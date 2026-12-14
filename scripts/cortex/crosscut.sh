#!/usr/bin/env bash
# This check needs a development disc with guest pose logging.
set -euo pipefail
disc="${CORTEX_DISC_DIR:-$PWD/build/cortex-gallery/crosscut-diag}"
if [[ ${CORTEX_CLEFT:-0} == 1 && -z ${CORTEX_DISC_DIR:-} ]]; then disc="$PWD/build/cortex-gallery/cleft/crosscut-diag"; fi
out=$(mktemp -d "$disc/run.XXXXXXXX")
frontend="${CORTEX_EMULATOR:-target/debug/psoxide-emulator}"
if [[ ! -x "$frontend" ]]; then
    cargo build --locked -p psoxide-emulator
fi
route=${1:-crosscut}
tape="$out/tape.csv"
cp "$PWD/docs/cortex/replays/$route.csv" "$tape"
polls=$(($(tail -1 "$tape" | cut -d, -f1)+1))
echo "$route log in $out"
"$frontend" launch --guest-debug-log --path "$disc/Intake.cue" --embedded-playtest \
    --input-tape "$tape" --stop-at-poll="$polls" --steps=$((polls*2000000)) \
    --route-log "$out/route.csv" >"$out/guest.log" 2>&1
grep -Fq "port1-polls=$polls " "$out/guest.log" || { echo "Incomplete replay" >&2; exit 1; }
# Keep simulation records independent of rendering cadence and host timestamps.
# An optional second argument is a previous run directory for the same tape.
sed -n 's/^.*camera-pose,//p' "$out/guest.log" >"$out/poses.csv"
test -s "$out/poses.csv" || { echo "Missing camera-pose-log records" >&2; exit 1; }
if [[ -n ${2:-} ]]; then
    cmp "$2/tape.csv" "$out/tape.csv"
    diff -u "$2/poses.csv" "$out/poses.csv"
    echo "Matched $(wc -l < "$out/poses.csv") recorded simulation poses"
fi
if [[ $route == threshold || $route == cleft || $route == west ]]; then
    rustc --edition=2021 scripts/cortex/threshold-check.rs -o "$out/check"
    "$out/check" "$out/guest.log" "$route"
    exit 0
fi
if [[ $route == crown || $route == assay || $route == plunge ]]; then
    rustc --edition=2021 scripts/cortex/traversal-check.rs -o "$out/check"
    "$out/check" "$route" "$out/guest.log"
    exit 0
elif [[ $route == exchange || $route == answer ]]; then
    awk '/exchange:|player stance:swap|flow:shot-interrupt/ {print $NF}' "$out/guest.log" >"$out/events"
    if [[ $route == answer ]]; then
        # Interrupt on the exposed frame, return before natural cooldown,
        # earn a second switch on contact and follow through.
        diff -u - "$out/events" <<'EVENTS'
stance:swap
exchange:ready
exchange:shot-hit
flow:shot-interrupt
stance:swap
exchange:ready
exchange:light-hit
exchange:light-hit
exchange:light-hit
EVENTS
    elif [[ ${CORTEX_CLEFT:-0} != 1 ]]; then
        # The opening swipe now catches a late heavy. The return heavy
        # lands after the shortened cooldown has already expired.
        diff -u - "$out/events" <<'EVENTS'
stance:swap
exchange:ready
exchange:shot-hit
flow:shot-interrupt
stance:swap
exchange:heavy-hit
EVENTS
    else
        diff -u - "$out/events" <<'EVENTS'
exchange:heavy-hit
stance:swap
exchange:ready
exchange:shot-hit
flow:shot-interrupt
stance:swap
exchange:ready
exchange:heavy-hit
EVENTS
    fi
    if [[ ${CORTEX_CLEFT:-0} == 1 ]]; then
        # An early bolt can connect on the first vulnerable simulation tick.
        # Require a visible opening on the approach, then confirmation after
        # the actual interrupt even if that particular opening wasn't drawn.
        awk '
            $NF=="tell:windup" && !hit { warn=1 }
            $NF=="tell:open" && warn && !hit { open=1 }
            $NF=="flow:shot-interrupt" { hit=1 }
            $NF=="tell:broken" { if (!hit) early=1; count++ }
            END {
                if (early || !open || !hit || count<1) {
                    print "Missing or out-of-order lock cue" > "/dev/stderr"
                    exit 1
                }
                print "Lock cue passed with", count, "confirmation frames"
            }
        ' "$out/guest.log"
    fi
    exit 0
fi
rustc --edition=2021 scripts/cortex/crosscut.rs -o "$out/check"
"$out/check" "$out/guest.log"
