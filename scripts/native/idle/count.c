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
#include <webgpu/webgpu.h>

struct counts {
    _Atomic uint64_t presents, failed, waits, timeouts;
};
static struct counts *stats;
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

WGPUStatus wgpuSurfacePresent(WGPUSurface surface) {
    WGPUStatus result = next_present(surface);
    if (result == WGPUStatus_Success) stats->presents++;
    else stats->failed++;
    return result;
}
