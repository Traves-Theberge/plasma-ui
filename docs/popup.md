# Popup

A [Popup](../plasma/popup.blood) controls an anchored, nonmodal panel in a single window. The [gallery](../examples/gallery/placement.blood) uses one in **Focus trap → Placement → Anchor**. The existing Root View owns the lifetime. One set of controls works in a bounded stack or in the window root.

## Source findings

- [Placement](placement.md) resolves a panel offer. The owner can calculate it from the same controlled geometry used to draw the anchor, or use an existing committed scene. An input probe cannot own the open state.
- [Portal](../plasma/portal.blood) requires a live base origin and its own root stack. It prefixes the destination with the host ID, checks for duplicate declarations and keeps the positioning column transparent to input.
- [RootView.show_overlay](../plasma/stack.blood) tracks the opener, slot and lifetime. [Initial focus and return](../plasma/scopes.blood) skip disabled targets and recover by identity and position. A modal suspends nonmodal peers.
- [DismissGesture](../plasma/layer.blood) consumes an outside press and validates the matching release. Its branch list can keep the opener interactive. A focus departure can close a panel without pulling focus back. Dismissal must revalidate the exact layer against the top peer. A live root alone does not prove a panel is still current.

## Behavior

| Event | Expected transition and test |
| --- | --- |
| Open | Resolve the offer before registering a peer. Reject absent or disabled openers, invalid owners, unavailable geometry, empty action sets and duplicate panel IDs without sending a focus command. |
| Mount | Use the window root, the stable trigger and a caller-supplied destination key. The hit rectangle must name the actual panel inside the Portal. Set the trigger's expanded state and focus the first eligible child or the requested live child. |
| Move or resize | Recompute on geometry changes. Keep the lifetime, focus and action IDs. Expose reduced offers so the caller can reflow or decline. No frame timer. |
| Escape, Close or trigger toggle | Check the request lifetime and top peer. Dismiss once, restore the surviving opener or the next valid target, and reject delayed input from a previous opening. |
| Outside press or focus departure | Route the trigger as an allowed branch. Respect outside policy, distinguish clicks from drags and preserve the destination of an intentional focus departure. Keep normal Tab traversal. |
| Trigger loss | Retire the panel even when suspended. Recover focus only if that panel owned it. A covered peer must never move focus away from the current dialog. |
| Teardown | Retire the peer, cancel outside gestures and drop pending actions. Reopening the same IDs must allocate a new lifetime. |

## Controller checks

**Measured on 2026-12-27.** Blood 0.0.24 passed check and all 151 gallery tests. Plasma, the ordinary gallery, the accessible gallery and the Linux bridge each had zero lint findings.

- [Five controller tests](../examples/gallery/popup_tests.blood) cover invalid hosts, unavailable placement, absent and disabled triggers, disabled children, initial focus, repeated openings, matching keys from another owner and late Move and Close messages. A second peer can decline outside clicks and Escape. An explicit focus departure leaves the new focus intact.
- A suspended popup retires behind a dialog without affecting either the active focus or its peer. On trigger removal, the current popup returns focus to a surviving target only when the last committed focus belonged to its panel.
- The final guard checks also reject a new open request issued while the popup was already visible, even if delivered after Close. A repeat of the same Escape is consumed on the restored trigger. A fresh Escape still reaches its parent.
- The host fixture exercises real scene coordinates for inside presses, branch clicks, outside release, invalidated drags, blur and repeated Escape across three palettes and both densities. The standalone RTL stack uses an actual stepped anchor. It verifies that the panel is mirrored once, its contents inherit RTL and duplicate or missing destinations emit no controls.
- The [placement tests](../examples/gallery/placement_tests.blood) now use this controller for all four corners, window resize, Tab and return. The previous local open flag is gone.

The [controller](../plasma/popup.blood) is independent of the app's content. The host owns trigger validity, placement refresh and the timing of removal. A missing offer suppresses drawing. Call unmount in the update path before removing a trigger or rejecting an offer permanently. A draw may be an input probe and cannot retire a registration. A normal Portal still requires the window root. The popup positioning path can also use an explicitly keyed local stack, where it inherits that stack's clip.

## Private gallery

