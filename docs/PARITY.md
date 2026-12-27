# Plasma parity and roadmap

**Definition of done · Plasma 0.2.0 on Blood 0.0.24 · 2026-12-26**

**Measured inventory, assessed against source.** 5 HAVE / 37 PARTIAL / 111 MISSING of 153 distinct capabilities. These counts measure scope. Work per capability varies. Existing usable behavior is recorded even where an entire reference family is incomplete.

**Measured change.** Intake was 0 HAVE / 42 PARTIAL / 111 MISSING. [Focus Trap](focus.md) brought the inventory to 1 HAVE / 41 PARTIAL / 111 MISSING. [Focus management](management.md) brought it to 2 HAVE / 40 PARTIAL / 111 MISSING. [Keyboard navigation](keyboard.md) moved from PARTIAL to HAVE. The [accessibility semantics pass](semantics.md) moved the count from 3 HAVE / 39 PARTIAL / 111 MISSING to 4 HAVE / 38 PARTIAL / 111 MISSING. Native screen-reader delivery remains a separate requirement. The [Git consumer check](consumer.md#verified-git-dependency) moved Packaging to HAVE, bringing the total to 5 HAVE / 37 PARTIAL / 111 MISSING.

See [current work, milestones and holds](PROGRESS.md). This audit owns each capability and its status. Link the tests, captures and measurements before promoting a row. Run `./scripts/check-parity --update` to refresh both inventories, then `./scripts/check-parity` to verify them. Recheck changed upstream catalogs as a separate revision so scope changes stay visible.

## Scope and evidence

The unit is a public component family, utility or independently testable framework contract. Each row counts once across references. Subparts and variants sit in their parent row. Counts come from the catalog entries below, with status based on the reviewed local code. These are documentation snapshots. A package version identifies the reference release and does not freeze an independently deployed documentation site.

- **G** covers 80 [GPUI Kit component entries](https://gpui-kit.com/component/) at [1.1.0](https://docs.rs/gpui-kit/1.1.0/gpui_kit/). **B** also covers 47 [GPUI Base entries](https://gpui-kit.com/base/), excluding Getting Started. The linked Focus Trap guide identifies itself as 1.0.0. Compare [Focus Trap](https://gpui-kit.com/component/focus-trap/) and [Switch](https://gpui-kit.com/component/switch/) for behavior and variants. GPUI Kit's documentation uses [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Names are normalized and the assessments are Plasma's.
- **S** covers the 66 entries under All Components in [shadcn/ui](https://ui.shadcn.com/docs/components), plus its scroll-fade and shimmer utilities. The reference [CLI release is 4.24.1 and registry release is 0.3.1](https://github.com/shadcn-ui/ui/releases). Copied components lack a single shared runtime version. The [Sonner route](https://ui.shadcn.com/docs/components/sonner) now resolves to Toast. **A** covers all 21 separately listed AI Elements including the shared Message row. External registry submissions, themes, blocks and integration tutorials are excluded.
- **R** covers the 30 [Radix primitives](https://www.radix-ui.com/primitives/docs/components) and five documented utilities, plus the unstable Dismissable Layer exported by [radix-ui 1.10.0](https://raw.githubusercontent.com/radix-ui/primitives/main/packages/react/radix-ui/package.json) in the [umbrella entry point](https://raw.githubusercontent.com/radix-ui/primitives/main/packages/react/radix-ui/src/index.ts). The password and one-time password fields also use unstable exports. This excludes Radix Themes and internal packages.
- **F** adds 20 cross-cutting requirements. Normalize spacing and casing, OTP Input and One-Time Password Field to Input OTP, Scrollable to Scroll Area, Notification to Toast, and Direction Provider to Direction. The GPUI Menu family includes contextual and dropdown triggers. The separate trigger rows track their explicit reference entries. The chart types are variants. Badge and Sidebar require public APIs beyond the existing status dot and gallery navigation.

### Scoring rule

**HAVE** requires public reusable API, documented variants and states, keyboard and pointer contracts where applicable, scene accessibility semantics and focus tests, gallery exercise in light and dark, contrast and density coverage, native evidence and idle and allocation measurements for rendering paths. A source-only check or one application working cannot earn HAVE. The host screen-reader bridge has a separate release gate. Scene semantics do not certify real assistive technology. **PARTIAL** means some relevant reusable behavior exists with the named gap. **MISSING** means Plasma exposes no usable implementation. Blood internals and private gallery drawings alone do not count.

Inspect [keyboard navigation](../plasma/keyboard.blood), [scope management](../plasma/scopes.blood), [focus](../plasma/focus.blood), [controls](../plasma/controls.blood), [forms](../plasma/forms.blood), [selection](../plasma/selection.blood), [activity](../plasma/activity.blood), [gallery](../examples/gallery/), [API](api.md), [native measurements](native.md), [accessibility experiment](filtering.md) and [idle audit](idle.md). No current application, including Input Overlay, sets the order. Its [compatibility map](consumer.md) tracks regressions independently.

## Ordered roadmap

Work top to bottom within each phase, moving dependencies ahead of their consumers. Each numbered milestone closes when every row under it is HAVE. A held item stays open while independent work continues. Haiwire determines the desktop hierarchy, charcoal surfaces and cyan focus. Jawjack is the secondary reference for lilac accents. LinX, Joe’s BEACN Link console, informs the spacing of repeated controls, understated section labels, alignment of values and thin separators. Its reference is the local LinX console capture and the GPUI implementation in `beacn-link-linux/app-gpui/src/ui.rs`. Reference libraries set the interaction and coverage bar. Approval of a package revision belongs to Joe and is independent of local feature work.

### 1. Focus, theme and host contracts

Focus Trap bounds keyboard traversal. Focus management handles entry, return and recovery. Shared keyboard navigation lets menus, toolbars and tabs reuse one policy for directional movement and Tab order. Shared accessibility rules let those controls expose roles, states and relationships consistently. Verify the host bridge separately before relying on desktop speech.

#### 1.1 Focus and keyboard

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Focus Trap | G | HAVE | [Inline, modal and nested return paths](focus.md) cover both directions, disabled and single targets, dismissal, access tree isolation, captures, allocations and idle cost. |
| Focus management | F | HAVE | [Managed scopes and recovery](management.md) cover nested teardown, stale tokens, changed targets, enabled successors, empty lists, native focus, both themes, idle and allocation checks. |
| Keyboard navigation | F | HAVE | [Roving focus, shortcuts and mnemonics](keyboard.md) cover remembered Tab entry, both axes, RTL, wrap and clamp, disabled items, manual and automatic activation, access tree state, native captures, idle and allocation checks. |

#### 1.2 Accessible controls and screen readers

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Accessibility semantics | F | HAVE | [Scene and external checks](semantics.md) cover field feedback, mixed and disabled states, role and name audits, priority and deduplication, light and dark captures, both densities, idle and allocation measurements. Blood uses field-name and switch fallbacks. |
| Accessibility bridge | F | PARTIAL | The [private Linux client](semantics.md#external-client) read mixed state, corrected field names and prioritized notifications. [Assistive clicks](semantics.md#assistive-activation) work on the staged host. Verify text access, native speech, lifecycle and event-driven updates before enabling a production bridge. |

#### 1.3 Themes and density

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Theme | G | PARTIAL | Palette provides dark, light and contrast. Add scoped overrides, system changes and persisted preferences. |
| Theme tokens | F | PARTIAL | Colors are named. Centralize spacing, radii, elevations, type scale and interaction states. |
| Density | F | PARTIAL | Two modes affect many controls. Normalize heights, hit targets, wrapping and spacing throughout. |

#### 1.4 Languages, text and motion

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Direction | S R | MISSING | Propagate direction through layouts, arrows and popup alignment. |
| Localization | F | MISSING | Provide localizable labels, plural rules and formatted dates and numbers. |
| Text and font metrics | F | PARTIAL | The type helper uses Blood fonts. Prove fallback, scaling, grapheme boundaries and multiline truncation. |
| Motion | B | MISSING | Define transition timing, cancellation and reduced-motion behavior. |

#### 1.5 Responsive layout and performance

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Layout and resizing | F | PARTIAL | Switches wrap and charts can follow width. Expose adaptive containers, breakpoints and scale-safe sizing. |
| Invalidation and scheduling | F | PARTIAL | The gallery sleeps when idle. Expose reusable deadline and dirty-state policies across windows. |
| Testing and profiling | F | PARTIAL | Scene tests and native probes exist. Require reusable contract checks, budgets and cross-host comparisons. |

#### 1.6 Versioned package

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Packaging | F | HAVE | [Verified 0.2.0 Git revision](consumer.md#verified-git-dependency), offline lock, clean build and native gallery run. Linux still uses temporary SDK staging. |

### 2. Layers, placement and feedback

Build the root and layer stack before anchoring popovers. Menus and pickers need reliable placement and dismissal. Dialogs and transient notices need independent lifetimes.

#### 2.1 Layer ownership and dismissal

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Root View | G | MISSING | Host theme, focus, layer and notification services per window. |
| Slot | R | MISSING | Compose child properties, events and refs without replacing control identity. |
| Portal | R | MISSING | Render detached content with logical ownership and correct accessibility order. |
| Dismissable Layer | R | PARTIAL | A modal barrier blocks background input. Add reusable top-layer arbitration, outside gestures and cancellation. |
| Overlay and dialog stack | F | PARTIAL | The gallery can replace a modal with its detail view. Add a shared stack, priority, restoration and teardown. |

#### 2.2 Anchored popups

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Placement and collision | F | MISSING | Anchor, offset, flip, shift and clamp within the usable viewport. |
| Popup | B | MISSING | Expose an anchored open/close primitive with focus handoff. |
| Popover | G B S R | MISSING | Provide interactive anchored content, modal and nonmodal behavior. |

#### 2.3 Dialogs and confirmations

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Dialog | G B S R | PARTIAL | The focus panel hosts content and a title. Add formal title and description linkage, sizing, scroll policy and controlled dismissal. |
| Alert Dialog | G B S R | PARTIAL | Cancel-first confirmation has keyboard tests. Add explicit alert semantics, naming and busy states. |

#### 2.4 Hover surfaces and side panels

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Tooltip | G B S R | MISSING | Support keyboard and hover triggers, timing, dismissal and descriptive association. |
| Hover Card | G B S R | MISSING | Keep content open along safe pointer paths and offer keyboard access. |
| Sheet | G B S | MISSING | Provide edge placement, focus containment and dismissal. |
| Drawer | S | MISSING | Support gestures, snap points and alternate keyboard actions. |

#### 2.5 Notifications

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Toast queue | F | MISSING | Bound queue size, coalesce duplicates and pause expiry on focus or hover. |
| Toast | G B S R | MISSING | Expose notifications with actions, live priority and accessible dismissal. |

### 3. Visual and interaction building blocks

Finish action, selection and content primitives so later composites share disabled, busy, focus and contrast behavior.

#### 3.1 Actions and toggles

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Button | G B S | PARTIAL | Five action kinds and disabled behavior exist. Add icon-only naming, loading, sizing and focus variants. |
| Button Group | S | MISSING | Compose joined actions with consistent borders and keyboard movement. |
| Toggle | G B S R | MISSING | Provide a controlled pressed button with a stable accessible name, keyboard activation and disabled state. Test [Mute](PROGRESS.md#linx-handoff). |
| Toggle Group | B S R | PARTIAL | Segments cover one required choice. Add multi-select, optional clearing, orientation and roving focus. |

#### 3.2 Binary and exclusive choices

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Switch | G B S R | PARTIAL | Tested switch rows include disabled and checked states. Add standalone sizes and label placement. |
| Checkbox | G B S R | PARTIAL | [Checked, mixed and disabled states](semantics.md#scene-contracts) use Blood’s switch convention. Native checkbox roles and action delivery remain unverified on the ordinary host. |
| Radio | G B | MISSING | Expose an individually labelled radio with disabled and checked states. |
| Radio Group | B S R | PARTIAL | Exclusive segments announce selection as buttons. Add radio roles, group naming and a single tab stop. |

#### 3.3 Icons and images

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Icon | G | MISSING | Promote glyphs from private gallery artwork into a sized, color-aware public API. |
| Accessible Icon | R | MISSING | Make decorative versus named graphics explicit. |
| Visually Hidden | R | MISSING | Supply screen-reader text without drawing or changing layout. |
| Image | G | MISSING | Support intrinsic sizing, fit, loading, failure, alternative text and bounded caching. |
| Avatar | G B S R | MISSING | Handle images, fallback initials, groups and accessible labels. |

#### 3.4 Labels, type and links

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Badge | G S | MISSING | Support counts, overflow and accessible status. |
| Tag | G | MISSING | Provide styled, selectable and removable labels. |
| Kbd | G S | MISSING | Format platform-specific key chords with readable equivalents. |
| Typography | S | PARTIAL | type_style exists. Add semantic heading, body and code scales with wrapping. |
| Link | B | MISSING | Expose named links, keyboard opening and safe application callbacks. |

#### 3.5 Content layout

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Separator | S R | PARTIAL | rule draws horizontally. Add vertical and meaningful versus decorative variants. |
| Aspect Ratio | S R | MISSING | Constrain children while respecting parent sizes. |
| Card | S | PARTIAL | card_style supplies a background. Add composable title, body and actions. |
| Group Box | G | MISSING | Associate a labelled boundary with related controls. |
| Description List | G | MISSING | Pair terms and values in responsive layouts. |
| Item | S | MISSING | Standardize media, text, trailing actions and selection. |
| Empty | G S | MISSING | Compose an empty-state title, guidance and optional action. |

#### 3.6 Feedback and loading

Test whether the same bar drawing code can serve a [read-only LinX level indicator](PROGRESS.md#linx-handoff). A level describes a current measurement. Completing Progress alone cannot verify the meter.

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Alert | G S | PARTIAL | Inline notice provides tones. Add announcement policy, action and dismissal. |
| Progress | G B S R | MISSING | Represent current, maximum and indeterminate states. |
| Spinner | G S | MISSING | Announce busy status and respect reduced motion. |
| Skeleton | G S | MISSING | Provide loading shapes without duplicate accessibility stops. |
| Shimmer | G S | MISSING | Provide bounded animation with a static fallback. |

### 4. Editing and forms

Make field behavior reliable with native input and validation before adding more editors.

#### 4.1 Labeled inputs

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Field | S | PARTIAL | [Field feedback](api.md#accessible-fields-and-checks) joins the accessible name. Add disabled, required and native description relationships and preserve caller-supplied editor IDs. |
| Label | G S R | PARTIAL | field repeats a visible name. Expose standalone label-to-control activation and association. |
| Input | G B S | PARTIAL | Single-line editing works. Add read-only, disabled, clear, validation and size contracts. |
| Input Group | G S | MISSING | Support attached text, icons and actions in one field surface. |
| Textarea | G B S | MISSING | Provide multiline editing, resize and auto-grow limits. |

#### 4.2 Specialized inputs and forms

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Number Input | G B | MISSING | Handle steps, limits, invalid drafts and localized entry. |
| Input OTP | G B S R | MISSING | Provide segmented entry, paste, deletion, focus and masking. |
| Password Toggle Field | R | MISSING | Support masking and announced visibility changes without leaking values. |
| Form | G R | PARTIAL | Field and action helpers exist. Add validation orchestration, submission, reset and error focus. |

#### 4.3 Editing, IME and clipboard

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Text Selection | B | PARTIAL | The searchable editor retains selection. Expose selectable content and cross-run navigation. |
| History | B | PARTIAL | Search uses Blood undo. Add general command grouping, redo and bounded history. |
| IME | F | PARTIAL | Fields delegate to Blood. Verify composition, candidate placement, commit and cancellation on native hosts. |
| Clipboard integration | F | PARTIAL | Blood editors handle edits. Verify copy, paste, cut, permissions and platform fallbacks. |
| Clipboard | G | MISSING | Provide a copy control with success and error feedback. |

#### 4.4 Value pickers

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Slider | G B S R | MISSING | Support controlled horizontal and vertical values, ranges, bounds, steps, click, captured drag, wheel, focused arrows, Home/End and disabled behavior. Verify accessible name, range and formatted value. [First vertical trial and LinX handoff](PROGRESS.md#linx-handoff). |
| Rating | G | MISSING | Provide clearable rating, read-only mode and keyboard movement. |
| Color Picker | G B | MISSING | Offer channel entry, swatches, contrast and alpha handling. |

### 5. Collections and navigation

Build scrolling, virtualization and keyboard collections before toolbar and menu families. Haiwire navigation, Jawjack controls and LinX console patterns guide priority among independent items.

#### 5.1 Scrolling and virtual lists

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Scroll Area | G S R | MISSING | Expose scrolling beyond the gallery’s raw Blood viewport. |
| Scrollbar | B | MISSING | Provide thumb sizing, tracks and keyboard control. |
| Scroll Fade | S | MISSING | Indicate overflow without hiding focus. |
| Virtualization | F | PARTIAL | Picker windows are bounded manually. Add keyed ranges, overscan, variable heights and focus retention. |
| Virtual List | G B | MISSING | Build a general virtual list with reveal, selection and accessible counts. |
| List | G | MISSING | Generalize keyed rows, keyboard selection and empty states. |

#### 5.2 Collection interactions

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Drag and drop | F | MISSING | Expose typed drag data, hit targets, cancellation, external files and keyboard alternatives. |
| Collapsible | G B S R | MISSING | Provide controlled disclosure with expanded state. |
| Accordion | G B S R | MISSING | Compose single and multiple disclosure sections with focus navigation. |
| Tabs | G B S R | MISSING | Support linked tab panels, orientation and automatic or manual activation. |
| Toolbar | G R | MISSING | Group actions with roving focus, labels and overflow. |

#### 5.3 Menus

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Menu | G | MISSING | Provide shared menu items, nested navigation, checks and typeahead. |
| Dropdown Menu | S R | MISSING | Bind a menu to a trigger, handle placement and return focus. |
| Dropdown Button | G | MISSING | Support a split primary action and a menu trigger. |
| Context Menu | S R | MISSING | Open from a pointer anchor or keyboard with submenus. |
| Menubar | S R | MISSING | Move between top-level menus and retain keyboard ownership. |

#### 5.4 Navigation and wayfinding

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Navigation Menu | S R | MISSING | Compose links, nested panels and current-item semantics. |
| Nav Stack | B | MISSING | Handle push, pop, back and view restoration. |
| Sidebar | G S | MISSING | Extract a reusable collapsible navigation shell with sections and active states. |
| Breadcrumb | S | MISSING | Expose a path, current item and overflow. |
| Pagination | G B S | MISSING | Provide range, disabled boundaries and keyboard navigation. |
| Stepper | G | MISSING | Track steps, completion, error and optional navigation. |

### 6. Composite workflows and desktop layout

Combine tested layers and collections for select, combobox, command palette and date entry. Build data views before docking and workspace shells.

#### 6.1 Search and selection

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Select | G B S R | PARTIAL | Inline select and picker support full names. Add anchored placement, grouped disabled options and typeahead. |
| Native Select | S | MISSING | Offer a platform-backed or explicitly documented equivalent select. |
| Combobox | G B S | PARTIAL | Searchable selection works. Add editable semantics, popup linkage, multi-select and asynchronous results. Verify stable selection IDs and focus return in the [application picker](PROGRESS.md#linx-handoff). |
| Command | G S | MISSING | Build a searchable action list with groups, shortcuts, empty state and focus return. |

#### 6.2 Date entry and settings

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Calendar | G B S | MISSING | Implement a localized day grid, range selection and keyboard movement. |
| Date Picker | G B S | MISSING | Combine date input and calendar with validation, ranges and popup behavior. |
| Time Field | G B | MISSING | Provide localized time segments, increments and validation. |
| Questionnaire | G S | MISSING | Compose questions, validation, progression and review. |
| Settings | G | PARTIAL | Individual setting rows exist. Add sections, search, dependencies and reset. |

#### 6.3 Tables and trees

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Table | G B S | MISSING | Expose headers, cells, alignment and accessible traversal. |
| Data Table | G S | MISSING | Add sorting, filtering, resizing, selection and virtual rows. |
| Tree | G B | MISSING | Provide hierarchy, expansion, navigation and selection. |

#### 6.4 Desktop workspaces

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Resizable | G B S | MISSING | Support split panes, size constraints, handles and keyboard resizing. |
| Dock | G B | MISSING | Compose tabbed panes, splits, drag targets and persistent layouts. |
| Grid Layout | G B | MISSING | Place, move and size dashboard widgets. |
| Status Bar | G | MISSING | Expose compact leading and trailing regions with accessible updates. |
| Title Bar | G | MISSING | Provide window controls, draggable areas and native fallback. |
| Platform integration | F | PARTIAL | One Linux host is proven. Package native menus, window lifecycle, scale changes and platform services. |

### 7. Content, media and communication

Use the common drawing, text and scrolling models for charts, editors and conversation surfaces.

#### 7.1 Charts and galleries

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Chart | G S | PARTIAL | Activity bars exist. Add axes, line, area, pie, candlestick, interaction and accessible summaries. |
| Plot | G B | PARTIAL | Fixed activity rendering only. Expose composable scales, marks and hit testing. |
| Carousel | G S | MISSING | Support slide navigation, announcements and controllable autoplay. |

#### 7.2 Editors and code

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Editor | G B | MISSING | Support code navigation, selection, gutter, folding and highlighting. |
| Code Block | S | MISSING | Expose highlighted code, language, copy and scrolling. |
| Diff | G | MISSING | Render unified and split changes with navigation. |
| Text View | G B | MISSING | Provide selectable rich text, Markdown and HTML rendering. |

#### 7.3 Messages and media

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Attachment | G S | MISSING | Expose file previews, progress, removal and open actions. |
| Message | G S A | MISSING | Compose roles, content, attachments and actions. |
| Bubble | G S | MISSING | Provide aligned conversation surfaces and reactions. |
| Marker | G S | MISSING | Mark conversation boundaries and unread state. |
| Message Scroller | G S | MISSING | Support history loading, tail following and preserved reading position. |
| Speech | G | MISSING | Provide speech state, permissions and cancellation. |
| Trace | S | MISSING | Present structured events, detail and duration. |

### 8. Specialized compositions

Build domain-specific compositions only after their reusable dependencies work. Examples demonstrate APIs and never substitute for them.

#### 8.1 Conversation workflows

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Chain of Thought | A | MISSING | Present application-provided step summaries and disclosure states. |
| Chat | A | MISSING | Compose a transcript and input with streaming updates. |
| Checkpoint | A | MISSING | Represent saved states with restore actions. |
| Confirmation | A | PARTIAL | Generic confirmation exists. Add pending, approved, denied and resolved tool states. |
| Context | A | MISSING | Display context usage with a readable breakdown. |

#### 8.2 Context and prompts

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| File Tree | A | MISSING | Present path hierarchy, expansion and selection. |
| Inline Citation | A | MISSING | Associate inline references with source previews. |
| Model Selector | A | MISSING | Group selectable providers and models with search. |
| Plan | A | MISSING | Present ordered tasks and changing status. |
| Prompt Input | A | MISSING | Compose multiline input, attachments, submit and stop. |

#### 8.3 Agent activity and sources

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Queue | A | MISSING | Show pending work and reorder or cancel it. |
| Reasoning | A | MISSING | Display supplied rationale with expandable detail and duration. |
| Sources | A | MISSING | Present grouped references and link actions. |
| Stack Trace | A | MISSING | Navigate errors and linked frames. |
| Subagent | A | MISSING | Show task status, progress and results. |

#### 8.4 Tasks, tools and results

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Suggestion | A | MISSING | Offer keyboard-selectable suggested actions. |
| Task | A | MISSING | Represent progress, details, failure and retry. |
| Terminal | A | MISSING | Provide bounded output, selection and accessible updates. |
| Test Results | A | MISSING | Summarize suites, failures and individual tests. |
| Tool | A | MISSING | Represent tool lifecycle and expandable input and output. |
