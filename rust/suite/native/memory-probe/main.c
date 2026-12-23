/* Minimal title: reads the memory counters a title sees and checks which
 * folders it can write to. It allocates no direct memory. */
#include <ps5platform/memory.h>

#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#define REPORT "/app0/memory-probe.txt"
#define PENDING "/app0/memory-probe.tmp"

struct notify_request { char reserved[45]; char message[3075]; };
_Static_assert(sizeof(struct notify_request) == 3120, "notification size");
int sceKernelSendNotificationRequest(int, struct notify_request *, size_t, int);

static char text[2048];
static size_t used;
static int truncated;

__attribute__((format(printf, 1, 2))) static void line(const char *format, ...) {
    va_list args;
    va_start(args, format);
    const int n = vsnprintf(text + used, sizeof text - used, format, args);
    va_end(args);
    if (n < 0 || (size_t)n >= sizeof text - used) truncated = 1;
    else used += (size_t)n;
}

/* Create, write, rename and remove inside a private folder, as the suite does. */
static void check_folder(const char *root) {
    char dir[64], from[80], to[80];
    snprintf(dir, sizeof dir, "%s/probe-XXXXXX", root);
    if (!mkdtemp(dir)) {
        line("folder %s mkdtemp errno=%d\n", root, errno);
        return;
    }
    snprintf(from, sizeof from, "%s/a", dir);
    snprintf(to, sizeof to, "%s/b", dir);
    const char *failed = NULL;
    int code = 0;
    const int fd = open(from, O_WRONLY | O_CREAT | O_EXCL, 0600);
    if (fd < 0) { failed = "open"; code = errno; }
    else {
        if (write(fd, "ok", 2) != 2) { failed = "write"; code = errno; }
        if (close(fd) && !failed) { failed = "close"; code = errno; }
        if (!failed && rename(from, to)) { failed = "rename"; code = errno; }
        /* Exactly one of the two names exists, depending on where it stopped. */
        if (unlink(failed ? from : to) && !failed) { failed = "unlink"; code = errno; }
    }
    if (rmdir(dir) && !failed) { failed = "rmdir"; code = errno; }
    if (failed) line("folder %s %s errno=%d\n", root, failed, code);
    else line("folder %s ok\n", root);
}

static int save(void) {
    const int fd = open(PENDING, O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (fd < 0) return 0;
    size_t done = 0;
    while (done < used) {
        const ssize_t n = write(fd, text + done, used - done);
        if (n <= 0) break;
        done += (size_t)n;
    }
    const int closed = close(fd) == 0;
    if (done == used && closed && rename(PENDING, REPORT) == 0) return 1;
    unlink(PENDING);
    return 0;
}

int main(void) {
    struct ps5_memory_info info;
    const int complete = ps5_memory_info_query(&info);
    line("revision=%s\n", SDK_REVISION);
    line("direct_total=%" PRId64 "\n", info.direct_total);
    if (info.direct_status == PS5_MEMORY_OK)
        line("direct_free=%" PRIu64 " largest=%" PRIu64 " ranges=%" PRIu32 "\n",
             info.direct_free, info.direct_largest, info.direct_ranges);
    else line("direct_free=unknown status=%" PRId32 " code=0x%08" PRIx32 "\n",
              info.direct_status, (uint32_t)info.direct_result);

    int32_t code = info.flexible_configured_result;
    if (code == 0) line("flexible_configured=%" PRIu64 "\n", info.flexible_configured);
    else line("flexible_configured=unknown code=0x%08" PRIx32 "\n", (uint32_t)code);
    code = info.flexible_available_result;
    if (code == 0) line("flexible_available=%" PRIu64 "\n", info.flexible_available);
    else line("flexible_available=unknown code=0x%08" PRIx32 "\n", (uint32_t)code);

    check_folder("/app0");
    check_folder("/download0");
    check_folder("/user/temp");

    const int saved = !truncated && save();
    struct notify_request request = {0};
    snprintf(request.message, sizeof request.message, "Memory Probe | DIRECT %" PRId64 "B | %s",
             info.direct_total, saved ? "SALVO" : "FALHA AO SALVAR");
    sceKernelSendNotificationRequest(0, &request, sizeof request, 0);
    return complete && saved ? 0 : 1;
}
