# Plot

Use the plot helpers to build a chart that [Chart](chart.md) does not cover. They provide scales, marks and hit testing for a Blood canvas.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, samples: [f32], p: plasma.Palette) {
    let y = plasma.PlotLinear.fit(samples, 90.0, 10.0)
    let x = plasma.PlotBand { count: samples.len, end: 240.0 }
    v.canvas_static("wave", ui.Size { w: 240.0, h: 100.0 }) { mut c =>
        for i in 1..samples.len {
            let a = ui.canvas.Pt.new(x.center(i-1), y.map(samples[i-1]))
            let b = ui.canvas.Pt.new(x.center(i), y.map(samples[i]))
            plasma.PlotMark.Line.paint(mut c, a, b, ui.Color.from_rgb(p.accent, 1.0))
        }
    }
    v.describe_image("Waveform")
}
```

## API and states

| Helper | Use |
| --- | --- |
| `PlotLinear.fit` | Make a scale from the finite values and the two ends of the axis. |
| `PlotLinear.map` | Turn a value into a position. Values outside the scale stop at its ends. |
| `PlotLinear.ticks` | Get rounded axis values in steps of 1, 2 or 5. Allocates, so call it when data changes. |
| `PlotBand.center` / `nearest` | Place evenly spaced samples and find the one under the pointer. |
| `plot_nearest` | Find the closest of several irregular points. |
| `PlotMark.paint` | Draw a `Line`, `Area`, `Bar`, `Point` or `Rule`. Lines can be dashed. |

Swap the start and end of a scale to reverse it, as with a vertical axis or a right-to-left layout. Skip a segment when either sample is missing. Marks with a position that is not finite are not drawn.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Skip the plot, unless the application adds input. |

## Accessibility

Name the canvas with `describe_image`. If people can inspect samples, add keys and a readout as [Chart](chart.md) does.

**Use** one scale for series that people compare. **Avoid** measuring or allocating while drawing.

[Tests](../../examples/gallery/plot_tests.blood) · [Source](../../plasma/plot.blood)
