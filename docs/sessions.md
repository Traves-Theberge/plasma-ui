# Offline session gallery and consumer

Open **Input Overlay** in the gallery. This is an offline example. Synthetic keyboard and mouse rates add up to the number above the chart. Start the demo to update the rates. The switches and source editor stay locked until you stop. The chart retains a preview of the signal while idle. Disabling both inputs clears the bars, disables Start and explains how to proceed.

**Edit source** opens a draft with the receiver's source-name rules and plugin selector. Use an empty name or a space to see the inline error. Apply stays disabled until the name is valid. Use the arrow keys to change plugin versions. Escape and Cancel discard the draft. Apply updates the session summary. Both paths restore focus to Edit source. The examples for individual controls keep their own state.

## Private gallery captures

**Measured on 2026-12-26.** These are actual gallery windows on a private 1280 × 1024 Xvfb display, 96 dpi, 1×. The normal window was 820 × 486. The narrow window was 480 × 470. The keyboard tests also cover the high contrast theme and the compact density.

| State | Dark | Light |
| --- | --- | --- |
| Previous preview | [Dark](screenshots/sessions/before-dark.png) | [Light](screenshots/sessions/before-light.png) |
| Session ready | [Dark](screenshots/sessions/dark.png) | [Light](screenshots/sessions/light.png) |
| Input required | [Dark](screenshots/sessions/dark-empty.png) | [Light](screenshots/sessions/light-empty.png) |
| Invalid draft | [Dark](screenshots/sessions/dark-validation.png) | [Light](screenshots/sessions/light-validation.png) |
| Running | [Dark](screenshots/sessions/dark-active.png) | [Light](screenshots/sessions/light-active.png) |
| Narrow after applying settings | [Dark](screenshots/sessions/dark-narrow.png) | [Light](screenshots/sessions/light-narrow.png) |

## Chart costs

The [activity control](../plasma/activity.blood) accepts an optional inner width. With a known width it paints the bars on one decorative canvas. A flexible container can continue to use the original call. Both keep the current rate, sample count and peak as accessible text. The [gallery](../examples/gallery/view.blood) owns its sidebar width, divider and pane padding. It passes the remaining width to the chart. An app that changes its own insets should update that calculation.

**Measured.** In a release experiment the overlay's previous single canvas cost 25.05 µs per update. Replacing it with the flexible chart's 40 layout nodes took 31.89 µs. The result was the median of 12 paired runs per build. This is why the session preview uses the width argument.

## Gallery performance

**Measured.** Both revisions were local Plasma 0.2.0 builds with Blood 0.0.23. The baseline is the [previous filtering pass](filtering.md). Jobs ran sequentially under the shared lock. The uninstrumented builds ran on private Xvfb with an NVIDIA GeForce RTX 3080. One warm-up launch per executable preceded four alternating launch pairs. The harness sampled first paint from process launch to observation of the lilac appearance swatch. It then opened the session page and checked the Start and Stop fills with XTest input and X11 pixel reads.

| Gallery measurement | Previous | Updated |
| --- | ---: | ---: |
| Median first paint, ms | 349.42 | 343.25 |
| Median idle CPU, percent of one core | 0.00 | 0.00 |
| Median running CPU, percent of one core | 2.50 | 2.18 |
| Median idle RSS, MiB | 159.33 | 159.36 |
| Median running RSS, MiB | 159.38 | 159.41 |
| Median running private memory, MiB | 61.27 | 61.20 |
| Release executable, bytes | 1,567,256 | 1,575,448 |
| Median update and layout, µs | 54.48 | 49.82 |
| Warm Blood heap allocations per 1,000 updates | 0 | 0 |

**Method.** Process CPU came from user and system tick deltas in `/proc/<pid>/stat` over 2 seconds idle and 3.2 seconds running. A single tick represents about 0.50 and 0.31 percentage points respectively. Resident memory and private clean plus dirty memory came from `smaps_rollup` at each interval's end. A separate release harness dispatched demo ticks and called `Scene.step_with` with `FakeShell` and `OutlineText`. It warmed up for 20 ticks and timed 1,000 more in each of 12 alternating pairs. Blood's thread-local heap counters bracketed the same loop. This excludes device access, scheduling, GPU work and presentation.

