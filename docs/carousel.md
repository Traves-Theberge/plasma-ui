# Carousel

`Carousel` shows one slide at a time, with previous and next buttons, a marker for each slide and optional playback. Open **Slider & Toggle → More → Carousel**, or read the [demo](../examples/gallery/carousel.blood).

```blood
let deck = plasma.Carousel.new([
    plasma.CarouselSlide { key: 10,label: "Input" },
    plasma.CarouselSlide { key: 20,label: "Mixer" }
],false,5_000_000_000)
```

The second argument wraps from the last slide to the first. The third is the time per slide in nanoseconds. Leave it out for a carousel that never moves by itself. Keys must be unique and above zero. A deck with invalid slides stays empty.

## Draw it

In one column, call `deck.open_slide(mut v,box)`. If it returns a group, draw the content for `deck.current()`, close the group with `v.end`, then call `deck.controls(mut v,p,send)`. Only the current slide is built.

Pass events to `deck.handle(event,root,mut cmds)`, where `root` is that column's ID. If a step disables the button that was pressed, focus moves to the markers. `deck.take_announcement()` returns the slide to announce, such as “Mixer, slide 2 of 4”.

## Playback

After each scene step, call `deck.settle(scene,root,now,reduced)`. Call `deck.advance(now)` before drawing, and join `deck.wakeup()` with the window's other deadlines.

- A pointer over the carousel or focus inside it holds the slide. Leaving gives the slide its full time again.
- **Pause** stops playback until **Play** is pressed.
- With reduced motion, slides only change by hand.
- Automatic changes are never announced.

## Keyboard

| Key | Result |
| --- | --- |
| Tab | Previous, markers, Next, then Pause or Play. |
| Left / Right on the markers | Change slide. Right-to-left layouts reverse them. |

## Limits

Each marker takes 28 points, so keep the deck small. Slides do not animate, and swiping is not supported.

[Tests](../examples/gallery/carousel_tests.blood) · [Window, speech and cost checks](settings-checks.md)
