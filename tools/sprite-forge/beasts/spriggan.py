"""The spriggan (TEXTURE.257): a tall, thin creature of pale wood two metres high, its long arms ending in claws of
twigs, a skirt of splinters hung from its hips, ridges of bark on its shoulders, and sprigs of green leaves at its
crown, on one forearm and at its knees. It stands on the two-legged plan (biped.py); the twigs, the splinters, the bark
and the leaves are rigid on the joints they grow from.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the spriggan faces -Y): a limb hanging down
swings forward on -X; the trunk, neck or head pitches forward on +X."""
import math

import numpy as np

import materials
from beastkit import hang, rigid, tube
from biped import Biped
from body import blob, blob_mesh

PLAN = Biped(
    spine={'pelvis': (0.0, 1.05), 'spine': (0.0, 1.3), 'chest': (-0.02, 1.55), 'neck': (-0.04, 1.75),
           'head': (-0.06, 1.84), 'jaw': (-0.11, 1.8)},
    limbs={'hip': (0.1, 0.0, 1.0), 'knee': (0.12, -0.04, 0.55), 'ankle': (0.12, 0.02, 0.08),
           'shoulder': (0.24, -0.02, 1.68), 'elbow': (0.31, 0.0, 1.38), 'wrist': (0.33, -0.05, 1.08)},
    foot=(0.0, -0.15, -0.07), hand=(0.0, -0.03, -0.1),
    trunk=([(0, 0.0, 0.92), (0, 0.0, 1.05), (0, 0.0, 1.3), (0, -0.02, 1.55), (0, -0.04, 1.76)],
           [(0.0, 0.11, 0.09, 0.09), (0.15, 0.15, 0.12, 0.12), (0.38, 0.13, 0.11, 0.11), (0.68, 0.19, 0.15, 0.14),
            (0.88, 0.25, 0.11, 0.11), (1.0, 0.07, 0.06, 0.06)]),
    head=([(0, -0.03, 1.78), (0, -0.07, 1.9), (0, -0.1, 2.0)],
          [(0.0, 0.07, 0.065, 0.065), (0.4, 0.11, 0.1, 0.1), (0.8, 0.09, 0.08, 0.08), (1.0, 0.04, 0.04, 0.04)]),
    leg=[(0.0, 0.1, 0.1, 0.1), (0.3, 0.08, 0.08, 0.08), (0.45, 0.06, 0.06, 0.06), (0.6, 0.065, 0.065, 0.065),
         (0.85, 0.04, 0.04, 0.04), (0.92, 0.045, 0.03, 0.03), (1.0, 0.025, 0.012, 0.012)],
    arm=[(0.0, 0.08, 0.08, 0.08), (0.3, 0.06, 0.06, 0.06), (0.5, 0.048, 0.048, 0.048), (0.75, 0.045, 0.045, 0.045),
         (0.9, 0.04, 0.04, 0.04), (1.0, 0.025, 0.025, 0.025)],
    nape=(0.1, 0.4), decimate=0.08)
SKELETON = PLAN.skel


def rest(j):
    return SKELETON.rest(j)


