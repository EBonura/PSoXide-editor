#!/usr/bin/env bash
# Run on a plain gallery release built with PSOXIDE_GUEST_LAYOUT=off.
# Keep the candidate separate until all three pacing reports have been checked.
set -euo pipefail
disc=${CORTEX_DISC_DIR:-"$PWD/build/cortex-gallery"}
if [[ ${CORTEX_CLEFT:-0} == 1 && -z ${CORTEX_DISC_DIR:-} ]]; then disc="$disc/cleft"; fi
frontend=${CORTEX_EMULATOR:-target/debug/psoxide-emulator}
pgo=${CORTEX_PGO:-target/release/psoxide-pgo}
out=$(mktemp -d "$disc/layout.XXXXXXXX")
echo "Training artifacts in $out"
cp "$disc"/Intake.{cue,bin,exe,map} "$out/"
for route in crosscut exchange; do
    # Record the baseline timing and the training counts on the same run.
    CORTEX_DISC_DIR="$out" CORTEX_PANELS=0 CORTEX_RANGE=0 CORTEX_ROUTE="$route" \
        CORTEX_TRAIN_WORDS="$out/$route.words" \
        bash scripts/cortex/profile.sh | tee "$out/$route.log"
done
shasum -a 256 "$frontend" "$pgo" "$out"/Intake.* "$out"/profile.*/tape.csv "$out"/*.words >"$out/inputs.sha256"
set -- "$out/crosscut.words" "$out/exchange.words"
# Give bridge traversal twice the weight on North Seal. Keep Cleft held out.
if [[ ${CORTEX_CLEFT:-0} == 1 ]]; then set -- "$@" "$out/crosscut.words"; fi
"$pgo" layout "$out/Intake.map" "$out/Intake.exe" "$@" "$out/link-order.layout"
