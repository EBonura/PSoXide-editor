"""Verify the contact patch after cooking, skinning, blending and movement."""

from pathlib import Path
from statistics import median
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[2]
disc = root / "build/cortex-stride/crosscut-diag/Intake.cue"


def write_tape(route, pressure=False, *, corner=False, pause=None):
    # Walk through the turn, sprint up the first incline, then release.
    changes = {
        0: (0, 128, 128),
        450: (0, 128, 1),
        582: (0, 1, 128),
        726: (0, 128, 1),
        850: (8192, 128, 1),
        1020: (0, 128, 1),
        1080: (0, 128, 128),
    }
    if pressure:
        changes = {
            0: (0, 128, 128),
            450: (0, 128, 69),
            620: (0, 128, 1),
            680: (0, 128, 69),
            760: (0, 128, 128),
        }
    if corner:
        # Hold Circle into the left rib, then push forward under the overhang.
        changes = {
            0: (0, 128, 128),
            450: (8192, 128, 1),
            582: (8192, 1, 128),
            670: (8192, 128, 1),
        }
    if pause is not None:
        # Release in the aisle, resume on the next support, then turn
        # into the wall to test the other shoulder under compression.
        changes = {
            0: (0, 128, 128),
            450: (8192, 128, 1),
            522: (0, 128, 128),
            522 + pause: (8192, 128, 1),
            602: (8192, 1, 128),
            629: (0, 128, 128),
        }
    with route.open("w") as f:
        f.write(
            "psoxide-tape,v2,clock=pad_poll,start_poll=0\nframe,buttons,right_x,right_y,left_x,left_y\n"
        )
        for poll in range(1122):
            if poll in changes:
                buttons, x, y = changes[poll]
            f.write(f"{poll},{buttons},128,128,{x},{y}\n")


def capture(pressure=False, *, corner=False, pause=None):
    with tempfile.TemporaryDirectory() as tmp:
        route = Path(tmp) / "stride.csv"
        write_tape(route, pressure, corner=corner, pause=pause)
        stop = (
            660 if pause is not None else 795 if corner else 780 if pressure else 1120
        )
        proc = subprocess.run(
            [
                root / ".tools/cortex/editor",
                "launch",
                "--guest-debug-log",
                "--path",
                disc,
                "--embedded-playtest",
                "--input-tape",
                route,
                f"--stop-at-poll={stop}",
                "--steps=4000000000",
                "--route-log",
                Path(tmp) / "route.csv",
            ],
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            check=True,
        )
        return proc.stdout


def samples(log):
    poses = {}
    for line in log.splitlines():
        if "stride," in line:
            row = list(map(int, line.split("stride,", 1)[1].rstrip(",").split(",")))
            assert len(row) == 12
            poses[row[0]] = row
    return poses


def check_corner(log):
    """Catch a ceiling-induced close-up while the player is pinned to a rib."""
    rows = [
        list(map(int, line.split("camera-pose,", 1)[1].rstrip(",").split(",")))
        for line in log.splitlines()
        if "camera-pose," in line
    ]
    window = [row for row in rows if 580 <= row[0] <= 785]
    assert [r[0] for r in window] == list(range(580, 786))
    # Ensure this is the intended wall contact. A different route on open
    # ground can have a steady boom and still miss the regression entirely.
    assert all(r[1:4] == [1296, 240, 2145] for r in window[30:80])
    assert window[-1][1:4] == [1296, 240, 2106]
    shortest = min(r[12] for r in window)
    jump = max(
        abs(a[axis] - b[axis]) for a, b in zip(window, window[1:]) for axis in (4, 5, 6)
    )
    print("Rib corner minimum distance", shortest, "largest axis step", jump)
    assert shortest >= 200 and jump <= 10
    assert all(r[10] == 0 and r[18] == 0 for r in window)


