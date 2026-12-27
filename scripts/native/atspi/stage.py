"""Pump the test ATK bridge on the Linux shell thread, without changing the SDK."""
from pathlib import Path
import sys

shell = Path(sys.argv[1]) / 'pkg/ui/linux/shell_linux.c'
source = shell.read_text()
for anchor, replacement in [
    ('#define UI_LINUX_A11Y_ENABLED 0', '''#define UI_LINUX_A11Y_ENABLED 1
#include <glib.h>
static uint64_t pump_accessibility(uint64_t wait_ms) {
    if (!g_getenv("PLASMA_PRIVATE_ATSPI")) return wait_ms;
    for (int i=0; i<32 && g_main_context_iteration(NULL, FALSE); ++i) {}
    // The stock XCB poll set lacks the accessibility bus. Only the private
    // experiment wakes periodically to service client requests while idle.
    return MIN(wait_ms, 8u);
}'''),
    ('    caps |= UI_CAP_A11Y;', '    if (g_getenv("PLASMA_PRIVATE_ATSPI")) caps |= UI_CAP_A11Y;'),
    ('        ok = ui_linux_a11y_update(', '''        extern void plasma_test_bind_host(UiLinuxA11y *, uint64_t);
        plasma_test_bind_host(s->a11y, host);
        ok = ui_linux_a11y_update('''),
    ('    if (tl_linux_in_live_cb) return 0u;\n    return blood_linux_poll(',
     '    if (tl_linux_in_live_cb) return 0u;\n    wait_ms = pump_accessibility(wait_ms);\n    return blood_linux_poll('),
    ('    bool live_entered = on_live ? linux_live_enter(host) : false;',
     '    wait_ms = pump_accessibility(wait_ms);\n    bool live_entered = on_live ? linux_live_enter(host) : false;'),
]:
    if source.count(anchor) != 1:
        raise RuntimeError(f'unexpected Blood source near {anchor!r}')
    source = source.replace(anchor, replacement)
shell.write_text(source)

# Blood validates the ELF dependencies against this exact local manifest.
manifest = shell.parents[1] / 'package.blood'
source = manifest.read_text()
marker = '"optional=dbus-1",'
if source.count(marker) != 1:
    raise RuntimeError('unexpected Linux library manifest')
manifest.write_text(source.replace(marker, marker+'''
                "atk-bridge-2.0", "atk-1.0", "gobject-2.0", "glib-2.0",'''))
