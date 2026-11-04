"""The gargoyle (TEXTURE.277): a hunched creature of grey stone near two metres tall, with a broad toothed muzzle,
glowing orange eyes, ivory ram's horns curled at its temples, red bat wings half spread on its back, and a flail in its
right fist: a handle, a chain and a skull. It stands on the two-legged plan (biped.py); its wings are the wing kit's
(wing.py), the flail's chain hangs from a joint of its own so it swings behind the arm.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the gargoyle faces -Y): a limb hanging down
swings forward on -X; the trunk, neck or head pitches forward on +X."""
import math

import numpy as np
from mathutils import Matrix

import materials
from beastkit import hang, rigid, tube
from biped import Biped
from body import blob, blob_mesh
from wing import Wing

PLAN = Biped(
    spine={'pelvis': (0.0, 0.95), 'spine': (-0.03, 1.18), 'chest': (-0.1, 1.42), 'neck': (-0.2, 1.6),
           'head': (-0.28, 1.7), 'jaw': (-0.36, 1.62)},
    limbs={'hip': (0.15, 0.0, 0.9), 'knee': (0.2, -0.12, 0.5), 'ankle': (0.23, 0.04, 0.1),
           'shoulder': (0.3, -0.12, 1.45), 'elbow': (0.45, -0.05, 1.15), 'wrist': (0.5, -0.2, 0.9)},
    foot=(0.0, -0.2, -0.08), hand=(0.0, -0.06, -0.13),
    trunk=([(0, 0.05, 0.8), (0, 0.0, 0.95), (0, -0.03, 1.18), (0, -0.1, 1.42), (0, -0.2, 1.62)],
           [(0.0, 0.14, 0.12, 0.12), (0.15, 0.23, 0.15, 0.16), (0.4, 0.2, 0.15, 0.14), (0.72, 0.32, 0.2, 0.18),
            (0.88, 0.34, 0.16, 0.15), (1.0, 0.15, 0.12, 0.12)]),
    head=([(0, -0.18, 1.68), (0, -0.3, 1.72), (0, -0.44, 1.68), (0, -0.55, 1.61)],
          [(0.0, 0.15, 0.12, 0.11), (0.35, 0.2, 0.12, 0.11), (0.75, 0.17, 0.08, 0.09), (1.0, 0.11, 0.05, 0.06)]),
    leg=[(0.0, 0.17, 0.17, 0.17), (0.3, 0.14, 0.14, 0.14), (0.45, 0.1, 0.1, 0.1), (0.6, 0.11, 0.11, 0.11),
         (0.8, 0.07, 0.07, 0.07), (0.9, 0.075, 0.05, 0.05), (1.0, 0.05, 0.025, 0.025)],
    arm=[(0.0, 0.12, 0.12, 0.12), (0.25, 0.1, 0.1, 0.1), (0.5, 0.08, 0.08, 0.08), (0.72, 0.075, 0.075, 0.075),
         (0.85, 0.06, 0.06, 0.06), (1.0, 0.035, 0.025, 0.025)],
    nape=(0.05, 0.3), decimate=0.08)
SKELETON = PLAN.skel
# the wing at rest as it is carried, half spread: the arm out, up and back from the shoulder blade, the membrane hung
# from it down and back to the waist, so it shows broad from before and from the side
WING = Wing(shoulder=(0.12, 0.12, 1.5), elbow=(0.36, 0.28, 1.66), wrist=(0.62, 0.42, 1.8),
            tips=[(1.1, 0.5, 1.68), (1.05, 0.7, 1.2), (0.8, 0.7, 0.9)],
            hip=(0.08, 0.2, 1.25), foot=(0.15, 0.36, 1.05), body='chest', leg='blade', camber=0.05,
            bone_r=(0.03, 0.024, 0.02, 0.014, 0.004), step=0.012, prefix='wing_')
FLAIL = (-0.5, -0.75, 0.72)   # the handle's end, forward of the right fist, where the chain hangs
for s in 'LR':
    _m = (lambda x: (lambda p: (p[0] * x, p[1], p[2])))(1.0 if s == 'L' else -1.0)
    SKELETON.joints.update(WING.joints(s, 'chest'))
    SKELETON.joints[f'blade_{s}'] = ('chest', _m(WING.foot))
    SKELETON.order += list(WING.joints(s, 'chest')) + [f'blade_{s}']
SKELETON.joints['chain'] = ('wrist_R', FLAIL)
SKELETON.joints['wound'] = ('head', (0.0, -0.42, 1.78))
SKELETON.order += ['chain', 'wound']


def rest(j):
    return SKELETON.rest(j)


