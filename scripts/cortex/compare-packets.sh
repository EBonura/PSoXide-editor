#!/usr/bin/env bash
# Render a shared camera path with two separately built psx-grid test binaries.
# Compare frame boundaries and every GPU word, including zero-length frames.
set -euo pipefail
if [[ $# != 7 || ! $6 =~ ^[0-9]+$ || ! $7 =~ ^[0-9]+$ ]]; then
    echo "Usage: $0 before.test after.test grid_level.pgl room.psxc poses.csv first-tick end-exclusive" >&2
    exit 2
fi
export GRID_LEVEL="$3" GRID_BEFORE="$4" GRID_AFTER="$4" GRID_POSES="$5"
export GRID_START="$6" GRID_END="$7"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/cortex-packets.XXXXXXXX")
trap 'rm -f "$tmp/before" "$tmp/after" "$tmp/compare"; rmdir "$tmp"' EXIT
for side in before after; do
    GRID_PACKET_TRACE="$tmp/$side" "$1" compare_room_packets --ignored --nocapture
    # An older test binary can return success without writing a trace.
    if [[ ! -s $tmp/$side ]]; then
        echo "$side did not produce a packet trace" >&2
        exit 1
    fi
    shift
done
rustc --edition=2021 "$(dirname "$0")/compare-packets.rs" -o "$tmp/compare"
"$tmp/compare" "$tmp/before" "$tmp/after"
echo "Matching packet streams for ticks [$GRID_START, $GRID_END) in $GRID_BEFORE"
