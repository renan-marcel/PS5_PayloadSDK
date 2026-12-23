/* Shared CPU/GPU direct-memory availability. No allocation or cached estimates. */
#ifndef PS5PLATFORM_MEMORY_H
#define PS5PLATFORM_MEMORY_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
struct ps5_memory_stats {
   uint64_t total_bytes, free_bytes, largest_bytes, flexible_bytes;
   unsigned free_ranges;
};
/* False means availability is unknown. A snapshot can change immediately;
 * callers must still handle allocation failure. Never called from a signal handler. */
/* Optional raw_total receives the signed result of the same size query,
 * even on failure. Use distinct storage. Discard stats on failure. */
bool ps5_memory_query_ex(struct ps5_memory_stats *stats, int64_t *raw_total);
bool ps5_memory_query(struct ps5_memory_stats *stats);

/* How reading the free direct ranges ended. */
enum ps5_memory_status {
   PS5_MEMORY_OK = 0,          /* every range read; none free is a valid answer */
   PS5_MEMORY_SIZE_ERROR = 1,  /* the total is negative: the size query failed */
   PS5_MEMORY_RANGE_ERROR = 2, /* the kernel refused a search: see direct_result */
   PS5_MEMORY_INCOMPLETE = 3,  /* too many ranges to read them all */
   PS5_MEMORY_INVALID = 4      /* the kernel answered outside the search */
};
/* Direct and flexible memory, each value beside what tells whether it was read.
 * A value that was not read is zero, never an estimate. */
struct ps5_memory_info {
   /* The kernel's answer as it is. Zero in a payload (13.60): it has no total,
    * yet the plain allocation call takes blocks from a small pool, which the
    * three direct counts below describe. Titles get their whole pool. */
   int64_t direct_total;
   uint64_t direct_free, direct_largest;                /* when direct_status is PS5_MEMORY_OK */
   uint64_t flexible_configured, flexible_available;    /* when their result is 0 */
   uint32_t direct_ranges;                              /* when direct_status is PS5_MEMORY_OK */
   int32_t direct_status;                               /* enum ps5_memory_status */
   int32_t direct_result;                               /* the kernel's code, with RANGE_ERROR */
   int32_t flexible_configured_result, flexible_available_result;
};
/* True when every value was read. On false the values that were read still
 * hold; a null info is false. It allocates nothing. The counts can change
 * immediately and free memory is no promise: handle allocation failure. Never
 * called from a signal handler. */
bool ps5_memory_info_query(struct ps5_memory_info *info);
#ifdef __cplusplus
}
#endif
#endif
