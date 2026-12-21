#include <pthread.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static atomic_uint live, attempts;
static unsigned created, joined;

int __real_pthread_create(pthread_t *, const pthread_attr_t *, void *(*)(void *), void *);
int __real_pthread_join(pthread_t, void **);

int __wrap_pthread_create(pthread_t *id, const pthread_attr_t *attr,
                          void *(*run)(void *), void *arg) {
    if (getenv("FAIL_CREATE") && created == 1) return 11;
    int rc = __real_pthread_create(id, attr, run, arg);
    if (!rc) ++created;
    return rc;
}

int __wrap_pthread_join(pthread_t id, void **out) {
    int rc = __real_pthread_join(id, out);
    if (!rc) ++joined;
    return rc;
}

void *ps5_heap_memalign(size_t align, size_t size) {
    if (++attempts == 2 && getenv("FAIL_HEAP")) return NULL;
    void *ptr;
    if (posix_memalign(&ptr, align, size)) return NULL;
    ++live;
    return ptr;
}

void ps5_heap_free(void *ptr) {
    if (!ptr || !live--) abort();
    free(ptr);
}

struct request { unsigned char reserved[45]; char message[3075]; };
int sceKernelSendNotificationRequest(int a, struct request *r, size_t size, int b) {
    const char *expected = getenv("EXPECTED");
    if (!expected || a || b || !r || size != sizeof *r || strcmp(r->message, expected) ||
        live || created != joined || created != (getenv("FAIL_CREATE") ? 1u : 2u)) abort();
    puts(r->message);
    return 0;
}
