"""Bake Gallery movement using the Aletha rig and fall/land IK convention."""

import math
import struct

import bpy
import numpy as np
from pathlib import Path
from mathutils import Matrix, Vector

root = Path(__file__).resolve().parents[2]
project = root / "projects/graybox-reach"
bpy.ops.wm.open_mainfile(
    filepath=str(
        project / "source_assets/characters/aletha_closed_458/Aletha-closed-458.blend"
    )
)
r = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE")
mesh = bpy.data.objects["Aletha optimized"]
r.animation_data_clear()
names = [b.name for b in r.data.bones]
world = r.matrix_world.copy()
inv = world.inverted()
rest = {n: world @ r.data.bones[n].matrix_local for n in names}
blob = (
    project / "assets/models/aletha_closed_458/aletha_mirror_458.psxmdl"
).read_bytes()
j, parts, nv, nf, nm, *_ = struct.unpack_from("<8H", blob, 12)
off = 28 + j * 4 + nm * 8 + parts * 16
raw = np.array([struct.unpack_from("<3h", blob, off + i * 8) for i in range(nv)], float)
verts = np.array([mesh.matrix_world @ v.co for v in mesh.data.vertices])
C = Matrix(((1, 0, 0), (0, 0, -1), (0, 1, 0)))
rv = raw[:, [0, 2, 1]] * np.array([1, -1, 1])
unit = np.ptp(verts[:, 2]) / np.ptp(rv[:, 2])
center = Vector(
    ((verts.min(0) + verts.max(0)) / 2 - (rv.min(0) + rv.max(0)) / 2 * unit).tolist()
)
engine_per_m = 98 / 4096 / 16 / unit


def point(n, target):
    b = r.pose.bones[n]
    m = world @ b.matrix
    direction = m.to_3x3() @ Vector((0, 1, 0))
    q = direction.rotation_difference(Vector(target) - m.translation)
    new = (q.to_matrix() @ m.to_3x3()).to_4x4()
    new.translation = m.translation
    b.matrix = inv @ new
    bpy.context.view_layer.update()


def ik(upper, lower, end, target, pole):
    start = (world @ r.pose.bones[upper].matrix).translation
    target = Vector(target)
    axis = (target - start).normalized()
    a = r.data.bones[upper].length
    b = r.data.bones[lower].length
    distance = (target - start).length
    assert distance < (a + b) * 0.998, (upper, distance, a + b)
    along = (a * a - b * b + distance * distance) / (2 * distance)
    bend = Vector(pole) - start
    bend = (bend - axis * bend.dot(axis)).normalized()
    elbow = start + axis * along + bend * math.sqrt(max(0, a * a - along * along))
    point(upper, elbow)
    point(lower, target)
    return (world @ r.pose.bones[end].matrix).translation.copy()


def rotate(name, x, twist=0, roll=0):
    bone = r.pose.bones[name]
    m = world @ bone.matrix
    rot = (
        Matrix.Rotation(math.radians(roll), 3, "Y")
        @ Matrix.Rotation(math.radians(twist), 3, "Z")
        @ Matrix.Rotation(math.radians(x), 3, "X")
    )
    new = (rot @ m.to_3x3()).to_4x4()
    new.translation = m.translation
    bone.matrix = inv @ new
    bpy.context.view_layer.update()


def emit(b):
    for n in names:
        skin = (world @ r.pose.bones[n].matrix) @ rest[n].inverted()
        rot = skin.to_3x3()
        rr = C.transposed() @ rot @ C
        tt = C.transposed() @ (skin.translation - center + rot @ center) / unit
        flat = [round(rr[row][col] * 4096) for col in range(3) for row in range(3)]
        b.extend(struct.pack("<9h3i", *flat, *[round(v) for v in tt]))


dest = root / "assets/models/cortex-characters"


# The toe pivots on Aletha's actual silhouette. The bind rig has longer
# foot bones than the playable mesh, so pinning the ankle leaves visible slip.
mesh_bytes = (dest / "aletha-cleft.psxmdl").read_bytes()
jc, pc, vc, fc, mc = struct.unpack_from("<5H", mesh_bytes, 12)
offset = 28 + jc * 4 + mc * 8 + pc * 16


def local(vertex):
    return (
        center
        + C @ Vector(struct.unpack_from("<3h", mesh_bytes, offset + vertex * 8)) * unit
    )


