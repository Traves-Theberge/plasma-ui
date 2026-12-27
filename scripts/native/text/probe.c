// Diagnostic only. Build against the exact source staged by plasma_sdk.
#include "linux/text_linux.c"

int main(void) {
    const char *strings[] = {"Launch 🚀", "קיצורים · Shortcuts", "Shortcuts"};
    for (int scale = 1; scale <= 2; ++scale) {
        UiText *t = ui_text_create(scale);
        if (!t) return 1;
        SizedFont *f = get_font(t, 0, 16*20);
        SizedFont *fb = get_font(t, FALLBACK_SLOT, 16*20);
        if (!f || !fb) return 2;
        printf("primary=%s fallback=%s\n", f->ft->family_name, fb->ft->family_name);
        for (size_t i = 0; i < 3; ++i) {
            const uint8_t *s = (const uint8_t *)strings[i];
            size_t len = strlen(strings[i]);
            const Shaped *g = NULL;
            float width = 0;
            uint32_t n = shape(t, f, fb, s, len, &width, &g);
            float measured = ui_text_measure(t, scale, s, len, 20, 0, NULL, 0);
            unsigned missing = 0;
            printf("%dx %s measured=%.3f drawn_advance=%.3f visual_latin=",scale,strings[i],measured,width/scale);
            for (uint32_t j=0; j<n; j++) {
                if (!g[j].gid) missing++;
                uint8_t c = s[g[j].cluster];
                if ((c>='a' && c<='z') || (c>='A' && c<='Z')) putchar(c);
            }
            printf(" missing=%u\n", missing);
            if (!n || measured <= 0 || fabsf(measured-width/scale) > 0.01f) return 3;
        }
        ui_text_destroy(t);
    }
    return 0;
}
