"""The dreugh (TEXTURE.296): a sea creature near three metres from its crest to its tentacles' ends. A broad mottled
torso and a horned head over a trunk that parts into a skirt of tentacles, four thick and brown, three thin and green;
arms ending in orange crab claws; six thin green legs fanned from a hub between its shoulder blades. The torso and the
arms are skinned along their joints, each leg along its own two, each tentacle along a chain of four; the head, the
claws and the crest are rigid. It swims: nothing grounds it.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the dreugh faces -Y): a turn about X swings a
limb back on + and forward on -."""
import math

import numpy as np
from mathutils import Vector

import materials
from beastkit import Piece, Pose, Skeleton, Skin, chain_weights, hang, rigid, tube, weights_over
from body import blob, blob_mesh

FLIES = True   # it hovers in the water: its place is fitted both ways (beastfit.flies)
W = 1.8        # the waist, where the trunk narrows above the tentacles
HUB = (0.0, 0.14, W + 0.3)   # the legs' root, between the shoulder blades
ARM = [(0.28, 0.0, W + 0.46), (0.52, -0.05, W + 0.22), (0.47, -0.2, W + 0.15)]   # shoulder, elbow, wrist (left)
TORSO_PATH = [(0, 0.0, W - 0.55), (0, 0.0, W - 0.2), (0, 0.0, W + 0.2), (0, 0.0, W + 0.45), (0, -0.01, W + 0.58)]
# rows (t, half width, front, back): the trunk above the tentacles, the hips, a slim waist, the chest, the shoulders
# broadest, the neck
TORSO = [(0.0, 0.11, 0.1, 0.1), (0.25, 0.13, 0.1, 0.1), (0.48, 0.12, 0.09, 0.09), (0.7, 0.2, 0.12, 0.11),
         (0.9, 0.27, 0.11, 0.1), (0.96, 0.14, 0.08, 0.08), (1.0, 0.08, 0.07, 0.07)]
# the legs (the left; the right mirrors them): their root's height on the hub, their slope from level in the body's
# plane, their tilt back, the femur's and tibia's lengths and the tibia's droop from the femur (degrees)
LEGS = [(0.12, 18, 12, 0.38, 0.46, 25), (0.0, -22, 14, 0.4, 0.46, 15), (-0.16, -50, 16, 0.36, 0.42, 8)]
# the tentacles: root, the way each hangs (its bend aside and forward at each quarter, degrees), length, root radius
TENTACLES = [((0.05, -0.03, W - 0.5), (10, 16, 8, -8), (4, 2, 0, -4), 1.3, 0.075),
             ((-0.05, -0.03, W - 0.5), (-8, -14, -6, 10), (2, 0, -2, -4), 1.35, 0.075),
             ((0.04, 0.05, W - 0.5), (16, 24, 12, -6), (-6, -8, -6, -4), 1.2, 0.065),
             ((-0.04, 0.05, W - 0.5), (-14, -24, -16, 4), (-6, -6, -8, -6), 1.25, 0.065),
             ((0.08, 0.0, W - 0.45), (28, 30, 10, -20), (0, -6, -12, -18), 1.1, 0.032),
             ((-0.08, 0.02, W - 0.45), (-30, -26, -6, 18), (0, 6, 10, 14), 1.05, 0.032),
             ((0.0, 0.08, W - 0.48), (6, -10, -22, -30), (-10, -14, -18, -10), 1.15, 0.032)]
THICK = 4   # the first four tentacles are the thick brown ones, the rest thin and green
BENDS = 4


def _leg_points(k, s):
    """Leg `k` on side `s`: its root, knee, tip and the tip's hook."""
    dz, slope, tilt, femur, tibia, droop = LEGS[k]
    x = 1.0 if s == 'L' else -1.0
    a, t = math.radians(slope), math.radians(tilt)
    d = Vector((math.cos(a) * math.cos(t) * x, math.sin(t), math.sin(a) * math.cos(t)))
    root = Vector((0.1 * x, HUB[1], HUB[2] + dz))
    knee = root + d * femur
    d2 = _droop(d, droop)
    tip = knee + d2 * tibia
    hook = tip + _droop(d2, 40) * 0.07
    return [root, knee, tip, hook]