**Inferred.** The gallery avoided a noticeable CPU or memory increase in these runs. The small CPU changes are around one tick and the measurements do not establish a startup speedup. The session workflow increased the release executable by 8 KiB. Private X11 results do not establish hardware latency or behavior under a desktop compositor.

**Measured gallery checks.** `blood check`, `blood lint plasma`, `blood lint examples/gallery`, `./run.sh --test` and `./run.sh --build` passed. Both lints reported zero findings and all 35 tests passed. On the native window, XTest toggled both inputs, tried the disabled start action, opened the editor, entered invalid text, cancelled, reopened, changed the name and version, applied, resized and started the demo. Pixel checks covered missing inputs, disabled actions, focus return and changing bars in both themes.

### Repeating the gallery update check

The [session probe](../scripts/native/session.blood) runs the offline example in an isolated release build and returns a failure if the demo stops updating or the warmed loop allocates. The launcher replaces the entry point only in its temporary directory. A single run can check allocations. Compare timing across alternating launches on the same machine.

```sh
flock "$HOME/.cache/blood-heavy.lock" bash -ec 'scripts/native/build session && build/native/session'
```

**Measured replay.** The isolated probe passed lint, advanced 1,020 ticks and recorded zero Blood heap allocations and zero bytes in its 1,000 measured updates. This one run took 55.03 µs per update and is separate from the paired comparison.

## Input Overlay

The app keeps its settings, permissions, health reporting, action routing and tray behavior. Plasma supplies status colors, surface radii and field styling. The host reserves space for the port beside the address. The address and source summary reuse their text until the endpoint, name, plugin or palette changes.

