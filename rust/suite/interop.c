#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

struct record { uint8_t tag; uint32_t value; int16_t delta; };

int suite_layout(size_t size, size_t alignment, size_t value, size_t delta) {
#ifdef __linux__
    if (getenv("FAIL_LAYOUT")) return 0;
#endif
    return size == sizeof(struct record) && alignment == _Alignof(struct record)
        && value == offsetof(struct record, value) && delta == offsetof(struct record, delta);
}

struct record suite_adjust(struct record r) {
    r.value += r.delta;
    r.tag ^= 0xff;
    return r;
}

int32_t suite_callback(int32_t (*fn)(int32_t, int32_t), int32_t seed) {
    return fn(fn(seed, 2), 3);
}

size_t suite_strlen(const char *s) { return strlen(s); }

void suite_sort(int32_t *values, size_t count, int (*cmp)(const void *, const void *)) {
    qsort(values, count, sizeof *values, cmp);
}

#ifndef __linux__
#include <ps5platform/kernel.h>
#endif

// Diagnostic only. A failed snapshot never becomes a successful zero reading.
int suite_zero_direct_total(void) {
#ifdef __linux__
    return getenv("ZERO_TOTAL") != NULL;
#else
    return sceKernelGetDirectMemorySize() == 0;
#endif
}
