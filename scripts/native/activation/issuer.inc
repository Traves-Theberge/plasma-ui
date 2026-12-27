// Test-only issuer on a separate, focused Wayland client connection.
// Only the private KWin test build includes this. Never record the token.
#ifdef UI_LINUX_SHELL_UNITY
typedef struct { uint8_t *out; size_t capacity; size_t len; } PlasmaTestToken;
static void plasma_test_done(void *ctx, struct xdg_activation_token_v1 *object, const char *value) {
    (void)object;
    PlasmaTestToken *state = ctx;
    size_t n = strlen(value);
    if (n && n <= state->capacity) {
        memcpy(state->out, value, n);
        state->len = n;
    }
}
static const struct xdg_activation_token_v1_listener plasma_issued = {.done = plasma_test_done};
uint64_t blood_linux_probe_issue(uint64_t handle, uint8_t *out, uint64_t capacity) {
    BORROW_SHELL(s, handle);
    WaylandRegistry *reg = activation_target(s);
    if (!reg || !s->focused || !s->wl_seat) return 0;
    WlClipState *input = wl_clip_find(s);
    if (!input || !input->has_serial) return 0;
    struct xdg_activation_v1 *manager =
        wl_registry_bind(s->wl_reg, reg->activation_name, &xdg_activation_v1_interface, 1);
    if (!manager) return 0;
    struct xdg_activation_token_v1 *request = xdg_activation_v1_get_activation_token(manager);
    PlasmaTestToken state = {out, capacity, 0};
    if (request) {
        xdg_activation_token_v1_add_listener(request, &plasma_issued, &state);
        xdg_activation_token_v1_set_surface(request, s->wl_surf);
        xdg_activation_token_v1_set_serial(request, input->last_serial, s->wl_seat);
        xdg_activation_token_v1_commit(request);
        if (wl_display_roundtrip(s->wl_dpy) < 0) state.len = 0;
        xdg_activation_token_v1_destroy(request);
    }
    xdg_activation_v1_destroy(manager);
    return state.len;
}
#endif
