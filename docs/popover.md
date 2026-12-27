# Popover

## Contract

A Popover gives a [Popup](popup.md) a name, a Close button and interactive content. A trigger emits a request. The application owns the data, accepts or declines the request and supplies a fresh [placement](placement.md). The root owns one lifetime. The panel renders in the window stack after its trigger. No timers or layout polling are required.

| Situation | Nonmodal | Modal |
| --- | --- | --- |
| Open from a live trigger | Enter, Space or click. Expand the button and focus the requested enabled action, falling back to Close. | The same entry contract applies. A viewport barrier isolates background input and reading order. |
| Name and explanation | The visible heading names the dialog. Optional explanatory text is a separate child. The Linux bridge links it as a description. | The same semantics apply inside the barrier. |
| Tab and Shift+Tab | Use native order. On actual focus departure, dismiss and retain the destination. | Wrap through the enabled controls. |
| Close, Escape or outside click | Restore the live trigger or its surviving neighbor. The trigger also toggles the panel. | Return to the opener. The outside hit cannot activate a background control. |
| Resize or owner change | Recompute the offer in window coordinates. Retire a lost trigger even under a covering modal. | Keep the same owner on resize. On removal, retire the scope and any descendants together. |

Hosts pass the current enabled focus order at open and close. An unavailable trigger, invalid placement or stale request must leave focus untouched. A missing offer during drawing cannot mutate state. Retire the owner in the update path before its geometry becomes unusable.

## Controller checks

**Measured on 2026-12-27.** Blood 0.0.24 passed check, all 156 gallery tests and four lint targets. [Five new tests](../examples/gallery/popover_tests.blood) cover both modes. The controller rejects disabled and missing triggers, stale opens, mismatched modes, empty titles and missing offers. Closing an old layer cannot dismiss a later one. A disabled initial target falls back to Close. An empty body remains dismissible. Removing a modal retires its descendant and restores focus once. Removing a covered nonmodal peer leaves the current owner untouched.

The gallery exercises the same title, explanatory label and action IDs in three palettes and both densities. The tests follow the header at 480, 676 and 820 logical points. They check the gap, matched end edges, visible focus, disabled activation and repeated open and close. Shift+Tab initially skipped Back where the panel covered the control at narrow width. Moving Back below the preview restored the expected destination. Forward Tab reaches the filter field. Both directions wrap within the modal barrier.

The fifth test uses a right-to-left root and a title-only Popover in both modes. It verifies physical placement, inherited body direction, the absence of an explanatory label and the exact UTF-8 name “Schließen” on Close. Blood 0.0.24's diagnostic `say_text` in `pkg/ui/a11y.blood` substitutes a question mark for each non-ASCII byte. The test reads the committed accessibility name bytes directly. It does not claim spoken German was tested. Existing [contrast checks](../examples/gallery/state_tests.blood) cover text, muted copy, focus on control and selected surfaces and primary button colors.

## Private gallery

