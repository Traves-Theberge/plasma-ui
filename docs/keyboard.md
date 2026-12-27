# Keyboard navigation verification

The [keyboard row](PARITY.md#1-focus-theme-and-host-contracts) covers the shared navigation policy, the [public API](api.md#keyboard-navigation), its [implementation](../plasma/keyboard.blood) and the [gallery example](../examples/gallery/keyboard.blood). Menus, tabs and toolbars can share the navigation policy. Their own structure, semantic roles and behaviors remain separate parity rows. Existing selectors keep their earlier keyboard contracts.

## Exercise the example

Open Keyboard navigation, called Keyboard in a narrow window. Press Ctrl+K and use Right. A cyan border moves to Move while the lilac border and Active tool readout still identify Select. Press Right again to skip Erase. Enter or Space now selects Draw. Tab exits to the orientation control and Shift+Tab restores Draw. Alt+M activates Move. Alt+E has no effect while Erase is disabled.

Switch to RTL and automatic activation. Left moves in the opposite logical direction from LTR. The strip is physically mirrored so the ring moves left on screen. Turn wrapping off to stop at an edge. In a vertical layout Up and Down follow the list regardless of direction. Home and End always choose the first and last enabled items in logical order.

## Scope and limitations

The [scene tests](../examples/gallery/keyboard_tests.blood) cover regular and compact density, light, dark and high contrast, the minimum window, reversed geometry, orthogonal arrows, bounded and wrapped movement, direct activation, remembered entry, empty and disabled groups, reordered targets, text editing and modal shortcut isolation. The [palette tests](../examples/gallery/state_tests.blood) check the selection tint, text and focus contrast across the built-in accent choices.

The library binds the real adjacent controls. There are no hidden focus sentinels. Blood 0.0.23 appends projected buttons to the tab table in `pkg/ui/routing/routes.blood` and walks it in `pkg/ui/step.blood`. Its [documented wiring here](api.md#roving-focus) intercepts only the required keys. If neighbors change, update both the policy and the bindings. A raw Tab walker outside this contract can still enumerate all buttons. Testing the scene access tree establishes which controls and states Blood exposes. The [Linux accessibility bridge](filtering.md) has its own host verification gate.

Blood's Linux host resolves physical shortcuts through XKB. The test uses a private X11 layout. It cannot establish how every keyboard layout, desktop reservation, IME or operating system delivers a chord. The [current direction example](direction.md) supersedes the former hand-reversed strip shown below. It uses a stable logical order, mirrors the sample and keeps settings and code left to right.

## Native captures

The private release gallery ran on Xvfb at 1280 × 1024, 24-bit depth, 96 dpi and 1× scale. The paired captures show the complete 820 × 486 window at regular density.

| State | Dark | Light |
| --- | --- | --- |
| Manual activation keeps Select active while Move has focus. | [![Dark manual](screenshots/keyboard/dark-manual.png)](screenshots/keyboard/dark-manual.png) | [![Light manual](screenshots/keyboard/light-manual.png)](screenshots/keyboard/light-manual.png) |
| Vertical arrows skip Erase and select Draw automatically. | [![Dark automatic](screenshots/keyboard/dark-automatic.png)](screenshots/keyboard/dark-automatic.png) | [![Light automatic](screenshots/keyboard/light-automatic.png)](screenshots/keyboard/light-automatic.png) |

The [minimum-size capture](screenshots/keyboard/dark-narrow.png) shows the vertical strip at 480 × 470 with Draw focused and Select active. To reproduce it, start on the default dark theme, resize the window, open Keyboard and press Ctrl+K, Right, Tab, Enter, Shift+Tab and Down.

## Navigation cost

**Measured on 2026-12-26.** Each of three release runs used 20 warm-up cycles per path followed by 1,000 timed cycles. The [probe](../scripts/native/keyboard.blood) routes real gallery input and checks focus and selection. It steps the scene after each key using Blood's FakeShell and OutlineText. Each value is the elapsed time in microseconds per whole cycle. The median is across the three run averages. The probe fails if either Blood heap counter increases during a timed batch.

| Cycle | Run 1 | Run 2 | Run 3 | Median | Allocations | Bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Horizontal manual | 345.300 | 352.541 | 353.300 | 352.541 | 0 | 0 |
| Vertical automatic | 243.706 | 251.881 | 302.304 | 251.881 | 0 | 0 |
| Shortcuts | 144.454 | 150.197 | 153.518 | 150.197 | 0 | 0 |

- The manual cycle presses Right twice, Enter, Tab, Shift+Tab, Home and Space.
- The automatic cycle presses Down twice, Tab, Shift+Tab and Home.
- The shortcuts cycle presses Alt+D, the disabled Alt+E, Alt+S and Ctrl+K.

The paths have different lengths and no pre-change equivalent. Zero allocations apply to the measured Blood heap after warm-up. These timings exclude cold initialization, native rendering, GPU presentation, physical input latency and screen-reader output.

## Idle and size

**Measured on 2026-12-26.** The [native test](../scripts/native/idle/check.py) uses XTest to drive keyboard and pointer input on the release gallery. It checks exact focus and selection colors, direction changes, disabled controls, activation, remembered Tab entry and both themes. The [counters](../scripts/native/idle/count.c) intercept WGPU surface presentations and the main event loop's blocking poll calls. Each row records one settled interval. Process and main thread CPU use one core as the denominator. RSS is a Linux process snapshot at the end of the interval. All observed wakes were timeouts. No presentations failed.

| State | Seconds | Presents | Poll wakes | Process CPU | Main thread CPU | RSS in KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Appearance before | 6.00019 | 0 | 3 | 0.00443% | 0.00111% | 231,096 |
| Appearance after | 6.00021 | 0 | 3 | 0.00510% | 0.00133% | 230,868 |
| Dark manual | 6.00025 | 0 | 3 | 0.02074% | 0.00141% | 231,444 |
| Dark automatic | 6.00018 | 0 | 3 | 0.00991% | 0.00148% | 231,500 |
| Light manual | 6.00019 | 0 | 3 | 0.00853% | 0.00116% | 231,132 |
| Light automatic | 6.00019 | 0 | 3 | 0.00873% | 0.00131% | 231,140 |

**Measured.** With the same release toolchain, the gallery grew from 1,624,600 to 1,645,080 bytes (+20,480 bytes, including the new example). The before sample used the saved release from the focus management pass. Only Appearance has a matching baseline. The RSS difference there was -228 KiB. A separate private resize check exercised both orientations at 480 × 470. The scene tests verify that the last line of code fits above the status bar in both densities.

**Inferred.** The keyboard example stayed idle between inputs under these test conditions. A single short interval per state cannot establish a long-term CPU or memory trend.

## Reproduce

Use the [local prerequisites](../README.md#build-and-run-the-example). The native probe requires Xvfb, XTest, Clang, dbus-run-session and Python with Pillow. The following commands serialize each job and save new captures under the build directory.

```sh
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" blood check
flock --close "$lock" blood lint plasma
flock --close "$lock" blood lint examples/gallery
flock --close "$lock" ./run.sh --test
flock --close "$lock" scripts/native/build keyboard
for i in 1 2 3
do
    flock --close "$lock" build/native/keyboard
done
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/idle/run --gallery build/native/plain --keyboard build/keyboard-captures
./scripts/check-parity
```
