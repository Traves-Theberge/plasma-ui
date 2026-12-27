#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source scripts/blood-env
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
lab="$HOME/git/blood-lab"
if [[ -z ${BLOOD_CC:-} && ( -f build/wgpu-native/include/webgpu/webgpu.h ||
      -f "$lab/tools/wgpu-native/include/webgpu/webgpu.h" ) ]]; then
    export BLOOD_CC="$PWD/scripts/wgpu-cc"
fi
if [[ -x $out && $force == 0 && ${1:-} != --test && ${1:-} != --build && $out -nt run.sh && $out -nt scripts/blood-env && $out -nt package.lock && $out -nt scripts/wgpu-cc &&
      -z $(find examples/gallery plasma workspace.blood -name '*.blood' -newer "$out" -print -quit) ]]; then
    launch "$@"
fi
src=$(plasma_sdk)
staging=$(mktemp -d)
trap 'rm -r -- "$staging"' EXIT
plasma_stage_gallery "$src" "$staging"
if [[ ${1:-} == --test ]]; then
    (cd "$staging" && blood --db "$PWD/.blood" test gallery)
else
    echo "Building Plasma UI with $(blood --version) ..." >&2
    (cd "$staging" && blood --db "$PWD/.blood" build gallery.main -o "$out")
    rm -r -- "$staging"
    trap - EXIT
    if [[ ${1:-} != --build ]]; then launch "$@"; fi
fi
