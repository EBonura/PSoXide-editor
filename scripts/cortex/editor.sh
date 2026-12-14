#!/usr/bin/env bash
set -euo pipefail
stage=${1:?expected persistent workspace}
sdk=${2:?expected sibling SDK}
source scripts/cortex/guest-overlay.sh
# Only the traversal workspace gets the interactive --play path.
patch -d "$stage" -f -F 0 -p1 < scripts/cortex/play-window.patch
cp scripts/cortex/play.mk "$stage/Makefile"
mkdir "$stage/bin"
host="$CARGO_TARGET_DIR/debug"
cp "$host"/{stack-guard,heap-guard,psx-gate,psoxide-rustc,hazard-scan,hazard-patch} "$stage/bin/"
(cd "$stage" && cargo build --locked \
    -p psxed-project -p psxed-ui -p psoxide-emulator -p psxed-mcp \
    --bin cook-playtest --bin psoxide-emulator --bin psxed-mcp \
    --features psxed-ui/traversal,psoxide-emulator/editor,psxed-mcp/traversal)
cp "$host/cook-playtest" "$stage/bin/"
cp "$host/psoxide-emulator" "$stage/bin/editor"
# Keep the workspace and the matching frontend paired. Paths compiled
# into the frontend and cooker must remain valid after make exits.
cat >"$stage/launch" <<'LAUNCH'
#!/usr/bin/env bash
set -eu
export PSXED_GRID_LOD_FAR=4
export PSXED_GRID_LOD_MIN_TILES=2
export PSXED_GRID_LOD_JOIN=${PSXED_GRID_LOD_JOIN:-1}
for arg in "$@"; do
    case "${arg%/}" in
        cortex-gallery|*/cortex-gallery|*/cortex-gallery/project.ron|cortex-sifter|*/cortex-sifter|*/cortex-sifter/project.ron|cortex-cleft|*/cortex-cleft|*/cortex-cleft/project.ron|cortex-span|*/cortex-span|*/cortex-span/project.ron)
            export PSXED_GRID_LOD_PERCENT=${PSXED_GRID_LOD_PERCENT:-70}
            export PSXED_GRID_FACE_BANDS=${PSXED_GRID_FACE_BANDS:-0,11,19}
            export PSXED_GRID_LOD_REPEAT=${PSXED_GRID_LOD_REPEAT:-1}
            export CORTEX_OPAQUE_SHUTTERS=${CORTEX_OPAQUE_SHUTTERS:-1}
            ;;
    esac
done
LAUNCH
printf 'exec %q/bin/editor "$@"\n' "$stage" >>"$stage/launch"
chmod +x "$stage/launch"
cp "$host/psxed-mcp" "$stage/server"
mv "$stage/server" .tools/cortex/psxed-mcp
mv "$stage/launch" .tools/cortex/editor
printf 'Play workspace %s\n' "$stage"
