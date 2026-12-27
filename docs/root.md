# Root View

## Window ownership

The gallery previously opened a stack named `shell` in [draw](../examples/gallery/view.blood). It resolved the palette there, managed focus separately in each example and kept a live-region cache in each native loop. The [workspace](../examples/gallery/management.blood) used managed scopes, the [shortcuts example](../examples/gallery/focus.blood) used individual return addresses, and the confirmation had its own flag and explicit focus commands.

The window owns one RootView from construction to close. The host supplies a lifetime ID, distinct across simultaneous windows and replacements. That ID identifies the owner of messages. The render key is separate so that both windows can still declare `shell` and preserve all descendant paths. Theme preferences and the current desktop appearance enter together at draw time. Rendering is read-only. Both planes resolve the same colors and spacing from the supplied theme.

Enter and leave in the input handler. Retain parent scopes while displaying only the active child above the content. The caller supplies the barrier, dialog semantics and actions. Read the current owner when building those actions, then validate it before model changes. Route announcements after committing a frame, never from the drawing callback. Clearing the live region on a layer change allows a new owner to announce identical text. Retiring the root releases the focus stack and text without delivering focus commands to a disappearing window. Reopen with a fresh lifetime ID.

## Tests

**Measured.** [Four new scene and model tests](../examples/gallery/root_tests.blood) passed with the other gallery tests. Simultaneous windows and reopened windows use distinct owner IDs. An action carrying the other window's token or a previous dialog's token cannot modify the current decision. Closing a root twice is safe. A retired root renders no controls or accessible nodes after invalidation and ignores input. Status and validation priorities are independent across owners. A background message cannot reset the active owner's duplicate suppression. The test renders both planes with the system preference and changes the desktop appearance while the layer stays open.

[Managed actions](../examples/gallery/management.blood), [modal shortcuts](../examples/gallery/focus.blood) and [confirmation actions](../examples/gallery/main.blood) now use the same root. The inline keyboard example still uses its local focus trap. The old `shell` path is unchanged. The gallery search accepts “Root View” for Focus management.

**Blood 0.0.24 compiler finding.** An inline callback written at two call sites was refused with `block_expand`. A callback borrowing the temporary palette was refused with `view_escapes`. The [implementation](../plasma/root.blood) uses one call site in a bounded loop, transferring the palette and plane into the callback. Both passes use the same controlled theme inputs. The inactive case invokes no callback.

## Gallery and reader

