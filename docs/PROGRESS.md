# Plasma UI progress

[Full audit](PARITY.md) · [Milestone map](#milestone-map) · [LinX handoff](#linx-handoff) · [Activity](#activity) · [What counts as done](PARITY.md#scoring-rule)

<!-- summary -->

**Measured on 2026-12-26** · **2 of 36 milestones complete** · **5 of 153 capabilities verified** · 37 partial · 111 missing

**In progress** · [1.2 Accessible controls and screen readers](PARITY.md#12-accessible-controls-and-screen-readers) · 2 of 6 checks complete for Accessibility bridge

**Up next** · Theme → Theme tokens → Density → Direction

<!-- /summary -->

## Now · Accessibility bridge

**Goal** · A Linux screen reader can discover Plasma, understand and operate its controls and follow changes while the desktop remains idle between events. Keep the stock host gated until the normal path is verified.

- [x] Establish the [stock capability and private AT-SPI baseline](semantics.md#external-client). An external client read mixed state and field correction and received one assertive and two polite announcements.
- [x] Route an assistive action through the real input loop. The [external action trial](semantics.md#assistive-activation) verified a single activation and inert disabled, stale and background targets before XTest started.
- [ ] Expose text, selection and caret changes. Check Unicode offsets, edits, focus transitions and removal from the external client.
- [ ] Replace periodic GLib polling with event-driven wakeups. Measure idle wakeups, CPU, memory, allocations and presentations with the bus connected and absent.
- [ ] Check window lifecycle, traversal order, roles, geometry, reparenting and cleanup across reconnects. Prove an isolated screen reader speaks focus, state changes and validation without repeats.
- [ ] Verify a supported native host path and its fallback. Record reproducible checks, release cost, gallery evidence, consumer compatibility and remaining host limitations.

**What this unlocks** · Screen-reader users can operate controls across applications. Theme, theme tokens and density follow this capability. The [scene semantics evidence](semantics.md) remains available independently of host support.

## On hold

No holds are active. A clean consumer verified the [Plasma 0.2.0 Git dependency](consumer.md#verified-git-dependency). The overlay keeps its [existing snapshot](consumer.md#next-pin-for-input-overlay) until a separate migration.

## LinX handoff

**Waiting for a controlled vertical Slider.** LinX is the BEACN Link console. Its GUI port is waiting for a local API it can exercise. These checks follow LinX’s integration priorities. The [framework milestones](#milestone-map) keep their order and only the [audit](PARITY.md#scoring-rule) counts toward parity.

- [ ] **Slider** · [4.4 Value pickers](PARITY.md#44-value-pickers). Accept the current value, bounds and step from the caller and emit proposed changes. Test minimum at the bottom, maximum at the top, track clicks, captured drag outside the track, release, cancellation, wheel, focused arrows and Home/End. Disabled input must emit nothing. Verify the accessible name, range and formatted value. LinX owns the −60 to 0 dB scale, 1 dB steps and silent stop.
- [ ] **Notify the LinX lead when Slider is usable locally.** Send the tested API example, exact local source identifier, test results and known limits to the LinX conversion thread. Link the evidence here. A local trial can precede a release.
- [ ] **Mute** · [3.1 Actions and toggles](PARITY.md#31-actions-and-toggles). Test a controlled Toggle with a stable accessible name, pressed and released states, keyboard activation and disabled behavior. LinX applies the mute change.
- [ ] **Level indicator** · [3.6 Feedback and loading](PARITY.md#36-feedback-and-loading). Exercise a read-only bar in both orientations with palette thresholds and optional peak and hold markers. Use normalized samples for eight stereo pairs. Verify no internal timer, redraws while static or per-frame announcements. LinX owns sampling, smoothing, hold timing and redraw decisions. The indicator can share drawing code with Progress while keeping its own level semantics.
- [ ] **Application picker** · [6.1 Search and selection](PARITY.md#61-search-and-selection). Keep selections by stable ID across filtering and reordering. Test keyboard search, multiple selections, dismissal and focus return. A [focus-trapped dialog](PARITY.md#23-dialogs-and-confirmations) can host the first trial. The final picker uses an [anchored popup](PARITY.md#22-anchored-popups). LinX owns application discovery, routing and device behavior.

**Measured in the local Blood 0.0.24 source.** `pkg/ui/kit/slider.blood` draws a horizontal track. `pkg/ui/view.blood` provides `View.on_drag` and `View.describe_range`. The vertical control and its input and accessibility tests are still outstanding in Plasma.

## Activity

Newest first. Each entry records the work verified at that point. Completing or reopening an audit row changes the verified count.

| Date | What changed | Evidence |
| --- | --- | --- |
| 2026-12-26 | Completed versioned packaging. The resolved 0.2.0 library passed the external gallery check and private native run. | [Clean checkout and Git consumer](consumer.md#verified-git-dependency) |
| 2026-12-26 | Verified one assistive activation before starting XTest. The counter and dialog remained correct after invalid requests. | [AT-SPI action trial](semantics.md#assistive-activation) |
| 2026-12-26 | Verified the private Linux client could read mixed state, correction and prioritized announcements. The ordinary host remains gated. | [External client](semantics.md#external-client) |
| 2026-12-26 | Completed Accessibility semantics. All six checks passed, bringing verified coverage from three to four capabilities. | [Gallery, contrast, tests, performance and consumer check](semantics.md) |
| 2026-12-26 | Verified control roles across themes and densities. Removed the status dot, notice stripe and dividers from the accessibility tree. | [Role checks](../examples/gallery/semantics_tests.blood) |
| 2026-12-26 | Verified status and validation priorities, duplicate suppression, re-arming and failed delivery. | [Live announcements](../examples/gallery/announcement_tests.blood) |
| 2026-12-26 | Verified mixed, checked, unchecked and disabled states with keyboard, pointer and accessibility actions. | [Checkbox checks](../examples/gallery/checkbox_tests.blood) |
| 2026-12-26 | Verified focused fields, note replacement, removal and separate UTF-8 values. | [Field checks](../examples/gallery/field_tests.blood) |
| 2026-12-26 | Mapped the LinX console to existing milestones and defined when to hand off the first local Slider trial. | [Consumer requirements and SDK baseline](#linx-handoff) |
| 2026-12-26 | Established the accessibility baseline. The stock Linux host still disables screen-reader delivery. | [Scene tests and host probe](api.md#accessibility-baseline) |
| 2026-12-26 | Verified the overlay against the same locked Blood release in an isolated copy. | [Consumer check](consumer.md#local-020-compatibility-check) |
| 2026-12-26 | Migrated the workspace to Blood 0.0.24 and verified the native gallery in both themes. | [Linux build and captures](consumer.md#current-blood-0024-workspace) |
| 2026-12-26 | Completed keyboard navigation. Focus, recovery and keyboard traversal now work together. | [Keyboard demo and measurements](keyboard.md) |
| 2026-12-26 | Completed focus management, including recovery after a target disappears. | [Focus recovery](management.md) |
| 2026-12-26 | Completed Focus Trap with inline and nested modal traversal. | [Focus tests and captures](focus.md) |

## Milestone map

Each link opens the exact acceptance criteria in the audit. Verified counts include only **HAVE** rows. **Partial** means some behavior works. **Missing** means there is no reusable Plasma implementation yet. Counts describe coverage. Capabilities vary in effort, so these ratios cannot predict delivery dates.

<!-- map -->

| Phase | Milestones done | Verified | Partial | Missing |
|---|---:|---:|---:|---:|
| [1. Focus, theme and host contracts](PARITY.md#1-focus-theme-and-host-contracts) | 2/6 | 5/16 | 8 | 3 |
| [2. Layers, placement and feedback](PARITY.md#2-layers-placement-and-feedback) | 0/5 | 0/16 | 4 | 12 |
| [3. Visual and interaction building blocks](PARITY.md#3-visual-and-interaction-building-blocks) | 0/6 | 0/30 | 9 | 21 |
| [4. Editing and forms](PARITY.md#4-editing-and-forms) | 0/4 | 0/17 | 8 | 9 |
| [5. Collections and navigation](PARITY.md#5-collections-and-navigation) | 0/4 | 0/22 | 1 | 21 |
| [6. Composite workflows and desktop layout](PARITY.md#6-composite-workflows-and-desktop-layout) | 0/4 | 0/18 | 4 | 14 |
| [7. Content, media and communication](PARITY.md#7-content-media-and-communication) | 0/3 | 0/14 | 2 | 12 |
| [8. Specialized compositions](PARITY.md#8-specialized-compositions) | 0/4 | 0/20 | 1 | 19 |

| Milestone | Status | Verified | Next capability |
|---|---|---:|---|
| [1.1 Focus and keyboard](PARITY.md#11-focus-and-keyboard) | Complete | 3/3 | — |
| [1.2 Accessible controls and screen readers](PARITY.md#12-accessible-controls-and-screen-readers) | **In progress** | 1/2 | Accessibility bridge |
| [1.3 Themes and density](PARITY.md#13-themes-and-density) | Planned | 0/3 | Theme |
| [1.4 Languages, text and motion](PARITY.md#14-languages-text-and-motion) | Planned | 0/4 | Direction |
| [1.5 Responsive layout and performance](PARITY.md#15-responsive-layout-and-performance) | Planned | 0/3 | Layout and resizing |
| [1.6 Versioned package](PARITY.md#16-versioned-package) | Complete | 1/1 | — |
| [2.1 Layer ownership and dismissal](PARITY.md#21-layer-ownership-and-dismissal) | Planned | 0/5 | Root View |
| [2.2 Anchored popups](PARITY.md#22-anchored-popups) | Planned | 0/3 | Placement and collision |
| [2.3 Dialogs and confirmations](PARITY.md#23-dialogs-and-confirmations) | Planned | 0/2 | Dialog |
| [2.4 Hover surfaces and side panels](PARITY.md#24-hover-surfaces-and-side-panels) | Planned | 0/4 | Tooltip |
| [2.5 Notifications](PARITY.md#25-notifications) | Planned | 0/2 | Toast queue |
| [3.1 Actions and toggles](PARITY.md#31-actions-and-toggles) | Planned | 0/4 | Button |
| [3.2 Binary and exclusive choices](PARITY.md#32-binary-and-exclusive-choices) | Planned | 0/4 | Switch |
| [3.3 Icons and images](PARITY.md#33-icons-and-images) | Planned | 0/5 | Icon |
| [3.4 Labels, type and links](PARITY.md#34-labels-type-and-links) | Planned | 0/5 | Badge |
| [3.5 Content layout](PARITY.md#35-content-layout) | Planned | 0/7 | Separator |
| [3.6 Feedback and loading](PARITY.md#36-feedback-and-loading) | Planned | 0/5 | Alert |
| [4.1 Labeled inputs](PARITY.md#41-labeled-inputs) | Planned | 0/5 | Field |
| [4.2 Specialized inputs and forms](PARITY.md#42-specialized-inputs-and-forms) | Planned | 0/4 | Number Input |
| [4.3 Editing, IME and clipboard](PARITY.md#43-editing-ime-and-clipboard) | Planned | 0/5 | Text Selection |
| [4.4 Value pickers](PARITY.md#44-value-pickers) | Planned | 0/3 | Slider |
| [5.1 Scrolling and virtual lists](PARITY.md#51-scrolling-and-virtual-lists) | Planned | 0/6 | Scroll Area |
| [5.2 Collection interactions](PARITY.md#52-collection-interactions) | Planned | 0/5 | Drag and drop |
| [5.3 Menus](PARITY.md#53-menus) | Planned | 0/5 | Menu |
| [5.4 Navigation and wayfinding](PARITY.md#54-navigation-and-wayfinding) | Planned | 0/6 | Navigation Menu |
| [6.1 Search and selection](PARITY.md#61-search-and-selection) | Planned | 0/4 | Select |
| [6.2 Date entry and settings](PARITY.md#62-date-entry-and-settings) | Planned | 0/5 | Calendar |
| [6.3 Tables and trees](PARITY.md#63-tables-and-trees) | Planned | 0/3 | Table |
| [6.4 Desktop workspaces](PARITY.md#64-desktop-workspaces) | Planned | 0/6 | Resizable |
| [7.1 Charts and galleries](PARITY.md#71-charts-and-galleries) | Planned | 0/3 | Chart |
| [7.2 Editors and code](PARITY.md#72-editors-and-code) | Planned | 0/4 | Editor |
| [7.3 Messages and media](PARITY.md#73-messages-and-media) | Planned | 0/7 | Attachment |
| [8.1 Conversation workflows](PARITY.md#81-conversation-workflows) | Planned | 0/5 | Chain of Thought |
| [8.2 Context and prompts](PARITY.md#82-context-and-prompts) | Planned | 0/5 | File Tree |
| [8.3 Agent activity and sources](PARITY.md#83-agent-activity-and-sources) | Planned | 0/5 | Queue |
| [8.4 Tasks, tools and results](PARITY.md#84-tasks-tools-and-results) | Planned | 0/5 | Suggestion |

<!-- /map -->

## Keeping this current

Run `./scripts/check-parity` from the repository root for a quick readout. It checks the dashboard against the audit without building Blood.

1. Set the **Now** heading to the active capability from [the audit](PARITY.md). List the checks in execution order. Link the evidence on each completed check. Put a blocked capability under **On hold** with the reason and what would unblock it. If everything is complete or blocked, use `## Now · None`.
2. After each verified step, tick the check, add a dated activity entry with a proof link and name the next action. Record a regression by reopening its check and correcting the audit row. Keep the prior evidence in the history.
3. Update the audit row when its status changes. Run `./scripts/check-parity --update` and then `./scripts/check-parity`. The two generated sections and the audit headline come from the same rows. When a capability closes, replace its checklist with the next one and retain the completed work in Activity.
