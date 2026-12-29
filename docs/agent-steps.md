# Agent steps

`Task`, `Plan`, `ToolCall`, `Queue`, `Reasoning` and `chain_of_thought` show work that your application runs. They never start work, measure time or make up text. Open **Slider & Toggle → More → Agent Steps**, or read the [demo](../examples/gallery/agent.blood).

```blood
let build = plasma.Task { title: "Build",status: .Failed,detail: "The linker stopped." }
build.render(mut v,"build",open,p,|e| send(.Build(e)))
```

## Task and Plan

A `Task` is Pending, Running, Done, Failed or Cancelled. Press its header to show the detail and progress. A failed task adds Retry. Your application keeps `open` and handles `Toggle` and `Retry`.

`Plan` shows tasks in order with a count of finished ones. Change `tasks`, then call `refresh`. The list is one Tab stop. Up, Down, Home and End move, and Enter or Space opens the details below the list. `handle` returns the index of a task to retry.

## Tool and confirmation

`ToolCall` shows a tool's input, output and state. While it is awaiting approval it shows Approve and Deny. `handle` returns true once, when that decision is made. Read `status`, then run the tool or skip it. Late or repeated decisions return false.

## Queue

Give each `QueueItem` a stable key. Each row has buttons to move it up, move it down or cancel it, and Alt+Up and Alt+Down also move it. After a cancel, focus goes to the next row, then the previous one, then the fallback you pass to `handle`.

## Reasoning and Chain of Thought

`Reasoning` folds a text and its steps under a duration, or “Thinking…” while `streaming` is set. `chain_of_thought` draws steps without the fold. Pass summaries that are meant to be shown.

## Limits

State names and button labels are in English. A plan draws every task, so keep it short. New states are not spoken by themselves. Use [live announcements](api.md#live-announcements) for the ones that matter.

[Tests](../examples/gallery/agent_tests.blood) · [Window, speech and cost checks](agent-checks.md)