def palette():
    mats = {
        'wood': materials.speckle('wood', (0.32, 0.22, 0.11), (0.4, 0.28, 0.14), scale=30.0, at=0.42, rough=0.65,
                                  metal=0.0),   # pale wood barely grained: its ridges shade it
        'leaf': materials.speckle('leaf', (0.02, 0.08, 0.02), (0.08, 0.22, 0.05), scale=60.0, at=0.45, rough=0.5,
                                  metal=0.0),
        'hollow': materials.plain('hollow', (0.04, 0.025, 0.012), rough=0.8, spec=0.2),
        'blood': materials.plain('blood', (0.35, 0.0, 0.0), rough=0.4, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    return mats


# colour classes in the reference (`ref_class`): 1 shadow, 2 the wood's tan, 3 the leaves' green
CLASS = {'wood': 2, 'leaf': 3}
GRADE_RGB = ('wood',)


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(r > g + 15) & (g > b + 15) & (r > 80)] = 2
    out[(g > r + 10) & (g > b + 10)] = 3
    return out


def _twig(name, a, b, bend, r=0.012):
    """A thin twig from `a` to `b`, bowed `bend` metres down at its middle."""
    a, b = np.asarray(a, dtype=np.float64), np.asarray(b, dtype=np.float64)
    mid = (a + b) / 2 + np.array((0, 0, -bend))
    return tube(name, [tuple(a), tuple(mid), tuple(b)], [(0.0, r, r, r), (1.0, r * 0.2, r * 0.2, r * 0.2)], n=6,
                up=(0, -1, 0) if abs((b - a)[1]) < 0.5 * np.linalg.norm(b - a) else (1, 0, 0), step=0.012)


def _sprig(name, at, out):
    """Two leaves from one stem, opened toward `out`."""
    at, out = np.asarray(at, dtype=np.float64), np.asarray(out, dtype=np.float64)
    side = np.cross(out, (0, 0, 1.0))
    side = side / max(np.linalg.norm(side), 1e-9)
    leaves = [blob(tuple(at + out * 0.06 + side * 0.04 * k + np.array((0, 0, 0.03))), (0.045, 0.012, 0.025),
                   along=tuple(out + side * k * 0.8)) for k in (-1, 1)]
    return blob_mesh(name, leaves, res=0.01)


def build(M):
    """The spriggan's meshes: (skins, rigid parts as (object, joint))."""
    skins, parts = [PLAN.build([M['wood']])], []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    for x in (1, -1):
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.03 * x, -0.15, 1.9), (0.018, 0.01, 0.012))], res=0.005),
                  M['hollow']), 'head', 'head')
        # ridges of bark standing up from each shoulder
        put(rigid(f'bark_{x}', blob_mesh(f'bark_{x}', [blob((0.2 * x, 0.0, 1.74), (0.07, 0.04, 0.05),
                                                             along=(0.6 * x, 0.0, 1.0))], res=0.012), M['wood']),
            'chest', 'trunk')
    for s, x in (('L', 1.0), ('R', -1.0)):
        w = np.array(rest(f'wrist_{s}')[:]) + np.array(PLAN.hand) * np.array((x, 1, 1))
        for k, (dx, dy) in enumerate(((-0.08, -0.05), (-0.02, -0.09), (0.04, -0.08), (0.09, -0.03))):
            tip = w + np.array((dx * x, dy, -0.28))
            put(rigid(f'twig_{s}{k}', _twig(f'twig_{s}{k}', w, tip, -0.02), M['wood']), f'wrist_{s}')
    # the skirt of splinters hung from the hips
    for k in range(9):
        a = math.pi * (0.1 + 0.8 * k / 8) + math.pi
        p = np.array((0.13 * math.cos(a), 0.09 * math.sin(a), 0.98))
        q = p + np.array((0.03 * math.cos(a), 0.03 * math.sin(a), -0.2 - 0.05 * (k % 3)))
        put(rigid(f'splinter{k}', _twig(f'splinter{k}', p, q, 0.0, r=0.02), M['wood']), 'pelvis', 'trunk')
    put(rigid('sprig_head', _sprig('sprig_head', (0, -0.08, 2.0), (0.0, 0.0, 1.0)), M['leaf']), 'head', 'head')
    put(rigid('sprig_arm', _sprig('sprig_arm', (0.33, -0.02, 1.3), (1.0, 0.0, 0.3)), M['leaf']), 'elbow_L')
    put(rigid('sprig_knee_L', _sprig('sprig_knee_L', (0.16, -0.06, 0.48), (1.0, -0.3, 0.2)), M['leaf']), 'knee_L')
    put(rigid('sprig_knee_R', _sprig('sprig_knee_R', (-0.16, -0.06, 0.3), (-1.0, -0.3, 0.2)), M['leaf']), 'knee_R')
    return skins, parts


def walk(frame, n=4):
    rot = PLAN.walk(frame / n, hip=22, knee=40, arm=14, elbow=25)
    for s in 'LR':
        rot[f'knee_{s}'] = (rot[f'knee_{s}'][0] + 12, 0, 0)   # it walks stooped, its knees never straight
        rot[f'hip_{s}'] = (rot[f'hip_{s}'][0] - 16, 0, 0)
    rot.update({'pelvis': (10, 0, 0), 'chest': (15, 0, 0), 'neck': (10, 0, 0), 'head': (-4, 0, 0)})
    for s, x in (('L', 1.0), ('R', -1.0)):
        sh = rot[f'shoulder_{s}']
        rot[f'shoulder_{s}'] = (sh[0] - 10, -16 * x, 0)   # its long arms held out, the elbows wide
        rot[f'elbow_{s}'] = (-35, 0, 10 * x)
    return rot, None, 0.0


# the rake over its five frames: the right arm raised high, held, then raked down across and through
RAKE = [(-165, 20), (-170, 10), (-110, -15), (-60, -40), (-20, -20)]   # the right arm's raise and swing across


def attack(frame, n=5):
    rot, _, _ = walk(0, 4)
    rot.update(PLAN.walk(0.0, 0.2))
    raise_, across = RAKE[frame]
    rot.update({'shoulder_R': (raise_, 0, across), 'elbow_R': (-25, 0, 0), 'chest': (8 + frame * 3, 0, -6 * frame),
                'shoulder_L': (-20, 0, 15), 'elbow_L': (-50, 0, 0)})
    return rot, None, 0.0


def hurt(frame, n=1):
    rot, _, _ = walk(0, 4)
    rot.update({'chest': (-15, 0, 8), 'neck': (-10, 0, 0), 'head': (-20, 0, 10), 'shoulder_L': (-30, 30, 0),
                'shoulder_R': (-20, -30, 0)})
    return rot, None, 0.0


def idle(frame, n=1):
    rot, _, _ = walk(0, 4)
    rot.update(PLAN.walk(0.0, 0.1, elbow=25))
    return rot, None, 0.0


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt, 'idle': idle}


def pose_for(anim, frame, yaw, adj=None):
    rot, planted, lift = ANIMS[anim](frame)
    return PLAN.pose(rot, planted, lift, yaw, adj)


PARAMS = {a: [q for q in PLAN.params() if q[0] != 'jaw'] for a in ANIMS}
