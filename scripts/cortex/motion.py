"""Bake Gallery movement using the Aletha rig and fall/land IK convention."""

import bpy, math, struct
import numpy as np
from pathlib import Path
from mathutils import Matrix, Vector

root = Path(__file__).resolve().parents[2]
project = root / "projects/graybox-reach"
out = project / "source_assets/animations/player/fall_land_v1"
bpy.ops.wm.open_mainfile(
    filepath=str(out.parent / "zenith_ranged_v1/zenith-ranged.blend")
)
r = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE")
r.animation_data.action = bpy.data.actions["Aletha_Zenith_aim"]
bpy.context.scene.frame_set(0)
bpy.context.view_layer.update()
ready_hand = (r.matrix_world @ r.pose.bones["RightHand"].matrix).to_3x3().copy()
bpy.ops.wm.open_mainfile(
    filepath=str(
        project / "source_assets/characters/aletha_closed_458/Aletha-closed-458.blend"
    )
)
s = bpy.context.scene
r = next(o for o in s.objects if o.type == "ARMATURE")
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


def rotate(name, x, twist=0):
    bone = r.pose.bones[name]
    m = world @ bone.matrix
    rot = Matrix.Rotation(math.radians(twist), 3, "Z") @ Matrix.Rotation(
        math.radians(x), 3, "X"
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


# Compression, push, extension, catch, recover. Forward is -Y.
keys = [
    (0.15, 18, -0.16, 0.12, 0.01, 0.01, 0.24),
    (0.22, 34, -0.17, 0.37, 0.07, 0.10, 0.42),
    (0.16, 39, -0.13, 0.49, 0.17, 0.16, 0.48),
    (0.13, 34, -0.24, 0.44, 0.14, 0.14, 0.43),
    (0.16, 23, -0.36, 0.32, 0.06, 0.09, 0.30),
    (0.22, 16, -0.34, 0.20, 0, 0.06, 0.19),
    (0.13, 10, -0.18, 0.12, 0, 0.03, 0.10),
    (0.05, 4, -0.06, 0.04, 0, 0, 0.04),
]
assert len(names) == 26
b = bytearray(b"PSXA" + struct.pack("<HHI4H", 1, 0, 8 + 26 * 30 * 8, 26, 8, 24, 0))
for drop, lean, lead, trail, lift, heel, sweep in keys:
    for bone in r.pose.bones:
        bone.matrix_basis = Matrix.Identity(4)
    bpy.context.view_layer.update()
    hips = r.pose.bones["Hips"]
    m = world @ hips.matrix
    m.translation.z -= drop
    hips.matrix = inv @ m
    bpy.context.view_layer.update()
    rotate("Chest", lean, -lean * 0.36)
    rotate("Neck", -lean * 0.68, lean * 0.27)
    for side, sign in [("Left", 1), ("Right", -1)]:
        target = rest[side + "Foot"].translation.copy()
        target.x *= 1.16
        target.y += lead if sign == 1 else trail
        target.z += lift if sign == 1 else heel
        ik(
            side + "UpperLeg",
            side + "LowerLeg",
            side + "Foot",
            target,
            (target.x * 1.4, -0.75, target.z + 0.3),
        )
        foot = side + "Foot"
        m = rest[foot].copy()
        m.translation = target
        r.pose.bones[foot].matrix = inv @ m
        bpy.context.view_layer.update()
        rotate(foot, heel * 196 if sign < 0 else lift * 65)
        shoulder = (world @ r.pose.bones[side + "UpperArm"].matrix).translation
        direction = Vector(
            (
                sign * (0.09 + sweep * 0.24),
                sweep if sign > 0 else -sweep * 0.48,
                -0.49 + sweep * 0.49,
            )
        ).normalized()
        target = shoulder + direction * (0.51 if sign > 0 else 0.47 - sweep * 0.19)
        ik(
            side + "UpperArm",
            side + "LowerArm",
            side + "Hand",
            target,
            shoulder + Vector((sign * 0.16, 0.28, -0.45)),
        )
        n = side + "Hand"
        m = world @ r.pose.bones[n].matrix
        if sign < 0:
            hand = (
                Vector((0, -1, 0)).rotation_difference(direction).to_matrix()
                @ ready_hand
            ).to_4x4()
            hand.translation = m.translation
            r.pose.bones[n].matrix = inv @ hand
            bpy.context.view_layer.update()
    emit(b)
(root / "assets/models/cortex-characters/step.psxanim").write_bytes(b)

# Stance foot moves rearward at constant speed, free foot recovers on an arc.
# Both cycles start on left contact so changes of speed preserve support.
for sprint, label in [(False, "stride"), (True, "sprint")]:
    frames = 16
    b = bytearray(
        b"PSXA" + struct.pack("<HHI4H", 1, 0, 8 + 26 * 30 * frames, 26, frames, 24, 0)
    )
    for i in range(frames):
        t = i / frames
        swing = math.cos(2 * math.pi * t)
        compression = math.sin(4 * math.pi * t)
        for bone in r.pose.bones:
            bone.matrix_basis = Matrix.Identity(4)
        bpy.context.view_layer.update()
        hips = r.pose.bones["Hips"]
        m = world @ hips.matrix
        m.translation += Vector(
            (
                0.024 * math.sin(2 * math.pi * t),
                0,
                -(
                    0.124 + 0.035 * compression
                    if sprint
                    else 0.092 + 0.019 * compression
                ),
            )
        )
        hips.matrix = inv @ m
        bpy.context.view_layer.update()
        rotate("Hips", 0, -6 * swing)
        rotate("Chest", 17 if sprint else 7, 14 * swing)
        rotate("Neck", -12 if sprint else -5, -7 * swing)
        for side, sign in [("Left", 1), ("Right", -1)]:
            phase = (t + (0 if sign == 1 else 0.5)) % 1
            stance = 0.32 if sprint else 0.43
            half = 0.327 if sprint else 0.28
            u = max(0, (phase - stance) / (1 - stance))
            arc = math.sin(math.pi * u)
            foot = side + "Foot"
            target = rest[foot].translation.copy()
            target.x *= 0.82
            target.y += (
                half
                * (2 * phase / stance - 1 if phase < stance else math.cos(math.pi * u))
                + 0.11 * arc
            )
            target.z += arc * (0.245 if sprint else 0.12)
            ik(
                side + "UpperLeg",
                side + "LowerLeg",
                foot,
                target,
                (target.x * 1.15, -0.76, target.z + 0.28),
            )
            m = rest[foot].copy()
            m.translation = target
            r.pose.bones[foot].matrix = inv @ m
            bpy.context.view_layer.update()
            rotate(foot, arc * (45 if sprint else 26) * (1.25 - u))
            shoulder = (world @ r.pose.bones[side + "UpperArm"].matrix).translation
            back = sign * swing
            direction = Vector(
                (
                    0.12 * sign,
                    back * (0.46 if sprint else 0.27) - 0.08,
                    -0.41 + 0.10 * max(0, -back),
                )
            ).normalized()
            target = shoulder + direction * (
                0.435 + 0.065 * back if sprint else 0.49 + 0.025 * back
            )
            ik(
                side + "UpperArm",
                side + "LowerArm",
                side + "Hand",
                target,
                shoulder + Vector((sign * 0.14, 0.34, -0.40)),
            )
            if sign < 0:
                hand = (
                    Vector((0, -1, 0)).rotation_difference(direction).to_matrix()
                    @ ready_hand
                ).to_4x4()
                hand.translation = (
                    world @ r.pose.bones["RightHand"].matrix
                ).translation
                r.pose.bones["RightHand"].matrix = inv @ hand
                bpy.context.view_layer.update()
        emit(b)
    (root / f"assets/models/cortex-characters/{label}.psxanim").write_bytes(b)


# A locked step travels on a different axis from Aletha's gaze.
# Leading foot reaches across the gap while the other leg pushes and gathers.
def locked_step(lateral, label):
    b = bytearray(b"PSXA" + struct.pack("<HHI4H", 1, 0, 8 + 26 * 30 * 8, 26, 8, 24, 0))
    for i, (drop, lean, lead, trail, lift, heel, sweep) in enumerate(keys):
        for bone in r.pose.bones:
            bone.matrix_basis = Matrix.Identity(4)
        bpy.context.view_layer.update()
        hips = r.pose.bones["Hips"]
        m = world @ hips.matrix
        m.translation.z -= drop
        hips.matrix = inv @ m
        bpy.context.view_layer.update()
        bank = lateral * (6, 18, 25, 21, 8, -6, -3, 0)[i]
        pitch = lean * 0.38 if lateral else (5, -6, -17, -12, -2, 12, 9, 3)[i]
        for joint, amount in (("Chest", 1), ("Neck", -0.78)):
            rotate(joint, pitch * amount, -lean * 0.31 * amount * (lateral or 1))
            bone = r.pose.bones[joint]
            m = world @ bone.matrix
            tilt = Matrix.Rotation(math.radians(amount * bank), 3, "Y")
            pose = (tilt @ m.to_3x3()).to_4x4()
            pose.translation = m.translation
            bone.matrix = inv @ pose
            bpy.context.view_layer.update()
        for side, sign in (("Left", 1), ("Right", -1)):
            leading = sign == (lateral or -1)
            foot = side + "Foot"
            target = rest[foot].translation.copy()
            if lateral:
                target.x += lateral * (-lead * 0.86 if leading else -trail * 0.83)
                target.y += (-0.12 if leading else 0.11) * sweep * 2
            else:
                target.y += -lead * 0.82 if leading else -trail * 0.77
                target.x *= 1.28
            target.z += lift if leading else heel
            ik(
                side + "UpperLeg",
                side + "LowerLeg",
                foot,
                target,
                (target.x * 1.25, -0.76, target.z + 0.24),
            )
            m = rest[foot].copy()
            m.translation = target
            r.pose.bones[foot].matrix = inv @ m
            bpy.context.view_layer.update()
            rotate(foot, (lift if leading else heel) * 100, sign * sweep * 27)
            shoulder = (world @ r.pose.bones[side + "UpperArm"].matrix).translation
            # Open the trailing arm for balance, keep the guard inside the silhouette.
            spread = 0.12 + sweep * (0.23 if leading else 0.85)
            direction = Vector(
                (
                    sign * spread,
                    -0.17 - sweep * 0.42 if leading else sweep * 0.38,
                    -0.46 + sweep * 0.38,
                )
            ).normalized()
            target = shoulder + direction * (0.44 if leading else 0.51)
            ik(
                side + "UpperArm",
                side + "LowerArm",
                side + "Hand",
                target,
                shoulder + Vector((sign * 0.18, 0.25, -0.4)),
            )
            if sign < 0:
                hand = (
                    Vector((0, -1, 0)).rotation_difference(direction).to_matrix()
                    @ ready_hand
                ).to_4x4()
                hand.translation = (
                    world @ r.pose.bones["RightHand"].matrix
                ).translation
                r.pose.bones["RightHand"].matrix = inv @ hand
                bpy.context.view_layer.update()
        emit(b)
    (root / f"assets/models/cortex-characters/{label}.psxanim").write_bytes(b)


locked_step(1, "step-left")
locked_step(-1, "step-right")
locked_step(0, "step-back")
