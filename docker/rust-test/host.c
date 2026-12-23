#include <ps5platform/heap.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>

_Static_assert(sizeof(struct ps5_heap_stats) == 64, "heap stats size");
_Static_assert(offsetof(struct ps5_heap_stats, libc_fallbacks) == 40, "fallback offset");
_Static_assert(offsetof(struct ps5_heap_stats, in_use_bytes) == 56, "usage offset");

#include <ps5platform/memory.h>
#include <fcntl.h>
#include <sys/stat.h>
_Static_assert(sizeof(struct ps5_memory_stats) == 40, "memory size");
_Static_assert(offsetof(struct ps5_memory_stats, free_ranges) == 32, "ranges offset");
_Static_assert(sizeof(struct ps5_memory_info) == 64, "memory info size");
_Static_assert(offsetof(struct ps5_memory_info, direct_ranges) == 40, "info ranges offset");
_Static_assert(offsetof(struct ps5_memory_info, flexible_available_result) == 56, "info result offset");
#ifdef ABI_ONLY
_Static_assert((O_RDWR | O_NOFOLLOW) == 0x102 && (O_CREAT | O_EXCL) == 0xa00 && sizeof(mode_t) == 2, "SDK flags");
#else
_Static_assert((O_RDWR | O_NOFOLLOW) == 0x20002 && (O_CREAT | O_EXCL) == 0xc0 && sizeof(mode_t) == 4, "Linux flags");
#include <malloc.h>
static _Atomic size_t used;
static _Atomic unsigned live;
static _Atomic unsigned attempts;
static int notified;
void *ps5_heap_memalign(size_t alignment, size_t size) {
    const char *fail = getenv("FAIL_ALLOC");
    unsigned attempt = ++attempts;
    if (notified == 119 && getenv("FAIL_PROJECT")) return NULL;
    if (notified == 56 && getenv("FAIL_FRAGMENT")) return NULL;
    if (notified == 66 && getenv("FAIL_CLEANUP")) return NULL;
    if (notified == 22 && size == 8192 && getenv("FAIL_REALLOC")) return NULL;
    if (fail && attempt == atoi(fail)) return NULL;
    void *ptr;
    if (posix_memalign(&ptr, alignment, size)) return NULL;
    used += malloc_usable_size(ptr);
    ++live;
    return ptr;
}
void ps5_heap_free(void *ptr) {
    if (!ptr || !live) abort();
    used -= malloc_usable_size(ptr);
    --live;
    free(ptr);
}
void ps5_heap_stats(struct ps5_heap_stats *out) {
    size_t bytes = used;
    *out = (struct ps5_heap_stats){ .mapped_bytes = (bytes + 16383) & ~(size_t)16383,
        .in_use_bytes = notified == 25 && getenv("FAIL_STATS") ? 0 : bytes };
}
void ps5_heap_trim(void) {
    if (live || !notified) abort();
}
struct request { unsigned char reserved[45]; char message[3075]; };
#ifdef SUITE
#include <pthread.h>
#include <errno.h>
#include <stdarg.h>
int __real_open(const char *, int, ...);
int __wrap_open(const char *path, int flags, ...) {
    if (notified == 161 && getenv("MISSING_ERROR")) {
        errno = !strcmp(getenv("MISSING_ERROR"), "io") ? EIO : EACCES;
        return -1;
    }
    if (!(flags & O_CREAT)) return __real_open(path, flags);
    va_list args;
    va_start(args, flags);
    int mode = va_arg(args, int);
    va_end(args);
    return __real_open(path, flags, mode);
}
int32_t sceKernelConfiguredFlexibleMemorySize(size_t *n) {
    *n = 8u << 20;
    return getenv("FAIL_FLEX") ? -1 : 0;
}
int32_t sceKernelAvailableFlexibleMemorySize(size_t *n) {
    *n = getenv("BAD_FLEX") ? (9u << 20) : (4u << 20);
    return 0;
}
bool ps5_memory_query_ex(struct ps5_memory_stats *out, int64_t *raw_total) {
    static unsigned memory_reads;
    if (++memory_reads != 1) abort();
    *raw_total = getenv("ZERO_TOTAL") ? 0 : getenv("FAIL_SIZE") ? -1 : 131072;
    if (*raw_total <= 0 || getenv("FAIL_MEMORY")) return false;
    *out = (struct ps5_memory_stats){ 131072, 65536, 32768, 16384, 2 };
    if (notified == 135 && getenv("INVALID_MEMORY")) out->largest_bytes = 65537;
    return true;
}
int ps5_platform_report(char *line, size_t size) {
    static unsigned full_reports;
    if (size == 320 && ++full_reports != 1) abort();
    if (notified == 143 && getenv("INVALID_REPORT")) {
        line[0] = (char)0xff;
        line[1] = 0;
        return 1;
    }
    return snprintf(line, size, "platform exec=0/0MiB shm=0/0MiB views=0 ranges=0/0MiB committed=0MiB");
}
int __real_mkstemp(char *path);
int __wrap_mkstemp(char *path) {
    if (notified == 128 && getenv("FAIL_REF_FILE")) return -1;
    if (notified == 86 && getenv("FAIL_COPY")) return -1;
    if (notified == 58 && getenv("FAIL_IO")) return -1;
    if (notified == 59 && getenv("FAIL_INTEGRATION")) return -1;
    return __real_mkstemp(path);
}
int __real_ftruncate(int fd, off_t length);
int __wrap_ftruncate(int fd, off_t length) {
    if ((notified == 19 && getenv("FAIL_RESIZE")) || (notified == 158 && getenv("FAIL_PERSIST"))) return -1;
    return __real_ftruncate(fd, length);
}
int __real_pthread_create(pthread_t *, const pthread_attr_t *, void *(*)(void *), void *);
int __wrap_pthread_create(pthread_t *id, const pthread_attr_t *attr,
                          void *(*start)(void *), void *arg) {
    static unsigned created, producers;
    if (notified == 179 && getenv("FAIL_SYNC_WORKER")) return 11;
    if (notified == 120 && getenv("FAIL_REF_WORKER")) return 11;
    if (notified == 103 && getenv("FAIL_SECOND") && ++producers == 2) return 11;
    if (notified == 57 && getenv("FAIL_WORKER") && ++created == 3) return 11;
    if (notified == 10 && getenv("FAIL_CHANNEL")) return 11;
    if (notified == 24 && getenv("FAIL_CROSS")) return 11;
    if (notified == 35 && getenv("FAIL_SYNC")) return 11;
    return __real_pthread_create(id, attr, start, arg);
}
static unsigned pauses, emitted;
int suite_mode(void);
// Failure injection targets logical steps, independent of the UI cadence.
void suite_begin_step(int id) { notified = id - 1; }

