#!/usr/bin/env bash
# Run in the editor checkout. Use the plain training directory and the disc
# built with its link-order.layout. Leave Assay and Cleft out of the search.
set -euo pipefail
plain=${1:?expected plain training directory}
disc=${2:?expected matching ordered disc directory}
pgo=${CORTEX_PGO:-target/release/psoxide-pgo}
frontend=${CORTEX_EMULATOR:-target/debug/psoxide-emulator}
out=$(mktemp -d "$plain/search.XXXXXXXX")
echo "Search artifacts in $out"
shasum -a 256 "$pgo" "$frontend" sdk/psoxide.ld "$plain"/{Intake.map,Intake.exe,link-order.layout} \
    "$disc"/Intake.{cue,bin,map,exe} docs/cortex/replays/{crosscut,exchange}.csv >"$out/inputs.sha256"
traces=()
capture_window() {
    local name=$1 route=$2 tick=$3 stop=$4
    local prefix="$out/$name"
    "$frontend" launch --path "$disc/Intake.cue" --embedded-playtest \
        --input-tape "docs/cortex/replays/$route.csv" --stop-at-poll="$stop" \
        --steps=$((stop*2000000)) --route-log "$prefix.csv" \
        --fetch-trace-log "$prefix.trace" --fetch-trace-start-route-tick "$tick" \
        >"$prefix.log" 2>&1 || { tail "$prefix.log" >&2; return 1; }
    # The controller may be polled again before the final tick is complete.
    local polls
    polls=$(sed -n 's/.*port1-polls=\([0-9][0-9]*\).*/\1/p' "$prefix.log" | tail -1)
    if [[ ! -s "$prefix.trace" || -z "$polls" ]] || (( polls < stop )); then
        echo "Incomplete $name trace, inspect $prefix.log" >&2
        return 1
    fi
    traces+=(--trace "$name" "$disc/Intake.map" "$disc/Intake.exe" "$prefix.trace")
}
capture_window bridge crosscut 1270 1152
capture_window combat exchange 1880 1763
# The Exchange approach also appears on the two held-out routes. Train
# this window only from Exchange and keep the original search reproducible.
refine=(--passes 2 --top 32 --offsets 5)
if [[ ${CORTEX_PRESSURE_WINDOW:-0} == 1 ]]; then
    capture_window pressure exchange 1695 1580
    refine=(--passes 4 --top 48 --offsets 7)
fi
# The earlier combat trace ends before the first strike. Include the
# first swap's burst and flight while both actors are in view.
if [[ ${CORTEX_STANCE_WINDOW:-0} == 1 ]]; then
    capture_window stance exchange 2260 2145
    refine=(--passes 4 --top 48 --offsets 7)
fi
if [[ ${CORTEX_DEEP_SEARCH:-0} == 1 ]]; then
    refine=(--passes 8 --top 72 --offsets 11)
fi
shasum -a 256 "$out"/*.trace >>"$out/inputs.sha256"
"$pgo" search "$plain/link-order.layout" "$plain/Intake.map" "$plain/Intake.exe" \
    sdk/psoxide.ld "$out/link-order.layout" "${traces[@]}" --threads 3 \
    "${refine[@]}" 2>&1 | tee "$out/search.log"
