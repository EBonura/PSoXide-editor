"""Compare two ordered PSoXide captures, allowing differences in frame holds."""

import argparse
import csv
import hashlib
from itertools import groupby
from pathlib import Path


def frames(path, start):
    if path.is_file():
        for line in path.read_text().splitlines():
            tick, poll, digest = line.split()
            if int(poll) >= start:
                yield int(tick), int(poll), digest
        return
    with (path / "run.csv").open() as log:
        for row in csv.DictReader(log):
            tick, poll = int(row["route_tick"]), int(row["port1_polls"])
            if poll >= start:
                image = path / f"tick-{tick:06}.ppm"
                yield tick, poll, hashlib.sha256(image.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("candidate", type=Path, nargs="?")
    parser.add_argument("--start", type=int, default=580, help="first pad poll")
    args = parser.parse_args()
    a = list(frames(args.reference, args.start))
    if not a:
        parser.error("empty reference")
    if args.candidate is None:
        for frame in a:
            print(*frame)
        return
    b = list(frames(args.candidate, args.start))
    # Never sort or discard nonadjacent repeats. A late redraw of a stale
    # room must fail even if every individual image appeared before.
    old, new = [
        [next(group) for _, group in groupby(seq, key=lambda row: row[2])]
        for seq in (a, b)
    ]
    for idx, (left, right) in enumerate(zip(old, new)):
        if left[2] != right[2]:
            raise SystemExit(
                f"Presentation {idx} differs at reference tick {left[0]} "
                f"and candidate tick {right[0]}"
            )
    if len(old) != len(new):
        raise SystemExit(f"Presentation counts differ ({len(old)} vs {len(new)})")
    changed = sum(x[2] != y[2] for x, y in zip(a, b)) + abs(len(a) - len(b))
    print(f"{len(old)} matching presentations in order across {len(a)} and "
          f"{len(b)} refreshes, {changed} refreshes differ in timing")


if __name__ == "__main__":
    main()
