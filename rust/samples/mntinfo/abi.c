#include <sys/types.h>
#include <sys/mount.h>
#include <stdint.h>

// Keep the target's struct statfs layout on the C side.
int mounts(const void **table) {
    struct statfs *items = NULL;
    int n = getmntinfo(&items, MNT_WAIT);
    *table = items;
    return n;
}

uint64_t mount_fields(const void *table, int i, const char **from,
                      const char **to, const char **kind) {
    const struct statfs *entry = &((const struct statfs *)table)[i];
    *from = entry->f_mntfromname;
    *to = entry->f_mntonname;
    *kind = entry->f_fstypename;
    return entry->f_flags;
}
