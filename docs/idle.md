# Idle invalidation audit

The question is whether the window draws a new frame without a visible change. A poll can return to run a device or transport deadline even when there is nothing to draw. A successful WebGPU present is a separate event.

## Results

**Measured before → after.** Each cell shows medians from three paired runs of the local release builds. The order was baseline first, updated first, baseline first. The [individual samples](idle-samples.csv) include elapsed time, successful and failed presents, poll returns and timeouts. CPU percentages use one logical core as 100%. The baseline includes the preceding [combined session](sessions.md) changes.

Each static interval lasted 6 seconds per run, including Devices while the demo sampled in the background. The live dashboard and Activity checks lasted 2.5 seconds each. Those short windows verify continued updates. Their counts depend on where the next sample falls.

| Window and state | Presents/s | Poll wakeups/s | Process CPU | Main thread CPU |
| --- | ---: | ---: | ---: | ---: |
| Gallery, Appearance | 0.00 → 0.00 | 19.83 → 0.50 | 0.0405% → 0.0044% | 0.0375% → 0.0013% |
| Gallery, stopped | 0.00 → 0.00 | 19.83 → 0.50 | 0.0493% → 0.0174% | 0.0380% → 0.0011% |
| Overlay, disconnected | 0.00 → 0.00 | 1.00 → 0.50 | 0.0060% → 0.0046% | 0.0030% → 0.0015% |
| Overlay, stopped | 0.00 → 0.00 | 1.00 → 0.50 | 0.0065% → 0.0052% | 0.0031% → 0.0015% |
| Overlay, Devices while demo runs | 1.00 → 0.00 | 1.00 → 1.00 | 0.5573% → 0.0088% | 0.5200% → 0.0037% |
| Gallery, demo | 2.40 → 2.40 | 108.79 → 2.40 | 2.2295% → 2.1040% | 2.1629% → 2.0384% |
| Overlay, demo | 0.80 → 0.80 | 0.80 → 0.80 | 0.4293% → 0.4449% | 0.4093% → 0.4173% |
| Overlay, Activity while demo runs | 1.20 → 1.20 | 1.20 → 1.20 | 0.6272% → 0.6727% | 0.6042% → 0.6298% |

**Measured.** Across 90 seconds of static samples per version, the baseline produced 18 successful presents and 770 poll returns. The updated builds produced zero successful presents and 54 poll returns. The Devices tab still woke for each sample. Returning to Activity restored visible updates. The gallery also continued to update during the demo.

**Inferred.** The prior static gallery spent time polling even though it did not present frames. The overlay issue was different. It presented on a report deadline with no visible change. Separating the two costs explains why fewer gallery wakeups and fewer Devices presentations are both relevant. Small CPU deltas near idle are sensitive to host load. Both active overlay controls showed slightly higher process CPU medians. Their short sampling windows do not establish a sustained change in active CPU use.

## What can dirty a window

**Measured by source inspection on 2026-12-26.** Plasma 0.2.0 and Blood 0.0.23 were local working builds. The overlay used its existing verified Plasma snapshot. No SDK or dependency code changed.

| Owner | Wake source | Work allowed after the wake |
| --- | --- | --- |
| Plasma controls | Input and layout supplied by their parent | Controls have no repeating timers. They draw on demand and send application messages. |
| [Gallery host](../examples/gallery/main.blood) | Input, resize, shell events, active motion, or a running demo's sample deadline | A monotonic deadline exists only during the demo. Late samples coalesce, stop cancels the deadline and a new generation cannot inherit an earlier deadline. The host invalidates only when the sample counter advanced. |
| Overlay dashboard | Demo sample or the sender's report deadline | Refresh visible counters, rate or moving history. Zero input still scrolls recent activity. Once the last active bar leaves, the zero-padded plot stays clean. |
| Overlay diagnostics | The same background reports, plus changes in sender state | Devices and Permissions can stay still while the sender runs. Activity also tracks counts, transport metrics and log changes, including replacement at the bounded log limit. Connection state, health and the test countdown remain visible. |
| Sender and device watches | File descriptor readiness, write or connect fallback, synthetic input, report, keepalive, retry, rescan, countdown and stop deadlines | Keep the original transport and safety deadlines. Compare the visible state before and after service. Deadline bookkeeping alone does not require repainting. |
| Tray | Bus descriptor, pending work, host loss, explicit actions | Skip repeated Show and stale Stop on an unchanged visible dashboard. Preserve activation, stopping, consent guards and the forced redraw on return from hidden state. The native tray publisher already compares status, title and running state before signaling. |
| Blood Linux host | Display events, wake pipe, watched descriptors, keyboard repeats, motion and pending submissions | The host caps a blocking poll at 2,000 ms in `pkg/ui/linux/shell_linux.c`. Input and file descriptors interrupt it. An idle timeout is not a paint request. |

