// Included in the staged wayland_linux.c alongside Blood's existing host table.
#ifdef UI_LINUX_SHELL_UNITY
static WaylandRegistry *activation_target(LinuxShell *s) {
    if (!s || s->dead || s->kind != UI_SURFACE_WAYLAND || !s->wl_surf || !s->wl_dpy ||
        !s->configured || s->no_key || ui_shell_core_is_closing(&s->core) ||
        !ui_shell_core_is_visible(&s->core)) return NULL;
    WaylandRegistry *reg = wayland_registry(s);
    return reg && !reg->closed && reg->activation_name ? reg : NULL;
}

uint64_t blood_linux_can_activate(uint64_t handle) {
    BORROW_SHELL(s, handle);
    return activation_target(s) != NULL;
}

uint64_t blood_linux_activate(uint64_t handle, const uint8_t *bytes, uint64_t len) {
    if (!bytes || !len || len > 4095 || memchr(bytes, 0, len)) return 2;
    BORROW_SHELL(s, handle);
    WaylandRegistry *reg = activation_target(s);
    if (!reg) return 0;

    // The receiving surface and the protocol object must share a connection.
    // Bind only when requested. No roundtrip, shared token slot or idle work.
    struct xdg_activation_v1 *activation =
        wl_registry_bind(s->wl_reg, reg->activation_name, &xdg_activation_v1_interface, 1);
    if (!activation) return 2;
    char token[4096];
    memcpy(token, bytes, len);
    token[len] = 0;
    xdg_activation_v1_activate(activation, token, s->wl_surf);
    for (size_t i = 0; i < len; ++i) ((volatile char *)token)[i] = 0;
    xdg_activation_v1_destroy(activation);
    // Blood's normal Wayland poll retries a pending flush on POLLOUT.
    if (wl_display_flush(s->wl_dpy) < 0 && errno != EAGAIN) return 2;
    return 1;
}
#endif
