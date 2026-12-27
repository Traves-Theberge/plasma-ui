# Component tests and profiling

## Run a comparison

From the repository root on Linux with [native prerequisites](native.md#repeat-locally) and the [optional reader dependencies](semantics.md#linux-package-verification), run the following command. It checks the budget rules, builds both release examples and opens one test-owned window at a time on a private Xvfb display. It writes JSON records to the log and refreshes [four screenshots](screenshots/README.md#component-checks).

```sh
flock --close "$HOME/.cache/blood-heavy.lock" ./scripts/test-contracts
```

Use the test layer that answers the question.

| Question | Check | Limit |
| --- | --- | --- |
| Does a control handle its states and messages? | [Gallery tests](../examples/gallery/), run with `./run.sh --test` | Deterministic scene tests have no compositor. |
| Does a hot loop allocate in Blood? | [Warmed release probes](../scripts/native/session.blood), for example `scripts/native/build session` followed by `build/native/session` | Direct updates skip the system event loop and GPU. |
| Are pointer behavior, keyboard focus and rendered states consistent with and without the accessibility bridge? | [Component comparison](../scripts/test-contracts) | Measures the Linux gallery hosts on X11. |
| Is the accessible tree usable after service or window changes? | [Reader tests](../scripts/native/atspi/check) and [multi-window tests](../scripts/native/atspi/platform_checks.py) | Uses a test bus and external AT-SPI client. Physical desktop behavior is separate. |
| Does a hidden host stay quiet and repaint on restore? | [Scheduling fixture](scheduling.md#performance) | The application supplies visibility. |
| Can another package consume this change? | [Isolated overlay](../scripts/test-overlay) and [Git dependency](../scripts/test-package) | The former uses the working library. The latter verifies a committed revision. |

## Add a component

The [native harness](../scripts/native/theme/contracts.py) supports controls with two stable checked states. For example, the checkbox case names a page, an enabled control and a disabled sibling. Tests resolve the page and targets by accessible name and role. No saved screen coordinates are needed.

```python
Control("Checkbox", "Hidden files", disabled_peer="Protected files")
```

Append a case to `cases`. The defaults are Space, the check box role and an initially checked value. Supply `role`, `key` or `initially_checked` for a different contract. Choose a unique gallery page name when capturing images. The reader must expose a single match inside the window, with the expected enabled state. The pointer toggles the value, including after an attempted disabled click. Space reverses it. The test requires a single focused node and checks its value. The ordinary host replays the same input positions. Each window must reproduce the same full image for each action.

The test warms both keyed states before sampling. Pointer focus and keyboard focus can draw differently. Each measured key must produce the correct keyed picture. Native reader queries run outside the samples. The two hosts share a private bus and preference settings, and only the accessible host registers a reader tree. The reference images are generated in memory during each run. This catches divergence and stale output. An identical visual mistake in both hosts still needs a scene assertion or design review.

For nonbinary interactions, use `node` and `target` to find the controls and `observe(h, proc, stats, action)` around the input callback. It returns a [Sample](../scripts/native/theme/budgets.py) containing elapsed and process time, presentation counts, poll returns and timeouts, allocation requests and presentation-thread CPU. Apply `budget(idle, active, changes)` to discrete edits. Animated, scrolling and background services need their own cadence tests. The harness and counters live in the test scripts and add no dependency to Plasma.

## Budgets

These are regression limits for discrete, warmed changes on this Linux harness. They deliberately allow variation across drivers. The [negative tests](../scripts/native/theme/test_budgets.py) inject unexpected frames, excessive wakes, CPU and allocations, missing timing data, request overruns and invalid sample lengths.

- Observe at least three seconds of idle time. Require one to three timed poll returns, under 1% of one core, zero presentation attempts and zero intercepted allocation requests.
- Require one to two successful presentations per edit on average, no failures and a positive CPU duration inside presentation bounded by process CPU. Check the rendered result of every edit separately.
- Require at most 512 allocation requests and 65,536 requested bytes per edit on average. The first calibration run across the two controls and hosts peaked at 2,517 calls and 200,092 bytes across eight edits. The limits include room for renderer and bridge variation. The startup check rejects a disconnected allocation counter. A truly allocation-free edit is valid.

The [interceptor](../scripts/native/idle/count.c) counts successful nonempty glibc allocation requests across the process. It times CPU on the calling thread inside `wgpuSurfacePresent`. That time is included in process CPU. The remainder includes application work, event routing, driver and background threads. Neither figure measures GPU duration, end-to-end latency or exclusively the time spent inside Plasma. Startup is elapsed time from launching a fresh process to the first observed successful presentation. RSS is the resident set after the edit batch. The X server, test driver and external reader are separate processes.

## Measured comparison

**Measured on Blood 0.0.24.** The [eight release samples](profiling-performance.csv) each use a fresh process in a private Xvfb session at 96 dpi and 1×. The gallery window is 820 × 486. Dark uses Regular density and light uses Compact. Each pair runs the reader first. The plain build is the functional reference for the normal application. Compare like control and theme rows. The earlier calibration run is excluded.

All four host pairs matched for pointer input and both keyed pictures. All 64 sampled Space presses produced the expected state and one successful presentation each. Each three-second idle interval had one timed poll return, zero presentations, zero failures and zero intercepted allocations. The three budget tests also passed, including 16 deliberately invalid inputs.

The table gives microseconds of CPU **per key**. Other CPU is process CPU minus the time inside presentation, including driver and other thread work. Heap requests and requested bytes cover the **entire eight-key batch**. No timing samples include image compression. Each case has one launch, so differences in startup or timing are observations only.

| Page | Theme | Host | Startup ms | RSS KiB | Idle CPU | Process µs | Present µs | Other µs | Requests | Bytes |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Checkbox | dark | accessible | 689.617 | 237,348 | 0.02576% | 10,409.88 | 9,265.16 | 1,144.72 | 2,517 | 200,108 |
| Checkbox | dark | plain | 1221.915 | 234,492 | 0.02049% | 9,924.20 | 8,969.32 | 954.88 | 965 | 173,616 |
| Checkbox | light | accessible | 711.808 | 236,888 | 0.02653% | 9,932.36 | 8,755.38 | 1,176.98 | 2,517 | 200,076 |
| Checkbox | light | plain | 585.404 | 234,444 | 0.02391% | 10,146.73 | 9,210.81 | 935.92 | 965 | 173,632 |
| Switch | dark | accessible | 610.467 | 237,040 | 0.02233% | 9,782.75 | 8,820.49 | 962.26 | 1,225 | 177,624 |
| Switch | dark | plain | 577.150 | 234,636 | 0.02381% | 10,365.69 | 9,415.14 | 950.55 | 961 | 173,120 |
| Switch | light | accessible | 595.189 | 236,920 | 0.02522% | 10,829.33 | 9,701.59 | 1,127.74 | 1,225 | 177,640 |
| Switch | light | plain | 634.135 | 234,636 | 0.02102% | 9,736.18 | 8,856.30 | 879.88 | 961 | 173,120 |

**Measured.** The share of process CPU spent inside presentation ranged from 88.2% to 91.0% in these samples. The plain release executable was 1,698,256 bytes. The accessible build was 1,726,992 bytes.

**Measured separately.** The [headless semantics probe](../scripts/native/semantics.blood) exercised 1,000 warmed updates per path. Checkbox averaged 63.622 µs, field validation 60.271 µs and status 55.890 µs. Each path used zero Blood heap allocations. These are direct updates, scene steps and announcement decisions with a fake shell. They exclude system input, display and accessibility transport.

**Inferred.** Most process CPU here went into surface presentation. Allocation totals include native rendering and accessibility. Use the [separate Blood heap probes](scheduling.md#performance) when investigating scene costs. Inspect a repeated matched workload before attributing a timing difference to the bridge. These results cover two Linux gallery hosts and do not certify another platform, hardware display, screen reader product or every variant of either control.
