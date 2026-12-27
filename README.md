# Plasma UI 0.2.0

**[Track progress](docs/PROGRESS.md)** · See the current checklist, upcoming milestones, decisions on hold and verification history. Run `./scripts/check-parity` for the latest local counts and next action.

[Plasma](plasma/package.blood) is a GPUI-style native desktop library and a Blood 0.0.24 R&D project. The [gallery](examples/gallery/main.blood) and Input Overlay exercise its public API and expose gaps in Blood's package and native UI support. Applications own the state, event loop and effects. Plasma draws into a Blood `ui.View<Msg>` and sends the application's typed messages.

[Definition of done and roadmap](docs/PARITY.md) · [Project rules](AGENTS.md) · [Public API](docs/api.md) · [Linux and consumer notes](docs/consumer.md) · [Dark and light screenshots](docs/screenshots/README.md) · [Implementation](plasma/controls.blood)

See the [design and performance guidance](AGENTS.md#design-and-performance) for how Haiwire, Jawjack and LinX inform Plasma's visual style.

## Try the current controls

Run `./run.sh` from this checkout with the [Linux prerequisites](#build-and-run-the-example). Open **Focus trap**. Choose **Open shortcuts** and press Tab. Open a group, then use Escape twice to return to the launcher. Try **Browse** to cycle inside the page while leaving other controls available to the pointer.

![Keyboard focus on a group in the shortcuts panel](docs/screenshots/focus/dark-modal.png)

The twelve component pages include live examples and Blood snippets. Choose Dark, Light or High contrast in Appearance and try either density.

- **Checkbox** starts with one editable option selected. Press Space on Select all, then Tab through the two choices. Protected files stays disabled.
- **Text field** switches between help and a validation error as you clear and refill the name. **Status** demonstrates polite updates. The [accessibility checks](docs/semantics.md) cover the gallery and a private Linux accessibility client.
- **Keyboard navigation** lets you try a tool strip with one Tab stop. Press Ctrl+K, use the arrows to skip Erase and choose a tool with Enter. Switch to automatic activation, reverse the horizontal layout or try vertical movement. Alt+M selects Move. See the [keyboard checks](docs/keyboard.md).
- **Focus management** lets you disable or remove a sample view. Open Manage beside Projects, choose Disable view, and press Delete on Archive. Focus moves back to Inbox. Choose Restore all to reset the list. In narrow windows the sidebar calls this page Focus manager.
- **Segmented control** lets you pick one of three OBS plugin versions. Left and Right move the choice and focus together.
- **Switch** lets you turn on Session active. It locks the Keyboard row and keeps its checked value visible. Turn the session off to edit the setting again.
- **Device picker** searches 128 synthetic names. Open Keyboard and type `clavier`, press Down then End, and check the final event suffix. Try the wheel or Page Up and Page Down. Enter selects and Escape cancels.
- **Confirmation** opens a warning dialog with Cancel focused. Tab cycles between actions. Only Start test accepts, and the example uses simulated input.

The [Input Overlay example](docs/sessions.md) combines controls in an offline session. Edit the source, choose simulated inputs and start the activity chart. The demo never opens a device or connects to OBS.

Resize the gallery down to 480 × 470. Narrow windows keep the labelled sidebar, move Appearance hints below each control and stack the simulated inputs. Both densities retain full switch descriptions. See the [paired gallery captures](docs/screenshots/tightening/README.md).

The [API guide](docs/api.md) covers focus handling, disabled controls, form feedback and activity charts. See the [consumer notes](docs/consumer.md#component-migration-map) for the next overlay pin, remaining gaps and measurements.

## Use Plasma in a Blood package

**0.2.0 is local.** The [gallery manifest](examples/gallery/package.blood) uses `Dep { name: "plasma" }` in this workspace. The workspace lists both `plasma` and `examples/gallery`. This is the supported way to develop the library and example together. Git consumers can only resolve revisions that exist in Git. The 0.2.0 manifest alone does not create a Git release.

Add these entries to the consuming package's `deps` array. Replace the example URL with the absolute path to your local Plasma Git clone. This example uses the existing Git revision of Plasma 0.1.0. The package lives in the repository's `plasma` subdirectory. The application uses Blood's UI types directly and grants the native callback to `ui` alone.

```blood
Dep { name: "plasma", source: .Git {
    url: "/absolute/path/to/plasma-ui",
    rev: "1771878ac298af335713c837e619cc9ba0d2c393", path: "plasma"
} }
Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
```

Use the official Blood packages or set `BLOOD_PKG_OFFICIAL_REPO` consistently to an absolute local Git checkout containing the v0.0.24 tag. Run `blood pkg lock` once, keep the generated `package.lock` with your application, then run `blood pkg info plasma` and `blood check`. A fresh consumer with a lock uses `blood pkg fetch`. Blood records the manifest version, exact commit and package tree hash. An exact Git tag can replace `rev` once one exists. There is no public release tag from this work.

Input Overlay uses a checksum-verified local 0.2.0 snapshot from before this tightening pass. The existing snapshot still works. The updated sources have different checksums. Its last Git pin was 0.1.0. Use the full Plasma revision and `path: "plasma"` for Git consumers, regenerate the lock and verify the resolved version and hash. See the [migration checklist](docs/consumer.md#next-pin-for-input-overlay).

```blood
namespace demo

pub enum Msg { Flip }
pub struct State { enabled: bool = false }

pub fn draw(s: State, mut v: ui.View<Msg>) {
    let p = plasma.Palette {}
    plasma.setting(mut v, "save", "Auto save", s.enabled, p, .Flip)
}
```

Handle `.Flip` in the application's update function. See [state and messages](examples/gallery/model.blood) and [working examples](examples/gallery/examples.blood). On Linux, Blood 0.0.24 checks the external packages but rejects this machine’s wgpu-native headers outside the external UI package. See the [verified limitation and workaround](docs/consumer.md) before building a desktop executable.

## Build and run the example

From a clean checkout with the prerequisites installed, run one command.

```sh
./run.sh
```

The example targets Linux x86-64. It needs Bash, Git, [Blood 0.0.24](https://github.com/anomalyco/blood/releases/tag/v0.0.24), a trusted matching [source checkout](https://github.com/anomalyco/blood/tree/v0.0.24), Clang 19+, a Vulkan driver, wgpu-native v29 and the [Linux UI development libraries](https://github.com/anomalyco/blood/blob/v0.0.24/pkg/ui/README.md#add-it-to-a-project). Nothing is downloaded by the launcher.

- Blood can be on PATH or in `$HOME/.blood/bin`. Set `BLOOD_SOURCE` to the trusted v0.0.24 source root. With no override, the launcher checks `build/blood-0.0.24`, `build/blood` and `$HOME/git/blood-lab/blood-0.0.24` in order. For Git checkouts it requires the locked commit `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`. The launcher selects the toolchain for its own processes and leaves the global default alone.
- Use system wgpu-native or set `BLOOD_CC` to your Clang wrapper. The bundled wrapper finds `build/wgpu-native`, then `$HOME/git/blood-lab/tools/wgpu-native`, with `include/webgpu/webgpu.h` and `lib/libwgpu_native.so`.
- `./run.sh --build` compiles without opening a window. `./run.sh --rebuild` refreshes the executable after changing dependencies. `PLASMA_BACKEND=x11 ./run.sh` selects XWayland when available.

![Narrow gallery with a searchable sidebar and Appearance controls](docs/screenshots/tightening/after-dark.png)

## Verify

The workspace and lockfile target Blood 0.0.24. For direct commands while a different toolchain is the machine default, select the installed version in your shell. Run builds and suites one at a time under the [shared Blood lock](AGENTS.md#scope-and-approval).

```sh
export PATH="$HOME/.blood/bin:$PATH" BLOOD_TOOLCHAIN=0.0.24 BLOOD_TOOLCHAIN_AUTO=0
blood --version
blood --frozen pkg fetch --offline
blood check
blood lint plasma
blood lint examples/gallery
```

A cold cache needs `blood pkg fetch` before the offline check. For local-only package resolution, set `BLOOD_PKG_OFFICIAL_REPO` to the matching Git checkout before the first fetch and use that setting consistently.

The [parity audit](docs/PARITY.md) defines completion. After updating a capability or the [current checklist](docs/PROGRESS.md), run `./scripts/check-parity --update` to rebuild the counts and milestone tables. Run `./scripts/check-parity` to verify the results and evidence links. See the [focus trap](docs/focus.md) and [focus management checks](docs/management.md) for the release allocation probe and private native tests.

The [idle audit](docs/idle.md) explains the window wakeups and the static-scene regression check. To count real presentations in an isolated X11 session, build a release gallery with `scripts/native/build plain`, then run `scripts/native/idle/run --gallery build/native/plain` under the shared Blood lock.

For the [Linux rendering and accessibility audit](docs/native.md), use the optional probes in `scripts/native/`. They build temporary copies of the host. The normal library and gallery have no profiling hooks. [Keyboard focus captures](docs/screenshots/native/README.md) show both themes.

The [filtering follow-up](docs/filtering.md) covers the native allocation regression check, the cost of opening a picker and the isolated AT-SPI client test. The gallery uses the [model-owned editor](docs/api.md#searchable-device-lists). The normal Linux host still leaves screen-reader delivery disabled.

```sh
./scripts/test-package
./run.sh --test
./run.sh --headless-render build/gallery.png --frames 3
```

The package test needs jq, the local Blood Git checkout and the selected Plasma commit. By default it checks the current commit. It uses a disposable bare clone, reads that commit's version and gallery, checks tag resolution in a fresh cache, compares fetched sources with the commit and typechecks the standalone consumer. Use `./scripts/test-package HEAD --native` to exercise the resolved library on Linux.

`./run.sh --test` uses the current workspace and covers the gallery model, keyboard and pointer interaction, accessible state, timer resets and theme contrast. It also checks Blood heap allocations after warm-up for the demo and the four overlay control examples with a fake shell.

The [session report](docs/sessions.md) includes both themes, overlay comparisons and a [repeatable release probe](docs/sessions.md#repeating-the-gallery-update-check) for the combined example.

For an additional compatibility check, run `./scripts/test-overlay` with a trusted local Input Overlay checkout. The default path is `$HOME/git/input-overlay-blood/blood`. This optional check requires jq, Xvfb, XTest, X11 development headers, ImageMagick 7 and a C compiler. It verifies the [consumer’s locked Blood packages](docs/consumer.md#local-020-compatibility-check) offline, so the packages must already be cached. It runs the app against the local library in a temporary workspace and leaves the consumer and its snapshot unchanged.
