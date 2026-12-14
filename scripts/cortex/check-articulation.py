"""Run after CORTEX_CROSSCUT_CHECK=1 make cortex-stride-disc, or pass a log."""

from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[2]


def write_tape(tape):
    # Enter Gallery, lock, sidestep, strike, switch and shoot.
    events = {
        0: (0, 128, 128),
        450: (0, 128, 1),
        582: (0, 1, 128),
        726: (0, 128, 1),
        1390: (4, 128, 1),
        1400: (0, 128, 1),
        1540: (0, 128, 128),
        1550: (1024, 1, 128),
        1556: (2048, 1, 128),
        1560: (0, 128, 128),
        1650: (4096, 128, 128),
        1660: (0, 128, 128),
        1740: (512, 128, 128),
        1750: (0, 128, 128),
    }
    with tape.open("w") as f:
        f.write("psoxide-tape,v2,clock=pad_poll,start_poll=0\n")
        f.write("frame,buttons,right_x,right_y,left_x,left_y\n")
        for i in range(2002):
            if i in events:
                buttons, x, y = events[i]
            f.write(f"{i},{buttons},128,128,{x},{y}\n")


def replay():
    with tempfile.TemporaryDirectory() as tmp:
        tape = Path(tmp) / "combat.csv"
        write_tape(tape)
        run = subprocess.run(
            [
                root / ".tools/cortex/editor",
                "launch",
                "--guest-debug-log",
                "--path",
                root / "build/cortex-stride/crosscut-diag/Intake.cue",
                "--embedded-playtest",
                "--input-tape",
                tape,
                "--stop-at-poll=2000",
                "--steps=4000000000",
                "--route-log",
                Path(tmp) / "route.csv",
            ],
            capture_output=True,
            text=True,
            check=True,
        )
        return run.stdout + run.stderr


def check(log):
    strike, shot, enemy = [], [], []
    for line in log.splitlines():
        if "bends," in line:
            _, actor, action, *angles = map(
                int, line.split("bends,")[1].rstrip(",").split(",")
            )
            assert len(angles) == 6
            if actor == -1 and action == 1:
                strike.append(angles)
            elif actor == -1 and action == 2:
                shot.append(angles)
            elif actor >= 0 and action == 4:
                enemy.append(angles)
        if "exchange:light-hit" in line:
            assert strike and strike[-1][4:] == [0, 0]
    assert "exchange:light-hit" in log and "exchange:shot-hit" in log
    assert any(a[4] for a in strike) and all(a[2] == 0 for a in strike)
    assert len({a[3] for a in shot}) > 1 and all(
        a[2] == a[4] == a[5] == 0 for a in shot
    )
    assert len({a[1] for a in enemy}) > 1 and all(not any(a[2:]) for a in enemy)
    print("Passed melee contact, firing chain, recoil and enemy commitment")


if __name__ == "__main__":
    check(Path(sys.argv[1]).read_text() if len(sys.argv) > 1 else replay())
