// Gallery-only effects. No desktop or filesystem dependency enters plasma.
#define _GNU_SOURCE
#include <fcntl.h>
#include <limits.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static bool settings_path(char *path, bool create) {
    const char *base = getenv("XDG_CONFIG_HOME");
    const bool xdg = base && base[0] == '/';
    if (!xdg) base = getenv("HOME");
    if (!base || base[0] != '/') return false;
    int n = snprintf(path, PATH_MAX, "%s%s", base, xdg ? "" : "/.config");
    if (n < 0 || n >= PATH_MAX - 48) return false;
    if (create) mkdir(path, 0700);
    strcpy(path + n, "/plasma-ui-gallery");
    if (create) mkdir(path, 0700);
    strcat(path, "/appearance");
    return true;
}

uint32_t gallery_load_theme(void) {
    char path[PATH_MAX], data[6];
    if (!settings_path(path, false)) return 0;
    int fd = open(path, O_RDONLY|O_CLOEXEC|O_NOFOLLOW|O_NONBLOCK);
    if (fd < 0) return 0;
    ssize_t n = read(fd, data, sizeof(data));
    close(fd);
    if (n != 5 || data[4] != '\n') return 0;
    uint32_t code = 0;
    for (int i = 0; i < 4; ++i) {
        if (data[i] < '0' || data[i] > '9') return 0;
        code = code*10 + (data[i]-'0');
    }
    return code;
}

uint32_t gallery_save_theme(uint32_t code) {
    char path[PATH_MAX], tmp[PATH_MAX];
    if (!settings_path(path, true) || code < 1000 || code > 9999) return 0;
    strcpy(tmp, path);
    strcat(tmp, ".XXXXXX");
    int fd = mkostemp(tmp, O_CLOEXEC);
    if (fd < 0) return 0;
    bool ok = dprintf(fd, "%u\n", code) == 5;
    if (close(fd) || !ok || rename(tmp,path)) { unlink(tmp); return 0; }
    return 1;
}

// Read only the appearance namespace. No synchronous round trips to the
// desktop. A single Blood one-shot watch handles authentication, writes
// and incoming changes. The default manual theme never opens a bus.
#if __has_include(<systemd/sd-bus.h>)
#include <systemd/sd-bus.h>
// Blood links the manifest's optional library only for this compiled branch.
static const char dependency[] __attribute__((used, section(".blood.deplibs"), aligned(1))) = "systemd";
#include <sys/epoll.h>
#include <time.h>
#define PORTAL "org.freedesktop.portal.Desktop"
#define SETTINGS "org.freedesktop.portal.Settings"
#define DESKTOP "/org/freedesktop/portal/desktop"
#define APPEARANCE "org.freedesktop.appearance"

static sd_bus *bus;
static sd_bus_slot *pending;
static int watch = -1;
static uint32_t subscribed, scheme, contrast;
static bool registered, more;

static void setting(const char *key, uint32_t value) {
    if (!strcmp(key,"color-scheme")) scheme = value <= 2 ? value : 0;
    if (!strcmp(key,"contrast")) contrast = value == 1;
}

static int changed(sd_bus_message *m, void *data, sd_bus_error *error) {
    (void)data; (void)error;
    const char *ns, *key;
    uint32_t value;
    if (sd_bus_message_read(m,"ss",&ns,&key) > 0 && !strcmp(ns,APPEARANCE) &&
        sd_bus_message_read(m,"v","u",&value) > 0) setting(key,value);
    return 0;
}

static int initial(sd_bus_message *m, void *data, sd_bus_error *error) {
    (void)data; (void)error;
    if (sd_bus_message_is_method_error(m,NULL) || sd_bus_message_enter_container(m,'a',"{sa{sv}}") <= 0) return 0;
    while (sd_bus_message_enter_container(m,'e',"sa{sv}") > 0) {
        const char *ns;
        if (sd_bus_message_read(m,"s",&ns) <= 0 || sd_bus_message_enter_container(m,'a',"{sv}") <= 0) break;
        while (sd_bus_message_enter_container(m,'e',"sv") > 0) {
            const char *key, *type;
            if (sd_bus_message_read(m,"s",&key) <= 0 || sd_bus_message_peek_type(m,NULL,&type) <= 0) return 0;
            uint32_t value;
            if (!strcmp(ns,APPEARANCE) && type && !strcmp(type,"u")) {
                if (sd_bus_message_read(m,"v","u",&value) > 0) setting(key,value);
            } else if (sd_bus_message_skip(m,"v") < 0) return 0;
            if (sd_bus_message_exit_container(m) < 0) return 0;
        }
        if (sd_bus_message_exit_container(m) < 0 || sd_bus_message_exit_container(m) < 0) break;
    }
    return 0;
}

