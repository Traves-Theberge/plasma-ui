// Loaded only by our private release probes. No timers, sampling threads or logs.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <poll.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <time.h>
#include <webgpu/webgpu.h>

struct counts {
    _Atomic uint64_t presents, failed, waits, timeouts;
#ifdef PLASMA_ATSPI_HEAP
    _Atomic uint64_t allocations, bytes;
#endif
#ifdef PLASMA_PRESENT_CPU
    _Atomic uint64_t present_cpu_ns;
#endif
};
static _Atomic(struct counts *) stats;
static pthread_t main_thread;
static int (*next_poll)(struct pollfd *, nfds_t, int);
static WGPUStatus (*next_present)(WGPUSurface);

__attribute__((constructor)) static void begin(void) {
    main_thread = pthread_self();
    next_poll = dlsym(RTLD_NEXT, "poll");
    next_present = dlsym(RTLD_NEXT, "wgpuSurfacePresent");
    const char *fd = getenv("PLASMA_IDLE_FD");
    if (!fd || !next_poll || !next_present) abort();
    void *p = mmap(NULL, sizeof(*stats), PROT_READ | PROT_WRITE, MAP_SHARED, atoi(fd), 0);
    if (p == MAP_FAILED) abort();
    stats = p;
}

int poll(struct pollfd *fds, nfds_t n, int timeout) {
    int result = next_poll(fds, n, timeout);
    int err = errno;
    // Blood's Linux host polls the display and wake pipe together, plus watches.
    if (stats && n >= 2 && timeout > 0 && pthread_equal(main_thread, pthread_self())) {
        stats->waits++;
        if (!result) stats->timeouts++;
    }
    errno = err;
    return result;
}

#ifdef PLASMA_PRESENT_CPU
static uint64_t thread_ns(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t)) abort();
    return (uint64_t)t.tv_sec*1000000000 + (uint64_t)t.tv_nsec;
}
#endif

WGPUStatus wgpuSurfacePresent(WGPUSurface surface) {
#ifdef PLASMA_PRESENT_CPU
    uint64_t start = thread_ns();
#endif
    WGPUStatus result = next_present(surface);
#ifdef PLASMA_PRESENT_CPU
    stats->present_cpu_ns += thread_ns() - start;
#endif
    if (result == WGPUStatus_Success) stats->presents++;
    else stats->failed++;
    return result;
}

#ifdef PLASMA_ATSPI_HEAP
// Test-only glibc counters across all threads. Avoid dlsym recursion during
// loader startup, and count only successful nonempty allocation requests.
#ifndef __GLIBC__
#error The AT-SPI heap probe requires glibc.
#endif
extern void *__libc_malloc(size_t);
extern void *__libc_calloc(size_t, size_t);
extern void *__libc_realloc(void *, size_t);

static void *record(void *p, size_t size) {
    struct counts *c = stats;
    if (c && p && size) {
        c->allocations++;
        c->bytes += size;
    }
    return p;
}

void *malloc(size_t size) { return record(__libc_malloc(size), size); }
void *calloc(size_t n, size_t size) { return record(__libc_calloc(n, size), n*size); }
void *realloc(void *ptr, size_t size) { return record(__libc_realloc(ptr, size), size); }
#endif
