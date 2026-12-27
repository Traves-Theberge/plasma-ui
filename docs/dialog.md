# Dialog

## Contract

Dialog builds on the [window stack](stack.md), the [focus trap](focus.md) and a persistent [portal origin](portal.md). Keep the current application data in the host. The root owns the modal lifetime. One visible title names the dialog. An optional explanatory label stays distinct from the name. The Close button is always available, including when every body action is disabled.

- **Sizing.** Center the panel within the viewport, cap its preferred width and height, and let short content fit naturally. Keep the title, optional short description and localized Close button above the scrolling body. The body receives the remaining height. Use a bounded size even when the requested size is invalid.
- **Keyboard.** Enter at a live initial action or Close. Tab and Shift+Tab wrap within the dialog and skip disabled controls. Reach actions below the fold, restore the opener or a surviving neighbor, and keep the active action visible on resize. Allow wheel scrolling without snapping back to focus on every frame.
- **Dismissal.** Click outside or press Escape to request dismissal. Application policy can veto either. A drag is not a click. An explicit Close remains available. Validate the current layer before accepting an action. Retiring an ancestor retires its descendants once.
- **Accessibility.** The modal barrier hides the parent from input and the access tree. Expose the dialog role, heading and separate description. Return the correct focused identity on each transition. Test the short and long examples with the optional Linux bridge and private Orca.

## Controller checks

**Measured on Blood 0.0.24.** The [gallery tests](../examples/gallery/dialog_tests.blood) run the short and long panels across all three palettes and both densities. They check wrapping forward and backward past clipped content, a stable Close target, page scrolling, resize, disabled and missing targets, a covered owner, the application veto, return to Workspace and no further frame request. A separate controller test exercises custom initial focus, fallback to Close, rejected implicit requests, explicit close, late events after reopen and removal of an ancestor.

**Source finding.** Blood 0.0.24 builds the Tab list from displayed hit targets in `pkg/ui/routing/projection.blood` and `pkg/ui/routing/routes.blood`. Native Tab alone can wrap before reaching a fully clipped action. [Dialog](../plasma/dialog.blood) uses the declared body order and the current unscrolled layout to reveal a target before requesting focus. It follows the bounds calculation used by the SDK's iOS focus reveal. No patch to the SDK or extra polling is involved.