def palette():
    mats = {
        'stone': materials.speckle('stone', (0.12, 0.12, 0.125), (0.17, 0.17, 0.18), scale=40.0, at=0.42,
                                   rough=0.75, metal=0.0),   # smooth grey stone: its relief shades it
        'wing': materials.speckle('wing', (0.42, 0.07, 0.02), (0.55, 0.12, 0.03), scale=16.0, at=0.45, rough=0.55,
                                  metal=0.0),
        'horn': materials.plain('horn', (0.6, 0.55, 0.4), rough=0.4, spec=0.5),
        'tooth': materials.plain('tooth', (0.65, 0.62, 0.55), rough=0.3, spec=0.6),
        'mouth': materials.plain('mouth', (0.3, 0.02, 0.01), rough=0.5, spec=0.3),
        'eye': materials.plain('eye', (0.9, 0.3, 0.02), rough=0.3, spec=0.4),
        'wood': materials.plain('wood', (0.1, 0.06, 0.04), rough=0.6, spec=0.3),
        'iron': materials.plain('iron', (0.05, 0.05, 0.05), metal=0.8, rough=0.4),
        'blood': materials.plain('blood', (0.35, 0.0, 0.0), rough=0.4, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    b = mats['eye'].node_tree.nodes['Principled BSDF']
    b.inputs['Emission Color'].default_value = (1.0, 0.35, 0.02, 1)
    b.inputs['Emission Strength'].default_value = 1.0
    return mats


# colour classes in the reference (`ref_class`): 1 shadow, 2 the stone's grey, 3 the wings' red, 4 the ivory
CLASS = {'stone': 2, 'wing': 3, 'horn': 4, 'tooth': 4}
GRADE_RGB = ('stone', 'wing')


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    lo, hi = np.minimum(np.minimum(r, g), b), np.maximum(np.maximum(r, g), b)
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(hi - lo < 14) & (hi > 45)] = 2
    out[(r > g + 60) & (r > 90)] = 3
    out[(lo > 120) & (r >= b)] = 4
    return out


def _horn(x):
    """A ram's horn curled from the temple out, back and down round to the front."""
    c = np.array((0.2 * x, -0.2, 1.78))
    turns = np.linspace(math.pi * 0.9, -math.pi * 0.7, 9)
    pts = [tuple(c + np.array((0.06 * math.cos(a) * x - 0.003 * x * k, 0.1 * math.sin(a), 0.1 * math.cos(a))))
           for k, a in enumerate(turns)]
    return tube(f'horn_{x}', pts, [(0.0, 0.045, 0.045, 0.045), (1.0, 0.008, 0.008, 0.008)], n=10, up=(1, 0, 0),
                step=0.01)


def build(M):
    """The gargoyle's meshes: (skins, rigid parts as (object, joint))."""
    skins, parts = [PLAN.build([M['stone']])], []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    put(rigid('jaw', tube('jaw', [(0, -0.22, 1.6), (0, -0.4, 1.58), (0, -0.52, 1.56)],
                          [(0.0, 0.11, 0.04, 0.04), (0.6, 0.11, 0.035, 0.035), (1.0, 0.07, 0.03, 0.03)], n=16,
                          step=0.01), M['stone']), 'jaw', 'head')
    put(rigid('mouth', blob_mesh('mouth', [blob((0, -0.42, 1.62), (0.1, 0.1, 0.03))], res=0.01), M['mouth']),
        'head', 'head')
    for x in (1, -1):
        put(rigid(f'horn_{x}', _horn(x), M['horn']), 'head', 'head')
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.08 * x, -0.42, 1.75), (0.022, 0.015, 0.015))], res=0.004),
                  M['eye']), 'head', 'head')
        for k in range(3):   # fangs down from the upper jaw, and up from the lower
            fx, fy = (0.04 + 0.03 * k) * x, -0.52 + 0.06 * k
            put(rigid(f'fang_up{x}{k}', tube(f'fang_up{x}{k}', [(fx, fy, 1.64), (fx, fy - 0.01, 1.57)],
                                             [(0.0, 0.012, 0.012, 0.012), (1.0, 0.002, 0.002, 0.002)], n=6,
                                             up=(0, -1, 0), step=0.01), M['tooth']), 'head', 'head')
            put(rigid(f'fang_lo{x}{k}', tube(f'fang_lo{x}{k}', [(fx, fy + 0.02, 1.57), (fx, fy + 0.01, 1.63)],
                                             [(0.0, 0.011, 0.011, 0.011), (1.0, 0.002, 0.002, 0.002)], n=6,
                                             up=(0, -1, 0), step=0.01), M['tooth']), 'jaw', 'head')
    for s in 'LR':
        WING.bones(s, put, M['stone'])
        skins.append(WING.membrane(SKELETON, s, M['wing']))
    # the flail: a handle down and forward from the right fist, a chain of links and a skull hanging from its end
    fist = np.array(rest('wrist_R')[:]) + np.array(PLAN.hand) * np.array((-1, 1, 1)) * 0.6
    put(rigid('handle', tube('handle', [tuple(fist + (0, 0.06, 0.08)), FLAIL],
                             [(0.0, 0.022, 0.022, 0.022), (1.0, 0.02, 0.02, 0.02)], n=8, up=(1, 0, 0), step=0.015),
              M['wood']), 'wrist_R')
    end = np.array(FLAIL) + np.array((0, -0.05, -0.5))
    put(rigid('links', tube('links', [FLAIL, tuple((np.array(FLAIL) + end) / 2 + (0, -0.04, 0)), tuple(end)],
                            [(0.0, 0.01, 0.01, 0.01), (1.0, 0.01, 0.01, 0.01)], n=6, up=(1, 0, 0), step=0.015),
              M['iron']), 'chain')
    skull = [blob(tuple(end + (0, 0, -0.06)), (0.06, 0.07, 0.065)),
             blob(tuple(end + (0, -0.04, -0.1)), (0.04, 0.04, 0.03))]
    put(rigid('skull', blob_mesh('skull', skull, res=0.01), M['tooth']), 'chain')
    put(rigid('blood', blob_mesh('blood', [blob(rest('wound')[:], (0.05, 0.03, 0.03))], res=0.012), M['blood']),
        'wound')
    return skins, parts


