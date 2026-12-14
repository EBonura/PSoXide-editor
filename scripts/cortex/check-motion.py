"""Replay Gallery's opening and check translation on a diagnostic motion disc."""

import csv
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[2]
disc = (
    Path(sys.argv[1])
    if len(sys.argv) > 1
    else root / "build/cortex-motion/crosscut-diag/Intake.cue"
)
# Poll, buttons, left Y. L1 on press, held Circle for sprint, then a short
# Circle tap for the reverse dodge and a chord to check duplicate evades.
inputs = {
    0: (0, 128),
    450: (0, 65),
    475: (0, 1),
    500: (0, 255),
    515: (0, 128),
    523: (0, 1),
    535: (1024, 1),
    565: (0, 128),
    600: (8192, 1),
    643: (0, 255),
    682: (0, 128),
    695: (8192, 255),
    701: (0, 255),
    730: (0, 128),
    742: (8192, 1),
    746: (9216, 1),
    749: (0, 1),
    784: (0, 128),
}


def tape(path):
    with path.open("w") as f:
        f.write("psoxide-tape,v2,clock=pad_poll,start_poll=0\n")
        rows = csv.writer(f, lineterminator="\n")
        rows.writerow(["frame", "buttons", "right_x", "right_y", "left_x", "left_y"])
        for poll in range(841):
            if poll in inputs:
                buttons, y = inputs[poll]
            rows.writerow([poll, buttons, 128, 128, 128, y])


def check(log):
    samples = {}
    for line in log.splitlines():
        if "camera-pose," in line:
            tick, x, _, z = map(int, line.split("camera-pose,")[1].split(",")[:4])
            samples[tick] = (x, z)
    # The opening boot can change the pad poll to simulation clock offset.
    start = next(i for i in range(440, 461) if samples[i] != samples[i - 1])

    def z(poll):
        return samples[start + poll - 450][1]

    assert 1.7 < (z(449) - z(474)) / 25 < 2.5
    assert z(498) - z(499) == 4 and z(500) - z(499) == 4
    assert len({samples[i][0] for i in range(start, start + 65)}) == 1
    assert z(514) == z(522)
    for press, sign in ((535, -1), (701, 1), (746, -1)):
        assert sign * (z(press) - z(press - 1)) == 10
        assert sign * (z(press + 15) - z(press - 1)) == 137
        assert 1 <= sign * (z(press + 16) - z(press + 15)) <= 4
    # Only Stride diagnostics emit these retained-pose samples. Check
    # all three exits, including the Circle/L1 overlap, at motor handoff.
    if "transfer," in log:
        fades = {}
        for line in log.splitlines():
            if "transfer," in line:
                tick, action, weight, phase, *_ = map(
                    int, line.split("transfer,")[1].rstrip(",").split(",")
                )
                fades[tick] = (action, weight, phase)
        for press in (535, 701, 746):
            first = start + press - 450 + 16
            exit_pose = [fades[t] for t in range(first, first + 6)]
            assert exit_pose[0][1] > 0 and exit_pose[-1][1] > 3900
            assert all(
                a[1] < b[1] and a[2] < b[2] for a, b in zip(exit_pose, exit_pose[1:])
            )
        print("Passed three dash recoveries into advancing gait")
    assert z(650) - z(643) == 28
    assert 34 <= z(700) - z(694) <= 39
    assert z(781) - z(770) == -44
    assert log.count("player roll:start") == 3
    assert z(555) - z(564) == 36
    assert z(610) - z(630) == 130
    print(
        "Passed pressure, reversal, release, L1, Circle tap, Circle sprint and overlap"
    )


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp) / "motion.csv"
        tape(path)
        run = subprocess.run(
            [
                root / ".tools/cortex/editor",
                "launch",
                "--guest-debug-log",
                "--path",
                disc,
                "--embedded-playtest",
                "--input-tape",
                path,
                "--stop-at-poll=800",
                "--steps=3500000000",
                "--route-log",
                Path(temp) / "route.csv",
            ],
            capture_output=True,
            text=True,
            check=True,
        )
        check(run.stdout + run.stderr)
