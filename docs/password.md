# Password Toggle Field

Open **Text field → Inputs → Password**. Type `river-42`, or anything else to see the error. Show reveals the password and hides it again without moving the caret. Enter or Sign in submits, which always hides the password first. A wrong password is selected for another try. An accepted one is cleared, the field is disabled and focus moves to Start over. Done closes the example and returns focus. The password is a fixed local sample. Nothing is sent.

## Contract

```blood
let password = plasma.PasswordField.new()
let _ = password.change(change)
password.show(true)
```

Keep the [control](../plasma/password.blood) in application state. `value()` returns a copy of the password, `empty()` tells whether there is one and `shown()` reports visibility. `read_only(true)` keeps focus and selection but refuses edits.

| Action | While hidden | While shown |
| --- | --- | --- |
| Typing, paste, deletion, selection | Works by character. Each one draws as a dot. | Works on the text. |
| Undo, Redo | Works, and carries across Show and Hide. | Same history. |
| Copy, Cut | Does nothing. The clipboard and selected text stay. | Works as in any field. |
| Input method preview | Blocked, because it would draw readable text. Committed text works. | Works. |
| `show` | Keeps the caret, selection and history. | Same. |
| `set` | Replaces the password and forgets history. | Also hides it. |

A dot stands for one visible character, so an accented letter or an emoji sequence is one dot. The number of dots shows the length of the password.

## Wiring

Render with a visible name, send edits to `change` and send the toggle's message to a handler that calls `show`. Call these two in the window's event filter for every event, before normal dispatch:

```blood
password.track(scene,id)
if password.guard(scene,id,input) { /* consume the input */ }
```

`track` remembers the caret, which Blood otherwise moves without telling the application. Without it, Show can put the caret back where the last edit left it. `guard` blocks hidden Copy, Cut and input method previews. Without it, Copy puts dots on the clipboard and a composition is readable on screen.

Focus `input_editor_id(root)` or `password_toggle_id(root)`. The [example](../examples/gallery/password.blood) and its [filter](../examples/gallery/inputs.blood) show the full path. The application owns submission, attempt limits and password rules. Hide the password before submitting and call `set("")` once it is accepted.

## Masking and screen readers

While hidden, the native field holds only dots. The password never enters the drawn text, the accessibility tree or the native undo history. The optional [AT-SPI bridge](../linux/atspi/tree.h) reports password text. Hosts without the bridge see an ordinary text field with dots.

The toggle is named Show password in both states and announces pressed or not pressed. Pass `PasswordLabels` to translate it. Showing the password makes it readable by a screen reader and by Copy.

Clearing drops the control's text but does not scrub memory. Copies from `value()` and buffers inside Blood, the clipboard and the reader are outside its control.

## Limits

- **A pasted line break becomes a space.** Blood 0.0.25 makes this change before the control sees the text, so it cannot be told apart from a real trailing space. The control keeps it rather than alter a password. A password copied with its line break therefore ends in a space.
- While hidden, call [`direct_input`](ime.md#host-loop) to turn the input method off. Without it, the preview is blocked but composed text is still committed.
- There is no strength meter, generator, password manager hook or Caps Lock warning.

## Reproduce

Run these separately under the shared Blood lock. Build with `scripts/native/build accessible`, then run `scripts/native/theme/check --password`, `scripts/native/theme/check --password-speech` and `scripts/native/atspi/check`. For the headless timings run `scripts/native/build password` and execute `build/native/password` three times.

## Private checks

**Measured on 2026-12-28.** The [60 private screenshots](screenshots/README.md#password) cover the empty, hidden, shown, mismatched and accepted states. All 12 combinations of dark, light and high contrast, regular and compact density, and 820 × 486 and 480 × 470 passed. The [driver](../scripts/native/theme/password.py) uses real key, pointer and clipboard events. It checks hidden Copy and Cut, the caret and Undo across visibility changes, paste, error and recovery, hiding on submit, and focus after acceptance and on Done.

**Measured with Orca in one dark regular window.** The toggle spoke “Show password”, “toggle button not pressed”, then “pressed” and “not pressed”. Returning to the hidden field spoke “Account password” and “password text required”. A wrong password spoke the error and “invalid entry”. The typed characters were not spoken while hidden. These are synthesis commands. Physical playback was not monitored.

**Measured in one wide regular reader window per theme.** The probe compared three idle seconds with eight visibility changes. Process CPU includes presentation. Native allocation counts include the host and its libraries.

| Theme | Idle frames | Idle wakes | Idle allocations | Active frames | CPU ms per change | Present ms per change | Active allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 9.010 | 8.183 | 1,760 |
| Light | 0 | 1 | 0 | 8 | 12.008 | 10.798 | 1,762 |
| High contrast | 0 | 1 | 0 | 8 | 8.837 | 8.035 | 1,760 |

The machine was busy with other work. Treat the times as upper readings, not as a comparison between themes.

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/password.blood) uses an 820 × 486 fake shell with outline text. After warm-up, each of three runs measured 1,200 updates per path. Times cover message dispatch and the scene step. They exclude platform input, speech, presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Show or hide | 44.372 | 3,600 |
| Select | 43.578 | 0 |
| Type | 44.205 | 7,215 |

The plain gallery executable grew from 2,316,752 bytes at `d24b501` to 2,329,040 bytes, one build each. That includes the example. CPU and memory of the plain gallery were not compared.

## Compatibility

The working tree passed `blood check`, both lints and all 363 gallery tests on Linux. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The [bridge checks](../scripts/native/atspi/check) and the dark [sign-in code](otp.md) and [channel form](number.md) window checks also passed. Windows was not run. The consumer snapshot stayed unchanged.