def _wings(rot, beat=0, fold=0, spread=0, curl=0, sweep=0):
    """The wings half spread behind the shoulders: their sweep is taken from the world, so a hunched back does not
    tip their trailing edges up."""
    pitch = sum(rot.get(j, (0, 0, 0))[0] for j in ('pelvis', 'spine', 'chest'))
    for s in 'LR':
        rot.update(Wing.flap(s, beat, fold, spread, curl, sweep - pitch, fingers=3, prefix='wing_'))
    return rot


def walk(frame, n=4):
    rot = PLAN.walk(frame / n, hip=22, knee=38)
    rot.update({'pelvis': (20, 0, 0), 'spine': (12, 0, 0), 'chest': (10, 0, 0), 'neck': (-25, 0, 0),
                'head': (-12, 0, 0), 'jaw': (14, 0, 0), 'chain': (-20 * math.cos(2 * math.pi * frame / n), 0, 0)})
    for s in 'LR':
        k = rot[f'knee_{s}'][0]
        rot[f'knee_{s}'] = (k + 30, 0, 0)   # its knees never straighten: it walks crouched
        rot[f'hip_{s}'] = (rot[f'hip_{s}'][0] - 40, 0, 0)
        rot[f'ankle_{s}'] = (rot[f'ankle_{s}'][0] - 8, 0, 0)
    return _wings(rot), None, 0.0, {'wound': 0.0}


# the flail's swing over its six frames: drawn back low, up over the shoulder, high overhead, brought down across,
# and through to the side. Each frame's raise of the right arm, its swing across and the chain's lag
SWING = [(20, -10, 30), (-60, -40, 60), (-150, -30, 20), (-120, 10, -60), (-50, 30, -40), (-10, 10, 10)]


def attack(frame, n=6):
    rot, _, _, _ = walk(0, 4)
    rot.update(PLAN.walk(0.0, 0.3))
    raise_, across, lag = SWING[frame]
    rot.update({'shoulder_R': (raise_, 0, across), 'elbow_R': (-30, 0, 0), 'chain': (lag, 0, 0),
                'chest': (6 - raise_ * 0.05, 0, across * -0.2), 'jaw': (25, 0, 0)})
    return _wings(rot, beat=20, fold=-10), None, 0.0, {'wound': 0.0}


def hurt(frame, n=1):
    rot, _, _, _ = walk(0, 4)
    rot.update({'pelvis': (4, 0, 0), 'chest': (-12, 0, 8), 'neck': (-20, 0, 10), 'head': (-12, 0, 0),
                'jaw': (30, 0, 0), 'shoulder_R': (-40, -30, 0), 'chain': (40, 0, 0)})
    return _wings(rot, beat=-10, fold=10), None, 0.0, {'wound': 1.0}


def idle(frame, n=1):
    rot, _, _, _ = walk(0, 4)
    rot.update(PLAN.walk(0.0, 0.1))
    return _wings(rot, beat=10, spread=4), None, 0.0, {'wound': 0.0}


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt, 'idle': idle}


def _carried(p, swing):
    """The flail as it is carried: the handle held ahead and the chain hung down from its end, set in the world
    however the hunched arm is turned, its chain swung `swing` degrees."""
    def local(parent, world):
        e = (p.world()[parent].to_3x3().inverted() @ world).to_euler('XYZ')
        return tuple(math.degrees(a) for a in e)
    ahead = Matrix.Rotation(math.radians(p.yaw), 3, 'Z')
    p.rot['wrist_R'] = local('elbow_R', ahead)
    p.rot['chain'] = local('wrist_R', ahead @ Matrix.Rotation(math.radians(swing), 3, 'X'))
    return p


def pose_for(anim, frame, yaw, adj=None):
    rot, planted, lift, scales = ANIMS[anim](frame)
    p = PLAN.pose(rot, planted, lift, yaw, adj, scales)
    if anim in ('walk', 'idle'):
        _carried(p, -15 * math.cos(2 * math.pi * frame / 4))
    return p


_WING_P = [p for s in 'LR' for p in [(f'wing_shoulder_{s}', 0, 8), (f'wing_shoulder_{s}', 1, 10),
                                     (f'wing_elbow_{s}', 2, 10)]]
PARAMS = {a: PLAN.params() + [('chain', 0, 12), ('chain', 2, 10)] + _WING_P for a in ANIMS}