def _droop(d, deg):
    """Direction `d` turned `deg` degrees down in its own upright plane."""
    across = d.cross(Vector((0, 0, 1))).normalized()
    up = across.cross(d).normalized()
    a = math.radians(deg)
    return (d * math.cos(a) - up * math.sin(a)).normalized()


def _tentacle_points(k):
    """Tentacle `k` at rest: its root, its four joints' heads after it and its tip, a quarter of its length apart."""
    root, aside, ahead, length, _ = TENTACLES[k]
    p, out = Vector(root), [Vector(root)]
    step = length / BENDS
    for i in range(BENDS):
        a, b = math.radians(aside[i]), math.radians(ahead[i])
        d = Vector((math.sin(a), -math.sin(b), -math.cos(a) * math.cos(b))).normalized()
        p = p + d * step
        out.append(p.copy())
    return out


JOINTS = {
    'root': (None, (0.0, 0.0, 0.0)),
    'pelvis': ('root', (0.0, 0.0, W - 0.3)),
    'chest': ('pelvis', (0.0, 0.0, W + 0.15)),
    'head': ('chest', (0.0, -0.02, W + 0.55)),
    'wound': ('head', (0.03, -0.1, W + 0.72)),
    'hub': ('chest', HUB),
}
for s in 'LR':
    m = (lambda x: (lambda p: (p[0] * x, p[1], p[2])))(1.0 if s == 'L' else -1.0)
    JOINTS.update({f'arm_{s}': ('chest', m(ARM[0])), f'fore_{s}': (f'arm_{s}', m(ARM[1])),
                   f'claw_{s}': (f'fore_{s}', m(ARM[2])), f'pincer_{s}': (f'claw_{s}', m(ARM[2]))})
    for k in range(len(LEGS)):
        root, knee, _, _ = _leg_points(k, s)
        JOINTS[f'coxa{k}_{s}'] = ('hub', root[:])
        JOINTS[f'knee{k}_{s}'] = (f'coxa{k}_{s}', knee[:])
for k in range(len(TENTACLES)):
    pts = _tentacle_points(k)
    for i in range(BENDS):
        JOINTS[f'tent{k}_{i}'] = ('pelvis' if i == 0 else f'tent{k}_{i - 1}', pts[i][:])
SKELETON = Skeleton(JOINTS)


def rest(j):
    return SKELETON.rest(j)