static int read_settings(void) {
    pending = sd_bus_slot_unref(pending);
    return sd_bus_call_method_async(bus,&pending,PORTAL,DESKTOP,SETTINGS,"ReadAll",
                                    initial,NULL,"as",1,APPEARANCE);
}

static int owner(sd_bus_message *m, void *data, sd_bus_error *error) {
    (void)data; (void)error;
    const char *name, *old, *next;
    if (sd_bus_message_read(m,"sss",&name,&old,&next) > 0 && !strcmp(name,PORTAL)) {
        pending = sd_bus_slot_unref(pending);
        scheme = contrast = 0;
        if (*next) read_settings();
    }
    return 0;
}

void gallery_portal_close(void) {
    if (watch >= 0) close(watch);
    watch = -1;
    pending = sd_bus_slot_unref(pending);
    bus = sd_bus_close_unref(bus);
    scheme = contrast = subscribed = 0;
    registered = more = false;
}

int32_t gallery_portal_open(void) {
    if (bus || !getenv("DBUS_SESSION_BUS_ADDRESS")) return -1;
    if (sd_bus_open_user(&bus) < 0 ||
        sd_bus_match_signal_async(bus,NULL,PORTAL,DESKTOP,SETTINGS,"SettingChanged",changed,NULL,NULL) < 0 ||
        sd_bus_add_match_async(bus,NULL,"type='signal',sender='org.freedesktop.DBus',"
            "interface='org.freedesktop.DBus',member='NameOwnerChanged',arg0='" PORTAL "'",
            owner,NULL,NULL) < 0 || read_settings() < 0 ||
        (watch = epoll_create1(EPOLL_CLOEXEC)) < 0) {
        gallery_portal_close();
        return -1;
    }
    return watch;
}

static int32_t remaining_ms(void) {
    uint64_t deadline;
    if (sd_bus_get_timeout(bus,&deadline) < 0 || deadline == UINT64_MAX) return -1;
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC,&t);
    uint64_t now = (uint64_t)t.tv_sec*1000000 + t.tv_nsec/1000;
    if (deadline <= now) return 0;
    uint64_t ms = (deadline-now+999)/1000;
    return ms > INT_MAX ? INT_MAX : (int32_t)ms;
}

// Return the nearest D-Bus deadline in ms. No deadline means the app keeps
// its own timeout. A disconnected session disarms the watch permanently.
int32_t gallery_portal_pump(void) {
    if (!bus) return -2;
    // The window also wakes for pointer events and its own idle deadline.
    // sd_bus_process allocates even on an empty read. Dispatch only when
    // the bus descriptor is ready or sd-bus reports pending work.
    if (registered && !more) {
        struct epoll_event event;
        int32_t ms = remaining_ms();
        if (ms != 0 && epoll_wait(watch,&event,1,0) == 0) return ms;
    }
    int ready = 0;
    for (int i = 0; i < 32; ++i) {
        ready = sd_bus_process(bus,NULL);
        if (ready < 0) return -2;
        if (!ready) break;
    }
    int events = sd_bus_get_events(bus);
    if (events < 0) return -2;
    struct epoll_event ev = {.events = (uint32_t)events};
    if (!registered || ev.events != subscribed) {
        if (epoll_ctl(watch,registered ? EPOLL_CTL_MOD : EPOLL_CTL_ADD,sd_bus_get_fd(bus),&ev) < 0) return -2;
        registered = true;
        subscribed = ev.events;
    }
    more = ready > 0;
    return more ? 0 : remaining_ms();
}

uint32_t gallery_portal_scheme(void) { return scheme; }
uint32_t gallery_portal_contrast(void) { return contrast; }
#else
int32_t gallery_portal_open(void) { return -1; }
void gallery_portal_close(void) {}
int32_t gallery_portal_pump(void) { return -2; }
uint32_t gallery_portal_scheme(void) { return 0; }
uint32_t gallery_portal_contrast(void) { return 0; }
#endif
