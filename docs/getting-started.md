# Get started with Plasma

Use this guide to add Plasma to a new Blood app and open a window that shows it beside Blood's own `ui.kit`. It covers Linux x86-64, the only platform tested. See [component coverage](coverage.md) for what Plasma includes and what you would build yourself.

## What you get

| | |
| --- | --- |
| Access | [github.com/joenilan/plasma-ui](https://github.com/joenilan/plasma-ui) is public. Cloning or depending on it needs no invitation or token. |
| Version | Plasma 0.2.0, following the `main` branch. Update when you choose with `blood pkg update plasma`. |
| Toolchain | Built for Blood 0.0.24. It also passes the [0.0.25 checks](#blood-0025) below. |
| License | None has been published. Ask the owner before redistributing Plasma or shipping it in a product. |
| Stability | Experimental, with [no compatibility promise](#versions-and-stability). |

`main` has buttons, switches, checkboxes, segments, labeled fields, searchable selects, sliders, toggles, popovers, dialogs, dragging, theme tokens and keyboard focus tools. Other guides may still call some of these local or working-tree features. They are now on `main`. Alert Dialog is unfinished. The [Rust port](../rust/README.md) is a separate library in progress.

## Prepare Linux

Install Blood, Clang 19 or newer, a Vulkan driver and the [Linux UI development libraries](https://github.com/anomalyco/blood/blob/v0.0.24/pkg/ui/README.md#add-it-to-a-project).

You also need wgpu-native v29, and **where you install it matters**. Put the headers at `/usr/local/include/webgpu/` and `libwgpu_native.so` in `/usr/local/lib`. Blood rejects headers from a private folder when `ui` is an external package. If `/usr/local/lib` is not on your loader path, run the app with `LD_LIBRARY_PATH=/usr/local/lib`.

If you cannot install it system-wide, use the [staged build](#build-without-a-system-install).

## Create the app

Make a folder with these three files.

`workspace.blood`:

```blood
Workspace {
    toolchain: "0.0.24"
    members: ["demo"]
}
```

`demo/package.blood`:

```blood
Package {
    name: "demo"
    version: "0.1.0"
    deps: [
        Dep { name: "plasma", source: .Git {
            url: "https://github.com/joenilan/plasma-ui.git",
            branch: "main", path: "plasma"
        } }
        Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
    ]
}
```

`demo/demo.blood`:

```blood
namespace demo

@derive(Copy, Eq) pub enum Msg { Flip, Pick(u64), Save }
@derive(Copy) pub struct State { enabled: bool = false, mode: u64 = 0, saves: u64 = 0 }

fn draw(s: State, mut v: ui.View<Msg>) {
    let p = plasma.Palette {}
    let root = v.style(ui.Style { bg: .Some(plasma.ink(p.background)), pad: ui.Insets.all(20.0) })
    v.row("root", ui.Box { h: .Fill, gap: 24.0, style: root }) { mut v =>
        v.col("plasma", ui.Box { w: .Fixed(300.0), gap: 12.0 }) { mut v =>
            v.text("title", "Plasma", plasma.type_style(mut v, 14.0, ui.FACE_SEMIBOLD, p.text))
            plasma.setting(mut v, "save", "Auto save", s.enabled, p, .Flip)
            plasma.segments(mut v, "mode", ["Fast", "Safe"], s.mode, p, |i| .Pick(i))
            plasma.button(mut v, "go", "Save ${s.saves}", .Primary, p, .Save)
        }
        v.col("kit", ui.Box { w: .Fixed(300.0), gap: 12.0 }) { mut v =>
            v.text("title", "ui.kit", plasma.type_style(mut v, 14.0, ui.FACE_SEMIBOLD, p.text))
            ui.kit.switch(mut v, "save", "Auto save", s.enabled, .Flip, .Dark)
            ui.kit.segments(mut v, "mode", ["Fast", "Safe"], s.mode, 300.0, .Dark, |i| .Pick(i))
            ui.kit.button(mut v, "go", "Save ${s.saves}", ui.kit.ButtonStyle { kind: .Primary }, .Dark, .Save)
        }
    }
}

fn on(mut s: State, move msg: Msg, move cmds: ui.Cmds<Msg>) -> ui.Cmds<Msg> {
    match msg {
        .Flip => s.enabled = !s.enabled
        .Pick(i) => s.mode = i
        .Save => s.saves += 1
    }
    move cmds
}

pub fn main() -> u8 {
    provide { ui.WindowHost } { ui.run("A/B", 680.0, 220.0, State {}, draw, on) }
}
```

Then build and run it.

```sh
blood pkg lock
blood check
blood build demo.main -o demo-app
./demo-app
```

Keep `package.lock` with the app. Both columns share one state, so changing either updates the other.

![Plasma and ui.kit versions of a switch, segments and a button, side by side](screenshots/getting-started/plasma-and-kit.png)

Plasma controls take a `plasma.Palette`. `ui.kit` controls take a `ui.tokens.Theme`. You can mix them in one view, but you must match their colors and sizes yourself.

### If the window does not open

| Symptom | Cause |
| --- | --- |
| The build succeeds, then the app exits with status 2 and reports `built without the wgpu-native v29 renderer` | Blood did not find the wgpu-native headers. `blood check` cannot catch this. |
| The build stops with `refused external package` and `webgpu.h is outside package root` | A `BLOOD_CC` wrapper points to a private wgpu-native folder. Install it system-wide or use the staged build. |

Blood's `ui` package causes both, so an app that uses only `ui.kit` needs the same setup.

## Build without a system install

This copies Blood's UI sources into a temporary workspace, where Blood accepts a private wgpu-native folder. Put matching `blood` and `plasma-ui` checkouts beside `demo`, and check out the Plasma revision you want. Place wgpu-native in `plasma-ui/build/wgpu-native`, with `include/webgpu/` and `lib/` inside it.

```sh
git clone --depth 1 --branch v0.0.24 https://github.com/anomalyco/blood.git
git clone https://github.com/joenilan/plasma-ui.git
mkdir -p stage/pkg
cp -R blood/pkg/{abi,color,gpu,motion,ui,verify} stage/pkg/
cp -R plasma-ui/plasma demo stage/
sed -i 's/, source: \.Blood//; s/, allow_callbacks: \["blood_ui_live_relayout_cb"\]//' stage/plasma/package.blood
cat > stage/demo/package.blood <<'EOF'
Package {
    name: "demo"
    version: "0.1.0"
    deps: [
        Dep { name: "plasma" }
        Dep { name: "ui", allow_ffi: true }
    ]
}
EOF
cat > stage/workspace.blood <<'EOF'
Workspace {
    toolchain: "0.0.24"
    members: [
        "plasma", "demo", "pkg/abi", "pkg/color", "pkg/gpu", "pkg/motion",
        "pkg/verify", "pkg/ui", "pkg/ui/authority", "pkg/ui/doc", "pkg/ui/handoff",
        "pkg/ui/render_plan", "pkg/ui/tokens"
    ]
}
EOF
export BLOOD_CC="$PWD/plasma-ui/scripts/wgpu-cc"
(cd stage && blood build demo.main -o ../demo-app)
./demo-app
```

To see every Plasma control instead, [run the gallery](../README.md#build-and-run-the-example). It handles this staging itself.

## Blood 0.0.25

**Measured on 2026-12-27** on one Linux x86-64 machine, using the official 0.0.25 release after checking its SHA-256.

| Check | 0.0.24 | 0.0.25 |
| --- | --- | --- |
| Earlier revision `83417068f153`: fetch from GitHub with an empty cache, then `blood check` | Pass | Pass |
| Earlier revision: app above, system wgpu-native, on a private X display | Opens | Opens |
| Earlier revision: app above, staged build, on a private X display | Opens | Opens |
| Current library: gallery tests | 163 of 163 | 163 of 163 |

Blood's `pkg/` sources, including `ui`, are identical in the two releases. The 0.0.25 API report lists no added, changed or removed APIs, and its notes list no breaking changes. No Plasma-specific problem appeared in these checks.

Set `toolchain: "0.0.25"` in your own workspace to use it. This repository's scripts still require 0.0.24, so `./run.sh` will not use 0.0.25 without editing `scripts/blood-env` and `workspace.blood`. Performance, Wayland and interactive input were not compared between the releases.

## Versions and stability

Plasma makes no compatibility promise. It has no changelog, deprecation period or release schedule. Blood also describes itself as early pre-alpha, with no backward compatibility before 1.0.

- **Update when you are ready.** `package.lock` keeps the same commit until you run `blood pkg update plasma`. To hold one commit permanently, use `rev` instead of `branch`. The version number alone does not identify the code. `main` has 22 more library files than `83417068f153`, and both say 0.2.0.
- **Read before updating.** The [migration notes](api.md#migrating-from-010) list known source changes since 0.1.0. Compare `plasma/` between revisions for anything newer.
- **Expect visual changes.** Regular button height went from 27 points in `83417068f153` to 28 on `main`.
