# Portal

## Render order and ownership

In the Blood 0.0.24 SDK, see `pkg/ui/slab/slab.blood` for `Style.overlay`, `blocks_input` and `clip_children`. A raised descendant still inherits a scroll viewport or clip. The projection in `pkg/ui/routing/projection.blood` intersects the presented bounds with that clip. A full-window overlay container with input blocking is a modal backdrop. That changes pointer routing, Tab candidates and the background subtree visible in `pkg/ui/a11y.blood`. Setting overlay on a local button alone cannot detach it.

Use the final sibling in the window's root stack as the destination. Content is declared once at the destination, after its source has declared a stable ID in the base scene. No copy remains inside the scrolling branch. Nonmodal content follows the workspace in the access tree. A modal uses a viewport barrier and exposes only the active surface. The origin identifies the owning branch in the base scene. The scope token identifies which lifetime may render there. For a nested dialog the base origin survives even while its immediate parent dialog is hidden. The [focus stack](management.md) tracks that separate return address.

## Scene tests

**Measured.** The [four new tests](../examples/gallery/portal_tests.blood) passed with all 129 gallery tests on Blood 0.0.24. One test opens a 110 × 45 clipping column in a 360 × 220 stack and verifies a button whose left and top edges both lie beyond that column. The button receives pointer input, follows the source in the committed accessibility tree and accepts forward and reverse Tab traversal. The original source still receives accessibility activation.

The declaration tests reject a missing origin, an origin replaced with a new ID, a foreign window, a retired root, the wrong host, a second mount and a stale modal token even when the layer reopens with the same key. The [shortcut tests](../examples/gallery/focus_tests.blood) cover wrapped keyboard traversal and return through two dialogs. The nonmodal case checks opening, dismissal and page teardown at 480 × 470, in both densities and all three palettes.

## Gallery and reader

Search for **Portal** and choose Focus trap. Show tip opens a nonmodal card after the workspace in reader order. Escape on Dismiss tip restores Show tip. While the card is visible, Open shortcuts takes input and replaces the card with a modal dialog. In the dialog Tab skips the disabled Editing action. Open Workspace, then Escape twice to return first to Workspace and then to Open shortcuts.

