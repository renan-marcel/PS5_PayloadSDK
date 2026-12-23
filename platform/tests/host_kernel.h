/*
 * PS5 Platform - the host's stand-in kernel, for tests (tests/host_kernel.c).
 * Copyright (C) 2026 Mihawk
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
#ifndef PS5PLATFORM_HOST_KERNEL_H
#define PS5PLATFORM_HOST_KERNEL_H

#include <stdbool.h>

enum {
   HOST_CALL_NONE,
   HOST_CALL_ALLOCATE,
   HOST_CALL_MAP,
   HOST_CALL_PROTECT,
   HOST_CALL_RESERVE,
};

/* The nth next call of that kind fails; with nth -1, every call fails until
 * host_fail(HOST_CALL_NONE, 0). */
void host_fail(int call, int nth);
/* The process whose direct memory is modelled:
 *   title    the whole pool, through either call;
 *   payload  measured on 13.60 with no application open: a zero total, a small
 *            pool the plain call takes from whatever the end, ForApp refused
 *            (evidence/probe-2026-12-23-payload);
 *   helper   a process beside a running application, as reported on a PS5 Pro,
 *            10.01 (c32d2be): the plain call refused, ForApp works. Its total
 *            was not reported; the model keeps the title's. */
enum host_process { HOST_TITLE, HOST_PAYLOAD, HOST_HELPER };
void host_process(enum host_process kind);
/* Direct-memory allocations outstanding. */
long long host_direct_allocations(void);
/* What sceKernelDebugOutText has written, as one string. */
void host_klog_text(char *out, unsigned long size);

#endif /* PS5PLATFORM_HOST_KERNEL_H */
