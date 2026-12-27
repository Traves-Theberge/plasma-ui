# Motion

## Host inventory

**Measured by source inspection.** Blood 0.0.24 at `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a` has two relevant layers.

- `pkg/motion` supplies pure spring, easing and sequence primitives. `pkg/ui/motion/track.blood` adds `ui.motion.Track` with retargeting, sampling, snap, target, end time and activity checks. Its `Clock` supports deterministic steps.
- `pkg/ui/slab/motion.blood` defines `ui.MotionPref`. Full permits normal animation. Reduced snaps geometry while allowing fades, scrolling and reveals. Instant resolves animating curves immediately and preserves clamp bounds. `pkg/ui/step.blood` exposes `Scene.prefer`, which schedules changes to existing scene motion. A clock scale of zero pauses the app clock. It does not complete a transition or stop internal timers.

`pkg/ui/window/caps.blood` reserves `CAP_REDUCE_MOTION` at bit 16. The Linux `blood_ui_capabilities` in `pkg/ui/linux/shell_linux.c` does not advertise it. The current [gallery portal](../examples/gallery/appearance_linux.c) listens for color scheme and contrast. There is no verified desktop motion preference in this path.

The [gallery loop](../examples/gallery/main.blood) and [reader-enabled example](../examples/accessible/main.blood) use `Scene.wants_frame()` and pending submissions to decide when to present. The offline session sample has a separate deadline. `DemoClock` checks the page, running state, generation and time before issuing an update. The [idle tests](../examples/gallery/idle_tests.blood) check deadline removal and settled pages.

## Timing and cancellation

[Transition](../plasma/transition.blood) is a controlled, two-endpoint geometry track. Use the application's logical value for the control, hit areas, focus and assistive state. Only decorative geometry reads the eased position. A full trip takes 125 ms for Control or 250 ms for Panel. Retargeting samples the old line at the supplied time and runs it in reverse with the remaining distance. A smoothstep maps that line to position. A reversal preserves position and changes the sign of the velocity. A timing change retimes the remaining distance.

Both Reduced and Instant immediately settle geometry at the requested endpoint. Cancellation takes the desired endpoint explicitly. The next wakeup is Idle in all three cases. Under Full the next wake is the earlier of a 60 Hz sample and the exact end. Early unrelated polls preserve that deadline. Late samples coalesce, backwards timestamps clamp to the last sample and the maximum timestamp always settles. The host supplies time and owns the wakeup.

**Measured.** All 101 gallery tests passed in the first successful run with the [deterministic track tests](../examples/gallery/transition_tests.blood). They include reversal between scheduled samples, simultaneous requests, both timing presets, cancellation, changing the preference while active, late frames and timestamp saturation.

## Gallery and reader

Open **Switch → Motion**. Choose Full, Reduced or Instant with the pointer or arrow keys. Press Space or Enter on **Loop outro**. The logical selection changes immediately. The lilac bracket travels across a static illustration under Full. Toggle again during the slide to reverse it. Both other modes skip the slide. No audio plays.

[The example](../examples/gallery/motion.blood) applies the preference to the scene and track before stepping, combines the track deadline with the existing host waits and restores Full on exit. The switch, selected label and steady focus ring reflect the logical state throughout. The waveform is decorative. Reset, leaving the page and closing the example discard the track. No preference is persisted. Automatic desktop detection remains outside this contract.

**Measured.** The [scene suite](../examples/gallery/transition_tests.blood) passed all 103 gallery tests including Regular and Compact in dark, light and high contrast at 480 × 470. A first placement of Motion inside the preview changed reverse Tab from Session active when Keyboard was locked. Moving it next to Compact in the header restored the original traversal and the existing regression passed unchanged.

The [private native test](../scripts/native/theme/motion.py) used the optional reader build, AT-SPI, real X11 input and private settings at 96 dpi and 1×. In both dark and light, the 820 × 486 Regular view showed distinct intro, moving and outro pixels. Two Space events finished within one 250 ms trip. The reader reported checked and focused during the outbound slide. Focus remained on the unchecked switch and the original intro pixels returned after reversal. Both 480 × 470 Compact cases exercised Reduced, Instant, reset and exit. The bridge exposes Blood switches as check boxes. These checks cover the external tree and visual state. They do not verify speech or physical display timing.

**Measured.** Elapsed time for the two keyboard actions including the intermediate sample was 146.1 ms in dark and 135.1 ms in light. Each settled three-second reader interval had one poll timeout, zero presents and no intercepted heap requests. Calculating relative luminance contrast from the dark, light and high contrast default sRGB tokens gave minima of 4.20 to 1 for waveform bars against the background, 5.30 to 1 for highlighted bars against their fill, 6.17 to 1 for the selected caption against the surface and 5.28 to 1 for focus against the control fill. These are token comparisons, independent of antialiasing.

