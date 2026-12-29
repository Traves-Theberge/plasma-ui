# Editor

`Editor` edits code with line numbers, colors, folding and undo. Open **Slider & Toggle → More → Editor**, or read the [demo](../../examples/gallery/editor.blood).

## In a view

```blood
namespace demo

pub enum Msg { Edit(plasma.EditorEvent) }

pub fn tokens(line: str, state: u64) -> plasma.EditorTokens {
    let _ = state
    plasma.EditorTokens { spans: plasma.code_tokens(line, ["fn", "let", "return"]) }
}

pub fn open(move source: str) -> Option<plasma.Editor> {
    let .Some(e) = move plasma.Editor.new(move source) else { return .None }
    let _ = e.highlight(tokens)
    .Some(move e)
}

pub fn draw(mut v: ui.View<Msg>, e: plasma.Editor, p: plasma.Palette) {
    e.render(mut v, "source", "Mixer code", 520.0, p, |ev| .Edit(ev))
}

pub fn update(mut e: plasma.Editor, ev: plasma.EditorEvent) {
    e.handle(ev)
    let _ = e.highlight(tokens)
}
```

`new` returns `None` when the text is over 512 KiB.

## API and states

- Pass platform input to `input` while the editor has focus. After each scene step call `settle`, which places the input method window at the caret.
- Call `highlight` after `handle`, `input`, `settle` or a command. It colors only changed lines and stops when the result matches what was there.
- Your tokenizer gets a line and the state left by the line before. Return a new state to carry a comment or string onto the next line.
- `value`, `selection`, `find`, `go_to`, `insert` and `command` work from code. `set_read_only` still allows selection and copying.
- `diagnostic(line, message)` marks one line and is read out with it. The next edit clears it.
- `rejected()` is true when an edit would pass the size limit.

**Do not keep the tokenizer in your application state.** Blood 0.0.25 rejects unrelated code when any part of the state stores a function. That is why `highlight` takes it each time.

## Keyboard

| Key | Result |
| --- | --- |
| Tab, Shift+Tab | Indent, outdent. |
| Escape, then Tab | Leave the editor. |
| Ctrl+Z, Ctrl+Y | Undo, redo. |
| Ctrl+/ | Comment. |
| Ctrl+D | Duplicate. |
| Alt+Up, Alt+Down | Move the line. |
| Ctrl+M | Fold or unfold. |
| Ctrl+] | Jump to the matching bracket. |

## Limits

Use a monospace font. Each character takes one cell, so wide characters do not line up. There is one caret, one diagnostic and 128 colored spans per line. Input methods are covered by scene tests and were not tried with a real one here.

[Tests](../../examples/gallery/editor_tests.blood) · [Window, speech and cost checks](../desktop-checks.md)