**Measured.** The [external AT-SPI and XTest client](../scripts/native/theme/portal.py) exercised both themes in private Xvfb. It found a single focused node, a single Dismiss tip button after its disclosure and heading, and a usable Browse action. Modal checks verified the background disappeared from the access tree. The nested dialog hid its parent actions. After returning, no detached card remained. [Captures](screenshots/README.md#portal) cover both gallery revisions and the new surface.

## Measurement boundaries

The [implementation](../plasma/portal.blood) checks the current window scope and walks the existing declaration IDs once per requested surface to find the live source and reject duplicate destinations. This is linear in the number of previously declared nodes. There is no persistent registry, observer or timer. Full placement and priority between independent overlays remain separate work.

**Measured on Blood 0.0.24.** The plain release grew by 4,096 bytes from 1,706,448 to 1,710,544 bytes. The optional accessibility release stayed at 1,731,088 bytes. The example includes a new interactive disclosure and additional content.

### Idle allocation investigation

**Measured.** Two [private test attempts](portal-idle-rechecks.csv) ran dark and light sequentially against one accessibility registry per attempt. All seven sampled three-second intervals had zero presentations. The second launch in each attempt recorded two intercepted allocation requests totaling 56 bytes. The first occurred with the light tip open, the second with that tip absent on the modal test's resting page. The original zero-allocation assertion stopped both runs.

A separate diagnostic build of the [test interceptor](../scripts/native/idle/count.c) enabled stack collection during the idle interval only. Its light tip sample recorded these outermost requests on the main thread, with no presentation.

| Request | Observed stack from caller toward allocation |
| ---: | --- |
| 32 bytes | GLib `g_main_context_iteration` → `g_slice_alloc` → `g_malloc` |
| 24 bytes | GLib `g_main_context_iteration` → libatspi → libdbus `dbus_connection_dispatch` |

Collecting stacks incurs its own costs. The instrumented total was three calls and 112 bytes, so that run is excluded from the timing table. The [optional Linux bridge](../linux/atspi/host.c) pumps the GLib main context to serve readers. The gallery performs no draw in response to these particular requests.

**Inferred.** The matching 32 and 24 byte requests explain a plausible source of the two earlier samples. The earlier builds counted allocations without stacks. The exact initiating D-Bus message remains unknown. The [test launcher](../scripts/native/theme/check) now gives each theme its own display, process, session bus and registry. The same idle duration and strict assertions still apply. A real reader or other bus clients may still cause native allocations without presenting frames.

### Tip update cost

**Measured.** The [release probe](../scripts/native/portal.blood) cycles Enter and Escape with a fake shell at 820 × 486. It checks focus on both sides and requires a settled scene without a pending frame. After 20 warmups per theme, [five batches of 1,000 cycles per theme](portal-tip.csv) had zero Blood heap allocations. Median elapsed time per complete open and close was 180.396 µs in dark Regular and 156.400 µs in light Compact. No equivalent tip existed in the previous release.

### Paired gallery cycles

**Measured.** [Five alternating pairs](portal-headless.csv) of release processes per probe at 820 × 486 used 20 warmups and 1,000 measured cycles per interaction. The [repeat](portal-headless-affinity.csv) fixed affinity to logical CPU 23, without reserving it. Both runs together recorded zero Blood heap allocations in 120,000 measured cycles across the two releases. The table shows median elapsed µs per cycle. The previous release includes Slot. Only the modal case traverses the new Portal API.

| Interaction | Before | After | Before on CPU 23 | After on CPU 23 |
| --- | ---: | ---: | ---: | ---: |
| Modal shortcut cycle | 335.315 | 359.516 | 397.574 | 370.386 |
| Inline shortcuts | 276.144 | 280.202 | 324.559 | 265.955 |
| Cancel removal | 320.866 | 319.363 | 368.081 | 355.728 |
| Delete and restore | 141.325 | 152.127 | 169.783 | 122.335 |
| Disable and restore | 248.889 | 256.539 | 231.652 | 286.143 |
| Remove and restore | 355.064 | 354.768 | 344.214 | 397.739 |

**Inferred.** The modal median rose by 24.201 µs on the first comparison and fell by 27.188 µs with affinity. Even the unchanged workspace cases varied appreciably. The first result could reflect the origin check, the extra gallery control or unrelated machine load. The before and after modal ranges on CPU 23 were 259.846–445.660 and 271.327–513.386 µs. This does not establish a general speedup or exclude a regression. A quieter machine and a larger declaration tree would be useful for profiling the linear ID check.

### Narrow gallery correction

The initial 480 × 470 previews showed the tip covering part of Open shortcuts even though XTest could still click its center. The gallery now uses shorter copy and a 160-point card below 768 points of window width. The wide layout keeps its 234-point card. The scene checks compare the button and card rectangles. The private X11 run resizes the actual window and checks the full right edge of Open shortcuts against the card's left edge through AT-SPI before clicking the button. Both palettes passed after the fix.

### Fresh-session native comparison

**Measured.** The [paired X11 runs](portal-native.csv) used a separate private Xvfb display and accessibility registry for each release and theme. The display was 1280 × 1024 at 96 dpi and 1× with an 820 × 486 accessible gallery. Each process opened and closed the shortcut dialog before sampling. All six settled three-second samples recorded zero presentations and zero intercepted glibc allocation requests. Modal batches repeated Return, Tab, Return, Escape and Escape three times, starting at Open shortcuts. Tip batches started with the card open and repeated Escape and Return three times. Every key produced one successful presentation. No active sample failed a presentation.

| Release and path | First frame ms | RSS KiB | Idle CPU | CPU µs/key | Present µs/key | Native requests per batch |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Before dark modal | 704.197 | 237,816 | 0.01869% | 13,705.36 | 8,268.41 | 105,608 |
| After dark modal | 730.143 | 237,696 | 0.01980% | 12,563.03 | 8,289.75 | 105,705 |
| Before light modal | 564.776 | 237,828 | 0.01894% | 14,146.66 | 8,199.05 | 105,704 |
| After light modal | 519.424 | 237,964 | 0.01802% | 12,896.93 | 8,533.76 | 105,801 |
| New dark tip | 730.143 | 237,740 | 0.00532% | 9,414.65 | 8,048.73 | 7,421 |
| New light tip | 519.424 | 238,008 | 0.00561% | 10,136.41 | 8,504.45 | 7,421 |

First frame measures launch to first observed presentation. The two new cases in each theme share a process and startup time. RSS follows each batch. CPU uses one core as 100%. Presentation measures the thread's CPU time in `wgpuSurfacePresent`. The process allocation counter spans native rendering and accessibility dispatch. Physical display and GPU latency were outside the test.

**Inferred.** Both modal batches added 97 native requests in 15 keys. Rebuilding the accessible workspace now includes a new disclosure each time the modal closes. That is a plausible contributor. The counters do not identify individual active callers. The headless measurements exclude these native requests. The idle samples do not guarantee silence in a live desktop session.

## Verification

**Measured.** Workspace check, lint for Plasma and both galleries, 129 gallery tests, plain and accessible release builds, and both private X11 themes passed. The isolated [Input Overlay](../scripts/test-overlay) passed 67 tests and its private offline demo with the final local library. The separate [committed package check](../scripts/test-package) and native smoke test during the Slot step exercised 4e9fd11a. That revision contains neither of the new APIs. No consumer pins changed.

## Reproduce

Use the [Linux prerequisites](native.md#repeat-locally) and [AT-SPI setup](semantics.md#linux-package-verification). The optional baseline comparisons need a saved local release from the preceding Slot checkpoint.

```bash
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" blood check
for target in plasma examples/gallery examples/accessible
do
    flock --close "$lock" blood lint "$target"
done
flock --close "$lock" ./run.sh --test
for probe in accessible plain focus management portal
do
    flock --close "$lock" scripts/native/build "$probe"
done
flock --close "$lock" scripts/native/theme/check --portal
flock --close "$lock" build/native/portal
flock --close "$lock" scripts/test-overlay
flock --close "$lock" scripts/test-package HEAD --native
# Optional when the previous binaries are available
flock --close "$lock" scripts/native/theme/check --portal "$BEFORE_DIR/accessible"
flock --close "$lock" scripts/native/compare-root "$BEFORE_DIR"
```
