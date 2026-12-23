#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <unistd.h>
#include <sys/stat.h>
#ifdef __linux__
#include <stdlib.h>
int suite_mode(void) {
    const char *mode = getenv("SUITE_MODE");
    return mode ? atoi(mode) : 0;
}
int suite_persist(void) { return getenv("SUITE_REPORT") != NULL; }
int suite_quick(void) { return getenv("QUICK") != NULL; }
const char *suite_root(void) {
    const char *root = getenv("SUITE_ROOT");
    return root ? root : "/user/temp";
}
#define ps5_opendir opendir
#define ps5_readdir readdir
#define ps5_closedir closedir
#else
#include <ps5platform/libc.h>
int suite_mode(void) { return SUITE_MODE; }
int suite_persist(void) { return 1; }
int suite_quick(void) { return QUICK; }
/* A title sees its own folder as /app0 and has no /user/temp. */
#ifdef SUITE_NATIVE
const char *suite_root(void) { return "/app0"; }
#else
const char *suite_root(void) { return "/user/temp"; }
#endif
#endif

// Keep platform-specific flags and dirent layouts in the SDK's C headers.
int suite_open(const char *path, int create) {
    if (create) return open(path, O_WRONLY | O_CREAT | O_EXCL, 0600);
    return open(path, O_RDONLY | O_NOFOLLOW);
}

int suite_expect_open_error(const char *path, int create) {
    int fd = suite_open(path, create);
    if (fd < 0) return errno == (create ? EEXIST : ENOENT);
    close(fd);
    return 0;
}

// Called immediately on the same thread after a failed path operation.
int suite_path_error(void) {
    int code = errno;
    if (code == ENOENT) return 1;
    if (code == EEXIST) return 2;
    if (code == ENOTEMPTY) return 3;
    return 0;
}

int suite_mkdir(const char *path) {
#ifdef __linux__
    if (getenv("FAIL_SUBDIR")) return -1;
#endif
    return mkdir(path, 0700);
}

/* mkdtemp and create_new are private to the title's user, which the console's
 * FTP service is not. Only the finished report becomes readable. */
int suite_publish(const char *dir, const char *file) {
    return chmod(file, 0644) == 0 && chmod(dir, 0755) == 0;
}

int suite_entries(const char *path) {
#ifdef __linux__
    if (getenv("FAIL_LIST")) return -1;
#endif
    DIR *dir = ps5_opendir(path);
    if (!dir) return -1;
    int mask = 0;
    for (;;) {
        errno = 0;
        struct dirent *entry = ps5_readdir(dir);
        if (!entry) {
            if (errno) mask = -1;
            break;
        }
        const char *name = entry->d_name;
        if (!strcmp(name, ".") || !strcmp(name, "..")) continue;
        if (!strcmp(name, "a")) mask |= 1;
        else if (!strcmp(name, "b")) mask |= 2;
        else if (!strcmp(name, "c")) mask |= 4;
        else mask |= 8;
    }
    return ps5_closedir(dir) == 0 ? mask : -1;
}

// The entry point is selected by the build, never inferred from a zero size.
int suite_payload(void) {
#ifdef __linux__
    return getenv("SIM_PAYLOAD") != NULL;
#elif defined(SUITE_NATIVE)
    return 0;
#else
    return 1;
#endif
}

#include <sys/mman.h>
#include <stdint.h>
#include <pthread.h>
#define FLEX_BYTES 65536
static int flex_probe(int step) {
    volatile unsigned char *p = mmap(NULL, FLEX_BYTES, PROT_READ | PROT_WRITE,
                                    MAP_PRIVATE | MAP_ANON, -1, 0);
    if (p == MAP_FAILED) return 0;
    int ok = 1;
    if (step == 186) {
        p[0] = 11;
        p[FLEX_BYTES - 1] = 12;
        ok = p[0] == 11 && p[FLEX_BYTES - 1] == 12;
    }
    if (step == 188) ok = (uintptr_t)p % 4096 == 0;
    if (step == 189) {
        volatile unsigned char *q = mmap(NULL, FLEX_BYTES * 2, PROT_READ | PROT_WRITE,
                                         MAP_PRIVATE | MAP_ANON, -1, 0);
        if (q == MAP_FAILED) ok = 0;
        else {
            p[0] = 73;
            q[0] = p[0];
            q[FLEX_BYTES] = 42;
            ok = q[0] == 73 && q[FLEX_BYTES] == 42;
            if (munmap((void *)q, FLEX_BYTES * 2)) ok = 0;
        }
    }
    if (step == 190) {
        for (size_t i = 0; i < FLEX_BYTES; ++i) p[i] = 17;
        for (size_t i = 0; i < FLEX_BYTES; ++i) p[i] = 91;
        for (size_t i = 0; i < FLEX_BYTES; ++i)
            if (p[i] != 91) { ok = 0; break; }
    }
    if (step >= 191) {
        for (size_t i = 0; i < FLEX_BYTES; ++i) p[i] = (unsigned char)i;
        for (size_t i = 0; i < FLEX_BYTES; ++i)
            if (p[i] != (unsigned char)i) { ok = 0; break; }
    }
    return munmap((void *)p, FLEX_BYTES) == 0 && ok;
}
static void *flex_worker(void *arg) {
    return flex_probe(192) ? NULL : arg;
}
int suite_flex_probe(int step) {
    if (step != 192) return flex_probe(step);
    static int failure;
    pthread_t worker;
    void *out = NULL;
    if (pthread_create(&worker, NULL, flex_worker, &failure)) return 0;
    int ok = flex_probe(step);
    return pthread_join(worker, &out) == 0 && !out && ok;
}
