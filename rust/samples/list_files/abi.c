#include <sys/stat.h>
#include <dirent.h>
#include <errno.h>
#include <ps5platform/libc.h>

// Borrow d_name only until the next call for this directory.
int next_name(void *dir, const char **name) {
    errno = 0;
    struct dirent *entry = ps5_readdir(dir);
    if (!entry) return errno ? -1 : 0;
    *name = entry->d_name;
    return 1;
}

int path_kind(const char *path) {
    struct stat st;
    if (lstat(path, &st)) return -1;
    return S_ISDIR(st.st_mode);
}