def check_pressure(log):
    poses = samples(log)
    for first, last, cycle in [(465, 610, 76), (635, 670, 136), (700, 752, 76)]:
        rows = [poses[i] for i in range(first, last)]
        travel = rows[0][5] - rows[-1][5]
        # The motor quantizes phase once per tick, before sampling 24 keys.
        for a, b in zip(rows, rows[1:]):
            assert a[3] == b[3] and a[1] == b[1] == 0
            delta = (b[2] - a[2]) % (24 * 4096)
            assert delta == 24 * ((a[5] - b[5]) * 4096 // cycle), (a, b, cycle)
        assert travel > 1.7 * (last - first)
        if cycle == 136:
            continue
        for foot in (6, 9):
            slip = []
            for i in range(len(rows) - 4):
                window = rows[i : i + 5]
                if all(r[foot + 1] <= r[4] for r in window):
                    slip.append(abs(window[0][foot + 2] - window[-1][foot + 2]))
            print(
                "walk",
                first,
                foot,
                len(slip),
                "windows, median",
                median(slip),
                "peak",
                max(slip),
            )
            assert len(slip) >= 10 and median(slip) <= 1 and max(slip) <= 4
    for first in (610, 670):
        steps = [
            (poses[i + 1][2] - poses[i][2]) % (24 * 4096)
            for i in range(first, first + 23)
        ]
        assert 0 < min(steps) and max(steps) < 5400, steps


def check_transfers(log):
    """Measure both sides of the walk/run boundary and the last contact."""
    poses = samples(log)
    transfers = []
    for line in log.splitlines():
        if "transfer," in line:
            transfers.append(
                list(map(int, line.split("transfer,")[1].rstrip(",").split(",")))
            )
    for poll, action in [(850, 2), (1020, 1), (1080, 0)]:
        rows = [r for r in transfers if r[1] == action and abs(r[0] - poll) < 14]
        assert len(rows) == (7 if action == 0 else 6), rows
        assert all(a[0] + 1 == b[0] and a[2] < b[2] for a, b in zip(rows, rows[1:]))
        assert rows[-1][2] > 3700
        if action:
            for tick, _, _, cycle, *_ in rows:
                assert poses[tick][2] == cycle * 24
        else:
            tick, _, alpha, cycle, left, right = rows[0]
            last = poses[tick - 1]
            assert alpha == 0 and cycle * 24 == last[2]
            assert all(row[3] == cycle for row in rows)
            assert (
                abs(left - (last[8] - last[5])) <= 1
                and abs(right - (last[11] - last[5])) <= 1
            )
            print("Release held both toes at phase", cycle)


def check_restart(log, pause):
    """Compare actual mixed toe positions across a release and re-press."""

    def records(tag):
        rows = {}
        for line in log.splitlines():
            if tag in line:
                tick, *values = map(int, line.split(tag, 1)[1].rstrip(",").split(","))
                rows[tick] = values
        return rows

    transfers = records("transfer,")
    balance = records("balance,")
    camera = records("camera-pose,")
    start = min(t for t, row in transfers.items() if row[0] == 2)
    stop = start + 72
    resume = stop + pause
    assert transfers[stop][:2] == [0, 0]
    assert transfers[resume][0] == 2
    assert all(camera[t][:3] == camera[stop - 1][:3] for t in range(stop, resume))
    assert camera[resume][2] < camera[stop][2]
    phase = transfers[stop][2]
    step = transfers[start][2]
    if pause == 4:
        # Reversing an incomplete stop must retain the outgoing leg.
        assert transfers[resume][2] == (phase + step) % 4096
        jump = max(abs(transfers[resume][j] - transfers[resume - 1][j]) for j in (3, 4))
        assert jump <= 5, jump
        print("Interrupted sprint, peak relative toe change", jump)
        return

    assert 1024 < phase < 2048 and transfers[resume][2] == 2048 + step
    release = [transfers[t] for t in range(stop, stop + 11)]
    assert all(row[0] == 0 and row[2] == phase for row in release)
    assert all(a[1] < b[1] for a, b in zip(release, release[1:]))
    assert release[-1][1] > 4000 and stop + 11 not in transfers
    # Compression peaks after stopping. A different support reverses the twist.
    assert balance[stop + 2][2] > balance[stop][2] > balance[stop + 10][2]
    assert balance[stop + 2][4] < -80
    hit = min(t for t, row in transfers.items() if t > resume and row[0] == 0)
    assert balance[hit + 2][4] > 80
    corner = resume + 32
    assert balance[corner + 2][3] > balance[corner + 7][3] > 60
    print("Opposite sprint leads, both stops and corner follow-through passed")


def check_follow_through(log):
    """Check the spring outputs at the first turn and final stick release."""
    poses = {}
    for line in log.splitlines():
        if "bends," in line:
            tick, actor, state, *angles = map(
                int, line.split("bends,")[1].rstrip(",").split(",")
            )
            if actor == -1 and state in (0, 5):
                poses[tick] = (state, angles)
    # The boot shifts simulation ticks slightly relative to the pad tape.
    turn = range(570, 600)

    def peak(j):
        return max(turn, key=lambda t: abs(poses[t][1][j]))

    head, chest = peak(0), peak(4)
    assert 0 < chest - head < 8 and abs(poses[head][1][0]) > 100
    stop = next(t for t in range(1070, 1090) if poses[t][0] == 0)
    release = [poses[t][1] for t in range(stop, stop + 21)]
    assert release[0][2] < 0 and release[0][3] < 0
    # Both arms carry through neutral after the motor has already stopped.
    crossing = [next(i for i, a in enumerate(release) if a[j] >= 0) for j in (2, 3)]
    assert 0 < crossing[0] < crossing[1] < 12
    assert max(abs(release[-1][j]) for j in (2, 3, 5)) < 16
    print("Turn lead", chest - head, "ticks, arm follow-through", crossing)


def measure(log):
    poses = samples(log)
    for run, start, end, speed in ((0, 750, 846, 4), (1, 865, 1015, 6.5)):
        # Stable heading on the approach and slope. Compare the same four
        # tick interval, even when the two clips have different contact times.
        rows = [poses[i] for i in range(start, end)]
        assert all(r[1] == run and r[3] == rows[0][3] for r in rows)
        assert abs(rows[0][5] - rows[-1][5] - speed * (len(rows) - 1)) <= 1
        drifts = []
        for side in (6, 9):
            foot = []
            for i in range(len(rows) - 4):
                window = rows[i : i + 5]
                # Quantized toe at or below the actor's floor plane.
                if all(r[side + 1] <= r[4] for r in window):
                    foot.append(abs(window[0][side + 2] - window[-1][side + 2]))
            assert len(foot) >= 10, (
                "insufficient grounded samples",
                run,
                side,
                len(foot),
            )
            drifts.extend(foot)
        print(
            "sprint" if run else "travel",
            len(drifts),
            "windows, median",
            median(drifts),
            "peak",
            max(drifts),
        )
        if len(sys.argv) == 1:
            assert median(drifts) <= 1 and max(drifts) <= 4


def compare_pose_logs(reference, candidate):
    """Ignore host timestamps but require the same samples in simulation order."""
    tags = ["camera-pose,", "stride,", "bends,", "transfer,"]
    if "balance," in reference or "balance," in candidate:
        tags.append("balance,")
    for tag in tags:

        def rows(log):
            return [line.split(tag, 1)[1] for line in log.splitlines() if tag in line]

        before, after = rows(reference), rows(candidate)
        if not before or len(before) != len(after):
            raise ValueError(
                f"{tag} expected a nonempty trace of equal length, got {len(before)} and {len(after)}"
            )
        for a, b in zip(before, after):
            if a != b:
                raise ValueError(f"{tag} changed from {a} to {b}")
        print(tag.rstrip(","), len(before), "identical samples")


if __name__ == "__main__":
    if len(sys.argv) == 3:
        compare_pose_logs(Path(sys.argv[1]).read_text(), Path(sys.argv[2]).read_text())
        sys.exit(0)
    log = Path(sys.argv[1]).read_text() if len(sys.argv) > 1 else capture()
    measure(log)
    if len(sys.argv) == 1 or "bends," in log and ",-1,5," in log:
        check_follow_through(log)
    if len(sys.argv) == 1:
        check_transfers(log)
        check_pressure(capture(True))
        check_corner(capture(corner=True))
        for pause in (4, 48):
            check_restart(capture(pause=pause), pause)
