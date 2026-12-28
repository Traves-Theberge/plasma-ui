# Clipboard integration

Open **Text field → Inputs** and use Ctrl+C, Ctrl+X and Ctrl+V in Track name or Session notes. If the clipboard refuses a copy or has no text to paste, a short message appears beside the Session notes label and is announced. Success shows in the field itself.

## Behavior by field

| Field | Copy and Cut | Paste |
| --- | --- | --- |
| Input, Field, Input Group, search | Handled by Blood. Read-only fields can't select, so offer a [copy button](copy-button.md). | Line breaks and tabs become spaces. Other control characters are dropped. |
| Textarea | Handled by Plasma. | Keeps lines and tabs, turns every kind of line break into one, and drops other control characters. |
| Password, shown | As in Input. | As in Input. |
| Password, hidden | Blocked by [`guard`](password.md#wiring). | Works, and stays hidden. |
| Input OTP | Blocked while masked. | Drops spaces and dashes. See [code entry](otp.md#contract). |
| Number Input | As in Input. | Drops spaces and line breaks at either end. |
| Selectable text | [Copy only](text-selection.md#contract). | — |

Cut removes text only after the clipboard takes it. Paste replaces the selection in one edit. When there is no text to paste, the text and selection stay as they were.

## Host loop

This package needs no native access, so the application passes the window's clipboard in. For a [Textarea](inputs.md#textarea), call `clipboard` before `input`:

```blood
let done = notes.clipboard(mut scene,notes_id,input,
    { => window.clipboard_read() },{ text => window.clipboard_write(text) })
return done is .Some(_) || notes.input(mut scene,notes_id,input)
```

Blood handles single-line fields but drops the outcome. To report it, wrap the ordinary routing in a `ClipboardWatch`:

```blood
let watch = plasma.ClipboardWatch.begin(mut scene,input)
if !window.route_event_with(event,mut scene,mut state,draw,on) { return false }
let result = watch.result(scene)
```

Both give a `ClipboardResult`: `Copied`, `Cut`, `Pasted`, `Nothing`, `NoText` or `Refused`. `None` means the key was not a clipboard shortcut for that field. The gallery does this in [`route_inputs`](../examples/gallery/inputs.blood). Read an `EV_COMMIT` event only once, because reading it empties it.

## Compared with Blood and the reference

| | Blood 0.0.25 | GPUI Base 1.0.0 | Plasma |
| --- | --- | --- | --- |
| Single-line copy, cut and paste | Yes | Yes | Blood's |
| Multi-line copy, cut and paste | No | Yes | Yes |
| Reports a refused copy or empty paste | No | No | Yes |
| Number pasted with a trailing line break | Invalid | Valid | Valid |
| `12`, line break, `34` pasted as a number | Invalid | Becomes 1234 | Invalid, so amounts are never joined |
| Waiting for a slow program | Blocks the window, up to 500 ms | In the background | Blood's |

## Limits

- Blood on Linux copies and pastes up to 4 MiB. A larger copy is `Refused`.
- An empty clipboard, an image, text above the limit and a program that is too slow all give `NoText`. Blood doesn't tell them apart.
- On Linux, Blood can report a copy as taken when the desktop ignored it. That can't be detected here.
- Copied text goes away when the application closes, unless the desktop has a clipboard manager.
- Middle-click paste is not supported.
- Bytes that aren't valid UTF-8 paste as `�`.
- Textarea still has no pointer selection, Up and Down or Undo.
- Typing slows down in very long notes. See [Cost](#cost).
- Windows was not checked.

## Reproduce

Needs KWin, IBus, `wayland-scanner` and `wl-clipboard`. Run these under the shared Blood lock. Build with `scripts/native/build plain`, then run `scripts/native/ime/check-clipboard` for the window checks and `scripts/native/ime/check-clipboard --cost` for the timings. For X11 run `scripts/native/build accessible` and `scripts/native/theme/check --inputs`. For the headless timings run `scripts/native/build clipboard` and execute `build/native/clipboard` three times.

## Private checks

**Measured on 2026-12-28.** The [60 private captures](screenshots/README.md#clipboard) come from private KWin sessions with their own clipboard. All 12 combinations of dark, light and high contrast, regular and compact density, and 820 × 486 and 480 × 470 passed.

- Text with a Windows line break, accents, Japanese and an emoji went from another program into both fields and back out.
- A second gallery window pasted what the first copied, and the first pasted nothing once the second had closed.
- An image on the clipboard left the notes alone.
- Cutting 4.5 MB was refused and kept the text.
- A hidden password took a paste and never reached the clipboard.
- Broken UTF-8 and control characters pasted without harm, checked in one dark window.

The X11 check pastes, cuts and finds an empty clipboard in all 12 combinations.

## Cost

**Measured in one wide regular window per theme.** Three idle seconds after a paste drew no frames and used no measurable CPU (10 ms resolution). Each size was pasted once per theme over the previous text. Protocol logging was on and the machine had other work.

| Pasted text | CPU for the paste | CPU for the next ten keys |
| --- | ---: | ---: |
| 6 KB | 0–10 ms | 10–20 ms |
| 60 KB | 10–30 ms | 60–120 ms |
| 1 MB | 150–280 ms | 620 ms |
| 4 MB | 190–200 ms | 350–370 ms |

Why 4 MB costs less than 1 MB was not investigated. The full 4 MB did arrive.

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/clipboard.blood) uses an 820 × 486 fake shell with fixed text widths and a clipboard in memory. Each of three runs measured 1,200 updates for the short paths, 200 for 6 and 60 KB and five for the largest two. Times exclude the window system, native text measuring and GPU time.

| Path in Session notes | Median µs per update | Blood heap allocations per update |
| --- | ---: | ---: |
| Copy 30 bytes | 56.975 | 0 |
| Paste 30 bytes | 58.530 | 3 |
| Paste 6 KB | 95.270 | 3 |
| Paste 60 KB | 425.771 | 3 |
| Paste 1 MB | 6,688 | 3 |
| Paste 4 MB | 26,930 | 3 |
| Redraw | 56.322 | 0 |

The plain gallery executable grew from 2,411,024 bytes at `38a5137` to 2,415,120, one build each.

## Compatibility

The working tree passed `blood check`, the lints and all 394 gallery tests on Linux. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The [input method](ime.md) check, the [bridge checks](../scripts/native/atspi/check) and the X11 window checks for [labeled inputs](inputs.md), [channel form](number.md), [sign-in code](otp.md), [password](password.md), [text selection](text-selection.md) and [history](history.md) also passed. The consumer snapshot stayed unchanged.
