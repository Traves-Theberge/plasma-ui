# Linux rendering and accessibility

This report records the native pass before the gallery switched to a model-owned filter editor. The [filtering and AT-SPI follow-up](filtering.md) repeats the allocation probe and tests a separate Linux adapter.

**Measured on 2026-12-26.** The local 0.2.0 gallery ran with Blood 0.0.23, stock SDK revision `f3fc22cb0beab5bef698feaf274a7d472deb61af`, on private Xvfb at 1280 × 1024, 96 dpi, 1×. The release gallery opened at 820 × 486. The adapter reported discrete NVIDIA GeForce RTX 3080, Vulkan, driver 620.85.02 and timestamp query support. Xvfb has no physical scanout. The tests used synthetic devices, isolated home directories and a shared exclusive Blood lock.

## Native frame timing

**Measured.** One timed run per build used 12 warm-up and 72 measured requests per action at 60 requests/s. The filter alternated typing “c” with Backspace over 128 names. Resize varied the width between 692 and 820 pixels in 4-pixel increments. Scrolling sent individual downward wheel pulses over the open list. The intervals below are between consecutive successful returns from presentation, using the monotonic CPU clock. Each group includes a 180 ms drain after the final request. It counts all completed presentations whose renderer entry falls inside the group. The first interval of each group is excluded. Pairs are median / nearest-rank p95 in milliseconds.

| Action | Before, presents and spacing | Updated, presents and spacing | Updated renderer entry to return | Inside wgpuSurfacePresent |
| --- | --- | --- | --- | --- |
| Filter | 72, 16.54 / 18.91 | 72, 16.66 / 17.20 | 8.04 / 8.59 | 7.89 / 8.41 |
| Resize | 72, 16.74 / 18.88 | 72, 16.67 / 17.40 | 7.62 / 8.35 | 7.45 / 8.16 |
| Scroll | 121, 9.17 / 16.38 | 72, 16.65 / 17.06 | 8.22 / 8.73 | 8.04 / 8.53 |

**Measured.** No spacing interval exceeded 25 ms in these runs. Resize also made 72 separate surface configuration calls at 3.95 / 4.72 ms after the changes, compared with 4.67 / 5.81 ms before. The host can configure before renderer entry. Do not add the percentiles. The release executable was 1,567,256 bytes before and 1,563,160 bytes after. The diagnostics only exist in the separate probe builds.

**Measured GPU work.** In a separate run, WebGPU timestamp queries bracketed the main render pass. Resolve, map and device poll followed each frame. Multiplying the tick difference by the queue timestamp period gave 16.38 / 17.41 µs for filtering and resize, and 17.41 / 17.41 µs for scrolling. The timestamp run recorded 70 filter, 72 resize and 72 scroll passes. Two filter requests had no separate presentation in this run. Before the changes, all three actions measured 16.38 / 17.41 µs across 72, 72 and 126 passes respectively. Samples fell on 1.024 µs increments. The scroll median moved by one increment. The interval excludes upload work before the pass, queue delay, readback, presentation and scanout. Synchronous readback changes scheduling, so the table uses the query-free build.

**Inferred.** The main measured wait is inside the FIFO presentation call. Its wall time includes host and driver work. This setup cannot separate copy, synchronization and virtual display costs, measure physical key-to-photon latency, or predict KDE Wayland pacing. More presentations per wheel pulse mean extra work. They do not establish smoother scrolling.

## Input and allocations

**Measured.** The uninstrumented release received alternating “c” and Backspace through XTest. A separate client read X11 pixel (200, 205) until the first row changed between the selected and unselected fills. Each sample started just before injection and ended after the expected pixel was read. Failed transitions time out. Polls sleep 200 µs between reads. This includes X client and server overhead, scheduler delays and polling granularity. The observation stops before a physical display.

