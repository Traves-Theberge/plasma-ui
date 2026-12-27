# Focus trap verification

This is the evidence for the [Focus Trap row](PARITY.md#1-focus-theme-and-host-contracts). The [public API](api.md#focus-trap), [implementation](../plasma/focus.blood), [example](../examples/gallery/focus.blood) and [interaction tests](../examples/gallery/focus_tests.blood) use the same Blood routing primitives. The default confirmation also uses the shared modal barrier.

## Behavior

The gallery shows a modal keyboard reference and an inline shortcut browser. The modal opens with Close focused. Tab moves to Navigation, skips the unavailable Editing action and reaches Workspace. Shift+Tab reverses the order. Opening either live group replaces the list with a single-stop panel. Escape or Close returns to the chosen group and then to Open shortcuts. Background clicks cannot activate another page.

Browse opens an inline region. Shift+Tab from Previous wraps to Done. Tab from Done returns to Previous. Done and Escape restore Browse. The keyboard handlers belong to each individual control, so a pointer can still reach the surrounding page. The native access tree retains the surrounding controls in this mode. LinX inspired the small section labels and right-aligned group and position readouts.

**Measured in the scene harness.** The modal passes in Dark, Light and High contrast, in regular and compact density at 480 × 470. Tests verify its dialog role, title value, heading, disabled state, absence of the covered launcher from the access tree, visible focus, stale event guards and return paths. Separate tests exercise sibling regions, singleton edges, inactive scopes and inline exit. The [palette tests](../examples/gallery/state_tests.blood) cover text and focus contrast. Blood's [Linux accessibility bridge](filtering.md) still needs host verification. The title is exposed as a value alongside a heading. An explicit labelled-by relationship and speech output remain unverified.

## Native windows

These private captures use the release gallery at 820 × 486 on an isolated Xvfb display at 1280 × 1024, 24-bit depth, 96 dpi and 1× scale. No user window, device or network connection is involved.

| State | Dark | Light |
| --- | --- | --- |
| Navigation focused in the modal | [![Dark modal](screenshots/focus/dark-modal.png)](screenshots/focus/dark-modal.png) | [![Light modal](screenshots/focus/light-modal.png)](screenshots/focus/light-modal.png) |
| Reverse Tab wrapped to Done | [![Dark inline](screenshots/focus/dark-inline.png)](screenshots/focus/dark-inline.png) | [![Light inline](screenshots/focus/light-inline.png)](screenshots/focus/light-inline.png) |

## Idle measurements

**Measured on 2026-12-26.** One interval per state on private Xvfb after settling. The pre-change release used the local gallery and library saved immediately before implementing Focus Trap. Both releases used the same Blood version, default accent and density, renderer and window dimensions. Appearance was measured once per executable. The focus states follow in order in the updated process.

| State | Seconds | Successful presents | Wakes | Process CPU | Main thread CPU | RSS in KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Appearance before | 6.00019 | 0 | 3 | 0.00490% | 0.00117% | 230,960 |
| Appearance after | 6.00021 | 0 | 3 | 0.00507% | 0.00126% | 231,240 |
| Dark modal | 6.00021 | 0 | 3 | 0.02198% | 0.00116% | 233,128 |
| Dark inline | 6.00021 | 0 | 3 | 0.02027% | 0.00131% | 233,164 |
| Light modal | 6.00022 | 0 | 3 | 0.01039% | 0.00118% | 233,180 |
| Light inline | 6.00019 | 0 | 3 | 0.00878% | 0.00107% | 233,180 |

**Measured.** No failed presentations occurred. Every wake was a poll timeout. The gallery release grew from 1,571,352 to 1,604,120 bytes, an increase of 32,768 bytes including the example. The resting Appearance RSS difference was +280 KiB. The focus demo is new and has no direct pre-change equivalent.

**Inferred.** These short samples show no repeat rendering while static. They cannot isolate allocator retention or driver memory, establish a significant CPU difference or predict a consumer binary's size.

## Keyboard path measurements

**Measured on 2026-12-26.** Three independent invocations of the release probe. Each warmed up for 20 cycles per mode, then timed 1,000 complete cycles per mode. It checks entry, nested activation for the modal, exit and return to the opener on every iteration. The probe fails on any measured Blood heap allocation.

| Scope | Run 1 µs/cycle | Run 2 µs/cycle | Run 3 µs/cycle | Median µs/cycle | Allocations across timed cycles | Bytes across timed cycles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Modal | 216.772 | 217.883 | 216.729 | 216.772 | 0 | 0 |
| Inline | 169.225 | 175.476 | 173.792 | 173.792 | 0 | 0 |

A cycle includes opening and dismissal. Each time is the elapsed duration divided by the cycle count. The probe covers the example's short labels and typed messages. Allocation counts exclude warm-up, native window creation, GPU work and the platform accessibility adapter. These timings cannot be interpreted as input-to-display latency.

**Measured compatibility.** All 41 gallery tests passed. Blood check and both library and gallery lints passed. A temporary native build using this library passed 65 Input Overlay tests and a private demo. Input Overlay retains its independently verified snapshot. This verifies local source compatibility only.

## Reproduce

Use the [local prerequisites](../README.md#build-and-run-the-example). The native probe also uses Clang, XTest, Xvfb, dbus-run-session and Python with Pillow. Each job shares the Blood lock. The final command saves new images in the build directory.

```sh
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" ./run.sh --test
flock --close "$lock" scripts/native/build focus
for i in 1 2 3
do
    flock --close "$lock" build/native/focus
done
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/idle/run --gallery build/native/plain --focus build/focus-captures
```

The [release benchmark](../scripts/native/focus.blood) stages the real gallery with its window entry point replaced. It sends keyboard events through the normal handler and calls the Blood scene step after each event with FakeShell and OutlineText. It uses the deltas of `std.perf.heap_allocs()`, `heap_bytes()` and `now_ns()`. A modal cycle opens the list, goes backward once and forward twice, opens the selected detail, tabs there and presses Escape twice. The inline cycle opens Browse, goes backward once and forward twice, then escapes.

The [private X11 probe](../scripts/native/idle/check.py) checks the native focus border at each expected stop using XTest. [The counter](../scripts/native/idle/count.c) observes successful and failed wgpu presentations and completed main-thread polls. CPU is child process CPU time divided by elapsed time, expressed as a percentage of one core. RSS is a single Linux process snapshot at interval end. The probe reports a failure on any static presentation, a failed presentation or continuous polling. This excludes real display scanout, physical input latency and platform speech.
