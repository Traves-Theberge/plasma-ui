# Copy button

Open **Text field → Inputs → Sharing**. Copy the room link with the button beside the field, or try Copy session log, which is too large for Blood's clipboard on Linux and shows a refusal.

```blood
namespace demo

pub enum Msg { Copy }

pub struct Room {
    link: str = "https://example.com/room"
    copy: plasma.CopyButton = plasma.CopyButton.new()
}

pub fn view(s: Room, mut v: ui.View<Msg>, p: plasma.Palette) {
    s.copy.icon(mut v,"copy","Copy room link",plasma.Button { disabled: s.link.len == 0 },p,.Copy)
}

pub fn update(mut s: Room, msg: Msg) {
    match msg { .Copy => s.copy.request() }
}

/// Call before each step. Returns whether to redraw.
pub fn settle(mut s: Room, window: ui.Window, now_ns: u64) -> bool needs { ui.WindowHost } {
    if s.copy.take() {
        let taken = window.clipboard_write(s.link)
        s.copy.finish(taken,now_ns)
        return true
    }
    s.copy.advance(now_ns)
}
```

Join `wakeup()` into the host's next deadline, so the success mark ends on time.

## Contract

| State | Mark | Ends |
| --- | --- | --- |
| Ready | Copy | — |
| `Copied` | Check | After two seconds |
| `Refused` | Alert | At the next result, or with `CopyButton.new()` |

- `render` draws a label after the mark. `icon` draws only the mark and needs a name for screen readers. Both take a [Button](button.md) for kind, size, focus and disabled.
- The label, name, size and focus stay the same in every state.
- Every press copies again, and success starts the two seconds over.
- Create the text when `take` returns true. It is not needed for drawing.
- Disable the button when there is nothing to copy. Writing empty text clears the clipboard.
- Call `CopyButton.new()` when the text changes, so an old check doesn't describe new text.

Always show or announce a refusal in words, because the mark alone doesn't explain it. Send the message through [`RootView.notify`](root.md). To repeat the same message on another press, notify with empty text first. The [example](../examples/gallery/share.blood) does both.

## Compared with the reference

| | GPUI Base 1.0.0 | Plasma |
| --- | --- | --- |
| Success mark | Two seconds | Two seconds |
| Pressing again while it shows | Ignored | Copies again |
| Refused copy | Not shown | Alert mark until the next result |
| Announcement | None | The application's message |
| Visible label | Optional | Optional |
| Tooltip | Built in | Add a [Tooltip](surfaces.md) |

## Limits

- On Linux, Blood refuses more than 4 MiB. It can also report success when the desktop ignored the copy. See the [clipboard limits](clipboard.md#limits).
- Text only. Blood has no image or rich text clipboard.
- Windows was not checked.

## Private checks

**Measured on 2026-12-28.** The [48 private captures](screenshots/README.md#copy-button) come from private Xvfb windows. All 12 combinations of dark, light and high contrast, regular and compact density, and 820 × 486 and 480 × 470 passed. The [driver](../scripts/native/theme/share.py) uses real key and pointer events and reads the clipboard from another program. It checks the copied text, that a refusal leaves the clipboard alone, that nothing moves between states, and that a closed room disables the button.

**Measured with Orca in one dark regular window.** Pressing Space twice spoke “Room link copied.” both times. The end of the mark was silent. Two refusals each spoke “Could not copy the session log.” These are synthesis commands. Physical playback was not monitored.

**Measured in one wide regular window per theme.** Three idle seconds with a refusal showing drew no frames and allocated nothing. The end of a success mark took one wake and one frame.

| Theme | Idle CPU, 3 s | CPU when the mark ends | Of that, presenting |
| --- | ---: | ---: | ---: |
| Dark | 0.755 ms | 10.275 ms | 8.730 ms |
| Light | 0.219 ms | 11.231 ms | 9.808 ms |
| High contrast | 0.694 ms | 10.384 ms | 9.501 ms |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/share.blood) uses an 820 × 486 fake shell with outline text and a clipboard in memory. After warm-up, each of three runs measured 1,200 updates per path. The machine had other work, with a load average of 34 on 24 cores. Times exclude the window system, speech and GPU time.

| Path | Median µs per update | Blood heap allocations per update |
| --- | ---: | ---: |
| Copy the link | 95.444 | 0 |
| Success mark ends | 72.874 | 0 |
| Redraw only | 69.693 | 0 |
| Check with nothing to do | 0.017 | 0 |

The plain gallery executable grew from 2,415,120 bytes at `14e06d6` to 2,423,312, one build each. That includes the example.

## Reproduce

Run these under the shared Blood lock. Build with `scripts/native/build plain` and `scripts/native/build accessible`, then run `scripts/native/theme/check --share` and `scripts/native/theme/check --share-speech`. For the headless timings run `scripts/native/build share` and execute `build/native/share` three times.

## Compatibility

The working tree passed `blood check`, both lints and all 398 gallery tests on Linux. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The [bridge checks](../scripts/native/atspi/check) and the window checks for [labeled inputs](inputs.md), [actions](actions.md), [history](history.md) and [clipboard shortcuts](clipboard.md) also passed. The consumer snapshot stayed unchanged.