int __real_rename(const char *from, const char *to);
int __wrap_rename(const char *from, const char *to) {
    if (getenv("FAIL_SAVE") && strstr(to, "/report.csv")) { errno = ENOSPC; return -1; }
    return __real_rename(from, to);
}
int __real_usleep(unsigned);
int __wrap_usleep(unsigned micros) {
    if (micros != 500000) return __real_usleep(micros);
    ++pauses;
    return 0;
}
int sceKernelSendNotificationRequest(int a, struct request *r, size_t size, int b) {
    if (a || b || !r || size != sizeof *r || live) abort();
    int mode = suite_mode();
    if (!mode && pauses != 8u * emitted && strcmp(r->message, "REPORT FAIL SAVE")) abort();
    if (mode && (!strncmp(r->message, "TOTAL ", 6) || !strncmp(r->message, "LOTE ", 5))) {
        unsigned expected = mode == 1 ? (getenv("QUICK") ? 1 : 13) : 0;
        if (pauses != 8u * expected) abort();
    }
    if (getenv("MISS_GROUP") && !strncmp(r->message, "[1-15/", 6)) return -1;
    if (getenv("MISS_RAW_SUMMARY") && !strncmp(r->message, "TOTAL 195 | OK 195 ", 19)) return -1;
    const char *miss = getenv("MISS");
    if (miss && notified + 1 == atoi(miss) && strstr(r->message, " OK")) return -1;
    if (getenv("FAIL_NOTIFY") && !strcmp(r->message, "[04/195] PS5-SYS OK")) return -1;
    if (getenv("FAIL_VERSION") && !strcmp(r->message, "[61/195] VERSION OK")) return -1;
    if (getenv("FAIL_SUMMARY") && !strncmp(r->message, "LOTE ", 5)) return -1;
    ++emitted;
    puts(r->message);
    return 0;
}
#else
int sceKernelSendNotificationRequest(int a, struct request *r, size_t size, int b) {
    const char *fail = getenv("FAIL_ALLOC");
#ifdef REFERENCE
    const char *expected = "Rust | N 4 | SUM 72 | >= 20 | HITS 2";
#elif defined(PROJECT)
    const char *expected = "Rust App | N 3 | SUM 60";
#else
    const char *expected = !fail ? "Rust - APP HEAP OK" :
        atoi(fail) == 1 ? "VEC FAIL" : atoi(fail) == 2 ? "GROW FAIL" : "STRING FAIL";
#endif
    if (a || b || !r || size != sizeof *r || strcmp(r->message, expected)) abort();
    notified = 1;
    puts(r->message);
    return 0;
}
#endif
#endif
