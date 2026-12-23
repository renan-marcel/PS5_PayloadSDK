#include "ps5platform/memory.h"
#include "ps5platform/kernel.h"
#include <string.h>

struct walk {
   uint64_t free_bytes, largest_bytes;
   uint32_t ranges;
   int32_t result; /* the kernel's code, when it refused a search */
};

/* The free ranges below end. The counts are partial unless it returns
 * PS5_MEMORY_OK. */
static enum ps5_memory_status
walk_free(int64_t end, struct walk *walk)
{
   *walk = (struct walk){0};
   /* Ask for the largest hole, then search both sides. Process the smaller
    * side first: the stack is bounded by log2(pool/page), not holes.
    * No malloc: this is also used after an allocation failed. */
   struct span { int64_t low, high; } pending[64], current = {0, end};
   unsigned count = 0, queries = 0;
   for (;;) {
      if (current.high - current.low >= (int64_t)PS5_KERNEL_PAGE_SIZE) {
         int64_t start = 0;
         size_t bytes = 0;
         if (++queries > 8192)
            return PS5_MEMORY_INCOMPLETE;
         const int32_t result = sceKernelAvailableDirectMemorySize(current.low,
            current.high, PS5_KERNEL_PAGE_SIZE, &start, &bytes);
         /* The console returns SCE_KERNEL_ERROR_ENOMEM for an occupied
          * search interval; this is an empty branch, not a failed query. */
         if ((uint32_t)result == UINT32_C(0x8002000c)) {
            bytes = 0;
         } else if (result != 0) {
            walk->result = result;
            return PS5_MEMORY_RANGE_ERROR;
         }
         if (bytes) {
            if (start < current.low || start >= current.high ||
                bytes > (uint64_t)(current.high - start))
               return PS5_MEMORY_INVALID;
            walk->free_bytes += bytes;
            if (bytes > walk->largest_bytes)
               walk->largest_bytes = bytes;
            walk->ranges++;
            struct span left = {current.low, start};
            struct span right = {start + (int64_t)bytes, current.high};
            /* Process the smaller side first, so every nested pending
             * branch came from at most half its parent's range. */
            if (left.high - left.low > right.high - right.low) {
               struct span swap = left; left = right; right = swap;
            }
            if (right.high - right.low >= (int64_t)PS5_KERNEL_PAGE_SIZE) {
               if (count == 64)
                  return PS5_MEMORY_INCOMPLETE;
               pending[count++] = right;
            }
            current = left;
            continue;
         }
      }
      if (!count)
         return PS5_MEMORY_OK;
      current = pending[--count];
   }
}

bool
ps5_memory_query(struct ps5_memory_stats *stats)
{
   return ps5_memory_query_ex(stats, NULL);
}

bool
ps5_memory_query_ex(struct ps5_memory_stats *stats, int64_t *raw_total)
{
   if (!stats)
      return false;
   memset(stats, 0, sizeof(*stats));
   const int64_t total = sceKernelGetDirectMemorySize();
   if (raw_total)
      *raw_total = total;
   if (total <= 0)
      return false;
   stats->total_bytes = (uint64_t)total;
   size_t flexible = 0;
   if (sceKernelAvailableFlexibleMemorySize(&flexible) == 0)
      stats->flexible_bytes = flexible;
   struct walk walk;
   if (walk_free(total, &walk) != PS5_MEMORY_OK)
      return false;
   stats->free_bytes = walk.free_bytes;
   stats->largest_bytes = walk.largest_bytes;
   stats->free_ranges = walk.ranges;
   return true;
}

bool
ps5_memory_info_query(struct ps5_memory_info *info)
{
   if (!info)
      return false;
   memset(info, 0, sizeof(*info));
   size_t bytes = 0;
   info->flexible_configured_result = sceKernelConfiguredFlexibleMemorySize(&bytes);
   if (info->flexible_configured_result == 0)
      info->flexible_configured = bytes;
   bytes = 0;
   info->flexible_available_result = sceKernelAvailableFlexibleMemorySize(&bytes);
   if (info->flexible_available_result == 0)
      info->flexible_available = bytes;

   info->direct_total = sceKernelGetDirectMemorySize();
   if (info->direct_total < 0) {
      info->direct_status = PS5_MEMORY_SIZE_ERROR;
      return false;
   }
   /* A payload has no total, and a search that ends at zero is refused: its
    * pool answers a search with no end (evidence/probe-2026-12-23-payload). */
   struct walk walk;
   info->direct_status = walk_free(info->direct_total ? info->direct_total : INT64_MAX, &walk);
   info->direct_result = walk.result;
   if (info->direct_status != PS5_MEMORY_OK)
      return false;
   info->direct_free = walk.free_bytes;
   info->direct_largest = walk.largest_bytes;
   info->direct_ranges = walk.ranges;
   return info->flexible_configured_result == 0 && info->flexible_available_result == 0;
}
