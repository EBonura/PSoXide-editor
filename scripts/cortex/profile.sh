#!/usr/bin/env bash
# Run from the editor checkout after cortex-gallery-disc.
set -euo pipefail
disc=${CORTEX_DISC_DIR:-"$PWD/build/cortex-gallery"}
if [[ ${CORTEX_CLEFT:-0} == 1 && -z ${CORTEX_DISC_DIR:-} ]]; then disc="$disc/cleft"; fi
if [[ ${CORTEX_RANGE:-0} == 1 ]]; then disc="$disc/range"; fi
if [[ ${CORTEX_PANELS:-0} == 1 ]]; then disc="$disc/panels"; fi
out=$(mktemp -d "$disc/profile.XXXXXXXX")
echo "Replay artifacts in $out"
mkdir "$out/frames"
frontend="${CORTEX_EMULATOR:-target/debug/psoxide-emulator}"
if [[ ! -x "$frontend" ]]; then
    cargo build --locked -p psoxide-emulator
fi
route=${CORTEX_ROUTE:-jump}
interval=30
case "$route" in
    jump) polls=2050 ;;
    crosscut) polls=3250 ;;
    exchange) polls=2510 ;;
    threshold) polls=2610 ;;
    west) polls=3615; interval=6 ;;
    assay) polls=2960; interval=6 ;;
    cleft) polls=3050; interval=6 ;;
    crown|plunge) polls=2340; interval=6 ;;
    relay) polls=2980; interval=6 ;;
    *) echo "Expected CORTEX_ROUTE=jump, crosscut, exchange, threshold, cleft, west, assay, crown, plunge or relay" >&2; exit 1 ;;
esac
# All motion checks and timeline thumbnails use multiples of 30.
# Limit disk use for timing runs while retaining the complete route log.
if [[ ${CORTEX_SPARSE_SHOTS:-0} == 1 ]]; then interval=30; fi
if [[ $route == relay ]]; then
    # Rest, dismiss the message, then stay through the combat fade.
    cp docs/cortex/replays/crown.csv "$out/tape.csv"
    awk -v stop="$polls" 'BEGIN {
        for (i=2340; i<stop; i++) {
            cross = i<2350 || (i>=2590 && i<2600)
            print i "," (cross ? 16384 : 0) ",128,128,128,128"
        }
    }' >>"$out/tape.csv"
else
    cp "docs/cortex/replays/$route.csv" "$out/tape.csv"
fi
cp "$disc/Intake.map" "$out/disc.map"
shasum -a 256 "$disc"/Intake.{cue,bin} "$out"/{disc.map,tape.csv} "$frontend" > "$out/inputs.sha256"
rustc --edition=2021 -O scripts/cortex/profile.rs -o "$out/report"
# Optional exact costs for a short passage on the same input clock.
# The starting tick is the last completed refresh to skip.
if [[ -n ${CORTEX_CYCLES_FROM:-} || -n ${CORTEX_CYCLES_STOP:-} ]]; then
    begin=${CORTEX_CYCLES_FROM:-0}
    stop=${CORTEX_CYCLES_STOP:-$polls}
    if ! [[ $begin =~ ^(0|[1-9][0-9]*)$ && $stop =~ ^[1-9][0-9]*$ ]] || (( stop > polls )); then
        echo "Expected a nonnegative starting tick and a stop poll from 1 to $polls" >&2
        exit 1
    fi
    card=()
    if [[ $route == relay ]]; then card+=(--memcard "$out/relay.mcd"); fi
    "$frontend" launch --path "$disc/Intake.cue" --embedded-playtest \
        ${card[@]+"${card[@]}"} --input-tape "$out/tape.csv" --stop-at-poll="$stop" \
        --steps=$((stop*2000000)) --route-log "$out/route.csv" \
        --pc-log-words --stall-pc-log "$out/stalls.csv" --stall-pc-start-route-tick "$begin" \
        --cpu-cycle-profile-log "$out/cycles.csv" >"$out/emu.log" 2>&1
    (cd "$out" && ./report --cycles "$begin" "$stop" | tee costs.txt)
    exit 0
fi
set --
if [[ $route == west || $route == cleft || $route == assay ]]; then set -- "$@" --dump-audio "$out/$route.wav"; fi
if [[ -n ${CORTEX_TRAIN_WORDS:-} ]]; then
    set -- --pc-log-words --pc-line-log "$CORTEX_TRAIN_WORDS" --pc-line-start-route-tick 610
fi
if [[ $route == relay ]]; then
    set -- "$@" --memcard "$out/relay.mcd" --dump-audio "$out/relay.wav"
fi
"$frontend" launch --path "$disc/Intake.cue" --embedded-playtest \
    "$@" \
    --input-tape "$out/tape.csv" --stop-at-poll="$polls" --steps=$((polls*2000000)) \
    --route-log "$out/route.csv" --pc-sample-window-log "$out/pc.csv" \
    --pc-sample-window-ticks 100 --pc-sample-instructions 499 \
    --route-screenshot-dir "$out/frames" --route-screenshot-interval "$interval" \
    >"$out/emulator.log" 2>&1
(cd "$out" && ./report "$route" | tee summary.txt)
if [[ -n ${CORTEX_TRAIN_WORDS:-} && -s "$disc/Intake.exe" ]]; then
    shasum -a 256 "$disc/Intake.exe" "$CORTEX_TRAIN_WORDS" >> "$out/inputs.sha256"
    "$out/report" --traffic "$out/disc.map" "$disc/Intake.exe" "$CORTEX_TRAIN_WORDS" > "$out/traffic.tsv"
fi