def palette():
    mats = {
        'hide': materials.speckle('hide', (0.07, 0.04, 0.045), (0.34, 0.25, 0.2), scale=26.0, at=0.45, rough=0.45,
                                  metal=0.0),
        'trunk': materials.speckle('trunk', (0.06, 0.04, 0.02), (0.2, 0.13, 0.06), scale=18.0, at=0.45, rough=0.6,
                                   metal=0.0),
        'leg': materials.speckle('leg', (0.03, 0.07, 0.03), (0.15, 0.25, 0.09), scale=30.0, at=0.45, rough=0.5,
                                 metal=0.0),
        'claw': materials.plain('claw', (0.42, 0.13, 0.035), rough=0.35, spec=0.6),
        'horn': materials.plain('horn', (0.12, 0.09, 0.08), rough=0.4, spec=0.5),
        'eye': materials.plain('eye', (0.02, 0.015, 0.015), rough=0.2, spec=0.8),
        'blood': materials.plain('blood', (0.35, 0.0, 0.0), rough=0.4, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    return mats


# colour classes in the reference (`ref_class`): 1 shadow and the brown, 2 the legs' and tendrils' green, 3 the claws
CLASS = {'leg': 2, 'claw': 3}
GRADE_RGB = ('hide', 'trunk', 'leg')


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(g > r + 8) & (g > b + 5)] = 2
    out[(r > g + 40) & (r > b + 60) & (r > 110)] = 3
    return out


def _chain(name, pts, radii, names, mat, n=12, blend=0.03, up=(1, 0, 0)):
    """A tube through `pts` skinned along them: the stretch from pts[k] to pts[k + 1] goes with joint `names[k]`. Its
    rings are 15 mm apart, under a pixel at the dreugh's one size."""
    pts = [tuple(p) for p in pts]
    me = tube(name, pts, [(t, r, r, r) for t, r in radii], n=n, up=up, step=0.015)
    w = chain_weights(np.array([v.co[:] for v in me.vertices]), pts, blend)
    joints = sorted(set(names))
    sk = Skin(SKELETON, name, me, mat, joints, weights_over(joints, names, w))
    sk.pieces = [Piece(name, None, None, pts)]
    return sk


def build(M):
    """The dreugh's meshes: (skins, rigid parts as (object, joint))."""
    skins, parts = [], []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    me = tube('torso', TORSO_PATH, TORSO, n=28, up=(0, -1, 0), step=0.015)
    torso = Skin(SKELETON, 'torso', me, M['hide'], ['pelvis', 'chest'],
                 chain_weights(np.array([v.co[:] for v in me.vertices]),
                               [(0, 0, W - 0.55), (0, 0, W + 0.15), (0, 0, W + 0.58)], 0.1))
    torso.pieces = [Piece('torso', None, None, TORSO_PATH, rows=[r[0] for r in TORSO])]
    skins.append(torso)
    head = [blob((0, -0.03, W + 0.68), (0.09, 0.1, 0.12)), blob((0, -0.09, W + 0.6), (0.06, 0.06, 0.06)),
            blob((0, -0.1, W + 0.71), (0.08, 0.03, 0.03)), blob((0, 0.0, W + 0.56), (0.07, 0.07, 0.06))]
    put(rigid('head', blob_mesh('head', head, res=0.012), M['hide']), 'head')
    put(rigid('crest', tube('crest', [(0, 0.0, W + 0.78), (0, 0.02, W + 0.88), (0, 0.04, W + 0.96)],
                            [(0.0, 0.03, 0.03, 0.03), (1.0, 0.004, 0.004, 0.004)], n=8, up=(0, 1, 0)), M['horn']),
        'head')
    for x in (1, -1):
        put(rigid(f'horn_{x}', tube(f'horn_{x}', [(0.06 * x, -0.02, W + 0.76), (0.1 * x, 0.0, W + 0.84),
                                                   (0.13 * x, 0.02, W + 0.9)],
                                    [(0.0, 0.022, 0.022, 0.022), (1.0, 0.004, 0.004, 0.004)], n=8, up=(0, 1, 0)),
                  M['horn']), 'head')
        put(rigid(f'fin_{x}', blob_mesh(f'fin_{x}', [blob((0.15 * x, 0.08, W + 0.64), (0.02, 0.06, 0.16),
                                                           along=(0.35 * x, 0.15, 1.0))], res=0.014), M['leg']),
            'chest')
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.04 * x, -0.12, W + 0.67), (0.018, 0.01, 0.012))],
                                         res=0.004), M['eye']), 'head')
    for s in 'LR':
        x = 1.0 if s == 'L' else -1.0
        m = lambda p: (p[0] * x, p[1], p[2])   # noqa: E731
        sh, el, wr = (m(p) for p in ARM)
        skins.append(_chain(f'arm_{s}', [sh, el, wr], [(0.0, 0.075), (0.45, 0.058), (1.0, 0.05)],
                            [f'arm_{s}', f'fore_{s}'], M['hide']))
        # the claw: a curved shell from the wrist forward and in, its moving finger hinged under it
        tip = (0.2 * x, -0.32, W + 0.17)
        put(rigid(f'claw_{s}', tube(f'claw_{s}', [wr, (0.4 * x, -0.3, W + 0.18), tip],
                                    [(0.0, 0.06, 0.06, 0.06), (0.4, 0.065, 0.06, 0.06), (1.0, 0.012, 0.012, 0.012)],
                                    n=12), M['claw']), f'claw_{s}')
        put(rigid(f'pincer_{s}', tube(f'pincer_{s}', [(wr[0] - 0.02 * x, wr[1] - 0.05, wr[2] - 0.05),
                                                       (0.36 * x, -0.3, W + 0.07), (0.24 * x, -0.32, W + 0.1)],
                                      [(0.0, 0.035, 0.035, 0.035), (1.0, 0.01, 0.01, 0.01)], n=10), M['claw']),
            f'pincer_{s}')
        for k in range(len(LEGS)):
            pts = _leg_points(k, s)
            skins.append(_chain(f'leg{k}_{s}', pts, [(0.0, 0.048), (0.42, 0.036), (0.45, 0.042), (0.5, 0.034),
                                                    (0.9, 0.02), (1.0, 0.006)],
                                [f'coxa{k}_{s}', f'knee{k}_{s}', f'knee{k}_{s}'], M['leg'], n=8))
    for k in range(len(TENTACLES)):
        pts = _tentacle_points(k)
        r0 = TENTACLES[k][4]
        radii = [(0.0, r0), (0.3, r0 * 0.8), (0.7, r0 * 0.4), (1.0, r0 * 0.06)]
        names = [f'tent{k}_{i}' for i in range(BENDS)]
        skins.append(_chain(f'tent{k}', pts, radii, names, M['trunk'] if k < THICK else M['leg'],
                            n=14 if k < THICK else 8, blend=0.08, up=(0, 1, 0)))
    put(rigid('blood', blob_mesh('blood', [blob(rest('wound')[:], (0.05, 0.03, 0.04))], res=0.012), M['blood']),
        'wound')
    return skins, parts


