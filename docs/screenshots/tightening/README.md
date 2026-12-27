# Narrow windows and searchable devices

**Private Xvfb captures.** The left side shows the saved pre-change release. The right side shows the updated release. Each panel is a complete, unscaled window. The comparisons use the default lilac accent. See the [API](../../api.md#searchable-device-lists) and [consumer notes](../../consumer.md#component-migration-map).

| What to inspect, top to bottom | Dark | Light |
| --- | --- | --- |
| Narrow Appearance, Input Overlay, open device list and last filtered result | [Dark](dark-narrow.png) | [Light](light-narrow.png) |
| Button, checkbox, exclusive selector, disabled switch, field, status, warning dialog and chart | [Dark](dark-examples.png) | [Light](light-examples.png) |
| Default Appearance, compact Appearance, locked switch and compact device picker | [Dark](dark-density.png) | [Light](light-density.png) |
| Filter focus, wheel, End, search, last match, chosen value and empty result | [Dark](dark-search.png) | [Light](light-search.png) |

**Measured.** Xvfb used 1280 × 1024 at 1×. Narrow windows are 480 × 486 and wide windows are 820 × 486. The baseline window manager minimum was 780 × 470. The private X11 driver forced the old gallery to the same narrow size for comparison. The new minimum is 480 × 470.

The old gallery exposed three devices and no filter. The search sheets repeat its open picker on the left for context. The new gallery uses 128 synthetic devices. Entering `clavier` finds 17 results. Tab then End focuses the final match. Enter chooses the original device with suffix `event147` and restores focus to the trigger. Searching for `zzzz` leaves no results. No devices or network connections were used.