**Measured.** After four warm-up strokes per process, four launch pairs alternated order for 160 observations per build. Median / p95 latency was 9.53 / 11.28 ms before and 10.23 / 12.86 ms after. The worst samples were 12.24 and 14.96 ms respectively. A preliminary single pair of 40 strokes each gave 9.48 / 10.59 ms and 8.85 / 9.51 ms. The change in direction prompted a longer paired test.

**Measured repeat.** Six more alternating launch pairs starting with the updated build gave 240 observations per executable. Uninstrumented median / p95 was 8.42 / 8.92 ms before and 8.47 / 9.07 ms after. A separate six-pair trace matched each keystroke to the next renderer entry and presentation. Median injection to entry was 0.248 → 0.250 ms, entry through queue submission was 0.202 → 0.198 ms and post-submit to return was 8.049 → 8.024 ms. Post-submit p95 was 8.655 → 9.164 ms. These measurements include trace overhead.

**Inferred.** The longer repeat did not reproduce the larger median increase from the four-pair run. The slower tail varies, and the traced post-submit interval dominates. These samples do not rule out a small input regression. A controlled compositor run would test whether this wait persists outside Xvfb.

**Measured allocation profile.** A separate release build took deltas of Blood's thread-local `std.perf.heap_allocs` and `heap_bytes` around the application update, view declaration and `RunDriver.after_draw` calls. Logging was outside the sampled intervals. Totals below cover the same 72 requests per action. The last column includes layout, host work and event routing within that driver call.

| Action | Update calls | View calls | View allocations / bytes | Driver calls | Update and driver allocations |
| --- | --- | --- | --- | --- | --- |
| Filter | 72 | 144 | 140 / 232,016 | 144 | 0 |
| Resize | 0 | 72 | 0 / 0 | 72 | 0 |
| Scroll | 72 | 216 | 0 / 0 | 216 | 0 |

**Measured.** The baseline showed the same allocation totals. Filter growth appeared during input-related view calls. Turning off sidebar replay in a temporary copy left the totals unchanged. This does not identify the exact owner of every buffer. A draw can be an input probe without a frame. These counters exclude unrelated event-loop work, C libraries, GPU memory, driver allocations and retained process memory.

## Wheel investigation

**Measured.** With the original row handlers and the updated focus styles, 72 wheel inputs produced 126 presentations. They spent 1,059.17 ms inside `wgpuSurfacePresent` combined. In a temporary host experiment, skipping a same-coordinate X11 move paired with a wheel event reduced that count to 72, but changed pixels on 10 of 13 stationary-pointer checks. The experiment was rejected and removed. Moving the pointer again on each wheel tick had hidden this difference during an earlier comparison.

