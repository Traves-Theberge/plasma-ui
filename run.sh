#!/usr/bin/env bash
# Blood 0.0.23 requires ui's native Linux code to build as a local package.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p build
out="$PWD/build/gallery"
if [[ ${1:-} == --rebuild ]]; then
    force=1
    shift
else
    force=0
fi
launch() {
    if [[ ${1:-} != --headless-* && -z ${DISPLAY:-} && -z ${WAYLAND_DISPLAY:-} ]]; then
        echo "Plasma UI needs a desktop session. DISPLAY and WAYLAND_DISPLAY are both unset." >&2
        exit 2
    fi
    if [[ ${PLASMA_BACKEND:-} == x11 ]]; then
        unset WAYLAND_DISPLAY
    fi
    echo "Opening Plasma UI ($out)" >&2
    local status=0
    "$out" "$@" || status=$?
    if (( status != 0 )); then
        echo "Plasma UI exited with status $status. Check the display and Vulkan driver." >&2
        if [[ -n ${DISPLAY:-} && -n ${WAYLAND_DISPLAY:-} ]]; then
            echo "To try XWayland, run PLASMA_BACKEND=x11 ./run.sh" >&2
        fi
    fi
    exit "$status"
}
if [[ -z ${BLOOD_CC:-} && -f build/wgpu-native/include/webgpu/webgpu.h ]]; then
    export BLOOD_CC="$PWD/scripts/wgpu-cc"
fi
if ! command -v blood >/dev/null && [[ -x $HOME/.blood/bin/blood ]]; then
    export PATH="$HOME/.blood/bin:$PATH"
fi
src=${BLOOD_SOURCE:-"$PWD/build/blood"}
if [[ -x $out && $force == 0 && ${1:-} != --test && $out -nt run.sh && $out -nt scripts/wgpu-cc &&
      -z $(find gallery plasma workspace.blood -name '*.blood' -newer "$out" -print -quit) ]]; then
    launch "$@"
fi
if ! command -v blood >/dev/null; then
    echo "Install Blood 0.0.23 or put blood on PATH." >&2
    exit 1
fi
if [[ ! -d "$src/pkg/ui" ]]; then
    echo 'Set BLOOD_SOURCE to the Blood 0.0.23 source directory. See README.md.' >&2
    exit 1
fi
staging=$(mktemp -d)
trap 'rm -r -- "$staging"' EXIT
mkdir "$staging/pkg"
cp -R "$src"/pkg/{ui,abi,verify} "$staging/pkg/"
cp -R plasma gallery "$staging/"
# Local workspace dependencies do not accept source or callback grants.
for file in "$staging"/{gallery,plasma}/package.blood; do
    sed 's/, source: .Blood//;s/, allow_callbacks: \["blood_ui_live_relayout_cb"\]//' "$file" > "$file.local"
    mv "$file.local" "$file"
done
cat >"$staging/workspace.blood" <<'WORKSPACE'
Workspace {
    toolchain: "0.0.23"
    members: [
        "plasma", "gallery", "pkg/abi", "pkg/verify", "pkg/ui", "pkg/ui/authority",
        "pkg/ui/doc", "pkg/ui/handoff", "pkg/ui/render_plan", "pkg/ui/tokens"
    ]
}
WORKSPACE
if [[ ${1:-} == --test ]]; then
    (cd "$staging" && blood test gallery)
else
    echo "Building Plasma UI with $(blood --version) ..." >&2
    (cd "$staging" && blood build gallery.main -o "$out")
    launch "$@"
fi
