/*
 * PS5 Platform - ps5_memory_info_query on the console, in a payload or a title.
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Reads the counters, takes one 2 MiB direct block, reads them again, releases
 * the block and reads them once more. It holds one block at most.
 */
#include <ps5platform/kernel.h>
#include <ps5platform/memory.h>

#include <fcntl.h>
#include <inttypes.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <sys/stat.h>
#include <unistd.h>

#define REPORT "/user/temp/memory-info.txt"
#define BLOCK ((size_t)2 << 20)

static char text[4096];
static size_t used;

__attribute__((format(printf, 1, 2))) static void
line(const char *format, ...)
{
   va_list args;
   va_start(args, format);
   const int n = vsnprintf(text + used, sizeof(text) - used, format, args);
   va_end(args);
   if (n > 0 && (size_t)n < sizeof(text) - used)
      used += (size_t)n;
}

static bool
read_info(const char *when)
{
   struct ps5_memory_info info;
   const uint64_t before = sceKernelReadTsc();
   const bool complete = ps5_memory_info_query(&info);
   const uint64_t ticks = sceKernelReadTsc() - before;
   line("%s complete=%d us=%" PRIu64 "\n", when, complete, ticks * 1000000 / sceKernelGetTscFrequency());
   line("%s direct status=%d result=0x%08" PRIx32 " total=%" PRId64 " free=%" PRIu64 " largest=%" PRIu64 " ranges=%" PRIu32 "\n",
        when, info.direct_status, (uint32_t)info.direct_result, info.direct_total, info.direct_free,
        info.direct_largest, info.direct_ranges);
   line("%s flexible configured=%" PRIu64 " code=0x%08" PRIx32 " available=%" PRIu64 " code=0x%08" PRIx32 "\n", when,
        info.flexible_configured, (uint32_t)info.flexible_configured_result, info.flexible_available,
        (uint32_t)info.flexible_available_result);
   return complete;
}

int
main(void)
{
   bool ok = read_info("before");
   int64_t start = -1;
   const int32_t code = sceKernelAllocateDirectMemory(0, INT64_MAX, BLOCK, PS5_KERNEL_DIRECT_ALIGNMENT,
                                                      PS5_KERNEL_DIRECT_TYPE_CPU, &start);
   line("block bytes=%zu code=0x%08" PRIx32 " start=0x%" PRIx64 "\n", BLOCK, (uint32_t)code, (uint64_t)start);
   if (code == 0) {
      ok = read_info("held") && ok;
      const int32_t released = sceKernelReleaseDirectMemory(start, BLOCK);
      line("release code=0x%08" PRIx32 "\n", (uint32_t)released);
      ok = released == 0 && ok;
   }
   ok = read_info("after") && code == 0 && ok;
   line("%s\n", ok ? "done" : "incomplete");

   const int fd = open(REPORT, O_WRONLY | O_CREAT | O_TRUNC, 0644);
   if (fd < 0)
      return 1;
   const ssize_t n = write(fd, text, used);
   fchmod(fd, 0644);
   return close(fd) == 0 && n == (ssize_t)used && ok ? 0 : 1;
}