**Inferred from source and isolated changes.** The X11 shell attaches a move event to each wheel event to provide coordinates. Blood tracks raw-input targets and schedules leave processing when a live target moves out from under the pointer. Moving the wheel handler from individual rows to their stable panel preserves the pointer updates and avoids that churn. This retains the original option IDs. Blood treats the panel as a focus stop, so Tab from the filter and Shift+Tab from the first result explicitly cross it. Consumers must [preserve the query on repeated open](api.md#searchable-device-lists).

**Measured after the library fix.** The final run made 72 presentations for 72 wheel inputs and spent 582.39 ms in presentation. A separate trial of the panel change made 72 presentations and spent 633.72 ms. The final implementation and its immediate predecessor produced identical full-window pixels on all 13 stationary-pointer checks. In the allocation runs, the same 72 scroll requests went from 428 view calls to 216. The avoided calls are the repeatable benefit. Total wait time also depends on driver scheduling.

The original library, the intermediate focus-only build and the final library all used the stock Blood event loop. Only the diagnostic probes added timers to a temporary copy. The gallery and overlay still use the standard launcher and unmodified SDK.

## Linux accessibility

**Measured.** The [private D-Bus test](../scripts/native/check-a11y) compiled the stock Linux shell and adapter with D-Bus headers available and WebGPU enabled. `blood_ui_capabilities()` had UI scale enabled and `UI_CAP_A11Y` clear. A separate listener in the private session received an `Announcement` with signature `sii`. This is a negative regression test. It calls the adapter directly to expose the incomplete wire behavior. The gallery does not attempt to use it.

The matching Blood source explains the gate.

- `pkg/ui/linux/ui_linux.h` probes for optional headers. In `shell_linux.c`, `UI_LINUX_A11Y_ENABLED` defaults to zero independently. Both conditions must pass before the capability, updates or announcements are enabled.
- `pkg/ui/window/shell.blood` checks the capability before forwarding the scene. `pkg/ui/linux/a11y_linux.c` connects to the session bus. It lacks the accessibility bus handshake, registered accessible objects and complete `siiva{sv}` event payloads specified in the host source.
- Leave the stock capability off. Forcing the flag would advertise a tree a screen reader cannot query. The [separate diagnostic adapter](filtering.md#linux-screen-reader-boundary) exercises registration and external queries. Screen-reader output and Orca interoperability remain unverified.

**Measured keyboard and contrast checks.** Blood previously drew an outer ring at the switch rail or checkbox mark using the window's fixed Dark text color. Light surfaces nearly hid it. Switches, checkboxes and sidebar links now use the palette outline on the full target. Swatches use the contrasting foreground inside their edge. [Private window captures](screenshots/native/README.md) show the differences. Native tests checked exact border pixels after Tab, End, Enter and Escape in both themes, including a long French device name. Scene tests cover Shift+Tab, locked controls, modal wrapping, cancellation and restoration in both densities and all three themes.

**Measured from palette colors.** Tests cover five accents in each theme. Text on the tested neutral, tinted and button hover surfaces clears 4.5:1. Neutral focus, switch tracks and thumb pairs clear 3:1. The dark cyan focus token against hover is 9.08:1 and the light teal token is 4.74:1. The danger hover label is close to the text threshold at 4.55:1. These are sRGB contrast calculations. This audit does not certify all rasterized text, arbitrary custom palettes or assistive technology.

## Verification

**Measured on this working tree.** `blood check` passed. `blood lint plasma` and `blood lint examples/gallery` each reported zero findings. `./run.sh --test` passed 29 gallery tests and `./run.sh --build` built the native gallery. `./scripts/test-overlay` passed 39 tests, built the independent app and ran its private offline demo against a temporary copy of this library. This checks working-tree compatibility. Git resolution of 0.2.0 and a consumer pin change remain separate work.

## Repeat locally

Use the [Linux prerequisites](../README.md#build-and-run-the-example), the matching trusted Blood source, wgpu-native headers and library, Python 3, Xvfb, XTest, Xlib, ImageMagick, Clang, pkg-config and the D-Bus and XCB development packages. The probes create isolated displays and a private D-Bus session. Start at the repository root.

```sh
export PATH="$HOME/.blood/bin:$PATH" BLOOD_TOOLCHAIN_AUTO=0
lock="$HOME/.cache/blood-heavy.lock"
flock "$lock" scripts/native/check-a11y
for mode in plain trace gpu alloc; do
    if [ "$mode" != gpu ]; then flock "$lock" scripts/native/build "$mode" || exit 1; fi
    flock "$lock" scripts/native/run "$mode" || exit 1
done
flock "$lock" scripts/native/run capture
python3 scripts/native/report.py build/native/{plain,trace,gpu,alloc}.log
```

For the optional pixel comparison, preserve a trusted pre-change trace executable as `build/native/reference` before rebuilding. Run `flock "$lock" scripts/native/run compare`. This opens each build sequentially, moves the pointer once, scrolls down nine times and up four times, then compares the entire X11 window at each settled step. A fresh checkout without a reference can still run all the other probes.

The wrappers stage a temporary Linux SDK and write binaries, PNGs and traces under ignored `build/native/`. The probes assume this gallery layout, scale and a single window. No probes, extra features or event handling changes enter the ordinary package or launcher.
