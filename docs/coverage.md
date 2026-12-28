# What Plasma covers

Use this page to decide which controls to take from Plasma, which to take from Blood and which to build. The [parity audit](PARITY.md) is the source for every Plasma status. Counts were taken on 2026-12-27.

| Plasma source | HAVE | PARTIAL | MISSING | Total |
| --- | --- | --- | --- | --- |
| `main` | 26 | 29 | 98 | 153 |
| Earlier revision `83417068f153` | 5 | 37 | 111 | 153 |

- **HAVE** means a public API with documentation, focus and accessibility tests, light and dark captures and native evidence.
- **PARTIAL** means something usable exists with a gap named in the audit. Most everyday controls are here.
- **MISSING** means Plasma has no public API for it. Blood may.

The 153 rows include chat and AI elements, editors and framework contracts, so the ratio understates coverage for a settings window and overstates it for a data-heavy app.

## Usable now

| Need | Plasma API | Status |
| --- | --- | --- |
| Buttons | `button`, `button_with`, `actions` | PARTIAL |
| Switches and settings rows | `setting`, `setting_row`, `switch_row` | PARTIAL |
| Checkboxes, including mixed | `checkbox`, `checkbox_with` | PARTIAL |
| Exclusive choices | `choice`, `segments` | PARTIAL |
| Page tabs (`main` only) | `tabs` | PARTIAL |
| Labeled text input with help or error | `field` | PARTIAL |
| Select and searchable select | `select`, `search_select`, `picker` | PARTIAL |
| Inline notice | `notice` | PARTIAL |
| [Confirmation and Retry](api.md#alert-dialog) (`main` only) | `AlertDialog`, `AlertState` | HAVE |
| Activity chart | `activity` | PARTIAL |
| Focus trap, scopes and return | `focus_trap`, `FocusTrap`, `FocusScopes` | HAVE |
| Arrow-key groups and shortcuts | `KeyGroup`, `RovingFocus`, `shortcuts` | HAVE |

`main` also has popover, popup, dialog, layers, portals, placement, toggle, theme tokens, density, direction, localization and motion as HAVE. Slider and drag and drop are PARTIAL. None of these are in the earlier revision. For a simple synchronous decision, the older `confirmation` helper remains available.

## Where to get the rest

This sorts the MISSING rows by whether Blood 0.0.24 or 0.0.25 offers a counterpart. It compares names and source. It does not claim that the Blood version meets Plasma's bar for keyboard, accessibility or themes.

| Source | Earlier revision | `main` |
| --- | --- | --- |
| `ui.kit` has a counterpart | 17 | 14 |
| `ui.View` has a building block | 7 | 6 |
| No counterpart identified, so compose or build it | 87 | 78 |
| **MISSING** | **111** | **98** |

**From `ui.kit`:** accordion, avatar, badge, drawer, empty state, keyboard hint, menu, popover, progress, radio, skeleton, slider, spinner, tabs, toast, toast queue and tooltip. `main` has its own popover, slider and tabs.

**From `ui.View`:** springs for motion, `image`, `icon`, `scroll`, virtual `list`, and `editor` for both multiline text and full editing. You supply the styling. `main` has its own motion API. Icon support on Linux was not checked.

**Compose or build yourself:**

- **Both revisions, desktop apps:** table, data table, tree, resizable panes, dock, sidebar, toolbar, menubar, context menu, command palette, status bar, title bar, breadcrumb, pagination and stepper.
- **Both revisions, input:** number input, one-time code, password reveal, date picker, calendar, time field, color picker and rating.
- **Both revisions, content:** link, tag, hover card, sheet, collapsible, code block, diff and text view.
- **Both revisions, chat and AI:** messages, prompt input, reasoning, tool calls, sources, tasks and the rest of roadmap phase 8 except confirmation.
- **Earlier revision only:** toggle, popup, placement, portal, root view, slot, direction, localization and drag and drop.

Some of these are short compositions. A context menu can start from `ui.kit.menu_with`, and a collapsible from one accordion section.

## For a fair comparison

- Record the Plasma commit from `package.lock` with your results, so someone else can reproduce them.
- Compare controls that exist on both sides: button, switch, checkbox, segments, field, select and dialog or focus trap. The [starter app](getting-started.md#create-the-app) already puts three of them side by side.
- Count Plasma's focus management and arrow-key navigation separately. They are shared behavior rather than visual controls.
- Both sides use Blood's `ui` renderer, so the native setup is the same for each.
