# Rating

Draw a whole-star score. The application owns the value and supplies the localized description. Zero means unrated. Empty stars have outlines and selected stars have solid triangle fills.

From the [tested review demo](../examples/gallery/rating.blood), where `score` is the spoken value, for example “3 of 5”.

```blood
plasma.rating(mut v,"rating","Sound quality",s.value,score,
    plasma.RatingSpec { disabled: s.disabled,read_only: s.read_only },p,|n| send(.Set(n)))
```

Tab reaches one range. Up and Right increase the score, Down and Left decrease it. RTL reverses the horizontal keys. Home picks one and End picks the maximum. Press the selected star again, Delete or Backspace to clear. Space or Enter selects one from zero or clears a selection. Set `clearable` to false to keep a selection.

Read-only scores are static. Disabled scores skip Tab. The application should format the bounded value and reject stale edits. A count of zero hides the control. Counts above twelve clamp to twelve because each star uses ten of the 128 triangles available per Blood 0.0.25 canvas. Reserve one control width per star.

[Fake-shell tests](../examples/gallery/rating_tests.blood) cover keys, pointer selection, the accessible description and passive modes. See the [shared window, speech and cost checks](example-checks.md).
