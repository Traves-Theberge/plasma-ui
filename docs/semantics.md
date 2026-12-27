# Accessibility semantics

[Public API](api.md#accessible-fields-and-checks) · [Live announcements](api.md#live-announcements) · [Milestone tracker](PROGRESS.md) · [Audit](PARITY.md#12-accessible-controls-and-screen-readers)

**Measured on 2026-12-26.** The local Plasma 0.2.0 gallery runs on Blood 0.0.24. The ordinary gallery exposes field feedback, check states and changing status in the scene. An independent client read the new states and received announcements from a private, instrumented Linux host. The stock Linux host still reports `CAP_A11Y=0`. Spoken output and assistive actions remain open in Accessibility bridge.

## Scene contracts

The [public control tests](../examples/gallery/semantics_tests.blood) exercise the reusable view functions alongside the existing [consumer suite](../examples/gallery/consumer_tests.blood). The theme matrix covers dark, light and high contrast at regular and compact density. [Palette tests](../examples/gallery/state_tests.blood) check text, focus and selection contrast across the built-in accents. These are color and scene checks. Native captures below use default density.

| Control | What the checks establish | Limit or convention |
| --- | --- | --- |
| `button`, `button_with`, `actions` | Named buttons support keyboard activation. Disabled buttons stay visible and skip input. Cancel precedes confirmation. | Applications own the action. |
| `choice`, `segments`, `nav_button` | Selected buttons retain names, positions or [shortcut hints](../examples/gallery/keyboard_tests.blood). Disabled keyboard targets are skipped. | Selectable buttons do not implement the Radio Group contract. |
| `setting`, `setting_row`, `switch_row` | The control is a named switch. Its checked flag, disabled flag and detail survive redraw. The painted track and repeated caption are decorative. | An unchecked switch has a clear checked flag. |
| `checkbox`, `checkbox_with` | [State tests](../examples/gallery/checkbox_tests.blood) cover a dash, tick and empty box, Space, Enter, pointer release, Tab skipping, disabled activation and a stable name. The gallery parent tracks both enabled children. | Blood uses a switch role. A clear checked flag plus the value `mixed` means indeterminate. The ordinary off state has the value `unchecked`. A native checkbox role is still a separate gap. |
| `field` | [Paired fields](../examples/gallery/field_tests.blood) retain their own help or error, editor contents and placeholder. Corrections, note-only changes, UTF-8 bytes, empty notes and removal of a focused field are covered. | The label and note share the accessible name. The app chooses the next focus target after removal. A caller using `field_style` alone must supply its own accessible name. |
| `status`, `notice`, `rule` | A readable status label, notice heading and body remain in the tree. The passive dot, stripe and divider add no nodes. | Dynamic announcements require the owner to pass the changed text to its live region. |
| `picker`, `select`, `search_select`, `search_select_editor` | Previous and Next include the group name. Expanded triggers, selected positions, a named filter field, [filtered focus](../examples/gallery/adaptive_tests.blood) and complete UTF-8 item names are checked. | The inline picker uses buttons and a field. Popup links and dedicated combobox semantics remain in Search and selection. |
| `focus_trap`, `confirmation` | [Focus tests](../examples/gallery/focus_tests.blood) verify a titled dialog, heading, background isolation, dismissal and focus return. | Blood carries the panel title in the dialog value. Dedicated alert semantics and description links remain open. |
| `activity` | A label and visible text give the current value, sample count and peak. The decorative bars are omitted in both drawing paths. | There is no general chart navigation contract yet. |

**SDK dependency.** In the locked Blood source at `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`, `pkg/ui/view.blood` uses the field label as the empty placeholder. The committed `Sem` structure in `pkg/ui/a11y.blood` has no description relation. Calling `describe` with the error would replace the semantic value. The [field helper](../plasma/forms.blood) checks the immediate field mark and extends its name over the note bytes in the declaration buffer. The error prefix and body use a single text node. If the SDK layout check fails the visible note remains. Rerun the paired field tests on any SDK change. This fallback does not create a native described-by relation.

**Announcement lifecycle.** The [gallery loop](../examples/gallery/main.blood) observes committed updates outside draw. [Tests](../examples/gallery/announcement_tests.blood) cover replacements, changes of priority, repeated updates, clearing and a headless host. New long messages may allocate once for retention. No retry is scheduled after a failed post.

## External client

**Measured in a private session.** The [stock probe](../scripts/native/check-a11y) reported D-Bus headers present, capability zero and the dormant adapter sending a session-bus `sii` signal. The [diagnostic adapter](../scripts/native/atspi/adapter.c) in a disposable host translates the mixed convention to ATK indeterminate and uses ATK's priority-aware notification signal. The release gallery has no direct ATK, ATK Bridge, GLib or GObject dependency according to `readelf -d`.

The [external libatspi client](../scripts/native/atspi/client.py) passed 13 checkpoints in a single run on a separate accessibility bus. It observed all of the following through the host boundary.

- Focus, locking, filtered selection and removal still passed. The accented device name remained intact.
- Select all was focused and indeterminate, then checked without the indeterminate bit after Space. Protected files remained disabled.
- The focused entry's name changed from help to error and back on correction. Another invalid edit did not repeat the announcement. The entry disappeared after navigation.
- It received one assertive “Enter a source name.” and two polite updates, “Connected” then “Connecting”. A second GIO connection saw `Announcement`, `ChildrenChanged` and `StateChanged` with signature `siiva{sv}`.

## Assistive activation

The diagnostic host uses the SDK’s existing input queue. [Staging](../scripts/native/atspi/stage.py) binds the current window handle to its adapter. Enabled buttons and switches offer a click action. The adapter checks the index, enabled state and live host before posting `UI_EV_A11Y_ACTION` with `UI_A11Y_ACT_PRESS` and the two halves of the control ID. Blood reconstructs the ID in `pkg/ui/window/core.blood`. The normal dispatcher in `pkg/ui/step.blood` looks up the current control. Removing a node clears its host handle before detaching it.

The [client](../scripts/native/atspi/client.py) runs this part before starting the XTest driver. It uses names, roles, state and actions from the accessibility bus. The later keyboard and pointer checks still use XTest.

**Measured in the isolated action trial.** The client opened Button and invoked the disabled Unavailable button and an invalid action index on Add item. ATK reported success for both calls even though the disabled control advertised zero actions. The visible count stayed at zero. A single valid press raised the count to one. The client moved to Confirmation, retried the removed Add item object and opened the review dialog. Only Cancel and Start test were reachable. A request through the old background handle left that set unchanged. The client cancelled and returned to Button, where the count was still one. The test checks both results and the resulting accessible tree because the bus acknowledgement alone is insufficient.

**Still open.** The diagnostic host is single-window and periodically pumps GLib. It lacks the text and caret interfaces, general geometry and reordering. The click trial does not establish role replacement, multiple windows, assistive focus requests or safety across bus restarts. The [experiment](filtering.md#linux-screen-reader-boundary) remains excluded from normal builds. No speech output was measured. An event received by a client does not prove that a screen reader spoke it.

## Gallery captures

**Measured in private Xvfb.** These are full 820 × 486 gallery windows on a 1280 × 1024 display at 96 dpi and 1× scale. The [driver](../scripts/native/idle/check.py) resets each example, checks keyboard focus and state colors and closes the test window. Select all starts mixed. Space selects both enabled rows, Enter clears them and Tab reaches each option. In Text field, clear the name and type a character to restore help. In Status, activate Next state to request a polite update.

| Example | Dark before | Dark after | Light before | Light after |
| --- | --- | --- | --- | --- |
| Checkbox | [![dark checkbox before](screenshots/semantics/before/dark-checkbox.png)](screenshots/semantics/before/dark-checkbox.png) | [![dark checkbox after](screenshots/semantics/after/dark-checkbox.png)](screenshots/semantics/after/dark-checkbox.png) | [![light checkbox before](screenshots/semantics/before/light-checkbox.png)](screenshots/semantics/before/light-checkbox.png) | [![light checkbox after](screenshots/semantics/after/light-checkbox.png)](screenshots/semantics/after/light-checkbox.png) |
| Field | [![dark field before](screenshots/semantics/before/dark-field.png)](screenshots/semantics/before/dark-field.png) | [![dark field after](screenshots/semantics/after/dark-field.png)](screenshots/semantics/after/dark-field.png) | [![light field before](screenshots/semantics/before/light-field.png)](screenshots/semantics/before/light-field.png) | [![light field after](screenshots/semantics/after/light-field.png)](screenshots/semantics/after/light-field.png) |
| Status | [![dark status before](screenshots/semantics/before/dark-status.png)](screenshots/semantics/before/dark-status.png) | [![dark status after](screenshots/semantics/after/dark-status.png)](screenshots/semantics/after/dark-status.png) | [![light status before](screenshots/semantics/before/light-status.png)](screenshots/semantics/before/light-status.png) | [![light status after](screenshots/semantics/after/light-status.png)](screenshots/semantics/after/light-status.png) |

## Performance

**Measured in release builds.** Each [paired update series](semantics-updates.csv) alternated execution order over five pairs of processes. Each process ran 20 warm-ups and 1,000 timed updates per example. The [probe](../scripts/native/semantics.blood) dispatches the same messages into an 820 × 486 scene and steps it with FakeShell and OutlineText. The updated gallery includes the live region decision. The baseline predates that API and omits those calls. Times below are medians of the per-process means. The heap counters measure Blood allocations. The results exclude the OS, AT-SPI, text editor input routing, rendering and GPU latency.

| Example | Before, µs/update | After, µs/update | Before → after, allocated bytes per 1,000 updates |
| --- | ---: | ---: | ---: |
| Toggle Hidden files | 37.268 | 43.674 | 0 → 0 |
| Alternate empty name and demo | 37.818 | 38.475 | 32,000 → 0 |
| Cycle connection state | 36.561 | 37.657 | 0 → 0 |

**Measured with the original gallery held constant.** A second series used the same original examples and dispatch code with each library. Checkbox took 37.455 → 36.761 µs, field 38.279 → 37.845 µs and status 36.371 → 36.348 µs. The original field allocated 500 times per 1,000 updates. Using the updated library removed all 500 allocations. All updated paths in both series recorded zero measured heap allocations after warm-up.

**Inferred.** The main extra cost comes from the expanded gallery example. The checkbox preview now draws four rows, a divider and a longer code sample and recomputes selection. The original one-row example showed no comparable slowdown with the new library. The field and status pages also changed their snippets or feedback logic. The small time differences do not isolate an individual instruction or predict a frame rate.

**Measured at idle.** The [raw samples](semantics-idle.csv) cover one three-second interval each on Appearance and the three examples in both themes, seven intervals per build. The field was blurred after correction so caret animation was excluded. Across roughly 21 seconds per build, [WGPU counters](../scripts/native/idle/count.c) saw zero presentations, zero failures and eight timed poll returns on each build. Median process CPU as a percentage of one core was 0.01081% before and 0.01008% after. Median RSS was 232,092 KiB before and 231,772 KiB after. Both release executables were 1,542,608 bytes. These short samples establish idle behavior only. The diagnostic AT-SPI host is excluded.

## Repeat locally

**Measured verification.** Blood check, both lints, the normal gallery build, all 60 gallery tests and all 67 tests in the isolated overlay copy passed. The private overlay demo passed. The consumer's manifest checksums, lock and verified Plasma files matched before and after. Its pinned copy still predates these changes.

Use the [Linux prerequisites](native.md#repeat-locally) and the [private AT-SPI setup](filtering.md#linux-screen-reader-boundary). The diagnostic host needs ATK 2.50 or newer. These commands reproduce the current side of the comparison. The original uncommitted baseline has no Git revision.

```sh
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" blood check
flock --close "$lock" blood lint plasma
flock --close "$lock" blood lint examples/gallery
flock --close "$lock" ./run.sh --test
flock --close "$lock" ./run.sh --build
flock --close "$lock" scripts/native/build semantics
flock --close "$lock" build/native/semantics
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/idle/run --gallery build/native/plain --semantics build/native/semantics-captures --seconds 3
flock --close "$lock" scripts/native/check-a11y
flock --close "$lock" scripts/native/build atspi
flock --close "$lock" scripts/native/atspi/check
flock --close "$lock" ./scripts/test-overlay
```