**Measured on 2026-12-27.** The [native test](../scripts/native/theme/placement.py) exercised XTest input and the optional AT-SPI bridge on private Xvfb at 96 dpi and 1×. Both dark Regular and light Compact passed at 820 × 486 and 480 × 470. The [30 captures](screenshots/README.md#popup) include the previous local placement build and the new controller. All 16 after images postdate the new accessible executable.

The initial popup focused Move. Three four-arrow cycles moved the anchor, flipped the surface and returned to the original bounds. Three Escape and Return pairs closed and reopened it. An outside click over Appearance closed only the popup. AT-SPI showed the expanded bit clearing, the child leaving the tree and focus returning to Anchor. Clicking the trigger separately toggled it closed. Focus survived resize with the anchor at the lower right. Tab reached Close, Escape restored Anchor, and the action became unreachable. Switching sides and direction kept the controls usable. Back retired an open popup and returned to Placement.

**Measured with [private Orca speech output](../scripts/native/theme/placement.py).** The launch used Speech Dispatcher with a private eSpeak NG sink. Return opened the popup and announced Move. Tab announced Close. Escape announced Anchor. Space, Tab and Return gave the same focus sequence. The final Escape announced Placement. All seven expected focused names occurred once each in the captured utterances and matched AT-SPI focus. This tests focus speech. No assertion was made about speaking each change to the position label.

## Native costs

**Measured.** The [matched samples](popup-native.csv) use the previous and current accessible releases under private Xvfb. Each path starts with one three-second idle interval, then repeats its sequence three times. These are spot checks. All twelve intervals had zero idle presentations. Each active key produced one successful presentation and there were no failures. The counter observes native allocation requests across the process, including the renderer and accessibility bus.

| Popup open, before → after | Dark Regular | Light Compact |
| --- | ---: | ---: |
| First idle interval, CPU % of one core | 0.00616 → 0.00528 | 0.00692 → 0.00536 |
| First idle interval, native requests | 0 → 0 | 0 → 0 |
| Second idle interval, CPU % of one core | 0.01408 → 0.01156 | 0.01852 → 0.01563 |
| Second idle interval, native requests | 288 → 288 | 291 → 291 |
| RSS after Escape and Return, KiB | 238,148 → 238,444 | 238,292 → 238,516 |
| Movement, process CPU ms/key | 9.949 → 8.916 | 9.617 → 8.911 |
| Movement, CPU in presentation ms/key | 8.725 → 8.021 | 8.464 → 8.012 |
| Movement, requests over 12 keys | 5,115 → 5,115 | 5,115 → 5,115 |
| Escape and Return, process CPU ms/key | 10.052 → 9.205 | 10.471 → 9.259 |
| Escape and Return, CPU in presentation ms/key | 8.197 → 7.824 | 8.424 → 7.867 |
| Escape and Return, requests over 6 keys | 9,010 → 9,010 | 9,010 → 9,010 |

**Measured.** The preliminary baseline run stopped on 220 native requests for 12,368 bytes in the later idle interval despite zero redraws. The longer popup probe now records both request count and bytes. An idle presentation or failed presentation still fails the check. The earlier probes retain their zero-request assertion.

**Inferred.** The late idle requests occurred before integration as well. Their exact native source is unproven. CPU inside presentation is part of the process time. It cannot establish GPU or hardware display latency. The short capture window and changes in host load make the timings unsuitable for a general performance claim.

## Release probes

**Measured.** Headless release probes use the 820 × 486 gallery with 20 warm-up cycles per theme. The [four-key movement test](../scripts/native/placement.blood) ran the old build, new build, new build and old build, with five batches of 1,000 cycles per theme in each run. The [reopening test](../scripts/native/popup.blood) ran five batches of 1,000 cycles per theme on the candidate. Each Escape restored the trigger. Each Return obtained a fresh layer, focused Move and finished with no pending frame. The [50,000 measured cycles](popup-cycles.csv) recorded zero Blood heap allocations and zero bytes. Native accessibility clients, GPU execution and presentation are outside these measurements.

| Median elapsed µs per cycle | Previous placement example | Popup |
| --- | ---: | ---: |
| Four moves, dark Regular | 392.994 | 258.805 |
| Four moves, light Compact | 394.608 | 323.772 |
| Close and reopen, dark Regular | Unmeasured | 158.178 |
| Close and reopen, light Compact | Unmeasured | 197.145 |

**Measured.** [Ten alternating launch pairs](popup-startup.csv) after a discarded warm-up pair reached the first observed successful presentation in a median of 499.576 ms before and 502.380 ms after. The plain gallery changed from 1,743,312 to 1,751,504 bytes (+8,192). The accessible gallery changed from 1,767,952 to 1,784,336 bytes (+16,384).

**Measured variation.** The [earlier movement run](popup-initial-movement.csv), before the final delayed-open and held-Escape guards, measured 246.634 → 254.888 µs per four moves in dark and 250.525 → 253.020 µs in light. The previous build was identical in both comparisons. Its own medians varied substantially. The new controller rechecks placement, identity and stack state instead of consulting a single open flag. The change in sign between the earlier and later timing results prevents attributing a speedup or a stable slowdown to that extra work. The zero-allocation result held in both comparisons.

## Compatibility

**Measured on Blood 0.0.24.** The [offline package check](../scripts/test-package) resolved committed revision `4e9fd11a471af02175bb52bb55af2bf39d815fab`, checked and built the matching gallery, and observed zero presentations while idle, six while running and zero after stopping. That Git package predates Popup.

The [isolated compatibility test](../scripts/test-overlay) used the current Plasma source with the consumer's locked Blood packages and four window overrides. All 67 tests passed. Its Linux desktop build and private offline Xvfb demo passed. No consumer checkout, published source, pin or package lock changed. LinX was not built here.

## Reproduce

Save the baseline plain, accessible and placement executables before rebuilding. Both revisions must contain the Placement example. Use the matching keyboard probe with each revision because the panel path changed. On the candidate, run the following under the shared lock. The native theme checks write the review captures.

```sh
flock --close "$HOME/.cache/blood-heavy.lock" ./run.sh --test
for probe in plain accessible placement popup; do
  flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/build "$probe"
done
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --popup
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --popup-speech
flock --close "$HOME/.cache/blood-heavy.lock" build/native/placement
flock --close "$HOME/.cache/blood-heavy.lock" build/native/popup
flock --close "$HOME/.cache/blood-heavy.lock" scripts/test-package HEAD --native
flock --close "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```

Pass the old accessible executable after `--popup` to capture the original placement example. Use the same path after `--layer-startup` to alternate launches. The earlier gallery has no outside-click dismissal for the placement card, so only the new gallery runs that case.
