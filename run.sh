#!/usr/bin/env bash
# Blood 0.0.23 requires ui's native Linux code to build as a local package.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p build
out="$PWD/build/gallery"
src=${BLOOD_SOURCE:-"$PWD/build/blood"}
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
    (cd "$staging" && blood build gallery.main -o "$out")
    "$out" "$@"
fi
