# Layout and resizing

## Before the change

**Measured in source.** Blood 0.0.24 at `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a` supplies fixed, content-sized and remaining-space sizing with per-axis bounds in `pkg/ui/slab/slab.blood`. The width and height readers in `pkg/ui/view.blood` set the viewport dependency for resize rebuilds. They return the viewport dimensions even inside a nested row. The caller can open either a row or a column under one stable key and close the returned group with `View.end`. That is how the [picker sample](../examples/gallery/examples.blood) keeps its filter identity while rearranging children.

The [gallery](../examples/gallery/view.blood) used to change sidebar width at 680 logical points and stack the theme selector below 540. The [mixer](../examples/gallery/slider.blood) uses 480 points of available content width and the [waveform](../examples/gallery/motion.blood) reduces the number of bars below 400. Text preparation and drawing shared the gallery's private `content_width` arithmetic. Density provides [shared control metrics](density.md#shared-measurements) with a 24 point target minimum. There was no equivalent container contract.

**Measured in source.** `Decl.snaps_children` in `pkg/ui/slab/slab.blood` interprets `Box.snap` as a child motion override. It does not align fractional dimensions to device pixels. `Scene.set_pixel_scale` in `pkg/ui/step.blood` records a positive backing scale for overscroll calculations. The [typography demo](../examples/gallery/typography.blood) separately supplies that scale for rasterization.

## Native baseline

**Measured.** The [private resize test](../scripts/native/theme/layout.py) opened the reader gallery on Xvfb at 96 dpi and 1×, with a 470 point window height. The external client read the same Loop outro switch through a round trip from 820 to 480 points and back. Coordinates and widths below are in logical points. Each window used one pass in each direction.

| Window width | Dark Regular x | Width | Light Compact x | Width |
| ---: | ---: | ---: | ---: | ---: |
| 480 | 165 | 303 | 165 | 303 |
| 679 | 165 | 502 | 165 | 502 |
| 680 | 193 | 471 | 189 | 479 |
| 820 | 193 | 611 | 189 | 619 |

The switch retained focus and its unchecked value at every step. The same window size produced the same rectangle on the return trip. Its height stayed at 48 Regular and 42 Compact. Each three-second settled interval recorded zero presentations and zero intercepted allocations. The [existing picker test](../examples/gallery/adaptive_tests.blood) also exercises focus and the live query across a resize.

**Inferred from the measurements and source.** Increasing window width by one point at 679 reduces available width by 31 points in Regular and 23 in Compact. The sidebar consumes another 24 points. In Regular the two margins each grow by four points. A child that uses the viewport to choose its layout can therefore select a wider arrangement just as its own space shrinks.

## Container contract

A [Container](../plasma/layout.blood) receives a parent's offer in logical points. Its inner width excludes resolved padding. The left inset takes priority when space is exhausted. Invalid lengths contribute zero. The row threshold includes inter-child gaps, excludes container padding and is inclusive. A zero, negative or non-finite threshold selects the column. The same group key and child order apply in both directions. Children own their own target minima.

For a nested group, construct a fresh container from the actual width allocated by the parent. Use the unrounded logical width for breakpoints. Where a canvas or divided surface needs pixel-aligned edges, align a shared interior offset against the supplied scale and absolute content origin. The outer bounds remain exact. Adjacent widths come from successive edges so rounding errors do not accumulate.

**Measured.** The gallery passed all 107 tests after the first [container checks](../examples/gallery/layout_tests.blood). These included widths just below, at and above a 56 point inner threshold, asymmetric and exhausted padding, invalid widths and thresholds, and seven adjoining spans with three origins at 1×, 1.25×, 1.5×, 1.75× and 2×. A live scene retained control IDs, keyboard focus and at least 24 point targets across both axes. This checks fractional arithmetic independently of a physical display.

## Gallery and reader

The [workspace layout](../examples/gallery/view.blood) grows the sidebar from 152 to 176 points over the 616–680 point interval. Regular margins grow from 12 to 16 points in the same interval. Compact keeps 12 point margins. One rounded total determines how much space the sidebar, divider and margins consume. The title, body, waveform and prepared labels use that same geometry. The layout uses the application's UI scale as read on opening the gallery.

