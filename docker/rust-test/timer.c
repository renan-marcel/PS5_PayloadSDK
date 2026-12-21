#include <stddef.h>
#include <time.h>
_Static_assert(sizeof(struct timespec) == 16, "timespec size");
_Static_assert(offsetof(struct timespec, tv_nsec) == 8, "nanosecond offset");
#ifdef ABI_ONLY
_Static_assert(CLOCK_MONOTONIC == 4, "SDK clock id");
#else
#include <stdlib.h>
_Static_assert(CLOCK_MONOTONIC == 1, "Linux clock id");
int __real_clock_gettime(clockid_t, struct timespec *);
int __real_nanosleep(const struct timespec *, struct timespec *);
int __wrap_clock_gettime(clockid_t id, struct timespec *out) {
    if (getenv("FAIL_CLOCK")) return -1;
    return __real_clock_gettime(id, out);
}
int __wrap_nanosleep(const struct timespec *req, struct timespec *rem) {
    if (getenv("FAIL_SLEEP")) return -1;
    if (getenv("FAIL_SHORT")) return 0;
    return __real_nanosleep(req, rem);
}
#endif