The measurements below cover the original session pass using `plasma.field`. The later tray integration preserves the original editor IDs with `plasma.field_style` and native fields. See the [consumer migration map](consumer.md#component-migration-map) for the exact paths.

The verified snapshot has the earlier flexible version of `activity`. The app still draws the activity bars and the application mark. The chart now follows the available width instead of always drawing the minimum window's plot. Its strokes use Plasma's palette. The current rate appears in the accessibility tree, and the canvas itself is decorative. The gallery exercises the new single-canvas API. A separate migration trial passed the offline demo with that API. A switch in the real app needs a matching reviewed library snapshot and a decision about retaining its idle scale and status legend.

**Measured in private Xvfb.** The overlay ran with synthetic counters and a temporary home directory. No physical input, OBS connection or desktop tray host was used. These windows were 480 × 440 and 680 × 480 at 1×.

| State | Dark | Light |
| --- | --- | --- |
| Previous settings | [Dark](screenshots/sessions/before-overlay-dark-settings.png) | [Light](screenshots/sessions/before-overlay-light-settings.png) |
| Settings | [Dark](screenshots/sessions/overlay-dark-settings.png) | [Light](screenshots/sessions/overlay-light-settings.png) |
| Previous demo | [Dark](screenshots/sessions/before-overlay-dark.png) | [Light](screenshots/sessions/before-overlay-light.png) |
| Running | [Dark](screenshots/sessions/overlay-dark.png) | [Light](screenshots/sessions/overlay-light.png) |
| Stopped and widened | [Dark](screenshots/sessions/overlay-dark-wide.png) | [Light](screenshots/sessions/overlay-light-wide.png) |

The active examples have different plugin selections. Both performance runs started from the original defaults, independently of the screenshots.

### Overlay update and layout

**Measured.** Both versions used the same tray-capable Blood application sources and the same verified Plasma 0.2.0 library. The baseline was the consumer working tree immediately before this styling pass. Its release executable matched the overlay lead's local release byte for byte. The measurements cover the offline dashboard. Each timed run dispatched 1,000 ticks to the model and stepped the scene with `FakeShell` and `OutlineText` after 60 warm-up ticks at 480 × 440. As in the gallery probe, this excludes the window host, driver, event scheduling and presentation.

| Measured work per release build | Previous | Updated |
| --- | ---: | ---: |
| Median update and layout, 24 alternating rounds on logical CPU 23, µs | 25.02 | 24.30 |
| Range of run averages on CPU 23, µs | 23.92–33.98 | 23.36–33.12 |
| Warm Blood heap allocations per 1,000 updates | 2,000 | 0 |
| Warm Blood heap bytes per 1,000 updates | 96,000 | 0 |
| Release executable, bytes | 1,825,304 | 1,862,168 |

**Measured variability and diagnosis.** In an early trial the unchanged baseline ranged from 41.32 to 86.58 µs across 16 runs. The first attempt at caching the header and address took 46.29 µs against 46.07 µs in 24 pairs on CPU 17. In a quieter repeat on CPU 21 the same attempt took 25.00 µs against 24.19 µs in 24 pairs. We kept that comparison separate from the final results.

**Measured in Blood source.** In `pkg/ui/slab/memo.blood`, `memo_closed` rejects canvases that can depend on time. The header used a general canvas for the app mark. Only that mark switched to `canvas_static`. The activity graph still uses a dynamic canvas. Header updates include the theme, mode and visible controls. The receiver summary tracks every displayed setting and both text colors.

**Measured comparison.** Five builds ran in alternating forward and reverse order on the same logical processor for 24 rounds. Median times were 25.02 µs for the baseline, 25.61 µs with a time-dependent logo and both caches, 25.28 µs with only the address cache, 24.30 µs with both caches and a static logo, and 24.32 µs with a static logo and neither cache. Removing both caches restored the original 2,000 allocations and 96,000 bytes per 1,000 updates. The selected build was faster than the baseline in 19 of 24 rounds. Its median paired difference was −0.79 µs.

**Inferred.** A static logo allows Blood to reuse the header during activity ticks. The full change, including the caches and the field and card migration, added 36 KiB to the release executable. The warm loop allocation result applies only to the offline dashboard. The picker, tray and device paths have separate costs.

### Overlay resource measurements

**Measured.** The same private display setup and process sampling as the gallery ran four alternating pairs after a warm-up launch per executable. The first paint signal was the fill of the Start button. XTest then started the demo and checked the Stop and Start fills on the way in and out.

| Median overlay cost | Previous | Updated |
| --- | ---: | ---: |
| First paint, ms | 331.14 | 328.49 |
| Idle CPU, percent of one core | 0.00 | 0.00 |
| Running CPU, percent of one core | 0.31 | 0.31 |
| Idle RSS, MiB | 156.64 | 156.92 |
| Running RSS, MiB | 156.70 | 156.98 |
| Running private memory, MiB | 58.93 | 58.91 |

**Measured repeated launches.** In a separate first-paint check we warmed each build once, then alternated launch order over 12 pairs. The previous median was 313.38 ms (293.54–355.89 ms). The updated median was 311.00 ms (296.30–345.15 ms). The updated build launched sooner in 9 of 12 pairs. The median paired difference was −9.97 ms.

**Inferred.** These samples show no clear first-paint or CPU regression. Zero idle ticks do not imply no work. Median running RSS increased by 0.28 MiB while private memory changed by less than 0.03 MiB. The small differences and overlapping launch ranges do not establish a startup improvement on a real desktop.

**Measured verification.** An isolated copy of the consumer ran `./run.sh --check`, `./run.sh --test`, `./run.sh --release` and `tests/private.sh` with its existing checksum. Both lints reported zero findings and 48 tests passed. A separate `./scripts/test-overlay` run passed all 48 tests and the private demo against Plasma's current sources. This confirms local source compatibility only. The [Git dependency](consumer.md#next-pin-for-input-overlay) still needs an approved revision. No real devices or network sessions were tested.
