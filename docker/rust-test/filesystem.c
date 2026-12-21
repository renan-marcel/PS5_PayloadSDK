#include <stdio.h>
#include <stdlib.h>
#include <string.h>

struct request { unsigned char reserved[45]; char message[3075]; };
int sceKernelSendNotificationRequest(int a, struct request *req, size_t size, int b) {
    const char *expected = getenv("EXPECTED");
    if (!expected || a || b || !req || size != sizeof *req ||
        strcmp(req->message, expected)) abort();
    puts(req->message);
    return 0;
}
