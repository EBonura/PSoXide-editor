#!/usr/bin/env bash
# Compare two completed crosscut.sh runs after a visibility optimization.
# Only common display samples can be paired when frame timing changes.
set -euo pipefail
if [[ ${1:-} == --lod ]]; then
    [[ $# == 5 && $4 =~ ^[0-9]+$ && $5 =~ ^[0-9]+$ ]] || {
        echo "Usage: $0 --lod reference-run candidate-run first-tick end-exclusive" >&2
        exit 2
    }
    shift
    temp=$(mktemp -d "${TMPDIR:-/tmp}/cortex-lod.XXXXXXXX")
    trap 'if [[ -f "$temp/compare-lod" ]]; then unlink "$temp/compare-lod"; fi; rmdir "$temp"' EXIT
    rustc --edition=2021 "$(dirname "$0")/compare-lod.rs" -o "$temp/compare-lod"
    "$temp/compare-lod" "$@"
    exit 0
fi
[[ $# -ge 2 && $# -le 3 && ${3-0} =~ ^[0-9]+$ ]] || {
    echo "Usage: $0 reference-run candidate-run [first-simulation-tick]" >&2
    exit 2
}
cmp "$1/tape.csv" "$2/tape.csv"
cmp "$1/poses.csv" "$2/poses.csv"
test -s "$1/poses.csv"
awk -F, -v start="${3-0}" '
FNR == 1 { tick = ""; draw = 0 }
/camera-pose,/ { tick = $2; draw = 0 }
/grid-draw,/ { draw++ }
/grid-room,/ && tick != "" {
    if (tick + 0 < start) next
    # Reading a ticket holds the pose over several complete draws. Pair
    # by ordinal within that pose, retaining retries and room identity.
    sample = tick SUBSEP draw SUBSEP $2
    key = sample SUBSEP $3
    frame[key] = sample
    if (NF < 12 || $8 !~ /^[0-9]+$/ || $6 !~ /^[0-9]+$/) {
        bad++
        next
    }
    if (NR == FNR) {
        reference[sample] = 1
        if (key in packets) bad++
        packets[key] = $8
        projected[key] = $6
    } else {
        candidate[sample] = 1
        if (++seen[key] > 1) {
            bad++
            next
        }
        if (!(key in packets)) next
        matched++
        before += projected[key]
        after += $6
        if (projected[key] > $6) reduced++
        if (projected[key] < $6) increased++
        if (packets[key] != $8 && ++changed <= 5)
            print "Packet count changed at tick", tick, "draw", draw, "attempt", $2, "room", $3, packets[key], "->", $8
    }
}
END {
    for (k in frame) {
        s = frame[k]
        if (s in reference && s in candidate && (!(k in packets) || !(k in seen))) {
            split(k, a, SUBSEP)
            if (++missing <= 5)
                print "Unpaired room at tick", a[1], "draw", a[2], "attempt", a[3], "room", a[4], (k in packets ? "reference only" : "candidate only")
        }
    }
    if (missing) print missing, "unpaired rooms on shared display samples"
    print "From tick", start, matched+0, "paired room draws,", changed+0, "packet count differences"
    print before+0, "->", after+0, "projected vertices,", reduced+0, "draws reduced,", increased+0, "increased"
    if (bad) print bad, "malformed or ambiguous samples"
    if (!matched || changed || bad || missing) exit 1
}' "$1/guest.log" "$2/guest.log"
