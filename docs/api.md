# Plasma 0.2.0 API

This guide targets [Plasma 0.2.0 on Blood 0.0.24](consumer.md#verified-git-dependency). Input Overlay uses an [earlier local snapshot](consumer.md#next-pin-for-input-overlay) of 0.2.0. Check the file hashes before relying on this workspace's newer APIs. Its last Git pin was 0.1.0. The library lives in [controls.blood](../plasma/controls.blood), [selection.blood](../plasma/selection.blood), [forms.blood](../plasma/forms.blood), [focus.blood](../plasma/focus.blood), [scopes.blood](../plasma/scopes.blood), [keyboard.blood](../plasma/keyboard.blood), [announcements.blood](../plasma/announcements.blood) and [activity.blood](../plasma/activity.blood). It has no entry point, declares `caps: []` and exports no native callbacks.

## Theme and size

Start with `plasma.Palette {}`, `plasma.Palette.light()` or `plasma.Palette.contrast()`. The last is a high-contrast dark theme. Set `p.density = .Compact` for shorter controls, or use the default `.Regular`. Set fields on a palette before drawing and pass it by borrow. For an independent copy, use `p.clone()`. Colors are opaque `u32` values in `0xRRGGBB` form.

| Fields | Purpose |
| --- | --- |
| `background`, `surface`, `control`, `hover` | Window, panel, interactive surface and hover fill |
| `border`, `outline` | Dividers and control outlines |
| `focus` | Focus and pressed outlines on neutral controls, independent of accent |
| `text`, `muted` | Primary and secondary labels |
| `accent`, `active_thumb` | Selected fill and its foreground |
| `track`, `thumb` | Off switch rail and knob |
| `success`, `warning`, `error` | Semantic foregrounds |
| `danger_fill`, `danger_text`, `warning_text` | Action colors. Warning buttons use `warning` as their fill. |

`p.tone(tone)` accepts `plasma.Tone.Info`, `.Success`, `.Warning` or `.Error`. Info uses the accent. `plasma.ink(color)` returns a Blood `ui.Color`. Keep foregrounds legible when overriding the palette. The gallery tests use `ui.tokens.contrast_ratio` to check selected color pairs across the three built-in themes and five gallery accents. They do not certify custom themes or a particular screen reader.

Switches and checkboxes use an inset outline on the full keyboard target. The same `pressed_border` appears during a press. Keep `focus` legible on all surrounding surfaces, including hovered rows. The gallery uses a contrasting inner border on colored swatches.

## Accessibility baseline

**Historical baseline before the [semantics pass](semantics.md), measured on 2026-12-26.** On Blood 0.0.24 at `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`, a fresh `./run.sh --test` passed all 49 gallery tests. The [stock host probe](../scripts/native/check-a11y) returned `CAP_A11Y=0` with D-Bus headers present. The isolated adapter emitted an announcement with signature `sii` on a private session bus. Neither that signal nor Blood’s scene descriptions verify desktop speech.

| Surface | Evidence today | Remaining check |
|---|---|---|
| Text fields | [The field](../plasma/forms.blood) names its input. [Scene tests](../examples/gallery/consumer_tests.blood) find the input and error as separate nodes. | Verify that a focused field identifies its own help or error, including after correction and removal. |
| Choices | [Switches and checkboxes](../plasma/controls.blood) expose binary state. The tests check disabled switches, buttons and selected options. | Verify mixed state independently of checked and disabled states. |
| Dialogs | [Focus tests](../examples/gallery/focus_tests.blood) check the dialog name, heading and isolation of background controls. | Audit role and description relationships across controls. |
| Status messages | [Inline notices](../plasma/forms.blood) display a heading and text. Blood’s `Window.a11y_announce` checks the host capability. | Test announcement priority, duplicate suppression and the unavailable-host path. |

Blood's `pkg/ui/a11y.blood` exposes a parent ID, name, value and flags on each semantic node. It has no dedicated field for an error target or a mixed-state flag. The Linux adapter checks for the literal value `mixed` on an unchecked switch in `pkg/ui/linux/a11y_linux.c`. The [private client](semantics.md#external-client) now verifies that convention on a staged host. The [private AT-SPI experiment](filtering.md#linux-screen-reader-boundary) runs only in a diagnostic build. Keep status and errors visible in the application.

## Accessible fields and checks

`field` keeps a stable input ID. Supply the visible label and the note that applies to that input on this draw. A nonempty note follows the label in the accessible name. The value remains the editor contents. Empty help and errors behave like `.None`. The app chooses the next focus target if it removes a focused field.

```blood
plasma.field(mut v,"name","Source name",s.value,
    if s.value.trim().len == 0 { .Error("Enter a source name.") }
    else { .Help("Use the same name in OBS.") },
    p,{ move text => .Edit(move text) })

let spec = plasma.CheckboxSpec { state: .Mixed, disabled: false }
plasma.checkbox_with(mut v,"all","Select all",spec,p,.CheckAll)
```

`CheckboxSpec.state` accepts `.Unchecked` (default), `.Checked` and `.Mixed`. The indicator uses an empty box, a tick or a horizontal dash. The owner resolves activation. In the [gallery](../examples/gallery/model.blood), both mixed and empty select all enabled files. A second activation clears them. Disabled controls retain state, skip Tab and reject activation. Space, Enter and pointer release can activate an enabled row.

Blood 0.0.24 has no separate checkbox role, mixed flag or described-by link. The checkbox uses a switch with the checked bit or the text `unchecked` or `mixed`. Field notes share the field name’s byte range in Blood’s declaration buffer. Recheck that layout on SDK upgrades. See [scene contracts and limitations](semantics.md#scene-contracts).

## Live announcements

Keep one `plasma.Announcements.new()` per independent live region. Call it after a committed change, outside draw and event probes, with the same text the interface displays. The [gallery loop](../examples/gallery/main.blood) has one visible example at a time.

```blood
// Create once with the window.
let live = plasma.Announcements.new()

// In the host loop under ui.WindowHost, after a non-idle scene update.
let (priority,message) = state.feedback()
let event = live.observe(priority,message)
if !(event is .Silent) {
    let _ = window.a11y_announce_bytes(std.bytes.of_str(message),event is .Polite)
}
```

`.Status` requests polite delivery and `.Validation` requests assertive delivery. The application holds the window grant and posts the event. The window returns true only if the host accepts the post. Repeating the same text and priority is silent. A change of either is eligible once. A failed post is consumed. Pass empty text or call `live.clear()` after correction or removal to allow the same message again. The app must keep feedback visible even if the host cannot announce.

For another host, immediately handle `.Polite`, `.Assertive` or `.Silent`. Call `observe` once per change because it consumes the event. This helper keeps only the last message. A new long string may allocate when retained. The stock Linux host disables accessibility delivery. See the [independent client evidence](semantics.md#external-client).

## Controls and styles

Use the `plasma` namespace. Each call in the table takes `mut v: ui.View<Msg>` before the arguments shown. Use a stable string key unique in the parent scope. Labels, details and values are strings. Dimensions are `f32` logical pixels. Style IDs belong to the current view. The app updates its model when it receives a message and supplies current state on the next draw.

| Call after the view argument | Behavior |
| --- | --- |
| `type_style(size, face, color)` | Text style using a `u8` face and RGB color. |
| `card_style(p)` | Rounded, borderless surface for a Blood row or column. The caller chooses padding. |
| `rule(key, p)` | Thin horizontal divider. |
| `button(key, label, kind, p, move msg)` | Label-width action. `Action` accepts `.Primary`, `.Normal`, `.Quiet`, `.Danger` and `.Warning`. |
| `button_with(key, label, spec, p, move msg)` | `ButtonSpec` takes `kind`, `width` (`ui.Sizing`), `height` and `disabled`. Defaults are Normal, Hug, theme height and enabled. Positive heights have a 24-point minimum. |
| `checkbox(key, label, checked, p, move msg)` | Binary convenience wrapper for `checkbox_with`. |
| `checkbox_with(key, label, spec, p, move msg)` | [Controlled checkbox](#accessible-fields-and-checks) with a mixed state and independent disabled flag. |
| `choice(key, labels, second, p, pick)` | Two labels and a boolean callback. Retained for 0.1 clients. |
| `segments(key, labels, selected, p, pick)` | One zero-based `u64` selection from a slice of labels. Each option has its own focus stop and position. Left and Right pick adjacent options with wraparound. Empty lists render nothing. Out-of-range selections highlight nothing. Labels should fit one row. |
| `setting(key, label, checked, p, move msg)` | Compact 42-point switch row. |
| `setting_row(key, label, detail, checked, height, p, move msg, availability = .Enabled)` | The height is a minimum. Zero follows density. Labels and descriptions wrap alongside the switch. Pass `.Disabled` as the optional `Availability` argument to lock the whole row, including its label and switch. It preserves the checked value and help text, skips focus and suppresses activation. |
| `switch_row(key, label, detail, spec, p, move msg)` | `SwitchSpec` takes `checked`, `disabled` and `height`. Zero height follows density. The switch exposes its detail and state even when disabled. |
| `field_style(p)` | Style for direct use with `v.field`. Use this when an existing editor must keep its own key. Pass the visible label to the editor as its accessible name. |
| `field(key, label, value, note, p, send)` | Named text editor. The editor ID is the field ID followed by `.child("input")`. `FieldNote` is `.None`, `.Help(str)` or `.Error(str)`. The callback takes ownership of a new string. Validation and storing edits belong to the app. |
| `status(key, label, color)` | Passive colored dot and text. |
| `notice(key, title, detail, tone, p)` | Inline heading and optional body. Use [live announcements](#live-announcements) for changes. |
| `actions(key, label, spec, p, move cancel, move confirm)` | Cancel followed by a confirmation button using `ButtonSpec`. The app provides the surrounding review screen, input gating and focus policy. |
| `confirmation(key, spec, p, move cancel, move accept)` | Modal panel and scrim for a viewport stack. `Confirmation` has a title, detail, action label and optional `button` spec. Requires cloneable messages. |
| `select(key, label, items, selected, open, p, send)` | Short inline disclosure with a zero-based `u64` selection. An empty list is disabled. An invalid index displays a prompt. See focus handling below. |
| `search_select(key, label, items, selected, open, search, p, send, edit)` | Filterable device list with bounded rendering. The host stores `plasma.Search` and handles `SelectEvent` plus query edits. |
| `search_select_editor(key, label, items, selected, open, search, editor, p, send, edit)` | The same picker with a persistent `ui.TextField` and a `ui.FieldChange` message. This is the gallery's path for frequent edits. |
| `picker(key, label, current, index, count, p, pick)` | Full display name and zero-based `u64` index/count. Previous and Next wrap. A single item disables both. Missing or stale selections show a message. Long names wrap onto additional lines. |
| `activity(key, label, unit, samples, p, plot_width = 0.0)` | Responsive bar chart of the most recent 40 unsigned 64-bit samples. Text exposes the latest and peak values. An empty list shows “No samples”. |

Message factories such as `pick` run when the view is built. Keep them free of side effects. Activation delivers a prepared message. Always recheck application permissions and device availability before starting a session.

## Focus trap

Use [focus.blood](../plasma/focus.blood) to contain keyboard navigation in a region. The [gallery example](../examples/gallery/focus.blood) has both modes. The application owns the active scope and its return address. Create each one with `plasma.FocusTrap.new()`.

### Modal surface

Render `plasma.focus_trap` last in a viewport-sized stack. Give it a stable key, a visible title, a palette, the dismissal message and a content callback. The dialog exposes a heading, the title in the access tree's value, and an enabled Close button before the supplied content. Close and Escape send the same message. The backdrop blocks clicks without dismissing. Tab and Shift+Tab wrap through enabled descendants using Blood's native tab order. Empty content leaves Close as the only stop.

```blood
// In the message handler, with the viewport stack keyed "shell".
let modal = ui.key("shell").child("shortcuts")
if event is .Open {
    let _ = demo.modal.enter(mut cmds,opener,plasma.focus_close_id(modal))
}
if event is .Close { demo.modal.leave(mut cmds) }

// In the stack, after the workspace.
if demo.modal.active() {
    plasma.focus_trap(mut v,"shortcuts","Keyboard shortcuts",p,.Trap(.Close)) { mut v =>
        groups(mut v,p)
    }
}
```

`enter` records the trigger and queues focus. It returns false for empty IDs or re-entry. `leave` clears the stored address and queues return focus exactly once. Use caller-provided live IDs. Reserve the panel's `header` key for Plasma. Keep the body bounded to the viewport. For nested navigation keep one trap per level, draw only the active surface and route dismissal to that level. The gallery switches between a group list and its details. For changing return targets use [FocusScopes](#focus-management). Arbitrary popup stacking and platform speech remain separate [roadmap](PARITY.md) items.

### Inline region

Call `focus_stop` immediately after each focusable leaf in a contiguous region. Pass its first and last enabled IDs in display order. These can be the same. A missing endpoint disables the bindings. Recompute the endpoints when available controls change. Bind only in the active state and supply a visible way out.

```blood
let first = v.scope_id().child("prev")
let last = v.scope_id().child("done")
plasma.button(mut v,"prev","Previous",.Normal,p,.Trap(.Step(false)))
plasma.focus_stop(mut v,first,last,.Trap(.Done),{ id => .Trap(.Wrap(id)) })
plasma.button(mut v,"done","Done",.Normal,p,.Trap(.Done))
plasma.focus_stop(mut v,first,last,.Trap(.Done),{ id => .Trap(.Wrap(id)) })
```

Enter the group with `demo.inline.enter(mut cmds,opener,first)`. Route `.Wrap(id)` to `cmds.focus(id)` while active. Use `demo.inline.leave(mut cmds)` on Done or Escape. Each binding belongs to its leaf. Pointer targets and the access tree outside the group stay available. Keep the native label and role on each control. Avoid attaching a second binding to a key the leaf already handles.

## Focus management

[FocusScopes](../plasma/scopes.blood) manages keyboard destinations across changing controls and nested surfaces. Use it with a [focus trap](#focus-trap) for modal containment or directly with ordinary controls. Blood owns the actual keyboard focus, focus ring, field editing and native tab order. Plasma keeps explicit scope lifetimes and computes the destination for `ui.Cmds.focus` during a state change. It has no background work.

Create one `plasma.FocusScopes.new(root)` per window, with a stable, distinct root ID. Retain it across renders and resets. Do not reuse a root across independent managers that exchange events. Capture `scopes.current()` when declaring each action and send that `plasma.FocusScope` token in the message. `scope.id()` is the surface key. Reopening a key creates a fresh token. Depth excludes the root.

Supply short ordered slices of `plasma.FocusTarget { id, disabled }` using the same IDs, order and enabled states as the corresponding controls. Use unique IDs in each list. Omit absent controls or leave an empty ID in a stable slot. A hidden target must never be reported as enabled. The manager stores the opener ID and slot without retaining the slices. For a dynamic list use the model order that will render after the event.

```blood
// In draw, bind the token to the rendered action.
let owner = demo.scopes.current()
plasma.button(mut v,"manage","Manage",.Normal,p,.Manage(owner,.Open(i)))

// In the handler, use the event's owner.
let entry = plasma.FocusEntry { key: modal, opener: view_id(i) }
if demo.scopes.enter(mut cmds,owner,entry,root_order(demo),actions_order()) {
    demo.index = i
}
```

- `enter` takes the triggering scope, entry, parent order and child order. Its optional `entry.initial` names a preferred enabled child. Otherwise the first enabled child wins. Missing or disabled openers, empty child sets, duplicate open keys and stale owners leave focus unchanged.
- `leave(mut cmds,owner,parent)` handles an ordinary Close or Escape on the top scope. Pass the freshly computed parent order. Returning to a still-enabled opener takes priority over its original position.
- `unmount(mut cmds,owner,parent)` deliberately closes that scope and every descendant in one operation. Use the parent order outside the outermost removed scope. This queues just one return, with no intermediate focus on disappearing panels.
- `repair(mut cmds,owner,focused,before,after)` handles mutations within a scope. Use the actual pre-change focused ID, for example the owner of a focused Delete binding or a value read from `scene.focused()`. A surviving enabled target, unrelated focus or a suspended scope produces no command. Reordering a live target preserves its identity.

If the opener became disabled, search forward from its current position. If it disappeared, search from its former slot. If there is no successor, search backward. If there are no enabled destinations, clear focus. Include a persistent action such as Restore all in the parent order to keep the empty state reachable. Each operation returns true only when it queues a focus command. Supply the child or parent view in the same update so Blood can resolve it.

The [example](../examples/gallery/management.blood) shows modal return, removing a branch of the scope stack, direct deletion and recovery. [Tests and measurements](management.md) document what is covered. Applications still own rendering, key bindings, data mutations and which surface is on top.

## Keyboard navigation

The [keyboard primitives](../plasma/keyboard.blood) provide one remembered Tab stop for a contiguous group of actionable controls. A [gallery example](../examples/gallery/keyboard.blood) uses them with a tool strip. Use one `plasma.RovingFocus {}` per group in application state. Keep the application's committed selection separate from its `cursor`. The cursor remembers where the next Tab entry lands. The host owns the actual keyboard focus.

### Roving focus

1. Define a `plasma.KeyGroup` with the live IDs immediately before and after the group. Supply an ordered slice of `plasma.FocusTarget` values in logical order, each with a unique ID and the same disabled state as its control. When a list changes, supply the current order. Use [FocusScopes.repair](#focus-management) for the separate case where the currently focused control disappears during a mutation.
2. Call `plasma.group_entry(mut v,group,navigate)` immediately after each neighboring leaf. It binds only the Tab direction toward the group. In a cycle with one outside control its ID may serve as both neighbors. Keep the neighbors enabled and update their IDs as the layout changes.
3. Use `plasma.nav_button` to render each item. It exposes the visible name, optional value or key hint, selection, unavailable state and keyboard bindings. An existing control can send `.Activate(id)` on normal activation and call `plasma.group_keys` immediately after its enabled leaf instead. Leave Enter, Space, pointer and accessibility activation on that ordinary action.
4. Pass each `plasma.NavEvent` into `focus.handle(mut cmds,group,order,event)`. Commit a selection when it returns `.Some(id)`. Ignore `.None`. Control activations and movement commands are checked against enabled targets before focus is queued.

```blood
let group = plasma.KeyGroup {
    before: focus_button, after: layout_button,
    axis: .Horizontal, rtl: false, wrap: true, activate_on_focus: false
}
// Inside the strip, use the same stable keys as in the ordered targets.
plasma.nav_button(mut v,"move",plasma.NavButton {
    label: "Move", hint: "Alt M", selected: demo.selected == 1
},group,p,navigate)
```

| Input | Behavior |
| --- | --- |
| Tab or Shift+Tab from the corresponding neighbor | Enters on the remembered enabled ID, otherwise the first enabled member. An empty or fully disabled group passes through. |
| Tab or Shift+Tab on any member | Goes directly to the following or preceding outside control. |
| Left and Right | Move horizontally, reversing in RTL. Up and Down are left to the host. |
| Up and Down | Move vertically, independently of RTL. Left and Right are left to the host. |
| Home and End | Go to the first or last enabled member in logical order. |
| Enter and Space | Activate the focused member. Pointer and accessibility actions use the same route. |

Use `group.logical_index(slot,count)` when rendering physical slots from left to right or top to bottom. Horizontal RTL mirrors both placement and arrows. `wrap` defaults to true. Setting it to false stops movement at either edge. Manual activation keeps the selected tool when arrows move focus. `activate_on_focus` also returns the focused ID on group entry and successful moves. Use that mode for selection that is safe to apply immediately.

Blood 0.0.24 adds each projected button to its native tab list in `pkg/ui/routing/routes.blood`. There is no per-button tab index in the public view API. Plasma binds the group's entry and exit directions through `View.on_key`. This keeps all enabled members available to the pointer and access tree. The single-stop traversal contract requires correctly wired neighbors. A direct programmatic focus or accessibility request can still target an individual member.

### Keyboard shortcuts and mnemonics

Declare a small `plasma.shortcuts` table once in the owning surface. The callback receives the original binding index. Omit unavailable actions or mark them disabled. The first enabled exact chord wins. Mnemonics use Alt plus the given character and fold ASCII capitals to lowercase. Show the same chord in the control hint or visible legend.

```blood
plasma.shortcuts(mut v,[
    plasma.Shortcut.mnemonic('M'),
    plasma.Shortcut { key: .Char { ch: 'k' }, mods: ui.Mods { cmd: true } }
],{ i => if i == 0 { navigate(.Activate(move_id)) } else { navigate(.Enter(false)) } })
```

The table reserves Tab and leaves plain typing and Shift-only text alone. It accepts function keys F1 through F12 and modified commands. Blood maps the primary shortcut modifier to `cmd` (Ctrl on Linux and Windows), and Alt to `opt`. Focused key handlers take priority, text fields retain native editing shortcuts and a full-window modal blocks background shortcuts. The OS or host may reserve combinations. Localize mnemonic choices in the application and avoid collisions with text composition. See [verification and limits](keyboard.md).

## Selection and confirmation

For an exclusive group such as plugin versions, update one selected index on each pick. Call `cmds.focus(plasma.segment_id(group, i))` with the scoped group ID and the new index so repeated Left and Right presses follow the selection. This also applies to `choice` using indices 0 and 1. The message factory prepares messages for pointer activation and arrow keys at draw time.

Use `select` for direct access to a short list. Use `picker` to cycle through one device at a time. Pass the original name and let the parent grow vertically. Both controls wrap full labels to the available width. The direct selector uses one accessible button per option and another for the current name. Its text and hit area grow together. Pass the full scoped ID of the selector to the focus helpers. The [gallery event handler](../examples/gallery/main.blood) demonstrates the four `SelectEvent` cases.

| Event | Host response |
| --- | --- |
| `.Open` | Show the options. Focus `plasma.select_item_id(id, selected)` or the first valid index if the selection went stale. |
| `.Focus(i)` | Use `cmds.focus(plasma.select_item_id(id, i))`. Up and Down wrap. Home and End jump to the first and last item. Keep the selection unchanged. |
| `.Pick(i)` | Recheck the index against the current devices and store the choice. Close the list and focus `plasma.select_trigger_id(id)`. |
| `.Close` | Escape or the open trigger closes the list without changing the choice. Restore trigger focus. |

### Searchable device lists

Initialize a separate search state with `plasma.Search.new()` for each picker in the application model. Keep names and stable device identities in the same order. The [gallery model](../examples/gallery/model.blood) creates its synthetic inventory on the first visit. It also keeps an `editor: ui.TextField = ui.TextField {}` in the model and a `Filter(ui.FieldChange)` variant in its message type.

```blood
plasma.search_select_editor(mut v, "devices", "Keyboard", names, selected, open,
    s.search, s.editor, p, { e => .Select(e) }, { move change => .Filter(move change) })
```

On each transition from closed to open, set `s.editor = plasma.filter_editor()` and clear the query together. This reserves the undo history and starts a fresh editing session. In the update function, use `.Filter(change) => if s.choosing { s.search.apply_edit(mut s.editor,change) }`. Forward every field change so selection, paste and undo work. Only text changes restart the search. After replacing the inventory while open, reset the editor alongside `prepare`. See the [allocation measurements and limits](filtering.md).

The original string callback is still available. With this form use `Filter(str)` and call `s.search.filter(move text)` on edit. Blood manages the editor internally and can allocate while recording rollback state.

```blood
plasma.search_select(mut v, "devices", "Keyboard", names, selected, open,
    s.search, p, { e => .Select(e) }, { move text => .Filter(move text) })
```

- Call `s.search.prepare(names)` once when loading or replacing the inventory, including changes to order and spelling. This clears the query and caches lowercase labels. When transitioning from closed to open, clear the previous query with `s.search.filter("")` and call `s.search.reveal(selected)` for a valid selection.
- Handle `.Open` idempotently. Always focus `plasma.select_filter_id(id)`. When the list is already open, preserve the query, committed selection and visible range. Shift+Tab from the first visible result uses this event to return to the filter. The [gallery update function](../examples/gallery/model.blood) shows this guard.
- The search trims surrounding spaces and uses Unicode simple lowercase substring matching. It preserves accents and does not normalize combining marks. An empty result leaves the selection unchanged.
- Handle `.Focus(i)` by calling `s.search.reveal(i)` and focusing `plasma.select_item_id(id,i)`. The index always refers to the original inventory. The list builds at most four options and wraps labels. Give its parent room to grow or scroll when names span many lines. Wheel, arrows, Home, End and page keys move the visible window. Enter chooses, Escape cancels. Restore trigger focus on either outcome.
- `search.count(names.len())` returns the number of matches. `search.start()` is the first visible offset among matches. Keep the open state and committed selection separate. Revalidate the device before opening it.

### Confirmation

For a modal review, draw `confirmation` last inside a window-sized `v.stack`. On open, call `cmds.focus(plasma.confirmation_cancel_id(id))` with the dialog's scoped ID. Blood confines Tab to the panel and the scrim blocks background clicks. Escape sends cancel. Remove the dialog and restore the opener's focus on either outcome. Guard background actions in the model, and act only on a valid explicit acceptance. The gallery's [view](../examples/gallery/view.blood) and [model](../examples/gallery/model.blood) show both parts.

## Overlay examples

The [session example](../examples/gallery/examples.blood) combines a live chart, switch rows and a separate source form. The application owns the draft and the saved settings. An invalid draft disables Apply. Escape cancels. Both closing paths return focus to the source button. Disabling both inputs leaves the controls available and explains how to start. A running demo locks its inputs and source until stopped. Changing pages or resetting invalidates the timer generation.

Use the default `activity` call inside a flexible container. If the host already knows the available inner width, pass it as the last argument to draw the bars on one canvas. The gallery computes that width from its viewport, sidebar, divider and margins. Recompute it when the layout or density changes. `v.width()` reports the whole viewport, so it cannot be used as the plot width inside a padded panel. In both forms the plot is decorative and the label, current rate, count and peak stay in the accessibility tree.

```blood
plasma.activity(mut v, "chart", "Input activity", "evt/s", samples, p, inner)
```

The source form uses these controls.

```blood
plasma.segments(mut v, "profiles", ["5.0.6", "5.1.0", "5.1.1–5.1.3"],
    s.profile.to_u64(), p, { i => .Profile(i.to_u32()) })

plasma.setting_row(mut v, "keyboard", "Keyboard", detail,
    s.keyboard, 0.0, p, .Keyboard, if running { .Disabled } else { .Enabled })

plasma.select(mut v, "devices", "Keyboard", names, index, open,
    p, { event => .Select(event) })

plasma.field(mut v, "name", "OBS source name", s.name,
    .Help("Use the same name in OBS."), p, { move text => .Name(move text) })
```

The first example uses the overlay's `u32` profile model. Use the detail string to explain why a row is locked. The application supplies the full device names, tracks the open state and handles the selection messages. See the [gallery](../examples/gallery/examples.blood) for complete draw functions. Keep permission and device checks in the application.

For a warning, pair an inline `notice` with a separate review action. Draw the following dialog only while the review is open.

```blood
plasma.confirmation(mut v, "review", plasma.Confirmation {
    title: "Start a test session?", action: "Start test",
    detail: "Use simulated input only. No devices are opened.",
    button: plasma.ButtonSpec { kind: .Warning }
}, p, .Cancel, .Accept)
```

## Migrating from 0.1.0

The original helper signatures remain available. The larger palette is borrowed and no longer derives `Copy`. Use `.clone()` when taking a second owned copy. Exhaustive matches on `Action` need the new Warning arm. Regular buttons default to 27 points and compact buttons to 24. The unit of distribution is the complete `plasma` folder with its manifest.
