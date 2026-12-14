#!/usr/bin/env bash
# Invoked by make cortex-gallery-disc in the editor root. Build the saved
# project using the traversal overlay without rewriting the pinned SDK.
set -euo pipefail
stage=${1:?expected disposable workspace}
sdk=${2:?expected sibling SDK}
root=$PWD
if [[ ${CORTEX_VERIFY_REFLECTIONS:-0} == 1 ]]; then
    # Keep the reference mapper and its extra CPU cost off the playable disc.
    export CORTEX_CROSSCUT_CHECK=1
fi
source scripts/cortex/guest-overlay.sh
cd "$stage"
cargo build --locked -p psxed-project --bin cook-playtest
host="$CARGO_TARGET_DIR/debug"
project="$root/projects/cortex-gallery"
if [[ ${CORTEX_SIFTER:-0} == 1 ]]; then project="$root/projects/cortex-sifter"; fi
if [[ ${CORTEX_CLEFT:-0} == 1 || ${CORTEX_SPAN:-0} == 1 ]]; then
    project="$root/projects/cortex-cleft"
    if [[ ${CORTEX_SPAN:-0} == 1 ]]; then project="$root/projects/cortex-span"; fi
    # Leave room for camera logging and the optional mirror checker.
    if [[ ${CORTEX_CROSSCUT_CHECK:-0} == 1 ]]; then
        export PSOXIDE_GUEST_OPT=${PSOXIDE_GUEST_OPT:-size}
    fi
fi
# Compact distant surfaces to keep the full streaming radius with the north seal.
if [[ -f "$project/seal.psxt" ]]; then
    export PSXED_GRID_LOD_PERCENT=${PSXED_GRID_LOD_PERCENT:-70}
    export PSXED_GRID_FACE_BANDS=${PSXED_GRID_FACE_BANDS:-0,11,19}
    export PSXED_GRID_LOD_REPEAT=${PSXED_GRID_LOD_REPEAT:-1}
fi
lod=4
if [[ ${CORTEX_RANGE:-0} == 1 ]]; then
    # Keep this diagnostic separate from the gallery and its link profile.
    if [[ ${CORTEX_PANELS:-0} == 1 ]]; then
        export PSXED_GRID_PANEL_RANGE=1
        export PSOXIDE_GUEST_OPT=size
    fi
fi
if [[ ${CORTEX_PANELS:-0} == 1 ]]; then
    # Isolate the experiment. Preserve the relative paths in the saved project.
    study="$stage/panel-study"
    mkdir -p "$study/projects/gallery"
    ln -s "$root/assets" "$study/assets"
    ln -s "$root/projects/default" "$study/projects/default"
    if [[ ${CORTEX_CLEFT:-0} == 1 ]]; then
        for tile in "$project"/{basalt,counterweight,dawn_??}.psxt; do ln -s "$tile" "$study/projects/gallery/"; done
    fi
    if [[ -f "$project/seal.psxt" && ! -e "$study/projects/gallery/seal.psxt" ]]; then ln -s "$project/seal.psxt" "$study/projects/gallery/"; fi
    for entry in assets level_textures freight.psxt skirt.psxt rail.psxt rung.psxt sluice.psxt; do
        ln -s "$project/$entry" "$study/projects/gallery/$entry"
    done
    grep -q "panels: 0" "$project/project.ron" || { echo "Expected gallery with panels off" >&2; exit 1; }
    sed "s/panels: 0/panels: 4/g" "$project/project.ron" >"$study/projects/gallery/project.ron"
    project="$study/projects/gallery"
    # Use the floor merge table budget for the panel stream.
    lod=0
fi
if [[ ${CORTEX_MOTION:-0} == 1 ]]; then
    source "$root/scripts/cortex/motion-study.sh"
