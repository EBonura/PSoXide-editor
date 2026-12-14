#!/usr/bin/env bash
# From the editor checkout, test the first swipe with the release HUD visible.
# Use the Exchange approach with a fresh save. Stop before the next swing.
set -euo pipefail
disc=${CORTEX_DISC_DIR:-"$PWD/build/cortex-gallery"}
frontend=${CORTEX_EMULATOR:-target/debug/psoxide-emulator}
out=$(mktemp -d "$disc/contact.XXXXXXXX")
echo "Contact captures in $out"
for path in inside reach escape; do
    run="$out/$path"
    mkdir "$run"
    awk -F, -v route="$path" 'BEGIN { OFS="," }
        NR>2 && $1>=1900 {
            $2=0
            if (route=="reach" && $1>=1971) $6=128
            if (route=="escape" && $1>=1985 && $1<2040) { $5=1; $6=128 }
        }
        { print }' docs/cortex/replays/exchange.csv > "$run/tape.csv"
    "$frontend" launch --path "$disc/Intake.cue" --embedded-playtest \
        --input-tape "$run/tape.csv" --stop-at-poll=2140 --steps=4280000000 \
        --route-log "$run/route.csv" --route-screenshot-dir "$run" \
        --route-screenshot-interval 30 > "$run/guest.log" 2>&1
    # The emulator stops at a display boundary, possibly several polls later.
    polls=$(sed -n 's/.*port1-polls=\([0-9]*\).*/\1/p' "$run/guest.log")
    [[ $polls -ge 2140 && $polls -lt 2150 ]]
    # Count lit pixels on the 100-point health track, excluding its three
    # quarter marks. Reject a blank or missing HUD even on the miss case.
    for tick in 2130 2220 2280; do
        frame=$(printf '%s/tick-%06d.ppm' "$run" "$tick")
        [[ $(head -n 3 "$frame") == $'P6\n320 240\n255' ]]
        lit=$(od -An -v -tu1 -j $((15+3*(320*22+13))) -N 300 "$frame" |
            awk '{for(i=1;i<=NF;i++) if (++n%3==2 && $i>220) bright++} END{print bright+0}')
        echo "$path at $tick has $lit lit health pixels"
        expected=97
        if [[ "$path" != escape && "$tick" -gt 2130 ]]; then expected=81; fi
        if [[ "$lit" != "$expected" ]]; then
            echo "Expected $expected. Inspect $frame and check swipe timing, damage and HUD layout." >&2
            exit 1
        fi
    done
done
