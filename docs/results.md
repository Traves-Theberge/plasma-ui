# Results

`StackTrace`, `TestResults`, `Terminal`, `Subagent` and `Trace` show what a run produced. Open **Slider & Toggle → More → Results**, or read the [demo](../examples/gallery/results.blood).

```blood
let output = plasma.Terminal.new(200)
output.append("Checking gain\n")
output.finish(1)
output.render(mut v,"output",p,|e| send(.Output(e)))
```

Keep each value in state and send its events to `handle`. The lists show a few rows at a time and are one Tab stop. Use the arrows, Home, End or the wheel to move, and Enter to choose a row.

- **StackTrace** lists frames in call order. Library frames are hidden until you press Libraries. `Open` carries the frame key. Opening the file and copying the trace are up to your application.
- **TestResults** groups tests by suite, counts them and can show only failures. Choose a test to read its failure. `Rerun` is a request to your application.
- **Terminal** keeps the last lines you allow. It follows new output until the reader moves up. A carriage return replaces the line and color codes are removed. `Copy` asks for `line(selected)`. Connect it to the clipboard.
- **Subagent** shows a name, task, state, progress and result. `Open` and `Stop` are requests to your application.
- **Trace** draws spans on a shared time scale in milliseconds. A child is named after its parent, for example “Mix / Load”.

## Limits

`Terminal` only shows output. It does not run a process, accept typing or draw colors, and one line has no length limit. Selection is by whole line. New output is not spoken by itself. When a row is open, Orca reads the visible rows as well as the chosen one. Labels are in English.

[Tests](../examples/gallery/results_tests.blood) · [Window, speech and cost checks](agent-checks.md)