# CMU 16_55 pitch in degrees, sampled by stride-reference.py.
# Each row spans half a stride.
# fmt: off
RUN_THIGH = (
    46, 41, 36, 31, 25, 18, 9, -2, -12, -22, -30, -31,
    -30, -24, -15, -6, 6, 18, 29, 37, 43, 45, 44, 41,
)
RUN_SHIN = (
    -10, -10, -14, -22, -30, -36, -41, -45, -47, -48, -49, -56,
    -59, -69, -79, -86, -89, -86, -77, -65, -51, -36, -22, -9,
)
# Minimum sole clearance in metres after toe-off and on approach.
RUN_CLEARANCE = (
    0, 0, 0, 0, 0, 0, 0.077, 0.092, 0.115, 0.134, 0.11, 0.081,
    0, 0, 0, 0, 0, 0.084, 0.073, 0.068, 0.071, 0.078, 0.075, 0.059,
)
# fmt: on


def plant(target, foot, u, fast, toe, slow):
    first = 54 if foot == "LeftFoot" else 76
    pivot = rest[foot].translation
    rot = Matrix.Rotation(math.radians(toe), 3, "X")
    offsets = [rot @ (local(i) - pivot) for i in range(first, first + 9)]
    contact = offsets[4]
    # At heel strike bring the sole down, then roll forward over the toe.
    # Release the slower gait earlier so its toe clears the floor before returning.
    k = (u % 1) * 24
    end = 13 if slow else 5 if fast else 7
    weight = max(0, 1 - max(0, k - end) / (2 if fast or slow else 1.3))
    distance = (76 if slow else 200 if fast else 136) * k / 24
    reach = (17.75 if slow else 12.6 if fast else 15.3) - distance
    desired_y = center.y - reach / engine_per_m - contact.y
    target.y += weight * (desired_y - target.y)
    ground = local(first + 4).z - min(v.z for v in offsets)
    if slow:
        weight = max(0, 1 - max(0, k - 12) / 2)
    target.z = ground + max(0, target.z - ground) * (1 - weight)
    if fast:
        # Leave enough clearance for the quantized toe on rising floors.
        target.z = max(target.z, ground + curve(RUN_CLEARANCE, u))


def curve(seq, t):
    u = (t % 1) * len(seq)
    i = int(u)
    a, b, c, d = [seq[(i + off) % len(seq)] for off in [-1, 0, 1, 2]]
    t = u - i
    return b + 0.5 * t * (
        (c - a) + t * ((2 * a - 5 * b + 4 * c - d) + t * (3 * (b - c) + d - a))
    )


def orient(name, vec):
    start = (world @ r.pose.bones[name].matrix).translation
    point(name, start + vec)


def setrest(name, ang):
    bone = r.pose.bones[name]
    m = rest[name].copy()
    m.translation = (world @ bone.matrix).translation
    bone.matrix = inv @ m
    bpy.context.view_layer.update()
    rotate(name, ang)


def swing(name, deg, spread):
    a = math.radians(deg)
    orient(name, Vector((spread, -math.sin(a), -math.cos(a))))


def check_hand_clearance(data, frames):
    """Check the actual skinned triangles at each key and halfway between."""
    from mathutils.bvhtree import BVHTree

    owners = np.zeros(vc, dtype=int)
    for i in range(pc):
        joint, start, count = struct.unpack_from(
            "<3H", mesh_bytes, offset - pc * 16 + i * 16
        )
        owners[start : start + count] = joint
    vertices = np.array(
        [struct.unpack_from("<3hBB", mesh_bytes, offset + i * 8) for i in range(vc)]
    )
    faces = np.array(
        [
            struct.unpack_from("<HxxHxxHxx", mesh_bytes, offset + vc * 8 + i * 12)
            for i in range(fc)
        ]
    )
    face_joints = owners[faces]
    hands = faces[np.isin(face_joints, [13, 21]).any(axis=1)].tolist()
    body = faces[np.isin(face_joints, [0, 1, 4, 7, 8]).all(axis=1)].tolist()
    assert hands and body

    def skin(frame):
        poses = np.frombuffer(
            data,
            dtype=[("rot", "<i2", (3, 3)), ("pos", "<i4", 3)],
            count=jc,
            offset=20 + frame * jc * 30,
        )

        def deform(ids):
            return (
                np.einsum("ni,nij->nj", vertices[:, :3], poses["rot"][ids] / 4096.0)
                + poses["pos"][ids]
            )

        w = vertices[:, 4, None] / 255.0
        return (1 - w) * deform(owners) + w * deform(
            np.where(w[:, 0] > 0, vertices[:, 3], 0)
        )

    previous = skin(frames - 1)
    for frame in range(frames):
        current = skin(frame)
        for points in (current, (previous + current) / 2):
            coords = points.tolist()
            palm = BVHTree.FromPolygons(coords, hands, all_triangles=True)
            trunk = BVHTree.FromPolygons(coords, body, all_triangles=True)
            assert not palm.overlap(trunk), ("hand intersects body", frame)
        previous = current


