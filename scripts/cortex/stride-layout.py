"""Train PS1 link placement from a plain Stride build. Keep the candidate separate."""

import argparse
import csv
from pathlib import Path
import runpy
import subprocess
import tempfile

root = Path(__file__).resolve().parents[2]
default_disc = root / "build/cortex-stride"
frontend = root / ".tools/cortex/editor"
pgo = root / "target/release/psoxide-pgo"


def capture(disc, out, name, check, stop, start_trace, end_trace, train):
    tape = out / f"{name}.csv"
    if check:
        runpy.run_path(str(Path(__file__).with_name(check)))["write_tape"](tape)
    else:
        tape.write_bytes((root / f"docs/cortex/replays/stride-{name}.csv").read_bytes())
    command = [
        frontend,
        "launch",
        "--path",
        disc / "Intake.cue",
        "--embedded-playtest",
        "--input-tape",
        tape,
        "--steps=4000000000",
    ]
    log = out / f"{name}-route.csv"
    counts = (
        [
            "--pc-log-words",
            "--pc-line-log",
            out / f"{name}.words",
            "--pc-line-start-route-tick",
            "610",
        ]
        if train
        else []
    )
    # The route log samples at refresh boundaries. Allow a final pair of
    # pad polls to land before stopping, then trim to the requested window.
    subprocess.run(
        command + [f"--stop-at-poll={stop + 2}", "--route-log", log] + counts,
        check=True,
    )
    with log.open() as f:
        data = list(csv.DictReader(f))
    if int(data[-1]["port1_polls"]) < stop - 1:
        raise RuntimeError(f"{name} did not reach the last poll")
    spans = (
        [(450, stop)]
        if name != "combat"
        else [(450, 1390), (1390, 1540), (1540, 1800), (1800, stop), (450, stop)]
    )
    if name == "transfer":
        # Same tape as the side-by-side capture. Align the two windows to
        # pad polls so boot time cannot dilute the cost of a transition.
        spans = [(588, 648), (656, 716), (588, stop)]
    for begin, end in spans:
        rows = [r for r in data if begin <= int(r["port1_polls"]) < end]
        ticks = [int(r["route_tick"]) for r in rows if int(r["display_start_changed"])]
        flips = len(ticks)
        long_gaps = sum(b - a >= 4 for a, b in zip(ticks, ticks[1:]))
        print(
            f"{name} {begin}-{end}  {flips} flips over {len(rows)} refreshes  {60*flips/len(rows):.2f} FPS  {long_gaps} gaps >=4 refreshes",
            flush=True,
        )
    if train:
        subprocess.run(
            command
            + [
                f"--stop-at-poll={end_trace}",
                "--route-log",
                out / f"{name}-trace.csv",
                "--fetch-trace-log",
                out / f"{name}.trace",
                "--fetch-trace-start-route-tick",
                str(start_trace),
            ],
            check=True,
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--train",
        action="store_true",
        help="record fetch traces and emit a candidate layout",
    )
    parser.add_argument("--disc-dir", type=Path, default=default_disc)
    args = parser.parse_args()
    disc = args.disc_dir.resolve()
    if not (disc / "Intake.cue").is_file():
        parser.error(f"No Intake.cue in {disc}")
    out = Path(tempfile.mkdtemp(prefix="pacing.", dir=disc))
    print(out, flush=True)
    capture(disc, out, "combat", "check-articulation.py", 2000, 1590, 1795, args.train)
    capture(disc, out, "sprint", "check-stride.py", 1120, 910, 1020, args.train)
    # Never use this route for training.
    capture(disc, out, "rush", None, 1780, None, None, False)
    capture(disc, out, "turn", None, 1250, None, None, False)
    capture(disc, out, "transfer", None, 847, None, None, False)
    if not args.train:
        return
    image = [disc / "Intake.map", disc / "Intake.exe"]
    greedy = out / "greedy.layout"
    subprocess.run(
        [pgo, "layout", *image, out / "combat.words", out / "sprint.words", greedy],
        check=True,
    )
    subprocess.run(
        [
            pgo,
            "search",
            greedy,
            *image,
            root / "sdk/psoxide.ld",
            out / "link-order.layout",
            "--trace",
            "combat",
            *image,
            out / "combat.trace",
            "--trace",
            "sprint",
            *image,
            out / "sprint.trace",
            "--start",
            "greedy",
            "--threads",
            "3",
            "--passes",
            "4",
        ],
        check=True,
    )


if __name__ == "__main__":
    main()
