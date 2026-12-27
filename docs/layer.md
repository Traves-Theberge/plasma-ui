# Dismissable Layer

## Input audit

**Measured by source inspection on Blood 0.0.24.** The existing [root](../plasma/root.blood) draws only the current managed layer. [Portal.trap](../plasma/portal.blood) places a full-viewport input barrier under the panel. The panel owns Escape and the Close button. [Portal.render](portal.md) leaves the workspace interactive. Each modal entry gets a fresh FocusScope. A base-plane surface needs a separate lifetime for reopen at the same key.

In the SDK, `pkg/ui/routing/projection.blood` projects a blocking container and its interactive descendants. In `pkg/ui/routing/routes.blood` each button hit also enters the Tab sequence. The `decorative` mark only hides it from the reading tree. Making the entire scrim a click or raw-input target would add an invisible keyboard stop. A captured `on_input` press also takes keyboard focus. An outside press that is later cancelled should preserve the original target.

Use the presented panel bounds from `Scene.rect_of`, in the same logical points as `HostEvent.input`. Inspect outside gestures before ordinary dispatch. Leave inside presses and releases with Blood, including a drag ending outside. Cancel an armed outside press on blur, resize, teardown or ownership change. Keep normal key dispatch so a focused child's Escape binding wins over a layer shortcut. No idle timer or synthetic background button is needed.

## Scene tests

**Measured.** All 133 gallery tests passed in the first combined run. The [new scene cases](../examples/gallery/layer_tests.blood) verify an outside release through two modal levels, one return address per click, no delivery to a workspace action, removed and reopened owners, rejected requests, no work on press and no frame deadline after a completed cycle. They cover all three palettes and both densities at 480 × 470. A separate 820 × 486 test exercises drag-away and return, inside release, blur, resize, quit, right and middle buttons, a disabled child and an inside drag released outside. The nonmodal test checks an allowed branch by ID and descendant focus, a real departure and a stale instance.

The first lint pass advised removing implicit copies of the gesture and gallery model. Both now use borrowed parameters. The updated suite also checks auto-repeat on Escape after returning to the parent and normal dispatch of the next fresh key. The first compile rejected an inline modifier literal inside a compound condition. Naming the empty modifier set fixed it. Blood check, all four lint targets and the 133 tests then passed.

## Host integration

[DismissGesture](../plasma/layer.blood) lives in the window model. Its host method decodes only primary pointer events, plain repeated Escape and lifecycle cancellation. Regular key dispatch and field editing stay with Blood. The [gallery sample](../examples/gallery/focus.blood) uses the top owner to construct a request, then validates the owner and policy again at dispatch. `Portal.dismissable` reuses the existing Focus Trap geometry, localized Close action and reading order. Outside presses do not acquire a separate focus target. The button and keyboard paths each carry their own reason.