def check_drive_clearance(data, frames):
    """Approximate straight sprint post-blend angles at cruise and launch."""
    for pitch in [105, 195, 240]:
        trial = bytearray(data)
        for frame in range(frames):
            bones = np.frombuffer(
                trial,
                dtype=[("rot", "<i2", (3, 3)), ("pos", "<i4", 3)],
                count=jc,
                offset=20 + frame * jc * 30,
            )

            def turn(parent, first, last, bind, angle):
                R = np.array(Matrix.Rotation(angle * math.tau / 4096, 3, "X"))
                pivot = (
                    bones["rot"][parent].T @ np.array(bind, dtype=float) / 256
                    + bones["pos"][parent]
                )
                rows = bones[first:last]
                rows["pos"] = np.rint((rows["pos"] - pivot) @ R.T + pivot)
                rows["rot"] = np.rint(rows["rot"] @ R.T)

            turn(10, 11, 18, [-299, 1162, -415], -83 - pitch // 4)
            turn(18, 19, 26, [299, 1162, -415], -104 - pitch // 4)
            turn(0, 7, 26, [0, 512, -347], pitch)
        check_hand_clearance(trial, frames)
        print("clear", pitch)


def check_sprint(data, frames):
    """Measure the exported transforms, including the wrap from 23 to 0."""

    def matrix(frame, joint):
        start = 20 + (frame * len(names) + joint) * 30
        return np.frombuffer(data, "<i2", 9, start).reshape(3, 3).T / 4096

    def degrees(a, b):
        return math.degrees(math.acos(np.clip((np.trace(a.T @ b) - 1) / 2, -1, 1)))

    # Measure the exported silhouette instead of summing local rotations.
    def anchor(frame, name):
        joint = names.index(name)
        start = 20 + (frame * len(names) + joint) * 30
        bind = C.transposed() @ (rest[name].translation - center) / unit
        return matrix(frame, joint) @ np.array(bind) + np.frombuffer(
            data, "<i4", 3, start + 18
        )

    # At touchdown the same-side wrist trails the hip and the other
    # wrist leads it. Measure in the exported mesh's forward axis.
    for frame, rear, lead in [(0, "Left", "Right"), (12, "Right", "Left")]:
        hip = anchor(frame, "Hips")[2]
        trail = (hip - anchor(frame, rear + "Hand")[2]) * unit
        reach = (anchor(frame, lead + "Hand")[2] - hip) * unit
        print("touchdown", frame, "trail", trail, "reach", reach)
        assert trail > 0.07 and reach > 0.4, (frame, trail, reach)

    # From behind, the wrist opens outside the shoulder at contact,
    # then sweeps back under it. Check both beats on each arm.
    for frame, side, outward in [(0, "Left", 1), (12, "Right", -1)]:

        def lateral(i):
            wrist = anchor(i, side + "Hand")
            shoulder = anchor(i, side + "UpperArm")
            return outward * (wrist[0] - shoulder[0]) * unit

        opening = lateral(frame)
        passing = lateral(frame + 7)
        print("rear wrist", side, opening, passing)
        assert 0.20 < opening < 0.30 and abs(passing) < 0.10, (side, opening, passing)

    # Check the rear silhouette on both loaded steps after touchdown.
    # The pelvis carries the weight while the gaze stays near the path.
    for frame, outward in [(2, 1), (14, -1)]:

        def pair(part):
            return [anchor(frame, side + part) for side in ("Left", "Right")]

        hip = np.mean(pair("UpperLeg"), axis=0)
        neck = anchor(frame, "Neck")
        left, right = pair("UpperArm")
        dx, dy, _ = left - right
        bank = -outward * math.degrees(math.atan2(dy, dx))
        offset = outward * (hip[0] - neck[0]) * unit
        print("loaded step", frame, "shoulder bank", bank, "hip offset", offset)
        assert 12 < bank < 21 and 0.035 < offset < 0.08, (frame, bank, offset)

    lean, gaze = [], []
    for frame in range(frames):
        axis = sum(
            anchor(frame, side + "UpperArm") - anchor(frame, side + "UpperLeg")
            for side in ("Left", "Right")
        )
        lean.append(math.degrees(math.atan2(axis[2], axis[1])))
        forward = matrix(frame, names.index("Neck"))[:, 2]
        gaze.append(math.degrees(math.atan2(-forward[1], forward[2])))
    print("sprint pitch", min(lean), max(lean), "gaze range", np.ptp(gaze))
    assert 16 < min(lean) and max(lean) < 26, lean
    assert np.ptp(lean) > 3 and np.ptp(gaze) < 6, (lean, gaze)

    for side in ("Left", "Right"):
        chain = [names.index(side + part) for part in ("UpperArm", "LowerArm", "Hand")]
        for joint in chain:
            path = [matrix(i, joint) for i in range(frames)]
            # Catch an IK flip or discontinuity even at the closing sample.
            step = max(degrees(path[i - 1], path[i]) for i in range(frames))
            assert step < 22, (names[joint], "angular step", step)
        for parent, joint, minimum in zip(chain, chain[1:], (50, 25)):
            # A rigid wrist can travel a long way carried by the forearm.
            # Test relative rotation to ensure the joint itself articulates.
            relative = [matrix(i, parent).T @ matrix(i, joint) for i in range(frames)]
            arc = max(degrees(a, b) for a in relative for b in relative)
            assert arc > minimum, (names[joint], "relative motion", arc)


for fast, label in [(False, "flow"), (True, "drive"), (False, "poise")]:
    slow = label == "poise"
    frames = 24
    b = bytearray(
        b"PSXA" + struct.pack("<HHI4H", 1, 0, 8 + 26 * 30 * frames, 26, frames, 24, 0)
    )
    for frame in range(frames):
        t = frame / frames
        for bone in r.pose.bones:
            bone.matrix_basis = Matrix.Identity(4)
        bpy.context.view_layer.update()
        hips = r.pose.bones["Hips"]
        m = world @ hips.matrix
        w = math.cos(2 * math.pi * (t - 0.045))
        drop = curve(
            [0.098, 0.116, 0.128, 0.118, 0.092, 0.067, 0.061, 0.078]
            if fast
            else [0.10, 0.093, 0.084, 0.071, 0.06, 0.051, 0.061, 0.083],
            t * 2,
        )
        if slow:
            # CMU 16_15 pelvis rises over the supporting leg and descends
            # into double support. One complete rise per half stride.
            drop = curve([0.108, 0.101, 0.078, 0.061, 0.069, 0.089], 2 * t)
        m.translation += Vector(
            (
                (0.034 if slow else 0.077 if fast else 0.043)
                * math.sin(2 * math.pi * (t + (0.125 if fast else 0.045))),
                0.012 * math.cos(4 * math.pi * t),
                -drop,
            )
        )
        hips.matrix = inv @ m
        bpy.context.view_layer.update()
        # Transfer weight onto the planted leg. The ribs answer the pelvis
        # a little later, then the neck stabilizes the eyes over the foot.
        beat = 2 * math.pi * t
        settle = math.sin(beat + 0.26)
        ribs = math.sin(beat - 0.22)
        lead = math.cos(beat + 0.12)
        tilt = (25 if fast else 6) + (4 if fast else 2) * math.sin(2 * beat - 0.3)
        if slow:
            tilt = 3 + math.sin(2 * beat - 0.3)
        # Carry the chest forward from the pelvis. The rest rig leans
        # back, so bending the spine alone leaves the silhouette upright.
        # Load the hips first, then let the ribs follow into compression.
        drive = 13 + 2 * math.cos(2 * beat) if fast else 0
        # In Drive, counter the early pelvis shift through the spine.
        # Clavicles add the dip independently as the bent elbow passes.
        rotate(
            "Hips",
            drive,
            -(14 if fast else 7) * w,
            -5 * math.sin(beat + 0.7) if fast else -2.5 * settle,
        )
        rotate(
            "Spine",
            tilt * 0.61,
            (14 if fast else 10) * w,
            -5 * math.cos(beat) if fast else 4 * settle - 5 * ribs,
        )
        rotate(
            "Chest",
            tilt * 0.39,
            (22 if fast else 9) * lead,
            -6 * lead if fast else 8 * ribs,
        )
        # Keep the gaze steady while the trunk pitches beneath it.
        counter = drive - 3 + 0.8 * math.sin(2 * beat - 0.8) if fast else 0
        rotate(
            "Neck",
            -tilt * 0.84 - counter,
            -(20 if fast else 10) * lead,
            11 * lead + 5 * settle if fast else -4 * ribs,
        )
        for side, sign in (("Left", 1), ("Right", -1)):
            u = t + (0.5 if sign < 0 else 0)
            foot = side + "Foot"
            start = (world @ r.pose.bones[side + "UpperLeg"].matrix).translation
            if fast:
                # CMU 16_55, signed pitch relative to vertical. Start support
                # three samples past maximum ankle reach, then let the foot
                # travel back while the hip passes above the planted toe.
                k = (frame + (12 if sign < 0 else 0)) % 24
                f = (k + 3) % 24
                target = start.copy()
                for bone, pitch in (
                    ("UpperLeg", RUN_THIGH[f]),
                    ("LowerLeg", RUN_SHIN[f]),
                ):
                    length = r.data.bones[side + bone].length
                    target.y -= length * math.sin(math.radians(pitch))
                    target.z -= length * math.cos(math.radians(pitch))
                target.x = sign * (0.05 + 0.026 * math.sin(math.pi * k / 24) ** 2)
                # Fold the heel earlier, then drive the knee through before
                # reaching forward. Leave the contact interval untouched.
                target.z += curve(
                    [0, 0, 0, 0, 0.042, 0.098, 0.13, 0.14, 0.122, 0.09, 0.052, 0.018], u
                )
                if k >= 20:
                    target.y = start.y - [0.165, 0.25, 0.31, 0.348][k - 20]
                toe = curve([4, 16, 49, 78, 88, 94, 90, 75, 52, 26, 7, 0], u)
            else:
                y = curve(
                    [
                        -0.282,
                        -0.097,
                        0.088,
                        0.273,
                        0.404,
                        0.452,
                        0.354,
                        0.135,
                        -0.152,
                        -0.272,
                        -0.345,
                        -0.354,
                    ],
                    u,
                )
                lift = curve(
                    [
                        0,
                        0,
                        0,
                        0.024,
                        0.152,
                        0.194,
                        0.218,
                        0.196,
                        0.152,
                        0.098,
                        0.087,
                        0.062,
                    ],
                    u,
                )
                toe = curve([-4, 0, 5, 28, 47, 55, 56, 41, 26, 10, -3, -10], u)
                if slow:
                    # The foot rolls off the toes after the other heel lands.
                    # Keep the returning ankle low as it crosses the planted foot.
                    y = curve(
                        [
                            -0.34,
                            -0.23,
                            -0.12,
                            0,
                            0.11,
                            0.22,
                            0.33,
                            0.448,
                            0.324,
                            0.13,
                            -0.09,
                            -0.29,
                        ],
                        u,
                    )
                    lift = curve(
                        [0.003, 0, 0, 0, 0, 0, 0.02, 0.154, 0.183, 0.162, 0.096, 0.044],
                        u,
                    )
                    toe = curve([-10, -3, 0, 0, 0, 4, 16, 37, 49, 34, 8, -8], u)
                target = rest[foot].translation.copy()
                target.x = sign * (0.046 + 0.08 * lift)
                target.y += y
                target.z += lift + max(0, toe) * 0.0019 * max(0, 1 - lift / 0.16)
            plant(target, foot, u, fast, toe, slow)
            delta = target - start
            if delta.length > 0.739:
                target = start + delta.normalized() * 0.739
            ik(
                side + "UpperLeg",
                side + "LowerLeg",
                foot,
                target,
                (target.x * 1.27, -0.8, 0.58),
            )
            setrest(foot, toe)
            # The palm describes a loop in three dimensions. Open the
            # elbow on the backswing and sweep the hand inward on the return.
            # CMU Graphics Lab, subject 16, trials 15 and 55 (120 Hz).
            # Pitch from shoulder to elbow and elbow to wrist, in degrees.
            # Average both sides half a cycle apart from the leading ankle's
            # maximum reach (walk samples 132:270, run 102:174, zero based).
            # Keep the phase of the capture and adapt amplitude to Aletha.
            phase = u + (0.012 if sign < 0 else -0.006)
            if fast:
                # Retarget the run to the toe contact, not maximum ankle
                # reach. The elbow reverses first, then the wrist. Let the
                # trailing arm unfold behind the silhouette at touchdown.
                upper = curve(
                    [-83, -65, -30, 8, 26, 33, 26, 9, -22, -53, -75, -88], phase
                )
                fore = curve([-3, 17, 51, 90, 124, 142, 142, 119, 85, 51, 20, 0], phase)
                hand = curve(
                    [-19, -1, 33, 69, 103, 132, 146, 135, 105, 69, 34, 4], phase - 0.021
                )
                # The collarbone leads the arm through the passing pose.
                phase += 0.06
            else:
                upper = (
                    2.0 * curve([-9, -9, -8, -6, -2, 1, 3, 2, -2, -4, -6, -9], phase)
                    - 3
                )
                fore = (
                    1.85
                    * curve([13, 10, 12, 17, 24, 31, 35, 34, 31, 28, 24, 19], phase)
                    - 15
                )
                hand = curve([-1, -13, -19, -17, -8, 4, 18, 30, 37, 34, 25, 12], phase)
                phase += 0.04
            if slow:
                upper = upper * 0.68
                fore = fore * 0.7 + 3
                hand = hand * 0.65
            reach = math.cos(2 * math.pi * phase)
            passing = math.sin(2 * math.pi * phase)
            front = (1 - reach) * 0.5
            # The clavicle starts lifting before the hand reverses. Let
            # the loaded shoulder sink as the opposite arm comes through.
            clavicle = -0.15 - 0.13 * passing + 0.04 * front
            if fast:
                clavicle -= (
                    0.09 * math.cos(2 * beat - 0.9)
                    + 0.25 * sign * math.cos(beat - 0.45)
                    + 0.04 * reach
                )
            orient(
                side + "Shoulder",
                Vector(
                    (
                        sign,
                        (0.64 if fast else 0.17) * reach,
                        clavicle,
                    )
                ),
            )
            # Open the trailing elbow and let the wrist follow, with a tighter
            # inward reach only once the hand is in front of the ribcage.
            spread = curve(
                [0.75, 0.74, 0.55, 0.32, 0.23, 0.22, 0.25, 0.38, 0.54, 0.71, 0.77, 0.78]
                if fast
                else [
                    0.27,
                    0.30,
                    0.34,
                    0.40,
                    0.43,
                    0.45,
                    0.42,
                    0.33,
                    0.28,
                    0.36,
                    0.46,
                    0.40,
                ],
                phase,
            )
            sweep = curve(
                [
                    0.17,
                    0.21,
                    0.33,
                    0.05,
                    -0.08,
                    -0.25,
                    -0.39,
                    -0.43,
                    -0.29,
                    -0.05,
                    0.12,
                    0.25,
                ]
                if fast
                else [
                    0.12,
                    0.18,
                    0.19,
                    0.14,
                    0.09,
                    0.07,
                    0.01,
                    -0.13,
                    -0.21,
                    -0.10,
                    0.12,
                    0.19,
                ],
                phase,
            )
            swing(side + "UpperArm", upper, sign * spread)
            swing(side + "LowerArm", fore, sign * sweep)
            swing(side + "Hand", hand, sign * (sweep + 0.11 * passing))
        emit(b)
    # PSXA stores an extra endpoint. The runtime loops over count - 1.
    b.extend(b[20 : 20 + 26 * 30])
    struct.pack_into("<I", b, 8, len(b) - 12)
    struct.pack_into("<H", b, 14, frames + 1)
    check_hand_clearance(b, frames)
    if fast:
        check_sprint(b, frames)
        check_drive_clearance(b, frames)
    (dest / (label + ".psxanim")).write_bytes(b)