def _sway(phase, gain=1.0):
    """The tentacles' and the legs' slow beat at a share `phase` of a stroke: each tentacle's joints swung a little
    later than the one above, harder toward its end; each leg raised and lowered out of step with its neighbours."""
    rot = {}
    for k in range(len(TENTACLES)):
        for i in range(BENDS):
            a = 2 * math.pi * phase - 0.8 * i + 1.3 * k
            rot[f'tent{k}_{i}'] = (gain * (4 + 3 * i) * math.sin(a), gain * (3 + 2 * i) * math.cos(a), 0)
    for s, x in (('L', 1.0), ('R', -1.0)):
        for k in range(len(LEGS)):
            a = 2 * math.pi * phase + 2.1 * k + (0 if x > 0 else math.pi)
            rot[f'coxa{k}_{s}'] = (0, -gain * 8 * math.sin(a) * x, 0)
            rot[f'knee{k}_{s}'] = (0, -gain * 6 * math.cos(a) * x, 0)
    return rot


def walk(frame, n=8):
    rot = _sway(frame / n)
    rot.update({'chest': (0, 0, 0), 'head': (4, 0, 0)})
    return rot, {'wound': 0.0}


# the strike over its eight frames: the claws drawn back and up, flung forward and snapped shut
REACH = [0, 15, 35, 50, 35, 10, -10, -5]   # the arms raised forward (degrees)
SNAP = [0, 10, 25, 30, 5, 0, 0, 0]          # the pincers opened


def attack(frame, n=8):
    rot = _sway(frame / n, 1.4)
    for s, x in (('L', 1.0), ('R', -1.0)):
        reach = REACH[frame]
        rot.update({f'arm_{s}': (-reach, 0, 0.2 * x * reach), f'fore_{s}': (-reach * 0.4, 0, 0),
                    f'pincer_{s}': (SNAP[frame], 0, 0)})
    rot.update({'chest': (REACH[frame] * 0.15, 0, 0), 'head': (4, 0, 0)})
    return rot, {'wound': 0.0}


def hurt(frame, n=1):
    rot = _sway(0.0)
    rot.update({'chest': (-8, 0, 6), 'head': (-25, 0, 10), 'arm_R': (-60, -40, 0), 'fore_R': (-50, 0, 0)})
    return rot, {'wound': 1.0}


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt}


def pose_for(anim, frame, yaw, adj=None):
    adj = adj or {}
    rot, scales = ANIMS[anim](frame)
    for j, d in adj.get('rot', {}).items():
        rot[j] = tuple(a + b for a, b in zip(rot.get(j, (0, 0, 0)), d))
    p = Pose(SKELETON, rot, yaw=yaw + adj.get('turn', 0.0), scales=scales)
    p.root_loc.z += adj.get('lift', 0.0)
    return p


_ARM_P = [p for s in 'LR' for p in [(f'arm_{s}', 0, 10), (f'arm_{s}', 2, 10), (f'fore_{s}', 0, 10)]]
_LEG_P = [(f'coxa{k}_{s}', ax, 8) for s in 'LR' for k in range(len(LEGS)) for ax in (1, 2)]
_TENT_P = [(f'tent{k}_{i}', ax, 10) for k in range(THICK) for i in (0, 2) for ax in (0, 1)]
PARAMS = {a: [('pelvis', 0, 6), ('pelvis', 1, 6), ('pelvis', 2, 6), ('chest', 0, 6), ('head', 0, 8)] + _ARM_P + _LEG_P
          + _TENT_P for a in ANIMS}
