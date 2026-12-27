# Plasma gallery screenshots

## Current gallery

**Measured on 2026-12-26.** These captures show the native Plasma 0.2.0 gallery built with Blood 0.0.24. The private Xvfb display was 1280 × 1024 at 96 dpi and 1× scale. Each window is 820 × 486. The session uses simulated data.

| Example | Dark | Light |
| --- | --- | --- |
| Appearance | [![Dark appearance](../gallery.png)](../gallery.png) | [![Light appearance](../gallery-light.png)](../gallery-light.png) |
| Simulated session | [![Dark session](../overlay.png)](../overlay.png) | [![Light session](../overlay-light.png)](../overlay-light.png) |

Refresh these four files from the repository root with the [native prerequisites](../native.md#repeat-locally). The capture script checks theme and session colors, stops each simulation and closes the window.

```sh
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/idle/run --gallery build/native/plain --readme docs --seconds 3
```

## Component checks

See the [before and after accessibility captures](../semantics.md#gallery-captures) for the checkbox, field and status examples in both themes.

The [keyboard navigation captures](../keyboard.md) show manual and automatic activation. The [focus management captures](../management.md) show a disabled trigger and its successor. The [focus trap checks](../focus.md) show the current modal and inline controls in both themes.

## Plasma UI 0.2.0 gallery before tightening

See the [combined session](../sessions.md), the [native keyboard focus comparisons](native/README.md) and the [updated before and after comparisons](tightening/README.md) for the searchable picker and narrow layouts.

**Measured on 2026-12-26.** Each PNG shows the complete release gallery window at 820 × 486 pixels, default density and 1× scale. The private Xvfb display was 1280 × 1024. The gallery used simulated data and the default lilac accent. The [gallery source](../../examples/gallery/examples.blood) shows the calls behind the examples.

| State | Dark | Light |
| --- | --- | --- |
| Appearance shows the entire component sidebar. | [![Dark overview](dark-overview.png)](dark-overview.png) | [![Light overview](light-overview.png)](light-overview.png) |
| The last plugin version has selection and focus. | [![Dark selector](dark-selector.png)](dark-selector.png) | [![Light selector](light-selector.png)](light-selector.png) |
| Session active locks Keyboard and preserves its value. | [![Dark disabled setting](dark-disabled-setting.png)](dark-disabled-setting.png) | [![Light disabled setting](light-disabled-setting.png)](light-disabled-setting.png) |
| The selected name wraps through the event suffix. Mouse has no devices. | [![Dark device picker](dark-device-picker.png)](dark-device-picker.png) | [![Light device picker](light-device-picker.png)](light-device-picker.png) |
| Cancel receives initial focus. Start test requires explicit activation. | [![Dark warning](dark-warning.png)](dark-warning.png) | [![Light warning](light-warning.png)](light-warning.png) |

These historical screenshots show the expanded `select` list. Input Overlay used the related `picker` with Previous and Next at the time. Both preserve full device names. See the [consumer audit](../consumer.md#component-migration-map).