The old gallery passed 50 ms to `Window.run_with`. In Blood 0.0.23, `Scene.wants_frame` includes future `Cmds.after` messages. The standard runner keeps the display link active while the demo waits 450 ms for the next update. The new loop uses `ui.Wakeup.wait_ms` with the same 450 ms cadence. It retains Blood's event routing, scene measurement, pending submission and animation handling.

The overlay previously used a change in `Link.report` as a proxy for a visible change. The demo branch also returned true after every tick. That redrew a static Devices page while the model advanced in the background. The service now compares a small value snapshot of the visible data. The history check runs only when a report is due. It does not scan the chart on each device event.

## Reproduce the check

Build release binaries, then pass the executables to the [private test runner](../scripts/native/idle/run). The gallery can run alone. The overlay is optional and must be a trusted build containing the changes under test. Keep the overlay lead's measured release intact.

```sh
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build plain
flock "$HOME/.cache/blood-heavy.lock" scripts/native/idle/run --gallery build/native/plain
```

Add `--overlay /absolute/path/to/test-executable` to exercise the offline overlay. The runner needs Clang, the matching WebGPU headers, X11 and XTest, Xvfb, dbus-run-session, Python and Pillow. It creates a temporary home and a private X11 display at 1280 × 1024, 96 dpi and 1×. The helper libraries are built in the temporary directory. Only the two test applications load the counters. No real capture, network connection or desktop tray host is used.

The runner requires a successful first paint. It then checks idle, running and stopped views. In the overlay it opens Devices during the demo, switches to Activity to check that counters repaint, returns and stops. The default regression gate rejects any successful presentation during a settled static interval, failed presentation calls, missing positive controls or a return to continuous polling. Use `--observe` only to measure a baseline that may exceed the idle budget.

## Measurement boundary

The [counter probe](../scripts/native/idle/count.c) observes successful `wgpuSurfacePresent` calls. Wakeups mean returns from main-thread `poll` calls with a positive timeout and at least two descriptors, matching Blood's display and wake pipe. These include timeouts and early returns. They do not count every scheduler wakeup in the process. Kernel scheduler wakeup statistics were disabled. We left that setting unchanged.

The [sampler](../scripts/native/idle/check.py) uses the child process CPU clock and the main thread's runtime in `/proc/PID/schedstat`. Both percentages are relative to elapsed monotonic time on one logical core. It reads counters at interval boundaries from outside the application. These measurements exclude compositor work and do not establish physical display latency, GPU power use, Wayland behavior or real OBS performance.

## Regression coverage

**Measured in the local checkouts.** Blood checks and lints passed for Plasma, the gallery, the application and its Linux host. The gallery passed 37 tests and built in both normal and release configurations. The overlay passed 52 tests and its offline demo against the verified snapshot, then passed those same tests and the demo against the current Plasma source. The release also passed the consumer's private virtual KWin test for an initial buffer, close to tray, activation and a remapped buffer. This is a lifecycle check. The performance numbers use X11 only.

- [Gallery tests](../examples/gallery/idle_tests.blood) check the first deadline, late and early ticks, a rapid restart, cancellation on navigation and 120 simulated seconds on each static page.
- In Input Overlay, `blood/app/repaint_tests.blood` covers idle waits and descriptor fallback, foreground and background ticks, the last bar scrolling away, quiet reports, health, countdown, activity metrics and repeated tray actions. The previous deadline and hotplug tests still run.
- The [native allocation probe](../scripts/native/inject.py) now observes input routing through `Window.poll_inputs_with`. In one private run, 72 filter updates, 144 draws and 144 route-driver calls each recorded zero Blood heap allocations. The host count covers the input route, not the entire window loop. The separate session probe recorded zero allocations and zero bytes for 1,000 warmed synthetic updates.
- Release sizes from one build of each version changed from 1,575,448 to 1,571,352 bytes in the gallery and 1,862,168 to 1,853,976 bytes in the overlay. The counters and XTest driver are separate test tools.
