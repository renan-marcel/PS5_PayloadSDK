#include <ps5platform/heap.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>

_Static_assert(sizeof(struct ps5_heap_stats) == 64, "heap stats size");
_Static_assert(offsetof(struct ps5_heap_stats, libc_fallbacks) == 40, "fallback offset");
_Static_assert(offsetof(struct ps5_heap_stats, in_use_bytes) == 56, "usage offset");

#ifndef ABI_ONLY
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
int __real_mkstemp(char *path);
int __wrap_mkstemp(char *path) {
    if (getenv("QUICK") && notified == 8 && getenv("FAIL_REF_FILE")) return -1;
    if (notified == 86 && getenv("FAIL_COPY")) return -1;
    if (notified == 58 && getenv("FAIL_IO")) return -1;
    if (notified == 59 && getenv("FAIL_INTEGRATION")) return -1;
    return __real_mkstemp(path);
}
int __real_ftruncate(int fd, off_t length);
int __wrap_ftruncate(int fd, off_t length) {
    if (getenv("FAIL_RESIZE")) return -1;
    return __real_ftruncate(fd, length);
}
int __real_pthread_create(pthread_t *, const pthread_attr_t *, void *(*)(void *), void *);
int __wrap_pthread_create(pthread_t *id, const pthread_attr_t *attr,
                          void *(*start)(void *), void *arg) {
    static unsigned created, producers;
    if (getenv("QUICK") && notified == 0 && getenv("FAIL_REF_WORKER")) return 11;
    if (notified == 103 && getenv("FAIL_SECOND") && ++producers == 2) return 11;
    if (notified == 57 && getenv("FAIL_WORKER") && ++created == 3) return 11;
    if (notified == 10 && getenv("FAIL_CHANNEL")) return 11;
    if (notified == 24 && getenv("FAIL_CROSS")) return 11;
    if (notified == 35 && getenv("FAIL_SYNC")) return 11;
    return __real_pthread_create(id, attr, start, arg);
}
static unsigned pauses;
int __real_usleep(unsigned);
int __wrap_usleep(unsigned micros) {
    if (micros != 500000) return __real_usleep(micros);
    ++pauses;
    return 0;
}
int sceKernelSendNotificationRequest(int a, struct request *r, size_t size, int b) {
    if (a || b || !r || size != sizeof *r || live || pauses != 8u * notified) abort();
    if (getenv("FAIL_NOTIFY") && !strcmp(r->message, "[04/135] PS5-SYS OK")) return -1;
    if (getenv("FAIL_VERSION") && !strcmp(r->message, "[61/135] VERSION OK")) return -1;
    if (getenv("FAIL_SUMMARY") && !strncmp(r->message, "LOTE ", 5)) return -1;
    ++notified;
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