The [ordinary gallery](../examples/gallery/main.blood) switches to explicit event routing while the example dialog is active. The [accessible gallery](../examples/accessible/main.blood) observes window events before filtering them. No global filter changes the activation or privacy confirmation examples. A custom host must forward cancellation when it loses pointer capture and supply visible panel rectangles in window coordinates. See the [integration guide](api.md#dismissable-layer).

## Package and consumer

**Measured.** `scripts/test-package HEAD --native` resolved Plasma 0.2.0 at local Git revision `4e9fd11a471af02175bb52bb55af2bf39d815fab` offline. The frozen consumer matched its archived source and its matching gallery built and passed private idle, active and stopped checks. This revision predates both the new dismissal API and the Toggle adapter fix.

**Measured separately.** `scripts/test-overlay` passed all 67 application tests, the native build and the private offline demo using a copy of the current library. The overlay's pin, lock, binaries and source were left untouched. LinX reported the original Toggle issue and has not been retested against the fix by this thread.

## Private windows

**Measured on 2026-12-27.** The [XTest and AT-SPI checks](../scripts/native/theme/layer.py) ran the real gallery under private Xvfb at 96 dpi and 1× with a separate display and accessibility session per theme. Both dark Regular and light Compact passed at 820 × 486 and 480 × 470. The [before and after images](screenshots/README.md#dismissable-layer) show the updated hint, example code, navigation focus and return to Workspace. The narrow view scrolls the example code in the workspace beneath the dialog.

Tab and Shift+Tab wrapped past the disabled Editing action. The workspace left the reader tree while the dialog was active. The test clicked the disabled button, dragged from Navigation to the sidebar, dragged across the scrim, right-clicked and blurred the window while holding a press. None dismissed a dialog. One fresh outside click over Appearance returned focus to Workspace. The next restored Open shortcuts on the same gallery page. Clicking through the nonmodal tip still opened shortcuts. Close, Escape and a narrow-window outside click restored the original target. Each focus assertion checked for a single focused node. These are AT-SPI state checks. The separate [Toggle test](toggle.md) covers actual speech output.

## Measurements

**Measured on Blood 0.0.24.** The baseline was the local Portal release immediately before the matching Toggle and layer changes. The plain release stayed at 1,710,544 bytes. The opt-in accessible release went from 1,731,088 to 1,743,376 bytes. The intermediate Toggle-only accessible release was 1,735,184 bytes.

The [outside release probe](../scripts/native/layer.blood) exercised the same application handler as the windows. Each cycle opens the dialog with Enter, presses the scrim, checks that the press requests no frame, releases, restores the opener and checks for no work pending. After 20 warm-up cycles per theme, [five batches of 1,000 cycles](layer-outside.csv) per theme at 820 × 486 recorded zero Blood heap requests. Median time per whole cycle was 149.272 µs dark Regular and 157.216 µs light Compact. This path did not exist before the change. It includes the headless scene and excludes the native accessibility bridge, GPU and presentation.

The [private accessible window samples](layer-native.csv) cover one launch, one settled three-second interval with the dialog open and 15 keys per revision and theme. Each idle sample had one poll return, zero presentations and zero tracked allocation requests. Each sequence produced 15 presentations without failure. Active allocation requests count the native accessibility path separately from the Blood heap. These process clocks cannot measure GPU completion or input-to-display latency.

| Measurement | Dark Regular before → after | Light Compact before → after |
| --- | --- | --- |
| Idle CPU, % of one core | 0.02008 → 0.02219 | 0.02507 → 0.02660 |
| RSS after 15 keys, KiB | 237,824 → 237,660 | 237,772 → 237,896 |
| Process CPU per key, ms | 14.116 → 15.644 | 14.659 → 14.859 |
| CPU in present per key, ms | 8.293 → 9.338 | 9.232 → 8.847 |
| Tracked native requests per 15 keys | 105,705 → 105,707 | 105,801 → 105,803 |
| First presentation, ms | 532.671 → 1,461.388 | 626.527 → 819.313 |

### Paired checks

**Measured.** The first launch comparison justified repeating startup. After one warm-up per revision, [ten alternating pairs](layer-startup.csv) of the accessible binaries on the same private display gave a median first presentation of 822.078 ms before and 793.367 ms after. Observed ranges overlapped at 655.734–1,168.605 ms before and 639.910–968.088 ms after. These are process launch to the first presentation call. They include graphics initialization.

The [release comparison](../scripts/native/compare-root) exercised five alternating pairs of 1,000 cycles per case in each of two experiments. All 120,000 paired scene cycles across the six cases and two revisions recorded zero Blood heap allocations. Each probe warmed for 20 cycles. The [ordinary run](layer-headless.csv) gave a median of 357.384 → 386.816 µs per nested keyboard cycle. The [repeat pinned to CPU 23](layer-headless-affinity.csv) gave 300.687 → 300.968 µs. Inline traversal went from 279.300 to 288.516 µs and 224.027 to 248.476 µs respectively. Four unrelated management cases are included in both files.

**Inferred.** The single launch slowdown did not repeat across alternating pairs. Timing variation also affected the unchanged management example. Some measured keyboard paths were slower. The tests do not isolate a cause or establish a speed improvement. The unchanged scene allocation counts and lack of idle presentations held across these runs. The active native bridge still allocates during tree replacement. A separate profile is needed to attribute those requests.

## Repeat

Save the earlier accessible, plain, focus and management releases outside `build/native` before rebuilding. Set `base` to their directory. Use the shared Blood lock for each command. The native checks write the corresponding images under `docs/screenshots/layer`.

```sh
scripts/native/theme/check --layer "$base/accessible"
for mode in plain accessible focus management layer; do scripts/native/build "$mode"; done
scripts/native/theme/check --layer
scripts/native/theme/check --layer-startup "$base/accessible"
scripts/native/compare-root "$base"
taskset -c 23 scripts/native/compare-root "$base"
build/native/layer
```
