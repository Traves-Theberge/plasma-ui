# Stepper

Show an ordered process. Each `StepItem` needs a stable unique key and a nonblank label. Set its state to Upcoming, Current, Complete or Error. The application decides which step is current and which steps allow visits.

From the [tested setup demo](../examples/gallery/stepper.blood).

```blood
plasma.stepper(mut v,"setup",items,plasma.StepperSpec { vertical: s.vertical,navigate: s.navigate,disabled: s.disabled },p,|i| send(.Visit(i)))
```

By default steps are static. Enable `navigate` and mark individual items `allowed` for keyboard and pointer navigation. Tab and Shift+Tab visit allowed steps. Space or Enter requests the focused zero-based index. Disabled controls skip Tab. Recheck permission in the application handler.

A ring, arrow, check or alert accompanies each visible status word. Localize the four words in `StepperSpec`. Each target exposes its status and the current step is selected. Horizontal steps share the row width and follow text direction. Use vertical layout for long names or many steps. Empty or duplicate keys suppress the control.

[Fake-shell tests](../examples/gallery/stepper_tests.blood) cover both layouts and keyboard permissions. See the [shared window, speech and cost checks](example-checks.md).