Open **Device picker → Layout** to inspect the [adaptive API](api.md#adaptive-layout). The readout switches between Stacked and Two columns. Press Left to see the original picker code again. The [picker and session examples](../examples/gallery/examples.blood) use separate thresholds. At 448 inner points the picker has room for a 280 point primary selector, 12 point gap and 156 point disabled selector. The session switches use 420 points including their 26 point gap. Both keep the same parent and child keys across the threshold.

**Measured in private windows.** The [external AT-SPI client](../scripts/native/theme/layout.py) repeated the same 1× resize sequence in each theme and density pairing as the baseline. The selected switch kept its name, focus and state. At the original discontinuity one extra point of window width now adds one point to the pane. The minimum and initial widths are unchanged.

| Window width | Regular before | Regular after | Compact before | Compact after |
| ---: | ---: | ---: | ---: | ---: |
| 480 | 303 | 303 | 303 | 303 |
| 679 | 502 | 470 | 502 | 478 |
| 680 | 471 | 471 | 479 | 479 |
| 820 | 611 | 611 | 619 | 619 |

**Tradeoff.** Starting the sidebar expansion sooner reserves more space for navigation at intermediate widths. The picker and session preview can now fit two columns before the sidebar finishes expanding. At 660 points in Regular, the picker widths measured 293 and 156. The session switches measured 218 and 217. In Compact they were 298 and 156, then 220 and 220. Both examples stacked at 480. A wider viewport no longer forced a wider child layout into a smaller parent.

**Measured.** Native runs in dark Regular and light Compact checked the Layout segment through arrow navigation and resize, a focused filter containing `147`, a full French device name, disabled state, Escape focus return, forward and reverse Tab order, and clicks one point inside a switch's right edge. The [scene tests](../examples/gallery/layout_tests.blood) also cover both densities in high contrast. The original picker query and disabled-action checks still pass. The four settled three-second samples after the change across the reader and adaptive checks had zero presents, failed presents and intercepted allocations.

The [screenshots](screenshots/README.md#adaptive-layout) show both themes before and after at 1× and the scaled test host. Test data and settings are private. The Input Overlay example runs a simulation. It never accesses physical devices.

## Scale checks

**Measured.** The physical-pixel sweep first failed at 75% because both edges of the divider could land on the same pixel. The workspace now reserves one physical pixel in this case. All 110 tests passed after the fix. The sweep visits every whole physical pixel width in the 480–820 logical point range at 75%, 100%, 125%, 150%, 175% and 200%, for both densities. It checks that the divider stays visible, the two pane edges align and the available width does not decrease within a 0.001 point floating-point tolerance.

**Measured on Xvfb.** A [staged host](../scripts/native/build) set the Blood application scale to 125% before reading it back for layout. The X server stayed at 96 dpi and 1×. Each theme ran at 660 → 480 → 660 logical points wide and 480 points tall. At 825 × 600 and 600 × 600 physical pixels respectively, the divider occupied a single pixel at x = 211 and x = 190 on scan line 400. The adjacent pixels matched the expected surfaces. In each position a click at (315, 162) opened the filter and Escape restored the sampled region. Each final three-second idle interval had zero presents. Physical fractional-scale monitors and live changes between displays remain unverified.

## Performance

**Measured on Blood 0.0.24.** The comparison uses local release builds immediately before and after the adaptive layout change, including the gallery's new layout controls. The before build already contains the earlier uncommitted milestones. The committed package has a different gallery.

The [headless probe](../scripts/native/resize.blood) stepped real resize events through a scene with a fake shell and outline text. Widths cycled through 480, 600, 640, 679, 680, 820, 680, 679, 640 and 600 points at height 470. Each of five paired process runs alternated which revision ran first. Each page and density had 40 warmups then 1,000 updates per run. The table reports median microseconds per update from [all 40 blocks](layout-updates.csv). Each block ended with an idle step. The Blood heap counters reported zero allocations and zero bytes over the 40,000 measured updates.

| Page | Density | Before (µs) | After (µs) |
| --- | --- | ---: | ---: |
| Closed picker | Regular | 68.512 | 69.963 |
| Closed picker | Compact | 68.930 | 71.428 |
| Session preview | Regular | 73.530 | 72.498 |
| Session preview | Compact | 73.927 | 74.673 |

**Measured.** The largest increase in these medians was 2.498 µs for the Compact picker. The fifth after run was slower across all four cases, at 115.676–118.198 µs per update. It is included. The picker now draws a segmented code selector and a live layout description. This comparison cannot separate their cost from the geometry change or explain the slow run.

The [native probe](../scripts/native/theme/layout.py) used the plain dark Regular gallery on a private 1280 × 1024 Xvfb display at 96 dpi. Each revision and width pair had three fresh processes with the order reversed for the middle run. Each process opened the closed picker, warmed both widths, settled, idled for five seconds, then performed 20 alternating resizes at height 470. The probe waited for a matching region of the rendered window at each width. Each process presented exactly 20 frames during those resizes with zero failed presents. [Raw samples](layout-performance.csv) include process CPU, resident memory and intercepted allocations. The table shows medians. CPU is per change. Heap requests and requested bytes cover all 20 changes per process.

| Widths | Build | Process CPU (ms) | Present thread CPU (ms) | Idle RSS (KiB) | Requests | Bytes requested |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 600 ↔ 820 | Before | 11.411 | 7.338 | 234,724 | 6,122 | 2,306,128 |
| 600 ↔ 820 | After | 11.203 | 7.222 | 234,752 | 6,121 | 2,306,072 |
| 679 ↔ 680 | Before | 10.912 | 6.909 | 233,628 | 6,121 | 2,306,168 |
| 679 ↔ 680 | After | 11.142 | 7.037 | 233,764 | 6,121 | 2,306,136 |

**Measured.** Median launch to first observed presentation across the six processes per revision was 493.911 ms before and 493.661 ms after. The 12 idle intervals had zero presentations, failures and intercepted allocations. Idle CPU ranged from 0.00461% to 0.00645% of one core. The plain executable grew from 1,698,256 to 1,702,352 bytes. The reader build grew from 1,718,800 to 1,722,896 bytes.

**Inferred.** Resize cost changed in opposite directions across the two pairs. At the old boundary, median process CPU increased by 0.230 ms per change and the median time inside presentation increased by 0.128 ms. The [interposer](../scripts/native/idle/count.c) times the calling thread inside wgpuSurfacePresent. That time is included in process CPU. It also counts successful glibc malloc, calloc and realloc requests across the process. Native allocations include the window and renderer. These samples cannot establish a GPU duration, input latency, retained heap size or a general speedup.

## Verification

**Measured.** Blood check succeeded. All six lint targets were clean. All 110 gallery tests passed, including [the container and resize tests](../examples/gallery/layout_tests.blood). The independent AT-SPI client and the targeted layout, keyboard, pointer and scaled window runs passed. Blood reports CAP_A11Y=0. The external reader checks use Plasma's optional Linux bridge. The [isolated consumer test](../scripts/test-overlay) passed all 67 tests, built the application and ran its private offline demo against the working library. The [Git package test](../scripts/test-package) resolved the previously committed 0.2.0 at 4e9fd11a and passed the native idle, running and stopped checks. The adaptive API is local and has no committed dependency revision yet.

Run the [standard checks](../README.md#verify) and then the following private probes. The adaptive and scaled runs write gallery captures.

```sh
lock="$HOME/.cache/blood-heavy.lock"
for mode in plain accessible layout-scale resize; do
    flock --close "$lock" scripts/native/build "$mode" || exit 1
done
flock --close "$lock" build/native/resize
flock --close "$lock" scripts/native/atspi/check
for mode in --layout --adaptive --layout-scale; do
    flock --close "$lock" scripts/native/theme/check "$mode" || exit 1
done
```

To repeat the comparison, save the plain, accessible and resize binaries before editing. Run the saved and new headless binaries under the lock in alternating order. The native launcher accepts `--adaptive /path/to/saved/accessible` for before captures and `--resize-cost /path/to/saved/plain 1` for timing. Run numbers 1, 2 and 3 reproduce the order used above.