**Measured on 2026-12-27.** The [private Xvfb test](../scripts/native/theme/popover.py) exercised pointer and keyboard input in dark Regular and light Compact on Blood 0.0.24. The window began at 820 × 486 and resized to 480 × 470 at 96 dpi and 1×. The [24 verified PNGs](screenshots/README.md#popover) include baseline navigation and the previously available shortcut modal, then the same views and the new control states after the change.

AT-SPI exposed one dialog named “Visible columns” with a DescribedBy relation to “Choose details for recent files.” Both controls were reachable as toggle buttons. Sizes changed to pressed on Space. In nonmodal mode the trigger reported expanded and Tab left for Filter components. Shift+Tab returned through Close to Back. In modal mode the underlying controls left the tree and Tab wrapped in each direction. Focus stayed on Close after the window narrowed. A click over the sidebar dismissed the panel without navigating. Clicks on Close and the nonmodal opener restored focus. The locked opener stayed disabled and did not open on click.

**Measured with private Orca.** All 12 expected focused names appeared once each at their respective keyboard steps and matched AT-SPI focus. On both Return into the nonmodal and Space into the modal, Speech Dispatcher received “Visible columns”, “dialog Choose details for recent files.” and the focused “Dates” toggle in order. The initial test incorrectly expected the role to be a separate utterance. The corrected assertion checks the complete role and explanation together, plus title order. Speech went to a private sink.

## Native costs

**Measured on private Xvfb.** [Raw process samples](popover-native.csv) include three seconds idle per path followed by three repeats of an input sequence. The common paths were the existing shortcut modal sequence and the Popup Escape and Return sequence. The new panels each ran Escape and Return. Dark used Regular density and light used Compact. There were zero idle presentations in all 12 intervals, one successful presentation per active key and no failures. Idle windows had one to three wakes. CPU is summed process time, including the native renderer and optional accessibility bridge.

| Scene | Idle CPU, % of one core | Idle native requests | Active CPU, ms/key | Of which presentation, ms/key | RSS, KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Shortcut dialog, dark, before → after | 0.02794 → 0.02081 | 0 → 0 | 14.90 → 14.12 | 8.51 → 8.16 | 238,492 → 238,148 |
| Shortcut dialog, light, before → after | 0.02035 → 0.02635 | 0 → 0 | 13.84 → 14.64 | 8.15 → 9.36 | 238,204 → 238,492 |
| Existing Popup, dark, before → after | 0.00552 → 0.00543 | 0 → 0 | 10.35 → 9.91 | 8.48 → 8.25 | 238,608 → 238,264 |
| Existing Popup, light, before → after | 0.00557 → 0.00664 | 0 → 0 | 9.75 → 11.16 | 8.05 → 9.23 | 238,324 → 238,612 |
| Nonmodal Popover, dark | 0.01526 | 295 | 10.53 | 8.06 | 238,592 |
| Nonmodal Popover, light | 0.01606 | 292 | 12.00 | 9.32 | 238,928 |
| Modal Popover, dark | 0.01372 | 388 | 19.90 | 8.09 | 238,224 |
| Modal Popover, light | 0.00928 | 19 | 18.33 | 9.04 | 238,560 |

**Measured.** Across six active keys, native requests numbered 9,009 in both builds on the original Popup. The new nonmodal and modal examples had 17,201 and 93,033 requests respectively in each theme. The existing shortcut path added 1,032 requests over 15 keys in both themes. The four new open-panel idle intervals had 19–388 native requests each with no presentations. These process-wide counters do not attribute requests to a particular caller.

**Inferred.** The viewport barrier removes the background from the accessibility tree and restores it on close. This makes the cost of republishing nodes a candidate for profiling, especially given the larger gap in native requests than in the headless results. The light Popup's higher presentation CPU accounts for about 1.18 ms of the observed 1.41 ms/key increase. The dark sample moved in the other direction. These are single short intervals. This test cannot establish physical GPU cost, input latency or a sustained regression.

## Release probes

**Measured.** The [headless results](popover-cycles.csv) use 820 × 486 scenes. Each probe warmed up for 20 cycles before five batches of 1,000 cycles per condition. The [existing Popup](../scripts/native/popup.blood) ran in old, new, new, old order. The [Popover probe](../scripts/native/popover.blood) checked two operations in each mode and theme. Escape and Return restored the trigger and created a fresh lifetime. Two Space presses toggled Dates and restored the original state without replacing that lifetime. Each operation checked focus and that no frame was pending. All 40,000 comparison cycles and 40,000 new Popover cycles recorded zero Blood heap allocations and zero Blood heap bytes. Timing excludes the window host, renderer and native bridge.

| Median elapsed µs per two-key cycle | Dark Regular | Light Compact |
| --- | ---: | ---: |
| Existing Popup reopen, before → after | 119.967 → 118.320 | 122.178 → 120.709 |
| Nonmodal Popover reopen | 178.724 | 176.391 |
| Nonmodal Popover change and revert | 195.605 | 193.781 |
| Modal Popover reopen | 170.709 | 163.835 |
| Modal Popover change and revert | 174.617 | 115.261 |

**Measured.** Plain release size went from 1,751,504 to 1,784,272 bytes (+32,768). The optional accessible release went from 1,784,336 to 1,800,720 bytes (+16,384). These sizes include the new gallery example.

## Launch comparison

**Measured.** The accessible gallery launched into the default Appearance page with the private window and the existing counter. The clock ran from process launch through the first observed successful presentation. Both series alternated old and new order, discarded a warm-up pair and recorded ten measured pairs. The [repeat](popover-startup-repeat.csv) reversed the initial order from the [first series](popover-startup.csv) and also sampled the Linux process CPU clock immediately after observing presentation.

| Measurement | Median before → after, ms | Candidate higher, pairs of 10 | Median paired change, ms |
| --- | ---: | ---: | ---: |
| First elapsed time | 561.923 → 638.501 | 8 | +38.368 |
| Repeat elapsed time | 1093.374 → 1062.091 | 5 | -181.296 |
| Repeat process CPU | 651.786 → 633.568 | 4 | -16.739 |

**Measured.** The repeat ranged from 540.824 to 6,708.650 ms before and 540.747 to 3,405.957 ms after. A host load reading partway through the repeat showed a one-minute load average of 40.76. **Inferred.** The first series raises a launch regression concern. The direction reversed in the more variable repeat and the CPU sample did not reproduce the increase. The measurements leave startup impact unresolved. Repeat on a quieter machine before making a performance claim.

## Compatibility

**Measured on Blood 0.0.24.** The [offline package check](../scripts/test-package) resolved committed revision `4e9fd11a471af02175bb52bb55af2bf39d815fab`, checked and built the matching gallery, and observed zero presentations while idle, six while running and zero after stopping. That Git package predates Popover.

The [isolated compatibility test](../scripts/test-overlay) used the current Plasma source with the consumer's locked Blood packages and four window overrides. All 67 tests passed. Its Linux desktop build and private offline Xvfb demo passed. No consumer checkout, published source, pin or package lock changed. LinX was not built here.

## Reproduce

Save the baseline plain, accessible and popup executables before rebuilding. Both revisions must contain the Popup example. On the candidate, run the following under the shared lock. The native theme checks write the review captures.

```sh
flock --close "$HOME/.cache/blood-heavy.lock" ./run.sh --test
for probe in plain accessible popup popover; do
  flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/build "$probe"
done
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --popover
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --popover-speech
flock --close "$HOME/.cache/blood-heavy.lock" build/native/popover
flock --close "$HOME/.cache/blood-heavy.lock" build/native/popup
flock --close "$HOME/.cache/blood-heavy.lock" scripts/test-package HEAD --native
flock --close "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```

Pass the baseline accessible executable after `--popover` to capture the older navigation and run its common paths. Use that same path after `--layer-startup` to alternate launches and `--popover-startup` for the reversed initial order with process CPU. Both comparisons discard the warm-up pair.
