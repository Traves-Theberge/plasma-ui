# Plasma UI

A small native desktop component library for [Blood](https://github.com/anomalyco/blood). Plasma builds on Blood’s `ui` and `ui.kit`. Components take their state from your model and send typed messages back to your app.

[**Browse the components**](plasma/controls.blood) · [**Explore the gallery source**](gallery/main.blood)

![Plasma UI on Linux showing a bar chart with highlighted peaks, three settings and a reset button](docs/gallery.png)

## Try the gallery

Use the switches to change the plot, hide the time labels or highlight peaks. Press Tab to focus a control and Space to activate it. Reset restores the defaults.

The gallery is experimental and has been tested on Linux x86-64 with Blood 0.0.23. You need Bash, Git, the [Blood compiler](https://github.com/anomalyco/blood/releases/tag/v0.0.23) and the [native UI dependencies](https://github.com/anomalyco/blood/blob/v0.0.23/pkg/ui/README.md#add-it-to-a-project), including wgpu-native v29 and a Vulkan driver.

```sh
git clone https://github.com/joenilan/plasma-ui.git
cd plasma-ui
git clone --depth 1 --branch v0.0.23 https://github.com/anomalyco/blood.git build/blood
./run.sh
```

If you already have the Blood 0.0.23 source, skip the second clone and set `BLOOD_SOURCE` to its root directory. For a custom wgpu-native installation, follow [Blood’s Clang wrapper instructions](https://github.com/anomalyco/blood/blob/v0.0.23/pkg/ui/README.md#linux-install-wgpu-native-outside-the-system-search-paths) and export `BLOOD_CC` before running the gallery.

### Why a source checkout?

The compiler can check the locked packages directly. On Linux, Blood 0.0.23 rejected the external UI package’s native assembly and headers outside the package directory during linking. The launcher builds the trusted UI sources as local workspace members in a temporary directory. It leaves the original source and package cache untouched. The gallery executable is written to `build/gallery`.

## Components

- `plasma.setting` makes the entire row a switch with one keyboard focus target. Pass a stable key, its visible label, the current value, a palette and a message.
- `plasma.status` pairs a colored indicator with a text label.
- `plasma.Palette` sets the colors for the settings rows. Override individual fields to match your app.

Inside a draw function with a view named `v` and a `Msg.Highlight` message, use the setting like this.

```blood
let colors = plasma.Palette { accent: 0x77e0c0 }
plasma.setting(mut v, "peaks", "Highlight peaks", s.highlight, colors, Msg.Highlight)
```

The [gallery](gallery/main.blood) shows how to handle the message and redraw the chart. The chart and its sample data belong to the example.

## Development

```sh
blood check
blood lint plasma
blood lint gallery
./run.sh --test
./run.sh --headless-render build/gallery.png --frames 3
```

The tests exercise state changes and reset behavior. Headless rendering still needs the graphics dependencies. The API may change while the library is in development.
