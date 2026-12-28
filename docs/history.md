# History

Open **Text field → Inputs → Mixer**. Move a slider, mute a channel or reset the mixer, then use Undo and Redo or their shortcuts. Done closes the example and returns focus.

## Contract

```blood
let history = plasma.History.new<MixChange>()
history.record(change,"Mute Voice")
```

Keep the [history](../plasma/history.blood) in application state next to the data it covers. A change is any type that holds what is needed to apply it in both directions, usually the old and new value. The history stores changes and hands them back. The application applies them.

| Call | Result |
| --- | --- |
| `record(change, label)` | Adds one step. |
| `begin(label)`, `end()` | Joins every change between them into one step. Groups can nest, and the outermost label is used. An empty group leaves nothing behind. |
| `merge(key, now, change, label, join)` | Joins repeated edits of one key, such as a drag, while each follows the last within 750 ms. Return false from `join` when the edits cancel out and the change is dropped. |
| `seal()` | Ends merging, for example when a drag ends. |
| `undo(revert)`, `redo(apply)` | Hands back one step. Undo goes newest first, redo oldest first. Both return false when there is nothing to do or a group is open. |
| `clear()` | Forgets everything, for example after loading another document. |

A new change after an undo drops the steps that could be redone. `can_undo`, `can_redo`, `undo_label` and `redo_label` describe what is available.

## Size limit

The defaults are 100 steps and 1,000 changes. Set them with `HistorySpec`. The oldest steps are dropped whole, so a group is never undone in part. A single group larger than the change limit clears the history.

The limit counts changes, not bytes. Store small values, and lower the limit if a change holds a large one.

## Compared with fields and the reference

| | Blood text field | GPUI navigation history | Plasma History |
| --- | --- | --- | --- |
| Holds | Whole text values | Visited places | Application changes |
| Limit | 64 entries or 1 MiB | 1,000 entries | 100 steps and 1,000 changes |
| Grouping | Typing within 750 ms | None | Explicit groups, or one key within 750 ms |
| New edit after undo | Drops redo | Drops the forward entries | Drops redo |

Each text field keeps its own typing history. It is separate from this one.

## Shortcuts and buttons

Call `history_shortcuts` once in the surface that owns the history. Ctrl+Z undoes. Ctrl+Shift+Z and Ctrl+Y redo. On a Mac the Command key is used and Y is left alone. A focused single-line text field handles these keys first, for its own typing.

`buttons` draws the Undo and Redo pair and disables each when it has nothing to do. Call `settle` after handling a request. It moves focus to the other button when the one in use becomes disabled. The labels follow the [catalog](localization.md).

The application announces the result. The [example](../examples/gallery/history.blood) says what was undone and how many steps are left.

## Screen readers

Each button's description names the step it would affect, such as “Undo button. Voice gain.”

## Limits

- When undo changes the slider that has focus, Orca speaks the new value instead of the announcement.
- History lives in memory. Saving it across restarts is up to the application.
- Changes from another source, such as a device, are not tracked. Clear the history or record them if they affect earlier steps.

## Reproduce

Run these separately under the shared Blood lock. Build with `scripts/native/build accessible`, then run `scripts/native/theme/check` with `--history-dark`, `--history-light`, `--history-contrast`, `--history-speech` and `--history-cost`. Run the cost mode alone. For the headless timings run `scripts/native/build history` and execute `build/native/history` three times.

## Private checks

**Measured on 2026-12-28.** The [60 private screenshots](screenshots/README.md#history) cover an empty history, edits, undo, the start of the history and typing in the name field. All 12 combinations of dark, light and high contrast, regular and compact density, and 820 × 486 and 480 × 470 passed. The [driver](../scripts/native/theme/undo_history.py) uses real key and pointer events.

**Measured by the tests.** They cover mixed changes, groups, merging, new changes after undo, both limits and field typing. One test compares 4,000 random operations with a plain list of snapshots.

**Measured with Orca in one dark regular window.** Undo spoke “Undid Mute Voice. 1 left.” and redo spoke “Redid Mute Voice. None left.” When Undo ran out, focus moved and Orca spoke “Redo button. Voice gain.” These are synthesis commands. Physical playback was not monitored.

**Measured in one wide regular window per theme.** The probe compared three idle seconds with eight undo and redo steps. Process CPU includes presentation. Native allocation counts are totals for the eight steps and include the host and its libraries.

| Theme | Idle frames | Idle wakes | Idle allocations | Active frames | CPU ms per step | Present ms per step | Active allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 9.991 | 8.949 | 3,863 |
| Light | 0 | 1 | 0 | 8 | 10.194 | 9.123 | 3,863 |
| High contrast | 0 | 1 | 0 | 8 | 10.035 | 8.953 | 3,863 |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/history.blood) uses an 820 × 486 fake shell with outline text. After warm-up, each of three runs measured 1,200 updates per path. Times cover message dispatch and the scene step. They exclude platform input, speech, presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Undo and redo | 65.155 | 7,200 |
| Drag a slider | 62.609 | 0 |
| Record at the limit | 62.554 | 0 |
| Redraw only | 61.054 | 0 |

Undo and redo allocate 128 bytes per update. Recording alone at the default limit took a median of 635 ns and allocated nothing over 1,000,000 records. Filling 1,000 steps allocated 130,888 bytes in total while the list grew. Resident memory was not measured.

The plain gallery executable grew from 2,357,712 bytes at `9b2c1c9` to 2,386,384 bytes, one build each. That includes the example.

## Compatibility

The working tree passed `blood check`, both lints and all 380 gallery tests on Linux. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The [bridge checks](../scripts/native/atspi/check) and the dark window checks for [labeled inputs](inputs.md), [channel form](number.md), [sign-in code](otp.md), [password](password.md) and [text selection](text-selection.md) also passed. Windows was not run. The consumer snapshot stayed unchanged.
