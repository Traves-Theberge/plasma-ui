# Focus management verification

This is the evidence for [Focus management](PARITY.md#1-focus-theme-and-host-contracts). [FocusScopes](../plasma/scopes.blood) supplies the return policy for dynamic targets and nested scopes. The [API guide](api.md#focus-management) describes the order and lifetime contract. The [workspace views example](../examples/gallery/management.blood) uses the same public API available to applications.

## Try it

Open Focus management in the gallery. The narrow sidebar uses Focus manager. Choose Manage beside Projects. Tab reaches Disable view. Activating it leaves Projects visible and moves focus to Archive. Delete now removes Archive and skips the disabled row to reach Inbox. Delete again and Restore all becomes the only available action in the example. Restoring the sample gives focus to Inbox.

To exercise nesting, manage Inbox and use Shift+Tab to reach Remove view. The confirmation starts on Cancel. Escape returns to Remove view, and a second Escape returns to Inbox. Confirming instead removes both scopes in one step and gives focus to the next available view. The data is local to the gallery.

## Coverage

The [tests](../examples/gallery/management_tests.blood) use reordered lists, absent IDs, disabled controls, a missing opener, an empty parent, reopened scopes, foreign roots, stale messages, non-top Escape and removal of an entire branch. An unchanged focus target emits no command. A deliberate branch removal emits just one. A parent with no enabled destination receives an explicit focus clear. Stable IDs are the application's responsibility, including keeping the model's order consistent with the rendered controls.

**Measured in Blood scenes.** Keyboard tests cover Dark, Light and High contrast in regular and compact density at 480 × 470. They verify visible focus, Tab and Shift+Tab, Enter, Space, Escape and Delete, as well as dialog titles, action labels with view names, disabled states, access-tree isolation and removal of stale nodes. The [gallery smoke test](../examples/gallery/consumer_tests.blood) opens the page's action by pointer. The [static scene check](../examples/gallery/idle_tests.blood) includes the new page. The [palette tests](../examples/gallery/state_tests.blood) check text and focus contrast. The Linux [assistive technology bridge](filtering.md) remains a separate host requirement. These tests cover the scene's semantics without establishing speech output.

## Private native captures

The release gallery ran on a private 1280 × 1024 Xvfb display at 24-bit depth, 96 dpi and 1× scale. Each capture includes the full 820 × 486 window in regular density.

| State | Dark | Light |
| --- | --- | --- |
| Disable view has keyboard focus | [![Dark management panel](screenshots/management/dark-manage.png)](screenshots/management/dark-manage.png) | [![Light management panel](screenshots/management/light-manage.png)](screenshots/management/light-manage.png) |
| Focus moved to Archive after Projects became unavailable | [![Dark return](screenshots/management/dark-return.png)](screenshots/management/dark-return.png) | [![Light return](screenshots/management/light-return.png)](screenshots/management/light-return.png) |

## Keyboard cost and allocation check

**Measured on 2026-12-26.** The [release probe](../scripts/native/management.blood) uses the actual gallery model, focus commands, keyboard routing and layout with Blood's FakeShell and OutlineText. Three independent runs warmed each path with 20 cycles, timed 1,000 cycles and checked the final focus each time. Values are elapsed microseconds per complete keyboard cycle, using the median of the run averages. The probe checks the deltas of `std.perf.heap_allocs()` and `heap_bytes()` and fails if either increases.

| Operation | Run 1 | Run 2 | Run 3 | Median | Timed heap allocations | Timed bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Open, enter confirmation and cancel both levels | 207.069 | 207.520 | 213.177 | 207.520 | 0 | 0 |
| Disable Inbox and restore the list | 166.703 | 164.869 | 169.869 | 166.703 | 0 | 0 |
| Confirm removal, unwind both levels and restore | 227.689 | 225.696 | 234.747 | 227.689 | 0 | 0 |
| Delete directly and restore | 94.942 | 95.860 | 100.221 | 95.860 | 0 | 0 |

These are new interactions with no previous equivalent. The allocation result is limited to the warmed paths tested. First use can grow the stack, as can a new maximum nesting depth. Native rendering, GPU work, screen-reader output and physical input latency are outside the probe.

## Idle measurements and size

**Measured on 2026-12-26.** The [native test](../scripts/native/idle/check.py) drives the release gallery with XTest. It checks focus border pixels on both surfaces and after returning, deleting, confirming removal and restoring. [Presentation and poll counters](../scripts/native/idle/count.c) observe a single settled interval per state. Process CPU and main thread CPU each use one core as their denominator. RSS is the Linux process snapshot at the end of each interval. All wakes were timeouts. No presentations failed.

| State | Seconds | Presents | Wakes | Process CPU | Main thread CPU | RSS in KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Appearance before | 6.00019 | 0 | 3 | 0.00533% | 0.00135% | 230,804 |
| Appearance after | 6.00020 | 0 | 3 | 0.00507% | 0.00114% | 230,716 |
| Dark confirmation | 6.00019 | 0 | 3 | 0.02116% | 0.00113% | 232,640 |
| Dark return | 6.00019 | 0 | 3 | 0.02085% | 0.00122% | 232,648 |
| Light confirmation | 6.00019 | 0 | 3 | 0.00901% | 0.00120% | 232,680 |
| Light return | 6.00018 | 0 | 3 | 0.00864% | 0.00110% | 232,680 |

**Measured.** Both releases used the same toolchain and native probe. The previous release was saved before adding managed focus. The release gallery grew from 1,604,120 to 1,624,600 bytes, an increase of 20,480 bytes including the new example. Appearance RSS was 88 KiB lower in the second sample. The new panels have no pre-change equivalent. A separate private resize exercise verified the shortened sidebar label and visible return focus at 480 × 470.

**Inferred.** The static samples show no sustained redraw. The single observations cannot establish an improvement in CPU or memory, isolate driver work or measure real display latency.

**Measured compatibility.** Blood check, both lints, all 44 gallery tests and the normal and release builds passed. The temporary Input Overlay build passed its 65 tests and private demo. The consumer's pinned library, dependency lock, verified binaries and staged entries were unchanged. These results verify local compatibility. No new Git release was tested.

## Reproduce

Use the [local setup](../README.md#build-and-run-the-example). The native test uses Clang, Xvfb, XTest, dbus-run-session and Python with Pillow. Each command takes the shared lock. New test images go in the build directory.

```sh
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" blood check
flock --close "$lock" blood lint plasma
flock --close "$lock" blood lint examples/gallery
flock --close "$lock" ./run.sh --test
flock --close "$lock" scripts/native/build management
for i in 1 2 3
do
    flock --close "$lock" build/native/management
done
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/idle/run --gallery build/native/plain --management build/management-captures
./scripts/check-parity
```