See the [before and after pictures and intermediate frames](screenshots/README.md#motion).

## Performance

**Measured with Blood 0.0.24 release builds.** The gallery grew from 1,690,064 to 1,698,256 bytes. The reader build went from 1,702,416 to 1,718,800 bytes. The comparison used local pre-Motion binaries with the same static-label support. The core library still depends only on Blood UI. The track uses the existing `ui.motion` surface.

### Headless scene updates

The [headless probe](../scripts/native/transitions.blood) drives a 480 × 470 gallery with a deterministic clock, fake shell and outline text. Full takes ten samples at 25 ms intervals per trip. Reduced changes the endpoint on every update. Both include scene rebuild, geometry, drawing commands and semantics. They exclude X11, native event dispatch, graphics submission and presentation.

**Measured.** Each of five processes warmed 20 updates per case and timed the next 1,000. Across all 20,000 measured updates the Blood heap counters reported zero allocations and zero bytes. Times are the median and range of five block means, in microseconds per update. See the [raw samples](motion-updates.csv).

| Density | Full | Reduced |
| --- | ---: | ---: |
| Regular | 55.295 (54.104–56.939) | 54.584 (53.983–55.516) |
| Compact | 55.261 (54.590–56.033) | 55.540 (55.031–56.342) |

### Native window

The [native harness](../scripts/native/theme/motion.py) uses private Xvfb at 1280 × 1024, 96 dpi and 1×, with an 820 × 486 dark Regular plain window. It checks the original Keyboard switch in both binaries and the new Loop outro switch with Full and Reduced in the new binary. The test warms both endpoints with keyboard focus and waits for the reference pixels after each Space. Each case uses three fresh launches, each with five seconds at rest then 20 changes. Launch order reverses for the middle run. The [interceptor](../scripts/native/idle/count.c) counts successful WGPU presents and glibc allocation requests across threads. Process CPU includes the native host and graphics driver. These observations cannot separate GPU time or physical input latency.

**Measured medians.** The [three runs per case](motion-performance.csv) recorded no failed presents. Across 12 settled five-second samples there were zero presentations and zero intercepted allocation requests. Each sample had two timed poll returns. Resting process CPU ranged from 0.00489% to 0.03891% of one core. Active CPU is accumulated process time per change, including all intermediate frames. The three rightmost columns cover 20 changes.

| Case | RSS KiB | Idle CPU | CPU ms per change | Presents | Native requests | Requested bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original switch before | 234,380 | 0.03235% | 9.943 | 20 | 2,405 | 498,176 |
| Original switch after | 234,616 | 0.02900% | 11.263 | 20 | 2,405 | 498,176 |
| Loop outro, Full | 234,424 | 0.00949% | 145.428 | 245 | 28,825 | 5,443,816 |
| Loop outro, Reduced | 234,632 | 0.02799% | 11.209 | 20 | 2,426 | 501,152 |

**Measured.** The original switch cost 1.320 ms more CPU by the difference of medians. The individual paired differences were −2.914, −0.116 and +1.320 ms. All original switch runs presented once per change. The measured Full runs presented 241, 320 and 245 times for 20 changes. Even with a fixed duration, the number of samples varies with the host. Extra presentations and native allocation traffic are real costs of selecting Full. Existing controls retain their static behavior.

**Measured startup.** A separate [ten paired launches](motion-startup.csv) after one warm pair alternated order between the original and updated plain galleries. From process start to the first successful present, medians were 643.648 ms before and 635.018 ms after. The median paired change was −7.988 ms with a range from −40.527 to +84.498 ms. The first attempt printed all pairs but exited nonzero without a diagnostic, so these figures use a clean repeat. **Inferred.** The sample does not establish a startup speedup.

### Presentation cost

**Measured separately.** The [diagnostic repeat](motion-presentation.csv) bracketed `wgpuSurfacePresent` with `CLOCK_THREAD_CPUTIME_ID`. The denominator is the whole process CPU clock over 20 changes. Each cell is the median of three runs. Thread time inside this call excludes time sleeping and execution on other threads. Remaining CPU includes the rest of the host and graphics stack, so it cannot be attributed entirely to Plasma.

| Case | Process ms per change | Present thread ms per frame | Other process ms per frame | Share inside present |
| --- | ---: | ---: | ---: | ---: |
| Original switch before | 9.081 | 8.470 | 0.612 | 93.28% |
| Original switch after | 9.135 | 8.478 | 0.618 | 93.04% |
| Loop outro, Full | 160.777 | 9.518 | 0.567 | 94.38% |
| Loop outro, Reduced | 10.103 | 9.322 | 0.727 | 92.65% |

**Inferred.** Presentation dominates this Xvfb workload. The original switch's median difference was only 0.054 ms in the instrumented repeat. With overlapping sample ranges, the data do not establish a repeatable slowdown or guarantee none. Existing controls retain immediate updates. Hosts can choose Reduced or Instant to skip intermediate presentations. Neither run measures physical display cadence, latency or GPU execution time.

## Verification

Use the Blood heavy lock for each command. To compare releases, keep the plain and accessible binaries from just before adding Motion in a separate local folder. The measurements here used `build/transitions`. The baseline arguments must identify actual earlier builds.

```sh
run_plasma_locked() { flock --close "$HOME/.cache/blood-heavy.lock" "$@"; }
run_plasma_locked scripts/native/build plain
run_plasma_locked scripts/native/build accessible
run_plasma_locked scripts/native/theme/check --motion build/transitions/accessible
run_plasma_locked scripts/native/theme/check --motion
run_plasma_locked scripts/native/build transitions
for run in 1 2 3 4 5; do run_plasma_locked build/native/transitions; done
for run in 1 2 3; do
    run_plasma_locked scripts/native/theme/check --motion-cost build/transitions/plain "$run"
    run_plasma_locked scripts/native/theme/check --motion-present build/transitions/plain "$run"
done
run_plasma_locked scripts/native/theme/check --motion-startup build/transitions/plain
```

**Measured locally.** `blood check` passed and all six lints were clean across Plasma, both Linux packages and all three examples. The gallery passed 103 of 103 tests. Both releases built. The isolated Input Overlay copy passed 67 of 67 tests and the private offline demo with this tree. The native package test resolved the existing Git dependency at `4e9fd11a471a` and ran the matching example. That revision predates Motion. Consumer snapshots and pins were left intact. The stock Linux capability probe still reported `CAP_A11Y=0`. Reader checks use the opt-in bridge.

The independent `scripts/native/atspi/check` regression passed, including focus, checked states, window lifecycle, text selection and announcement events.
