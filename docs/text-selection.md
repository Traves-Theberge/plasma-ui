# Text Selection

Open **Text field → Inputs → Notes**. Drag across the release notes, or use Shift with the arrow keys. Ctrl+C or Copy puts the selection on the clipboard. Select all takes everything. Done closes the example and returns focus.

## Contract

```blood
let notes = plasma.SelectableText.new([
    plasma.TextRun { text: "Mixer 2.4",kind: .Heading }
    plasma.TextRun { text: "Each channel remembers its gain." }
])
```

Keep the [control](../plasma/text_selection.blood) in application state. Each `TextRun` is a block of read-only text with a typography kind. One selection spans all the runs in a region. Line breaks start new paragraphs. Buttons, fields and text outside the region are never included.

`selected()` returns the selected text with one line break between paragraphs. `range()` gives byte offsets into `text()`. Both ends are always whole characters, including accents and emoji sequences. `set` replaces the text and clears the selection.

| Input | Result |
| --- | --- |
| Drag | Selects by character, across paragraphs. Dragging before a press selects nothing. |
| Double or triple click | Selects a word or a paragraph. A drag then extends by the same unit. |
| Shift+click | Extends from the original anchor. |
| Left, Right, Home, End | Moves the caret. Add Shift to select. |
| Ctrl+Left, Ctrl+Right | Moves by word. |
| Up, Down | Moves by visual line and remembers the column. |
| Ctrl+Home, Ctrl+End | Moves to the start or end of the text. |
| Ctrl+A | Selects everything. |
| Ctrl+C | Copies. Without a selection the key passes through and the clipboard is unchanged. |
| Escape | Clears the selection. Without one it passes through. |

The caret appears for keyboard use and hides after a pointer press. Losing focus keeps the selection, so a Copy button works.

## Wiring

The region needs its width before it can wrap. Call `fit` before each scene step and redraw when it returns true. It does no work when the width and theme are unchanged.

```blood
let text = window.host_text()
let changed = notes.fit(width,window.ui_scale(),palette,{ font,bytes,at,len => text.line(font,bytes,at,len) })
if changed { scene.invalidate() }
```

The application lends its text measuring through the last argument, so Plasma needs no native access of its own.

Call `render` with a key, a name for screen readers and a message. Pass each input to `handle`:

| Action | What to do |
| --- | --- |
| `Changed` | Redraw. After a key or drag, call `reveal` once the scene has stepped to keep the caret in view. |
| `Copy` | Write `selected()` to the clipboard, then announce the result. |
| `None` | Nothing. |

The application owns the clipboard. The [example](../examples/gallery/reader.blood) writes it from the event loop and reports success or failure. `selectable_text_id` gives the region to focus.

## Screen readers

The region is one Tab stop. Readers get one label per paragraph with headings marked. The wrapped lines and highlight stay out of the tree. Orca can read the paragraphs with its own commands.

## Limits

- The selection and caret are not reported through AT-SPI. The bridge supports text ranges only for editable fields, so Orca does not speak the characters as they are selected.
- Text runs left to right, including inside a mirrored layout. Highlights can miss the glyphs in Hebrew, Arabic or mixed text, because Blood does not expose shaped positions.
- Linux middle-click paste does not receive the selection.
- Holding a drag past the edge scrolls only while the pointer moves.
- All lines are drawn, so this suits notes and messages, not long logs.
- Shift+Tab skips controls that are scrolled out of view. This is Blood's Tab order.

## Reproduce

Run these separately under the shared Blood lock. Build with `scripts/native/build accessible`, then run `scripts/native/theme/check` with `--reader-dark`, `--reader-light`, `--reader-contrast` and `--reader-speech`. For the headless timings run `scripts/native/build reader` and execute `build/native/reader` three times.

## Private checks

**Measured on 2026-12-28.** The [72 private screenshots](screenshots/README.md#text-selection) cover the caret, drag, word, paragraph, everything and the end of the text. All 12 combinations of dark, light and high contrast, regular and compact density, and 820 × 486 and 480 × 470 passed. The [driver](../scripts/native/theme/text_reader.py) uses real key and pointer events. It checks that Copy without a selection leaves the clipboard alone, that a copy takes ownership of it, that the caret's paragraph is in view and where focus lands on Done.

**Calculated from the theme colors.** Text on the highlight is at least 7:1 across all three themes and five accents. Captions switch from muted to normal text while selected.

**Measured with Orca in one dark regular window.** Entering the region spoke “Release notes” followed by the paragraphs. Copy spoke “Copied”. These are synthesis commands. Physical playback was not monitored.

**Measured in one wide regular reader window per theme.** The probe compared three idle seconds with eight Shift+Right presses. Process CPU includes presentation. Native allocation counts include the host and its libraries.

| Theme | Idle frames | Idle wakes | Idle allocations | Active frames | CPU ms per move | Present ms per move | Active allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 8.734 | 7.941 | 1,097 |
| Light | 0 | 1 | 0 | 8 | 8.572 | 7.788 | 1,097 |
| High contrast | 0 | 1 | 0 | 8 | 9.199 | 8.273 | 1,097 |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/reader.blood) uses an 820 × 486 fake shell with outline text. After warm-up, each of three runs measured 1,200 updates per path. Times cover message dispatch and the scene step. They exclude platform input, clipboard access, speech, presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Move the caret | 61.714 | 0 |
| Extend by line | 62.077 | 0 |
| Drag | 62.200 | 0 |
| Resize and wrap | 64.117 | 0 |

The plain gallery executable grew from 2,329,040 bytes at `37e57b9` to 2,357,712 bytes, one build each. That includes the example. CPU and memory of the plain gallery were not compared.

## Compatibility

The working tree passed `blood check`, both lints and all 372 gallery tests on Linux. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The [bridge checks](../scripts/native/atspi/check) and the dark window checks for [labeled inputs](inputs.md), [channel form](number.md), [sign-in code](otp.md) and [password](password.md) also passed. The [package check](../scripts/test-package) resolved Plasma from Git without native access. Windows was not run. The consumer snapshot stayed unchanged.
