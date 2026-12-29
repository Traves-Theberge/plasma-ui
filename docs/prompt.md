# Prompt

These controls write a prompt and show what goes with it. Open **Slider & Toggle → More → Prompt**, or read the [demo](../examples/gallery/prompt.blood).

```blood
let spec = plasma.PromptInput { running }
spec.render(mut v,"prompt",width,draft,files.view_of(),p,|e| send(.Prompt(e)))
```

## Prompt Input

`PromptInput` joins a multiline draft, [attachments](attachment.md), Submit and Stop. Before the scene handles an event, call `prompt_input(mut draft,mut scene,root,event)` and stop if it returns true. After each scene step, settle the draft at `prompt_field(root)`.

Enter submits and Shift+Enter adds a line. Enter does not submit while an input method is composing. Check `ready` again when you receive `Submit`, then clear the draft. Attachment names must be unique.

## Suggestions, context and models

- `suggestions` draws short actions as one Tab stop. Left and Right move between them. Pass the controls before and after so Tab can leave.
- `ContextUsage` shows used and total amounts with a breakdown. It warns from 90 percent, when full, when over and when the limit is unknown.
- `ModelSelector` groups models by provider, with search. An entry with a `reason` is disabled and shows why. Escape closes it and returns focus.

## Sources and citations

`sources` lists references under their groups. `InlineCitation` puts a numbered button in the text. `preview` shows the source below the line and Escape returns to the number. Your application opens the link.

## Checkpoint

`Checkpoint` names a saved version. Restore asks first, with Cancel focused. `handle` returns true once, when the restore is confirmed. Your application restores the version.

## Limits

Model search ignores case for ASCII letters only. The model list does not scroll by itself, so put a long one in a [Scroll Area](scroll-area.md). Labels and warnings are in English.

[Tests](../examples/gallery/prompt_tests.blood) · [Window, speech and cost checks](agent-checks.md)