The host supplies the enabled order, including Close. A missing node, a disabled entry or a node in another panel is skipped. The host decides whether Page Up and Page Down belong to a child editor or the dialog. Use the [API guide](api.md#dialog) for the handoff.

**Measured on the final revision.** The gallery suite passed 159 tests. The additional empty-body fixture uses an invalid preferred size in a 302 × 204 scene, rejects a nameless dialog and verifies a localized Close button without an explanatory label. The SDK check and lints for the library, both galleries and the Linux adapter passed.

## Private gallery

**Measured in a private Xvfb display** at 96 dpi and 1×, with a private session bus and the optional Linux adapter. [The driver](../scripts/native/theme/dialog.py) exercises the real gallery in Dark Regular and Light Compact at 820 × 486 and 480 × 470. The [capture index](screenshots/README.md#dialog) compares the previous gallery with the revised one.

- Navigation accepts an outside click and returns to its group. Workspace vetoes that click. Pin group opens a third level with Cancel focused. Escape restores Pin group.
- Tab reaches Back to groups below the fold. Reverse traversal from Close reaches the same button. The driver shrinks and restores the window while that action has focus. Page Down, Page Up and wheel input scroll the body. Clicking Back to groups restores Workspace, then Escape restores Open shortcuts.
- AT-SPI reports one active dialog with a distinct DescribedBy target. The relationship survives scrolling to the last button. The underlying opener is absent during the modal interaction.
- A private Orca run captured the utterances sent to Speech Dispatcher. It announced Keyboard shortcuts, Navigation and Workspace with their descriptions before Close. Shift+Tab announced Back to groups. Return announced Workspace in the parent, and Escape announced Open shortcuts. The run checked all nine focus transitions and used a private speech sink.

The [outside-dismissal regression](../scripts/native/theme/layer.py) also passed in both themes. It checks a press interrupted by window blur, traversal from Close to Pin group and back, and dismissal of only the active layer.

These checks cover the optional Linux bridge on X11. They do not establish behavior on other screen readers, a physical desktop or other platform adapters.

## Native costs

**Measured with the accessible gallery.** The [process counters](dialog-native.csv) cover one three-second idle window and one active sequence per revision, theme and path. Each sample used the same private 820 × 486 setup. All eight idle samples had zero presentations. All 108 active keys produced one successful presentation each. The open-modal sequence repeated Tab, Return, Escape, Escape and Return three times. Workspace repeated Tab, Tab, Shift+Tab and Shift+Tab three times. The latter now visits a previously offscreen action, so it performs additional work.

| Before → after | Idle CPU, % of one core | Idle wakes | Active CPU, ms/key | Inside present, ms/key | RSS after input, KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Open modal, dark | 0.01999 → 0.01665 | 1 → 1 | 14.06 → 13.67 | 9.21 → 9.43 | 238,220 → 238,204 |
| Open modal, light | 0.01846 → 0.01911 | 1 → 1 | 14.23 → 13.73 | 9.27 → 9.41 | 236,192 → 238,040 |
| Workspace, dark | 0.00611 → 0.01538 | 1 → 3 | 9.87 → 11.06 | 9.13 → 9.82 | 238,480 → 238,484 |
| Workspace, light | 0.00651 → 0.01615 | 1 → 3 | 11.26 → 10.95 | 10.22 → 9.68 | 236,444 → 238,324 |

**Measured.** The [native interposer](../scripts/native/idle/count.c) saw zero allocation requests during the open-modal idle samples. While Workspace was idle, it saw zero requests before and 188 requests for 10,576 bytes in dark and 338 for 18,976 bytes in light after the change. The active open-modal path added 3,753 process-wide allocation requests across 15 keys in each theme. Workspace rose from 2,222 to 9,641 in dark and 2,277 to 9,491 in light over 12 keys. Those counts include host and bridge activity. They measure requests, not retained bytes.

**Inferred.** Scrolling changes which accessible nodes are visible. Republishing them is a possible source of extra work. The native measurement cannot attribute allocations to callers. Present CPU accounts for about 0.69 ms of the 1.19 ms increase per Workspace key in dark. The change went the other way in light. Short samples on Xvfb cannot establish a sustained regression, hardware GPU time or physical input latency.

**Measured separately without the optional bridge.** The [plain gallery](dialog-plain.csv) used the regular density in both themes on a private Xvfb display, without a desktop or accessibility bus. Each of the four three-second intervals had one poll wake, zero presentations, zero failed presentations and zero native allocation requests. CPU ranged from 0.00957% to 0.02577% of a core. The [plain test](../scripts/native/idle/check.py) also checked the focus outline of the last Workspace action. These conditions differ from the reader test, including density in light mode and which action held focus. This comparison alone cannot identify the owner of the native allocations.

## Release probes

**Measured using Blood 0.0.24.** The baseline is the local Popover gallery immediately before this change. The plain release grew from 1,784,272 to 1,800,656 bytes (+16,384). The optional accessible release grew from 1,800,720 to 1,821,200 bytes (+20,480). These sizes include the expanded gallery.

The [headless release samples](dialog-cycles.csv) use 820 × 486 scenes. Both probes warmed up for 20 cycles, measured 1,000 cycles per batch and checked the final focused identity and lack of pending frames. The [stack probe](../scripts/native/stack.blood) ran five batches per theme in each of four passes in old, new, new, old order. Its 12 keys open the peer, groups, Navigation and pin confirmation, change the pinned state and unwind the stack. The [new scrolling probe](../scripts/native/dialog.blood) ran five batches per theme, using Shift+Tab and Tab to reveal Back to groups and return to Close. The old three-row example had no such action.

| Median elapsed µs per cycle | Dark Regular | Light Compact |
| --- | ---: | ---: |
| Previous stack | 523.685 | 533.480 |
| Current stack | 530.247 | 554.546 |
| Current two-key scroll round trip | 135.474 | 140.993 |

**Measured.** All 40,000 stack cycles and 10,000 scroll cycles recorded zero Blood heap allocations and zero Blood heap bytes. The common stack cycle cost rose by 1.25% in dark and 3.95% in light. **Inferred.** The new scroll containers, description labels and routing add work even in a short dialog. These comparisons do not isolate their individual costs. They exclude the native renderer, bridge and display server.

**Measured in the [startup comparison](dialog-startup.csv).** Each accessible release opened on Appearance. The driver alternated order across ten measured pairs after discarding a warm-up pair. Process launch to first observed successful presentation had medians of 501.477 ms before and 493.319 ms after. CPU sampled immediately after that presentation had medians of 485.223 and 470.830 ms. Within pairs the median changes were −1.984 ms elapsed and −1.363 ms CPU. Four pairs had higher elapsed time and five had higher CPU. This launch path does not open a dialog. It does not support a speedup claim.

## Compatibility

**Measured.** The [offline package test](../scripts/test-package) resolved Plasma 0.2.0 from local Git revision `4e9fd11a471af02175bb52bb55af2bf39d815fab`. Its matching gallery checked and built. In the private demo it presented zero frames while idle, six while running and zero after stopping. This revision predates Dialog.

The [working-tree overlay check](../scripts/test-overlay) staged the local Plasma sources with the consumer's locked Blood 0.0.24 packages and four Linux host overrides. All 67 application tests passed. The desktop binary built and the private offline demo passed. That establishes compatibility with the consumer's existing calls. It does not exercise a consumer migration to Dialog. The original checkout, binaries and pin stayed untouched. No LinX build or hardware test was part of this pass.

## Reproduce

Save the baseline accessible, plain and stack releases before changing the gallery. Use an absolute path in `BASE` pointing to that directory. Run each command under the shared lock. The native driver writes the captures into the repository. Use a private directory for the independent plain focus checks.

```sh
flock --close "$HOME/.cache/blood-heavy.lock" ./run.sh --test
for probe in plain accessible stack dialog; do
  flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/build "$probe"
done
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --dialog "$BASE/accessible"
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --dialog
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --dialog-speech
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --popover-startup "$BASE/accessible"
for probe in "$BASE/stack" build/native/stack build/native/stack "$BASE/stack" build/native/dialog; do
  flock --close "$HOME/.cache/blood-heavy.lock" "$probe"
done
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/idle/run --no-bus --gallery build/native/plain --seconds 3 --focus build/dialog/plain-focus
flock --close "$HOME/.cache/blood-heavy.lock" scripts/test-package HEAD --native
flock --close "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```
