#include "ps5platform/memory.h"
#include "ps5platform/kernel.h"
#include <assert.h>
#include <stdio.h>
#define UNIT 0x4000
static const unsigned holes[][2] = {{1,3}, {5,6}, {9,15}};
static int mode, reads;
static int32_t configured_code, available_code;
static int64_t last_end;
int64_t sceKernelGetDirectMemorySize(void) { reads++; return mode == 6 ? 0 : mode == 3 ? -1 : mode == 7 ? INT64_C(1) << 40 : 16 * UNIT; }
int32_t sceKernelAvailableFlexibleMemorySize(size_t *n) { *n = 42; return available_code; }
int32_t sceKernelConfiguredFlexibleMemorySize(size_t *n) { *n = 64; return configured_code; }
int32_t sceKernelAvailableDirectMemorySize(int64_t lo, int64_t hi, size_t a, int64_t *at, size_t *n) {
   (void)a; *at = 0; *n = 0;
   if (hi > last_end) last_end = hi;
   /* A payload's search that ends at its zero total is refused (13.60). */
   if (hi <= lo) return (int32_t)UINT32_C(0x8002000c);
   /* Every other page free: more holes than the walk may ask about. */
   if (mode == 7) {
      const int64_t first = (lo / UNIT + 1) / 2 * 2 * UNIT;
      if (first + UNIT > hi) return (int32_t)UINT32_C(0x8002000c);
      *at = first; *n = UNIT; return 0;
   }
   if (mode == 1) return 0;
   if (mode == 2) { *at = hi; *n = UNIT; return 0; }
   if (mode == 4) return -1;
   for (unsigned i=0; i<3; i++) {
      int64_t first = holes[i][0] * UNIT, last = holes[i][1] * UNIT;
      if (first < lo) first = lo;
      if (last > hi) last = hi;
      if (last > first && (uint64_t)(last-first) > *n) { *at=first; *n=last-first; }
   }
   return mode == 5 && !*n ? (int32_t)UINT32_C(0x8002000c) : 0;
}
static void test_info(void) {
   struct ps5_memory_info i;
   /* A title: the total, and the ranges below it. */
   mode=0; reads=0; last_end=0;
   assert(ps5_memory_info_query(&i) && reads == 1 && last_end == 16*UNIT);
   assert(i.direct_total == 16*UNIT && i.direct_status == PS5_MEMORY_OK && i.direct_result == 0);
   assert(i.direct_free == 9*UNIT && i.direct_largest == 6*UNIT && i.direct_ranges == 3);
   assert(i.flexible_configured == 64 && i.flexible_available == 42);
   assert(i.flexible_configured_result == 0 && i.flexible_available_result == 0);
   /* A payload: a zero total, reported as such, and the ranges all the same. */
   mode=6; last_end=0;
   assert(ps5_memory_info_query(&i) && last_end == INT64_MAX);
   assert(i.direct_total == 0 && i.direct_status == PS5_MEMORY_OK);
   assert(i.direct_free == 9*UNIT && i.direct_largest == 6*UNIT && i.direct_ranges == 3);
   assert(i.flexible_configured == 64 && i.flexible_available == 42);
   /* Nothing free is an answer. */
   mode=1;
   assert(ps5_memory_info_query(&i) && i.direct_status == PS5_MEMORY_OK && i.direct_free == 0 && i.direct_ranges == 0);
   /* Each failure has its own status, no partial counts, and flexible memory still read. */
   static const struct { int mode, status; int32_t result; int64_t total; } failures[] = {
      {3, PS5_MEMORY_SIZE_ERROR, 0, -1},
      {4, PS5_MEMORY_RANGE_ERROR, -1, 16*UNIT},
      {2, PS5_MEMORY_INVALID, 0, 16*UNIT},
      {7, PS5_MEMORY_INCOMPLETE, 0, INT64_C(1) << 40},
   };
   for (unsigned f=0; f<4; f++) {
      mode=failures[f].mode;
      assert(!ps5_memory_info_query(&i));
      assert(i.direct_status == failures[f].status && i.direct_result == failures[f].result);
      assert(i.direct_total == failures[f].total);
      assert(i.direct_free == 0 && i.direct_largest == 0 && i.direct_ranges == 0);
      assert(i.flexible_configured == 64 && i.flexible_available == 42);
   }
   /* A refused flexible counter keeps its code and leaves the others alone. */
   mode=0; configured_code=-5;
   assert(!ps5_memory_info_query(&i) && i.flexible_configured_result == -5 && i.flexible_configured == 0);
   assert(i.flexible_available == 42 && i.direct_status == PS5_MEMORY_OK && i.direct_free == 9*UNIT);
   configured_code=0; available_code=-6;
   assert(!ps5_memory_info_query(&i) && i.flexible_available_result == -6 && i.flexible_available == 0);
   assert(i.flexible_configured == 64);
   available_code=0;
   assert(!ps5_memory_info_query(NULL));
}
int main(void) {
   struct ps5_memory_stats s;
   assert(ps5_memory_query(&s));
   assert(s.total_bytes == 16*UNIT && s.free_bytes == 9*UNIT);
   assert(s.largest_bytes == 6*UNIT && s.free_ranges == 3 && s.flexible_bytes == 42);
   mode=5; assert(ps5_memory_query(&s) && s.free_bytes==9*UNIT && s.free_ranges==3);
   mode=1; assert(ps5_memory_query(&s) && s.free_bytes==0 && s.free_ranges==0);
   mode=2; assert(!ps5_memory_query(&s));
   mode=3; assert(!ps5_memory_query(&s));
   mode=4; assert(!ps5_memory_query(&s));
   assert(!ps5_memory_query(NULL));
   int64_t total = -42;
   reads = 0;
   assert(!ps5_memory_query_ex(NULL, &total) && reads == 0 && total == -42);
   mode=6; assert(!ps5_memory_query_ex(&s, &total) && total == 0 && reads == 1);
   mode=3; assert(!ps5_memory_query_ex(&s, &total) && total == -1 && reads == 2);
   mode=4; assert(!ps5_memory_query_ex(&s, &total) && total == 16*UNIT && reads == 3);
   mode=0; assert(ps5_memory_query_ex(&s, &total) && total == 16*UNIT && reads == 4);
   test_info();
   puts("memory: fragmented, exhausted, invalid and unavailable snapshots pass");
}
