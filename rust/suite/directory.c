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
#define ps5_opendir opendir
#define ps5_readdir readdir
#define ps5_closedir closedir
#else
#include <ps5platform/libc.h>
int suite_mode(void) { return SUITE_MODE; }
int suite_persist(void) { return 1; }
int suite_quick(void) { return QUICK; }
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
