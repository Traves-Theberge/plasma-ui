# Invalidation and scheduling

## Host inventory

**Measured by source inspection.** Blood 0.0.24 at 41b020de provides the host primitives below. The [earlier idle audit](idle.md) covers an older toolchain. The [current layout measurements](layout.md#performance) provide a fresh static gallery baseline.

| Source | What wakes the host | What can require a frame |
| --- | --- | --- |
| [Gallery](../examples/gallery/main.blood) | Window events or the earliest of sample, animation and appearance waits. The idle cap is 2,000 ms. | The first frame, visible state changes, direction or text preparation, or scene work. A pending submit or a change of display-link activity also calls present. |
| [Demo clock](../examples/gallery/idle_tests.blood) | A monotonic 450 ms deadline only while the preview is running. | A changed tick. Restart replaces the generation. A late wake coalesces missed periods and leaving the page disarms the deadline. |
| [Motion](../examples/gallery/motion.blood) | The transition supplies a wakeup while progress is pending. | Advancing the active transition invalidates only on a changed value. The scene also receives the motion preference. |
| [Appearance](../examples/gallery/appearance.blood) | A one-shot descriptor watch and the portal's timeout. | A change to the displayed appearance. The bus must still be serviced and the watch rearmed when the view stays unchanged. |
| [Reader gallery](../examples/accessible/main.blood) | The same waits plus [bridge](../linux/atspi/bridge.blood) readiness and timeout. | The reader also observes focus and resize events, publishes semantics and rearms its watch. A bus wake alone does not require a new picture. |
| [Drag board](../examples/drag/main.blood) | The window poll uses a 2,000 ms timeout. | Initial invalidation, scene work or a pending submit. The board has no sample clock. |

In the SDK, `pkg/ui/session/wakeup.blood` defines `ui.Wakeup.join` and `wait_ms`. Join selects the earliest request. Immediate work wins and idle is neutral. A remaining fraction of a millisecond rounds up before the idle cap is applied. In `pkg/ui/step.blood`, `Scene.wants_frame()` includes future queued messages. `wants_frame_now()` excludes those timers and `next_deadline_ns()` can report them separately. `Scene.invalidate()` requests a rebuild and discards a staged draft. In `pkg/ui/window/core.blood`, `Window.has_pending_submit()` reports outstanding presentation work, independently of the scene's dirty state.

**Design.** The two gallery loops previously duplicated redraw decisions. The shared policy separates per-window redraws from the earliest process wakeup. The host services one-shot watches even on an idle turn. Each window keeps its own dirty state through hiding and restore.

## Controlled clock checks

The [public API](api.md#window-scheduling) separates periodic deadlines from a per-window redraw decision. An [Interval](../plasma/schedule.blood) stores a period and next deadline. A late poll consumes a single tick. Calculating the remaining part of the period avoids a multiply that could overflow after suspension. A deadline at the final representable nanosecond can fire exactly once. The interval then disarms.

WindowSchedule merges dirty signals, remembers whether the display link was active, and drops only visual wakeups while hidden. Rebuilding the wakeup from current inputs naturally removes cancelled deadlines. The host passes a separate service wakeup for background work. Pending submissions and the final transition to idle can require a call to the host even when a scene returns Idle. That call can disarm the display link without presenting a new image.

**Measured.** All 115 gallery tests passed. The [five new cases](../examples/gallery/schedule_tests.blood) exercise late and restarted periods, zero and overflowing deadlines, merging independent window and service wakeups, pending submissions, repeated visibility events and one rebuild after 120 hidden updates. Existing tests cover stopped, restarted and abandoned sessions and the [three motion preferences](../examples/gallery/transition_tests.blood).

## Gallery and reader

The [gallery host](../examples/gallery/main.blood) and [accessible host](../examples/accessible/main.blood) now share preparation and wait calculations. The [drag example](../examples/drag/main.blood) uses the same submission policy without a periodic clock. The gallery's Input Overlay session runs entirely on synthetic data. Use Start demo, Space to stop, Return to restart, then switch pages. [Private captures](screenshots/README.md#window-scheduling) show both states.

**Measured.** In the [two-window fixture](../scripts/native/atspi/windows.blood), identical gallery IDs belong to separate native windows. The [external reader](../scripts/native/atspi/platform_checks.py) kept focus on Filter components in the second window while the session in the first window changed. The fixture requires at least two ticks without an intervening present call in the quiet window. Closing the first window left the survivor usable. This fixture alternates short waits for independent X connections. It tests isolation, so it is excluded from idle budgets.

**Measured.** [Real input in the reader gallery](../scripts/native/theme/scheduling.py) worked in dark Regular and light Compact. The reader saw the live event rate change and focus stay on the session action. Space stopped the demo, Return restarted it and navigating to Button stopped further updates. The six settled intervals of three seconds each had zero presentations, failures and intercepted allocations. Each had one timed poll return.

## Performance

The [private release fixture](../scripts/native/schedule/fixture.py) inserts the same timed actions into temporary copies of the gallery before and after the scheduling change. Both versions use Blood 0.0.24, a dark Regular window at 820 × 486 and 1×, private Xvfb at 96 dpi and no desktop bus. The test drives the stopped session, runs the chart, explicitly hides the running window, then stops the session and shows the window again. The new host also mirrors the visibility changes into WindowSchedule. A screen pixel verifies unmap and remap. This measures an application-controlled hide. It does not detect minimization, occlusion or screen lock.

[Measurement code](../scripts/native/schedule/measure.py) reads the process CPU clock and resident memory from Linux. The [interceptor](../scripts/native/idle/count.c) counts successful surface presentations, failed attempts, main-thread returns from positive-timeout multi-descriptor polls and nonempty successful glibc malloc, calloc and realloc requests across the process. Wakes here are poll returns, not scheduler context switches. Allocation bytes are cumulative requests, not growth. GPU time and input-to-display latency are outside this test.

**Measured.** The [raw data](scheduling-performance.csv) contain three separate launches per revision and four observations per launch. Order was before then after, reversed for the middle pair. The figures below are medians over three four-second intervals per cell. Each interval began 550 ms into its five-second phase. CPU is a percentage of one core. Wakes, presentations and allocation requests are totals for that interval. All 24 intervals had zero failed presentations.

| Phase | Build | CPU | Wakes | Presents | Requests | Requested bytes | RSS KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Idle | Before | 0.00700% | 2 | 0 | 0 | 0 | 235,804 |
| Idle | After | 0.00611% | 2 | 0 | 0 | 0 | 235,660 |
| Active | Before | 2.34031% | 9 | 9 | 1,210 | 307,150 | 235,868 |
| Active | After | 2.32582% | 9 | 9 | 1,210 | 307,182 | 235,728 |
| Hidden | Before | 0.09868% | 9 | 0 | 0 | 0 | 235,876 |
| Hidden | After | 0.02174% | 2 | 0 | 0 | 0 | 235,728 |
| Restored, stopped | Before | 0.02353% | 2 | 0 | 0 | 0 | 235,888 |
| Restored, stopped | After | 0.02192% | 2 | 0 | 0 | 0 | 235,732 |

**Measured.** Before, the hidden demo advanced from tick 11 to 22. After, it stayed on tick 11. Both versions already avoided presenting while unmapped. The ordinary release executable went from 1,702,352 to 1,698,256 bytes. The reader executable went from 1,722,896 to 1,726,992 bytes. Those sizes exclude the automatic fixture actions. In a separate [headless release sample](../scripts/native/session.blood), 1,000 direct gallery updates after 20 warmups averaged 60.835 µs each with zero Blood heap allocations. This sample bypasses waiting and native rendering.

**Inferred.** Suppressing the hidden visual deadline explains the disappearance of the extra poll returns. The two remaining timed waits match the host idle cap. While visible, drawing cadence and request counts matched. Requested bytes differed by 32 in the active medians. This small sample does not establish an active speedup or a material change in resident memory.

## Verification

**Measured.** Blood check and lint for the library, gallery, reader and drag example passed. The drag example passed all eight release tests. The independent [AT-SPI suite](../scripts/native/atspi/check) passed. The isolated [Input Overlay run](../scripts/test-overlay) passed 67 tests and its private demo against the working library. The separate [Git dependency check](../scripts/test-package) passed at 4e9fd11a with the native idle, running and stopped checks. Only the local source includes this scheduling API.

Use the shared lock for each invocation. The normal launcher has no timed hide or automatic input. Build the probe separately. To reproduce a pair, supply a saved pre-change source directory to the baseline build. The original baseline was an uncommitted working tree, so a clean checkout of HEAD is a different baseline.

```bash
lock="$HOME/.cache/blood-heavy.lock"
for target in plain accessible windows drag session
do
    flock --close "$lock" scripts/native/build "$target"
done
flock --close "$lock" build/native/session
flock --close "$lock" scripts/native/atspi/platform x11
flock --close "$lock" scripts/native/theme/check --scheduling
flock --close "$lock" scripts/native/schedule/build after
flock --close "$lock" scripts/native/schedule/measure after 1
# Optional baseline
flock --close "$lock" scripts/native/schedule/build before "$BEFORE_SOURCE"
flock --close "$lock" scripts/native/schedule/measure before 1
```
