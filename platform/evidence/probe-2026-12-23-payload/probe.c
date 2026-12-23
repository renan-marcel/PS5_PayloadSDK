/*
 * PS5 Platform - what a payload gets from the direct memory calls.
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * One small block at a time, released before the next. It stops at the first
 * release that fails, so it never holds more than one block.
 */
#include <ps5platform/kernel.h>

#include <fcntl.h>
#include <inttypes.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <sys/stat.h>
#include <unistd.h>

#define REPORT "/user/temp/direct-probe.txt"

typedef int32_t allocate_fn(int64_t, int64_t, size_t, size_t, int, int64_t *);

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

static int
try_block(const char *name, allocate_fn *allocate, int64_t end, size_t bytes)
{
   int64_t start = -1;
   const int32_t code = allocate(0, end, bytes, PS5_KERNEL_DIRECT_ALIGNMENT, PS5_KERNEL_DIRECT_TYPE_CPU, &start);
   line("%s end=0x%" PRIx64 " bytes=%zu code=0x%08" PRIx32, name, (uint64_t)end, bytes, (uint32_t)code);
   if (code != 0) {
      line("\n");
      return 1;
   }
   const int32_t released = sceKernelReleaseDirectMemory(start, bytes);
   line(" start=0x%" PRIx64 " release=0x%08" PRIx32 "\n", (uint64_t)start, (uint32_t)released);
   return released == 0;
}

int
main(void)
{
   const int64_t total = sceKernelGetDirectMemorySize();
   line("direct_total=%" PRId64 "\n", total);
   const int64_t ends[] = {total, INT64_MAX};
   for (int i = 0; i < 2; i++) {
      int64_t start = -1;
      size_t bytes = 0;
      const int32_t code = sceKernelAvailableDirectMemorySize(0, ends[i], 0, &start, &bytes);
      line("available end=0x%" PRIx64 " code=0x%08" PRIx32 " start=0x%" PRIx64 " bytes=%zu\n",
           (uint64_t)ends[i], (uint32_t)code, (uint64_t)start, bytes);
   }
   const size_t sizes[] = {(size_t)64 << 10, (size_t)2 << 20};
   int released = 1;
   for (int s = 0; s < 2; s++)
      for (int i = 0; i < 2; i++) {
         released = released && try_block("plain", sceKernelAllocateDirectMemory, ends[i], sizes[s]);
         released = released && try_block("for_app", sceKernelAllocateDirectMemoryForApp, ends[i], sizes[s]);
      }
   line("%s\n", released ? "done" : "stopped: a release failed");

   const int fd = open(REPORT, O_WRONLY | O_CREAT | O_TRUNC, 0644);
   if (fd < 0)
      return 1;
   const ssize_t n = write(fd, text, used);
   fchmod(fd, 0644);
   return close(fd) == 0 && n == (ssize_t)used && released ? 0 : 1;
}
