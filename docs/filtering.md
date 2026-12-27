# Device filtering and Linux accessibility

The [idle audit](idle.md) changed the gallery's host loop. The allocation probe now counts the update, draw and route driver inside `Window.poll_inputs_with`. The historical driver counts below were collected with `Window.run_with`. The warmed filter still has an explicit zero-allocation check.

**Measured on 2026-12-26.** The before and after builds both used local Plasma 0.2.0 on Blood 0.0.23, revision `f3fc22cb0beab5bef698feaf274a7d472deb61af`. The baseline is the working tree from the [native pass](native.md). Neither build represents a new Git release. The gallery used an NVIDIA GeForce RTX 3080 with Vulkan on private Xvfb at 1280 × 1024, 96 dpi, 1×. The gallery window was 820 × 486. The jobs held the shared Blood lock and ran sequentially.

## Where the allocations went

**Measured.** The [native driver](../scripts/native/drive.c) opened the picker over 128 synthetic names, alternated the letter `c` and Backspace for 44 pixel checks, warmed up for 12 more edits and then sent 72 edits at 60 requests per second. The same [instrumentation](../scripts/native/inject.py) sampled Blood's thread-local heap counters around the application update, the view declaration and `RunDriver.after_draw`. Each sample was logged after both counters were read. A view declaration can process input without presenting a frame.

| Measured scope in the timed filter window | Before, calls | Before, allocations / bytes | After, calls | After, allocations / bytes |
| --- | ---: | ---: | ---: | ---: |
| Application update | 72 | 0 / 0 | 72 | 0 / 0 |
| View declaration | 144 | 140 / 232,016 | 144 | 0 / 0 |
| Host driver | 144 | 0 / 0 | 144 | 0 / 0 |

**Measured.** Two runs per executable gave identical filter allocation totals. The table shows the second pair, updated build first, when both presented 72 times. In the first pair the baseline presented 60 times with 156 view and driver calls each. The updated build presented 72 times with 144 calls each. All four runs handled all 72 updates. The [allocation check](../scripts/native/report.py) passed both new traces and rejected the original trace. It also rejected a test copy missing one update.

**Measured in the debugger.** A hardware watchpoint on the original release build's thread-local Blood byte counter caught a 2,056-byte allocation. The stack went through `std.rt.buf_grow_val_miss`, `ui.engine.SimpleFieldBook.record_rollback`, `ui.simple_field_declare_in`, `plasma.search_select` and `gallery.examples`. In the matching SDK, `pkg/ui/view.blood` records `state: f.clone()` in the rollback entry when processing a simple field edit. The snapshot includes the undo stack.

