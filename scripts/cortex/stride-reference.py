"""Recover the limb pitch samples and torso lean used by stride.py from CMU subject 16.

Pass a directory containing 16.asf, 16_15.amc and 16_55.amc from
https://mocap.cs.cmu.edu/search.php?subjectnumber=16 . Requires numpy.
Angles use +Z forward and +Y up, measured from the downward vertical.
"""

from pathlib import Path
import numpy as np
import sys

folder = Path(sys.argv[1])
src = (folder / "16.asf").read_text()


def rot(v):
    x, y, z = np.radians(v)
    a, b, c = np.cos([x, y, z])
    i, j, k = np.sin([x, y, z])
    return np.array(
        [
            [c * b, c * j * i - k * a, c * j * a + k * i],
            [k * b, k * j * i + c * a, k * j * a - c * i],
            [-j, b * i, b * a],
        ]
    )


bones = {}
for block in src.split(":bonedata")[1].split(":hierarchy")[0].split("begin")[1:]:
    d = {
        line.split()[0]: line.split()[1:] for line in block.splitlines() if line.strip()
    }
    bones[d["name"][0]] = (
        rot(list(map(float, d["axis"][:3]))),
        np.array(d["direction"], float) * float(d["length"][0]),
        d.get("dof", []),
    )
parent = {}
for line in src.split(":hierarchy")[1].splitlines():
    if len(line.split()) > 1:
        a, *b = line.split()
        for n in b:
            parent[n] = a


def fk(data):
    p = {"root": np.array(data["root"][:3])}
    r = {"root": rot(data["root"][3:])}
    for n, a in parent.items():
        C, d, axes = bones[n]
        v = dict(zip(axes, data.get(n, [])))
        r[n] = r[a] @ C @ rot([v.get("r" + k, 0) for k in "xyz"]) @ C.T
        p[n] = p[a] + r[n] @ d
    return p


def take(name):
    frames = []
    for line in (
        (folder / ("16_15.amc" if name == "walk" else "16_55.amc"))
        .read_text()
        .splitlines()[3:]
    ):
        n, *v = line.split()
        if n.isdigit():
            frames.append({})
        else:
            frames[-1][n] = list(map(float, v))
    pts = list(map(fk, frames))
    return {k: np.array([p[k] for p in pts]) for k in pts[0]}


def pitch(d):
    return np.degrees(np.arctan2(d[:, 2], -d[:, 1]))


for name, start, n in [("walk", 132, 138), ("run", 102, 72)]:
    p = take(name)
    # Measure the actual shoulder line above the hips. A local joint
    # rotation alone misses the slope of the bind pose.
    torso = sum(p[side + "clavicle"] - p[side + "hipjoint"] for side in "lr")
    lean = np.degrees(np.arctan2(torso[:, 2], torso[:, 1]))[start : start + n]
    print(name, "torso degrees", np.round([lean.min(), lean.max()], 1))
    if name == "run":
        print(name, "left support", lean[9:27:3].round(1))
    for part in ["humerus", "radius"] + (["femur", "tibia"] if name == "run" else []):
        paths = []
        for side in "lr":
            k = side + part
            x = pitch(p[k] - p[parent[k]])[start : start + n]
            x = np.roll(x, 0 if side == "l" else n // 2)
            paths.append(x)
        avg = np.mean(paths, 0)
        if part in ("femur", "tibia"):
            print(name, part, avg[::3].round().astype(int).tolist())
            continue
        avg = np.mean([np.roll(avg, i) for i in range(-n // 24, n // 24 + 1)], axis=0)
        print(
            name,
            part,
            avg[np.rint(np.arange(12) * n / 12).astype(int)].round().astype(int),
        )
