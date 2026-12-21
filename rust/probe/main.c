#include <stdint.h>
#include <stdio.h>

#if defined(PS5_NOTIFY) || defined(SYS_TEST)
#include <stddef.h>
typedef struct {
    char reserved[45];
    char message[3075];
} notify_request_t;
_Static_assert(sizeof(notify_request_t) == 3120, "notification size");
_Static_assert(offsetof(notify_request_t, message) == 45, "message offset");
extern int sceKernelSendNotificationRequest(int, notify_request_t *, size_t, int);
#endif

#ifdef SYS_TEST
extern int32_t rust_notify_test(void);
#ifndef PS5_NOTIFY
#include <string.h>
int sceKernelSendNotificationRequest(int a, notify_request_t *req, size_t n, int b) {
#ifdef PLATFORM_TEST
    const notify_request_t expected = {.message = "Rust - PS5-PLATFORM OK"};
#else
    const notify_request_t expected = {.message = "Rust - PS5-SYS OK"};
#endif
    if (a || b || !req || n != sizeof expected || memcmp(req, &expected, n)) return -1;
    puts(req->message);
    return 0;
}
#endif
#endif

#ifdef BASELINE
#define LABEL "C"
static uint32_t rust_sum(uint32_t a, uint32_t b) { return a + b; }
#else
#define LABEL "C + Rust"
extern uint32_t rust_sum(uint32_t a, uint32_t b);
#endif

#ifndef BASELINE
extern int32_t rust_buffer_test(void);
int32_t c_fill(uint8_t *dst, size_t capacity, size_t count) {
    if (count > capacity || count > INT32_MAX) return -1;
    for (size_t i = 0; i < count; ++i) dst[i] = (uint8_t)i;
    return (int32_t)count;
}
#endif

#ifdef HEAP_TEST
extern int32_t rust_heap_test(void);
#endif

#ifdef SUITE
typedef int (*entry_fn)(int, char **, char **);
extern int main(int, char **, char **);
int32_t c_check_entry(entry_fn entry) { return entry == main; }
int32_t c_check_sum(void) {
    return rust_sum(19, 23) == 42 && rust_sum(UINT32_MAX, 1) == 0;
}
int32_t c_check_buffer(void) { return rust_buffer_test(); }
#else
int main(void) {
    int ok = rust_sum(19, 23) == 42 && rust_sum(UINT32_MAX, 1) == 0;
    const char *result = ok ? "SUM OK" : "SUM FAIL";
#ifdef BUFFER_TEST
    if (ok) {
        int32_t status = rust_buffer_test();
        ok = status == 0;
        result = ok ? "BUFFER OK" :
                 status == 1 ? "BUFFER FAIL ZERO" :
                 status == 2 ? "BUFFER FAIL LIMIT" : "BUFFER FAIL DATA";
    }
#endif
#ifdef HEAP_TEST
    if (ok) {
        int32_t status = rust_heap_test();
        ok = status == 0;
        result = ok ? "HEAP OK" :
                 status == 1 ? "HEAP FAIL VEC" :
                 status == 2 ? "HEAP FAIL GROW" :
                 status == 3 ? "HEAP FAIL ALIGN" :
                 status == 4 ? "HEAP FAIL STRING" : "HEAP FAIL FREE";
    }
#endif
#ifdef SYS_TEST
    if (ok) {
        int32_t code = rust_notify_test();
        if (code == 0) return 0;
        printf("Rust notification error %d\n", code);
        ok = 0;
#ifdef PLATFORM_TEST
        result = "PS5-PLATFORM FAIL NOTIFY";
#else
        result = "PS5-SYS FAIL NOTIFY";
#endif
    }
#endif
    puts(result);
#ifdef PS5_NOTIFY
    notify_request_t req = {0};
    snprintf(req.message, sizeof req.message, "%s - %s", LABEL, result);
    int rc = sceKernelSendNotificationRequest(0, &req, sizeof req, 0);
    if (rc != 0) printf("Notification error %d\n", rc);
#endif
    return ok ? 0 : 1;
}
#endif
