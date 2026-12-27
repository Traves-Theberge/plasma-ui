# Plasma UI

A GPUI-style native desktop framework for [Blood](https://github.com/anomalyco/blood). Plasma draws controls into a `ui.View<Msg>` and sends typed messages back to your application. Your application owns the state, window and effects.

**Plasma 0.2.0** · **Blood 0.0.24** · Linux x86-64 · Experimental

[Run the gallery](#build-and-run-the-example) · [Add Plasma to an app](#use-plasma-in-a-blood-package) · [API guide](docs/api.md) · [Screenshots](docs/screenshots/README.md) · [Progress](docs/PROGRESS.md) · [Roadmap](docs/PARITY.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/gallery-light.png">
  <img src="docs/gallery.png" alt="Plasma’s component gallery with a searchable sidebar, theme and density settings, color swatches and switches" width="820">
</picture>

The [gallery](examples/gallery/) is a working consumer of the [library](plasma/). Each component page pairs an interactive example with the Blood code behind it. Choose dark, light or high contrast, then switch between regular and compact density.

Haiwire inspires the charcoal surfaces and cyan focus rings, Jawjack the lilac accents and LinX the compact groups of controls. See the [design guidance](AGENTS.md#design-and-performance).

## Explore the controls

| Mixed selection | Keyboard navigation |
| --- | --- |
| [![Select all with one file type checked and one locked](docs/screenshots/semantics/after/dark-checkbox.png)](docs/screenshots/semantics/after/dark-checkbox.png) | [![Keyboard focus moves independently of the selected tool](docs/screenshots/keyboard/light-manual.png)](docs/screenshots/keyboard/light-manual.png) |
| Press Space on **Select all**. Tab skips the disabled option. | Press Ctrl+K and use the arrows. Enter selects the focused tool. |

- **Forms** include labeled inputs, validation feedback, disabled settings, segmented choices and searchable lists. Try filtering the device picker with `clavier`.
- **Focus** examples cover nested dialogs, focus return after removal, roving keyboard focus, shortcuts and right-to-left movement.
- **Input Overlay** combines an activity chart, settings and a source editor in an offline simulation. It never opens an input device or sends network traffic.

| [Dark session preview](docs/overlay.png) | [Light session preview](docs/overlay-light.png) |
| --- | --- |
| ![Dark simulated input session](docs/overlay.png) | ![Light simulated input session](docs/overlay-light.png) |

## Build and run the example

With the [Linux prerequisites](#linux-prerequisites) installed, start the gallery from the repository root.

```sh
./run.sh
```

Use `./run.sh --build` to compile without opening a window. Use `./run.sh --rebuild` after changing native dependencies. Set `PLASMA_BACKEND=x11` to select X11 or XWayland.

### Linux prerequisites

- Install [Blood 0.0.24](https://github.com/anomalyco/blood/releases/tag/v0.0.24), Bash, Git, Clang 19 or newer, a Vulkan driver, wgpu-native v29 and the [Linux UI development libraries](https://github.com/anomalyco/blood/blob/v0.0.24/pkg/ui/README.md#add-it-to-a-project).
- Put `blood` on your PATH or in `$HOME/.blood/bin`. Set `BLOOD_SOURCE` to the absolute path of a trusted [Blood v0.0.24 checkout](https://github.com/anomalyco/blood/tree/v0.0.24). The pinned commit is `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`. The [launcher](scripts/blood-env) also looks in `build/blood-0.0.24`, `build/blood` and `$HOME/git/blood-lab/blood-0.0.24`.
- For the bundled Clang wrapper, place the wgpu-native header at `build/wgpu-native/include/webgpu/webgpu.h` and the library at `build/wgpu-native/lib/libwgpu_native.so`. The wrapper also checks `$HOME/git/blood-lab/tools/wgpu-native`. A system install or your own `BLOOD_CC` wrapper also works if it provides the same renderer.

For a fresh setup with the compiler and native libraries already installed, clone Plasma and the matching Blood sources together.

```sh
git clone https://github.com/joenilan/plasma-ui.git
cd plasma-ui
git clone --depth 1 --branch v0.0.24 https://github.com/anomalyco/blood.git build/blood-0.0.24
./run.sh
```

The launcher selects the compiler for its child processes and downloads nothing. It stages the matching Linux UI sources in a temporary workspace because Blood restricts native headers outside external packages. See the [native build notes](docs/consumer.md#current-blood-0024-workspace).

## Use Plasma in a Blood package

Add these entries to the application's `deps` array in `package.blood`. The [tested Git revision](docs/consumer.md#verified-git-dependency) identifies Plasma 0.2.0. The package lives in the `plasma` subdirectory. The application grants native access directly to Blood's UI package.

```blood
Dep { name: "plasma", source: .Git {
    url: "https://github.com/joenilan/plasma-ui.git",
    rev: "83417068f1538f90747603e361b09aa798187ba3", path: "plasma"
} }
Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
```

Run `blood pkg lock`, inspect `blood pkg info plasma` and run `blood check`. Keep `package.lock` with the application. Use `blood pkg fetch` on a fresh checkout. Inside this workspace the [gallery manifest](examples/gallery/package.blood) uses `Dep { name: "plasma" }` instead.

Here is a switch that sends a message when activated.

```blood
namespace demo

pub enum Msg { Flip }
pub struct State { enabled: bool = false }

pub fn draw(s: State, mut v: ui.View<Msg>) {
    let p = plasma.Palette {}
    plasma.setting(mut v, "save", "Auto save", s.enabled, p, .Flip)
}
```

Handle `.Flip` in the application's update function and draw again with the new value. See the [gallery model](examples/gallery/model.blood), [examples](examples/gallery/examples.blood) and [migration notes](docs/api.md#migrating-from-010).

## Project status

The [progress tracker](docs/PROGRESS.md) records every verified checkpoint. The [parity audit](docs/PARITY.md) defines completion and orders the work. Run `./scripts/check-parity` to see the current task without compiling Blood.

- **Accessibility** includes named fields, mixed states, live announcement decisions and keyboard focus management. An isolated Linux host exercises AT-SPI. Stock Blood still disables screen-reader delivery. [See the evidence and limits](docs/semantics.md).
- **Performance** is checked with release builds, idle presentation counts and allocation probes. The [measurements](docs/semantics.md#performance) distinguish scene updates from GPU and display latency.
- **Consumers** can pin the Git revision above. Input Overlay still uses an earlier, checksum-verified snapshot. The [consumer guide](docs/consumer.md) explains compatibility and the remaining migration.

## Verify

Select the matching toolchain with `source scripts/blood-env`. On a cold cache run `blood pkg fetch` before the offline check. To use a local source mirror, set `BLOOD_PKG_OFFICIAL_REPO` to the trusted Blood Git checkout consistently from the first fetch.

```sh
source scripts/blood-env
blood --frozen pkg fetch --offline
blood check
blood lint plasma
blood lint examples/gallery
./run.sh --test
./scripts/check-parity
./scripts/test-package HEAD
```

The package check needs jq and a matching Blood Git checkout. Add `--native` after the revision to build the resolved package with the Linux staging helper and exercise it on private Xvfb. The [native prerequisites](docs/native.md#repeat-locally) also apply. The optional `./scripts/test-overlay` checks a trusted local Input Overlay checkout using a temporary copy.

See the [idle audit](docs/idle.md) for the static-scene regression check and the [native probes](docs/native.md) for rendering and accessibility tests. Follow the [project rules](AGENTS.md) for the shared Blood lock and review process. The [screenshot guide](docs/screenshots/README.md) explains how to refresh the gallery captures.
