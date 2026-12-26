# Plasma UI

A small native desktop component library for [Blood](https://github.com/anomalyco/blood). Plasma builds on Blood’s `ui` and `ui.kit`. Components take their state from your model and send typed messages back to your app.

[**Browse the components**](plasma/controls.blood) · [**Explore the gallery source**](gallery/main.blood)

![Plasma UI on Linux with a searchable sidebar and a live Appearance pane](docs/gallery.png)

## Try the gallery

Open **Appearance** to change the theme, accent, density, sidebar icons, status bar and setting descriptions. The changes apply across the gallery until you close it. Filter components in the sidebar, try a control and see the Blood code behind it. **Reset** restores just the current page.

The gallery is experimental and has been tested on Linux x86-64 with Blood 0.0.23. You need Bash, Git, the [Blood compiler](https://github.com/anomalyco/blood/releases/tag/v0.0.23) and the [native UI dependencies](https://github.com/anomalyco/blood/blob/v0.0.23/pkg/ui/README.md#add-it-to-a-project), including wgpu-native v29 and a Vulkan driver.

```sh
git clone https://github.com/joenilan/plasma-ui.git
cd plasma-ui
git clone --depth 1 --branch v0.0.23 https://github.com/anomalyco/blood.git build/blood
./run.sh
```

If you already have Blood 0.0.23 sources, set `BLOOD_SOURCE` to their root directory or link that directory to `build/blood` instead of cloning again. For wgpu-native outside system directories, link its installation directory to `build/wgpu-native` so the launcher can find `include/webgpu/webgpu.h` and `lib/libwgpu_native.so`. Alternatively, export `BLOOD_CC` with your [Clang wrapper](https://github.com/anomalyco/blood/blob/v0.0.23/pkg/ui/README.md#linux-install-wgpu-native-outside-the-system-search-paths).

The launcher finds Blood on PATH or in `~/.blood/bin` and reuses the existing binary between edits. Run `./run.sh --rebuild` after changing toolchains, dependencies or native libraries. On Wayland, `PLASMA_BACKEND=x11 ./run.sh` selects XWayland when available.

### Why a source checkout?

The compiler can check the locked packages directly. On Linux, Blood 0.0.23 rejected the external UI package’s native assembly and headers outside the package directory during linking. The launcher builds the trusted UI sources as local workspace members in a temporary directory. It leaves the original source and package cache untouched. The gallery executable is written to `build/gallery`.

## Components

| Component | API |
| --- | --- |
| Push button | `plasma.button` with primary, normal, quiet and danger variants |
| Checkbox | `plasma.checkbox` |
| Two-option segmented control | `plasma.choice` |
| Switch | `plasma.setting` or `plasma.setting_row` for a label with help text |
| Text field | `plasma.field_style` with Blood's `v.field` |
| Status indicator | `plasma.status` with a colored dot and label |

Inside a draw function with a view named `v` and a `Msg.Flip` message, the switch takes its value from application state.

```blood
let colors = plasma.Palette { accent: 0x77e0c0 }
plasma.setting(mut v, "save", "Auto save", s.enabled, colors, Msg.Flip)
```

See the [live examples](gallery/examples.blood) and [message handlers](gallery/model.blood). The gallery uses a neutral dark palette by default. Start with `plasma.Palette.light()` for a light interface.

## Development

```sh
blood check
blood lint plasma
blood lint gallery
./run.sh --test
./run.sh --headless-render build/gallery.png --frames 3
```

The tests exercise state changes and reset behavior. Headless rendering still needs the graphics dependencies. The API may change while the library is in development.