Search for **Root View** and open Focus management. Choose Manage on the Projects row. Use Shift+Tab and Return to review removal. Cancel receives focus first. Escape restores Remove view, and another Escape returns to Projects. Reopen the dialog and disable Projects to land on Archive. The [private captures](screenshots/README.md#root-view) show the confirmation and return path.

**Measured.** The [external AT-SPI test](../scripts/native/theme/root.py) exercised both the previous and current hosts in dark Regular and light Compact. It checked that the covered controls disappeared from the reader tree, only one node was focused and disabled Projects stayed unavailable. The reader exposes the button name as Manage and the row name as its description. Both attributes identify the target.

In the [native fixture](../scripts/native/atspi/windows.blood), the two windows use different lifetime IDs, palettes and densities. They share the same declarative paths. The [external client](../scripts/native/atspi/platform_checks.py) opened the same Projects dialog in both windows, then opened a nested confirmation only in the first. It closed the first window while the nested dialog was active. The surviving window retained its own dialog. Activating Close restored focus to its Projects action. The survivor accepted a subsequent button action. Registry restart, full bus restart, late reader service discovery and independent redraw checks also passed.

## Performance

**Measured.** The [native samples](root-native.csv) used saved release binaries from the preceding local milestone and the new working tree on Blood 0.0.24. The private Xvfb display was 1280 × 1024 at 96 dpi, with the reader gallery at 820 × 486 and 1×. Each row represents one fresh process. The driver first clicked into the dialog, opened the confirmation and returned to Projects. During each settled three-second interval it observed one timed poll return, zero presentations and zero intercepted allocations. It then repeated the five-key sequence Return, Shift+Tab, Return, Escape, Escape three times. Every row had 15 successful presentations and zero failures.

| Theme and build | Startup ms | RSS KiB | Idle CPU | Process µs/key | Present µs/key | Other µs/key | Requests | Requested bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark Regular before | 879.018 | 238,336 | 0.02069% | 15,222.25 | 8,949.21 | 6,273.04 | 103,108 | 2,346,336 |
| Dark Regular after | 897.674 | 238,544 | 0.02681% | 16,158.79 | 10,170.58 | 5,988.21 | 103,108 | 2,346,304 |
| Light Compact before | 1,135.525 | 238,660 | 0.02184% | 14,513.81 | 9,192.85 | 5,320.96 | 103,204 | 2,347,947 |
| Light Compact after | 713.804 | 238,744 | 0.02062% | 13,984.18 | 9,346.43 | 4,637.75 | 103,204 | 2,347,915 |

Startup runs from process launch to the first observed successful presentation. RSS is the resident set after the keys. CPU uses one core as 100%. The [native interceptor](../scripts/native/idle/count.c) times thread CPU in `wgpuSurfacePresent`. Other CPU subtracts that from total process CPU. Requests count all successful nonempty intercepted glibc malloc, calloc and realloc calls across the 15 keys, including the native renderer and reader bridge. The workload repeatedly removes and restores the accessible subtree. Its allocation totals exceed the [stable checkbox and switch budgets](profiling.md#budgets). The counts matched before and after. Attributing individual native requests requires a separate allocation trace.

**Measured.** The plain gallery executable grew from 1,698,256 to 1,706,448 bytes. The reader executable remained 1,726,992 bytes. In the dark sample, total CPU rose by 936.54 µs per key. CPU inside presentation rose by 1,221.37 µs while the remaining CPU fell by 284.83 µs. In the light sample total CPU fell by 529.63 µs per key.

**Inferred.** The dark increase is accounted for by time inside presentation in this sample. Single launches cannot establish a general speed change. The timings exclude physical display latency and do not measure GPU duration.

**Measured.** The [plain gallery](root-plain.csv) also recorded zero presentations and zero failed presents in all ten three-second samples. Each build was measured at rest, then with the confirmation open and after focus returned in each theme at Regular density.

The previous Cancel check expected an exact focus color at a single pixel. In both builds the Regular button landed between pixels at 1×. Dark produced RGB (29, 171, 190) and light produced (164, 180, 187) at (445, 260). The [revised check](../scripts/native/idle/check.py) requires two parallel edges in the expected location and accepts the solid token or its observed half-coverage blend. The external reader independently checks that Cancel has focus.

### Headless comparison

**Measured.** The [management](../scripts/native/management.blood) and [focus](../scripts/native/focus.blood) probes routed keys through an 820 × 486 gallery with a fake shell. Each case started with 20 warmups, then timed 1,000 cycles. The [comparison script](../scripts/native/compare-root) alternated which release ran first across five pairs. The first experiment used [ordinary CPU scheduling](root-headless.csv). The [second](root-headless-affinity.csv) bound the test processes to logical CPU 23 with taskset. No CPU was reserved. Both experiments had zero Blood heap requests in all measured loops, spanning 120,000 cycles including both builds. This excludes cold setup, renderer, reader and native host work.

Median elapsed microseconds per cycle follow. These are elapsed times for a sequence of keys, distinct from CPU per key in the native table.

| Interaction | Before | After | Before on CPU 23 | After on CPU 23 |
| --- | ---: | ---: | ---: | ---: |
| Cancel nested removal | 330.892 | 423.845 | 350.994 | 367.513 |
| Disable and restore | 277.877 | 315.896 | 238.883 | 272.397 |
| Remove and restore | 413.787 | 467.226 | 407.437 | 394.922 |
| Delete and restore | 175.220 | 176.665 | 167.826 | 117.892 |
| Modal shortcut navigation | 552.435 | 423.186 | 376.676 | 404.181 |
| Inline shortcut navigation | 371.206 | 293.351 | 297.791 | 256.871 |

**Measured.** In the affinity run, median whole-process CPU was 1,192.113 ms before and 1,162.530 ms after for management. It was 700.955 ms before and 673.716 ms after for focus. These child CPU totals include startup and warmups. Each process measurement repeats on the rows for its individual cases. Count it once per trial, revision and probe.

**Inferred.** The measurements are noisy under concurrent machine load. For instance, the old modal navigation path ranged from 249.641 to 469.971 µs per cycle even with fixed affinity. Cancellation and disabling had higher elapsed medians in both comparisons. The direction of the modal change reversed between experiments. This does not establish a general speedup or rule out a path-specific regression. Repeat on a quiet machine before setting a latency threshold.

## Verification

**Measured.** Blood check and lint passed for Plasma, gallery, drag, accessible, AT-SPI and typeset. The gallery passed 119 tests. The [external reader](../scripts/native/atspi/check) verified live announcements and focus routing. The isolated [Input Overlay check](../scripts/test-overlay) passed 67 tests and ran the private demo using the local library. [Package resolution](../scripts/test-package) and the native gallery smoke test passed separately at 4e9fd11a. That committed version predates Root View. Neither consumer was repinned.

Run the following from the repository root with the [native prerequisites](native.md#repeat-locally). These probes use private displays and test data. Capture the old binaries before editing when making a comparison. The source used for this baseline included uncommitted scheduling and profiling changes.

```bash
lock="$HOME/.cache/blood-heavy.lock"
for probe in plain accessible windows management focus
do
    flock --close "$lock" scripts/native/build "$probe"
done
flock --close "$lock" scripts/native/atspi/platform x11
flock --close "$lock" scripts/native/atspi/check
flock --close "$lock" scripts/native/theme/check --root
flock --close "$lock" scripts/native/idle/run --gallery build/native/plain --management build/root/ordinary --seconds 3
# Optional comparison with saved accessible, management and focus binaries
flock --close "$lock" scripts/native/theme/check --root "$BEFORE_DIR/accessible"
flock --close "$lock" scripts/native/compare-root "$BEFORE_DIR"
```

Validate the application on its actual desktop before making claims about reader products, GPU latency or physical display behavior. The root does not provide detached rendering, outside-press arbitration, a visual notification queue or priority between independent overlay families. Those capabilities remain separately tracked in the [roadmap](PARITY.md#21-layer-ownership-and-dismissal).