fi
PSXED_GRID_LOD_FAR=$lod "$host/cook-playtest" "$project/project.ron"
export PSOXIDE_RUSTC="$host/psoxide-rustc" PSOXIDE_HAZARD_DIR="$host"
# Guest compilation has a separate canonical target directory. Keep the
# shared host target for the SDK placement tool across disposable builds.
visibility=sealed-interiors
if [[ ${CORTEX_OPAQUE_SHUTTERS:-1} == 1 ]]; then visibility=opaque-shutters; fi
if [[ ${CORTEX_RISING_SHUTTERS:-0} == 1 ]]; then visibility=rising-shutters; fi
if [[ ${CORTEX_RANGE:-0} == 1 ]]; then visibility="$visibility grid-far-rows"; fi
if [[ ${CORTEX_CROSSCUT_CHECK:-0} == 1 ]]; then
    visibility="$visibility host-tty camera-pose-log"
fi
if [[ ${CORTEX_VERIFY_REFLECTIONS:-0} == 1 ]]; then
    visibility="$visibility psx-engine/verify-facet-reflections"
fi
if [[ ${CORTEX_MOTION:-0} == 1 ]]; then visibility="$visibility aletha-motion"; fi
if [[ ${CORTEX_STRIDE:-0} == 1 ]]; then visibility="$visibility aletha-stride"; fi
# The Stride profile is tied to the release guest. Diagnostics and other
# experiments have different code. An explicit layout (including off) wins.
if [[ $visibility == "opaque-shutters aletha-motion aletha-stride" ]]; then
    export PSOXIDE_GUEST_LAYOUT="${PSOXIDE_GUEST_LAYOUT:-$root/scripts/cortex/stride.layout}"
fi
if [[ "$visibility" != opaque-shutters ]]; then
    export PSOXIDE_GUEST_LAYOUT="${PSOXIDE_GUEST_LAYOUT:-off}"
fi
sh tools/build_guest_staged.sh --target mipsel-sony-psx -Zjson-target-spec \
    -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem \
    --features "cd-stream-bench aletha-jump stance-exchange background-card-write $visibility"
g="$guest/generated"
out="$root/build/cortex-gallery"
if [[ ${CORTEX_MOTION:-0} == 1 ]]; then out="$root/build/cortex-motion"; fi
if [[ ${CORTEX_STRIDE:-0} == 1 ]]; then
    out="$root/build/cortex-stride"
    if [[ ${CORTEX_STRIDE_TRAIN:-0} == 1 ]]; then out="$out/training"; fi
fi
if [[ ${CORTEX_SIFTER:-0} == 1 ]]; then out="$root/build/cortex-sifter"; fi
if [[ ${CORTEX_SPAN:-0} == 1 ]]; then out="$root/build/cortex-span"; fi
if [[ ${CORTEX_CLEFT:-0} == 1 ]]; then out="$out/cleft"; fi
if [[ ${CORTEX_RANGE:-0} == 1 ]]; then out="$out/range"; fi
if [[ ${CORTEX_PANELS:-0} == 1 ]]; then out="$out/panels"; fi
if [[ ${CORTEX_CROSSCUT_CHECK:-0} == 1 ]]; then out="$out/crosscut-diag"; fi
mkdir -p "$out"
xa=()
while IFS=$'\t' read -r path _; do
    case "$path" in ''|'#'*) continue ;; esac
    xa+=(--xa-file "$path")
done <"$g/xa_music.txt"
if [[ ${CORTEX_CROSSCUT_CHECK:-0} == 1 ]]; then xa+=(--diag); fi
"$host/mkisopsx" --exe build/examples/mipsel-sony-psx/release/editor-playtest.exe \
    --out "$out/Intake.bin" --volume PSOXIDE --cdtest-sectors 32 \
    --world-pack-rooms-dir "$g/stream_chunks" --world-pack-order-file "$g/world_pack_order.txt" \
    --ui-pack-dir "$g/ui_stream_chunks" --ui-pack-order-file "$g/ui_pack_order.txt" \
    "${xa[@]}"
# Save the map alongside the exact executable it describes for offline sampling.
cp build/examples/mipsel-sony-psx/release/editor-playtest.exe "$out/Intake.exe"
cp "${PSOXIDE_GUEST_LINK_MAP:-${PSOXIDE_GUEST_STAGE_ROOT:-/tmp/psoxide-psx-guest-v1}/editor-playtest.map}" "$out/Intake.map"