**Implementation.** The gallery now keeps its own `ui.TextField`. The [editor form of the picker](api.md#searchable-device-lists) declares it with `v.text_field`, forwards the native change and updates the search only when the value changes. It preserves selection, undo and redo. The string callback remains available to existing callers. The gallery reserves space on both sides of the undo deque when a new session opens. The size follows the 64-entry history limit in Blood's `pkg/ui/field/field.blood`. Recheck that limit and `std/vec/deque.blood` when changing toolchains.

**Measured cold costs.** In these traces, opening the picker went from 1 allocation of 200 bytes to 3 totaling 6,552 bytes. The first character still cost 2,088 bytes in the update as the match buffer grew. The first view and driver calls allocated 87,608 and 2,846,112 bytes before, then 88,248 and 2,925,984 bytes after. The release executable grew from 1,563,160 to 1,567,256 bytes.

**Inferred.** Carrying the full field change increases storage for the gallery message type in preallocated UI buffers. The larger cold calls are consistent with that change. The zero result applies to the measured warmed sequence only. Longer strings, broader matches, paste, undo, redo, a replacement inventory and the string callback can allocate. The counters exclude work outside the sampled calls, C and driver allocations, GPU memory and retained process memory.

## Ordinary release builds

**Measured.** One warm-up per build preceded four alternating pairs on a private display. Startup ran from spawning the process until the X11 driver detected the first painted accent swatch. Each run then checked 44 input transitions and discarded the first four. The driver waited for a change in the first result's fill, using the [same pixel probe](native.md#input-and-allocations). With the picker left open after editing, the test sampled process CPU ticks over two seconds and read memory from `/proc/<pid>/smaps_rollup`. Values are medians unless specified.

| Measured quantity | Before | After |
| --- | ---: | ---: |
| First paint, ms | 293.59 | 289.20 |
| XTest to observed pixel, median / p95 ms across 160 edits | 8.50 / 9.88 | 8.46 / 9.39 |
| Idle CPU, percent of one core | 0.00 | 0.00 |
| Resident memory, MiB | 158.246 | 158.254 |
| Proportional memory, MiB | 81.747 | 81.757 |
| Private clean and dirty memory, MiB | 61.119 | 61.090 |

**Inferred.** The runs do not establish a speedup or a change in process memory. One updated run consumed one CPU tick, about 0.5 percentage points in this interval. The small samples cannot resolve fine idle differences. Xvfb supplies no physical display latency measurement.

**Measured interaction.** XTest entered `clavier`, moved through Tab and End, accepted the last device, reopened and cancelled. The driver also checked focus on a switch, sidebar link, checkbox and accent. The [dark](screenshots/filtering/dark.png) and [light](screenshots/filtering/light.png) focused results each differed by zero RGB pixels from the corresponding [previous capture](screenshots/native/README.md).

## Linux screen-reader boundary

**Measured on the stock host.** With the D-Bus development headers present, [the stock probe](../scripts/native/check-a11y) observed `UI_CAP_A11Y=0` again. Calling the dormant adapter directly produced an `Announcement` with signature `sii` on the session bus. [The host source](native.md#linux-accessibility) explains why forcing its feature flag cannot provide an accessible tree. The normal launcher keeps that gate closed. The ordinary gallery has no direct ELF dependency on ATK, the ATK bridge, GObject or GLib.

**Diagnostic build only.** The [test adapter](../scripts/native/atspi/adapter.c) replaces the Linux adapter in a temporary SDK copy. It maps Blood node IDs, parent links, labels, values, roles, flags, removals and focus to ATK objects. The standard ATK bridge registers the application. The staged shell pumps GLib on the UI thread. Its poll timeout is capped at 8 ms in the private experiment so requests can arrive while the window is idle. This increases idle wakeups and is excluded from the release measurements. A production host would integrate bus readiness into its actual wait set.

**Measured with a separate process.** The test started an isolated D-Bus session and explicitly launched the accessibility bus and registry because automatic activation of the launcher failed with permission denied in the private session. The [Python client](../scripts/native/atspi/client.py) checked that the accessibility bus address differed from the session bus address. It used libatspi to discover the application and frame. Only the XTest driver supplied input. No reader queried Blood's in-process scene.

| Measured checkpoint | Nodes including application and frame | What the external client read |
| --- | ---: | --- |
| Switches | 63 | Keyboard was enabled and checked. Session active was unchecked. |
| After clicking Keyboard and pressing Tab | 63 | Keyboard was unchecked. Session active had focus. |
| After Space | 63 | Session active was checked. Keyboard was disabled. |
| After filtering and jumping to the last result | 75 | The entry existed and the focused button exposed the complete accented name ending in `event147`. |
| After Enter | 71 | The entry disappeared and the selected trigger exposed the same full name with focus. |

**Measured event delivery.** Both private runs passed the five checkpoints. Libatspi reported focus and checked-state changes plus child additions and removals. On the second run an independent GIO connection also received `StateChanged` and `ChildrenChanged` on the accessibility bus. Both carried the full `siiva{sv}` signature. This verifies those event types only.

**Limits of this earlier run.** The [semantics follow-up](semantics.md#external-client) added priority-aware announcements, mixed states and a [private assistive action path](semantics.md#assistive-activation). The original test proves a read-only path to an external AT-SPI client on this private host. It does not prove spoken output with Orca. The experiment supports one window, uses first-seen order and maps switches to check boxes. It still lacks the text and caret interfaces, general geometry and reordering. It is excluded from Plasma, the ordinary gallery and Input Overlay.

## Repeat locally

**Measured verification.** `blood check` passed. Both `blood lint plasma` and `blood lint examples/gallery` reported zero findings. `./run.sh --test` passed all 32 gallery tests including editor history, the string callback and a warmed edit allocation check. `./run.sh --build` succeeded. `./scripts/test-overlay` passed all 39 consumer tests, built the independent app and exercised its private offline demo against a temporary copy of Plasma. The consumer uses a separate search implementation based on the string callback. This test does not verify a new dependency pin.

Use the [native probe prerequisites](native.md#repeat-locally) and the trusted Blood source checkout. The optional AT-SPI experiment also needs ATK 2.50 or newer, ATK Bridge and D-Bus development files, GLib's `gdbus`, the AT-SPI bus launcher and registry, Python GObject introspection and the Atspi 2.0 typelib. Set `ATSPI_LIBEXEC` if the service programs live outside `/usr/libexec`.

```sh
set -e
export PATH="$HOME/.blood/bin:$PATH" BLOOD_TOOLCHAIN_AUTO=0
lock="$HOME/.cache/blood-heavy.lock"
flock "$lock" scripts/native/build alloc
flock "$lock" scripts/native/run alloc
python3 scripts/native/report.py --check-filter build/native/alloc.log
flock "$lock" scripts/native/build plain
flock "$lock" scripts/native/run capture
flock "$lock" scripts/native/check-a11y
flock "$lock" scripts/native/build atspi
flock "$lock" scripts/native/atspi/check
```

The captures and native logs land under ignored `build/native/`. The private adapter requires the diagnostic build and test environment. The wrappers leave the SDK checkout, desktop and consumer untouched.
