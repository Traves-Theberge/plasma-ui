# Time Field

`TimeEntry` edits a time of day in separate parts, with 12- or 24-hour entry, optional seconds and limits. Open **Slider & Toggle → More → Time Field**, or read the [demo](../examples/gallery/time_entry.blood).

```blood
let quiet = plasma.TimeEntry.new("Quiet from",plasma.TimeSpec {
    twelve: true,earliest: 64800,latest: 21600
})
let _ = quiet.set(79200)
```

Times are seconds after midnight. Both limits are allowed values. An earliest time later than the latest one describes a range across midnight, as in this example from 6:00 PM to 6:00 AM.

## Use it

Call `quiet.render(mut v,key,p,send)` in a view and pass events to `quiet.handle(event,root,mut cmds)`, where `root` is the ID of that render call. Read `value()` when `handle` returns true. It is `.None` while the time is incomplete, invalid or outside the limits. `text()` returns the time for display and `problem()` returns the message under the field.

Use `configure` to switch between 12 and 24 hours or show seconds. The time is kept.

## Keyboard

| Key | Result |
| --- | --- |
| Digits | Fill a part, then move to the next one. |
| Up / Down | Change a part. A complete time rolls over, so one minute after 11:59 AM is 12:00 PM. |
| A / P | Choose AM or PM, from the period button or while typing. |
| Paste | A whole time such as “2:30 PM” fills every part. |

## Limits

The field has no date and no time zone. The parts keep clock order in right-to-left layouts. The AM and PM labels are not translated.

[Tests](../examples/gallery/time_entry_tests.blood) · [Window, speech and cost checks](picker-checks.md) · [Source](../plasma/time_entry.blood)
