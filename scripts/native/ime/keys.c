// Send keys and clicks to the private KWin session. Words are "k:CODE",
// "c:CODE" (with Ctrl), "s:CODE" (with Shift), "p:X,Y" to click, "w:MS".
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <wayland-client.h>
#include "fake-input-client.h"

static struct org_kde_kwin_fake_input *fake;

static void found(void *d, struct wl_registry *r, uint32_t name, const char *iface, uint32_t version) {
    (void)d;
    if (!strcmp(iface, org_kde_kwin_fake_input_interface.name) && version >= 4)
        fake = wl_registry_bind(r, name, &org_kde_kwin_fake_input_interface, 4);
}
static void lost(void *d, struct wl_registry *r, uint32_t name) { (void)d; (void)r; (void)name; }

int main(int argc, char **argv) {
    if (!getenv("PLASMA_PRIVATE_IME")) return 1;
    struct wl_display *d = wl_display_connect(NULL);
    if (!d) return 2;
    static const struct wl_registry_listener on = { found, lost };
    wl_registry_add_listener(wl_display_get_registry(d), &on, NULL);
    wl_display_roundtrip(d);
    if (!fake) return 3;
    org_kde_kwin_fake_input_authenticate(fake, "plasma-ui", "private input method test");
    wl_display_roundtrip(d);
    for (int i = 1; i < argc; i++) {
        const char *w = argv[i];
        if (strlen(w) < 3 || w[1] != ':') return 4;
        unsigned mod = w[0] == 'c' ? 29 : w[0] == 's' ? 42 : 0;
        if (w[0] == 'w') { usleep((useconds_t)atoi(w + 2) * 1000); continue; }
        if (w[0] == 'p') {
            double x, y;
            if (sscanf(w + 2, "%lf,%lf", &x, &y) != 2) return 4;
            org_kde_kwin_fake_input_pointer_motion_absolute(fake, wl_fixed_from_double(x), wl_fixed_from_double(y));
            wl_display_roundtrip(d);
            usleep(30000);
            org_kde_kwin_fake_input_button(fake, 272, 1);
            wl_display_roundtrip(d);
            usleep(30000);
            org_kde_kwin_fake_input_button(fake, 272, 0);
        } else {
            unsigned key = (unsigned)atoi(w + 2);
            if (mod) org_kde_kwin_fake_input_keyboard_key(fake, mod, 1);
            org_kde_kwin_fake_input_keyboard_key(fake, key, 1);
            wl_display_roundtrip(d);
            usleep(20000);
            org_kde_kwin_fake_input_keyboard_key(fake, key, 0);
            if (mod) org_kde_kwin_fake_input_keyboard_key(fake, mod, 0);
        }
        wl_display_roundtrip(d);
        usleep(40000);
    }
    wl_display_disconnect(d);
    return 0;
}
