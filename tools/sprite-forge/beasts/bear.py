"""The grizzly bear (TEXTURE.259): a heavy brown bear two and a half metres from nose to rump, its shoulders humped a
metre and a third high and its head carried low. It walks on all fours and rears onto its hind legs to strike, two
and a half metres tall, its long pale claws spread. One fused skin covers trunk, head and legs on the four-legged plan
(quadruped.py); the jaw, the ears, the eyes, the nose and the claws are rigid.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the bear faces -Y): a limb hanging down
swings forward on -X; a trunk, neck or head pitches nose-down on +X."""
import math

import numpy as np
from mathutils import Vector

import materials
from beastkit import hang, rigid, tube
from body import blob, blob_mesh
from quadruped import Quadruped
from shapes import loft

PLAN = Quadruped(
    spine={'pelvis': (0.85, 0.95), 'spine': (0.2, 1.05), 'chest': (-0.45, 1.0), 'neck': (-0.8, 0.95),
           'head': (-1.0, 0.92), 'jaw': (-1.06, 0.83)},
    legs={'shoulder': (0.25, -0.5, 0.85), 'elbow': (0.27, -0.42, 0.48), 'wrist': (0.25, -0.55, 0.1),
          'hip': (0.27, 0.8, 0.85), 'knee': (0.28, 0.55, 0.48), 'hock': (0.25, 0.8, 0.18)},
    tail=(2, (1.15, 0.9), (0.08, 0.03), (0.06, 0.03)), tail_from=(0, 1.08, 0.9),
    paw=(0.0, -0.18, -0.08), toe=(0.0, -0.24, -0.16),
    trunk=([(0, 1.14, 0.86), (0, 0.85, 0.95), (0, 0.2, 1.0), (0, -0.45, 0.98), (0, -0.78, 0.98)],
           [(0.0, 0.08, 0.08, 0.08), (0.08, 0.3, 0.22, 0.3), (0.2, 0.38, 0.25, 0.38), (0.5, 0.38, 0.26, 0.4),
            (0.75, 0.4, 0.33, 0.4), (0.92, 0.3, 0.26, 0.3), (1.0, 0.22, 0.2, 0.22)]),
    head=([(0, -0.74, 1.0), (0, -0.95, 1.0), (0, -1.15, 0.93), (0, -1.33, 0.87)],
          [(0.0, 0.2, 0.18, 0.18), (0.35, 0.23, 0.18, 0.17), (0.7, 0.12, 0.1, 0.1), (0.92, 0.08, 0.07, 0.07),
           (1.0, 0.04, 0.04, 0.04)]),
    fore=[(0.0, 0.2, 0.2, 0.2), (0.3, 0.16, 0.16, 0.16), (0.55, 0.12, 0.12, 0.12), (0.85, 0.1, 0.1, 0.1),
          (0.92, 0.11, 0.08, 0.08), (1.0, 0.09, 0.05, 0.05)],
    hind=[(0.0, 0.22, 0.22, 0.22), (0.3, 0.18, 0.18, 0.18), (0.5, 0.12, 0.12, 0.12), (0.75, 0.09, 0.09, 0.09),
          (0.85, 0.1, 0.07, 0.07), (1.0, 0.08, 0.04, 0.04)],
    nape=(-0.82, -0.74))
SKELETON = PLAN.skel


def rest(j):
    return SKELETON.rest(j)


def palette():
    mats = {
        # a grizzly's coat is one brown, its muscles shading it: the mottle barely there, or it reads as spots
        'fur': materials.speckle('fur', (0.22, 0.095, 0.03), (0.3, 0.13, 0.04), scale=30.0, at=0.42, rough=0.85,
                                 metal=0.0),
        'claw': materials.plain('claw', (0.6, 0.58, 0.55), rough=0.3, spec=0.6),
        'eye': materials.plain('eye', (0.02, 0.01, 0.005), rough=0.2, spec=0.7),
        'nose': materials.plain('nose', (0.03, 0.015, 0.01), rough=0.4, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    return mats


# colour classes in the reference (`ref_class`): 1 shadow, 2 the fur's brown, 3 the claws' white
CLASS = {'fur': 2, 'claw': 3}
GRADE_RGB = ('fur',)


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(r > g + 20) & (g > b) & (r > 70)] = 2
    out[(np.minimum(np.minimum(r, g), b) > 140) & (np.maximum(np.maximum(r, g), b) - np.minimum(np.minimum(r, g), b) < 50)] = 3
    return out


def _claws(put, M, s, joint, tip, length, spread):
    """Four long pale claws off a paw's tip, curved down."""
    x = 1.0 if s == 'L' else -1.0
    w = rest(joint)
    for k, d in enumerate((-1.5, -0.5, 0.5, 1.5)):
        a = w + Vector((tip[0] * x + d * spread, tip[1] + 0.03, tip[2] + 0.02))
        b = a + Vector((d * spread * 0.6, -length, -length * 0.45))
        put(rigid(f'claw_{joint}{k}', loft(f'claw_{joint}{k}', a[:], b[:], [(0, 0.014, 0.01), (1, 0.003, 0.003)],
                                           M['claw'], n=6, subsurf=1)), joint)


def build(M):
    """The bear's meshes: (skins, rigid parts as (object, joint))."""
    body, tail = PLAN.build([M['fur']])
    parts = []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    put(rigid('jaw', loft('jaw', (0, -0.95, 0.84), (0, -1.3, 0.8), [(0, 0.12, 0.06), (0.6, 0.09, 0.05), (1, 0.05, 0.03)],
                          M['fur'], n=12)), 'jaw', 'head')
    for x in (1, -1):
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob((0.15 * x, -0.86, 1.15), (0.055, 0.03, 0.05),
                                                           along=(0.3 * x, -0.5, 1.0))], res=0.006), M['fur']),
            'head', 'head')
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.1 * x, -1.08, 1.04), (0.02, 0.02, 0.015))], res=0.004),
                  M['eye']), 'head', 'head')
    put(rigid('nose', blob_mesh('nose', [blob((0, -1.36, 0.9), (0.05, 0.03, 0.04))], res=0.005), M['nose']),
        'head', 'head')
    for s in 'LR':
        _claws(put, M, s, f'wrist_{s}', PLAN.paw, 0.12, 0.035)
        _claws(put, M, s, f'hock_{s}', PLAN.toe, 0.08, 0.035)
    return [body, tail], parts


def walk(frame, n=4):
    rot = PLAN.walk_legs(frame / n, fore=(18, 35, 25), hind=(18, 20, 25, 8))
    rot.update({'neck': (8, 0, 0), 'head': (4, 0, 0), 'jaw': (12, 0, 0), 'spine': (0, 0, 3 * math.sin(
        2 * math.pi * frame / n))})
    return rot, None, 0.0


# the strike: crouched forward on all fours, rearing up with the forepaws raised, the swipe down and out, and coming
# down
ATTACK = [(6, -25, 25, 25), (-75, -130, 40, 35), (-70, -80, 10, 30), (-55, -40, 20, 20)]   # pitch, shoulder, elbow, jaw


def attack(frame, n=4):
    pitch, sh, el, jaw = ATTACK[frame]
    rot = {'pelvis': (pitch, 0, 0), 'neck': (-pitch * 0.3, 0, 0), 'head': (-pitch * 0.25, 0, 0), 'jaw': (jaw, 0, 0)}
    if pitch > 0:   # on all fours: the forelegs reach forward, the hind legs bunched under to spring
        for s in 'LR':
            rot.update({f'shoulder_{s}': (sh, 0, 0), f'elbow_{s}': (el, 0, 0), f'hip_{s}': (-15, 0, 0),
                        f'knee_{s}': (-25, 0, 0), f'hock_{s}': (25, 0, 0)})
        return rot, None, 0.0
    for s, x in (('L', 1), ('R', -1)):
        rot[f'shoulder_{s}'] = (sh, -15 * x, 0)
        rot[f'elbow_{s}'] = (el, 0, 0)
        rot[f'wrist_{s}'] = (-20, 0, 0)
        rot[f'hip_{s}'] = (-pitch * 0.85, 0, 0)   # the hind legs turned back under the reared body, feet down
        rot[f'knee_{s}'] = (-10, 0, 0)
        rot[f'hock_{s}'] = (-pitch * 0.15 + 10, 0, 0)
    return rot, [f'hock_{s}' for s in 'LR'], 0.0


def hurt(frame, n=1):
    pitch = -50
    rot = {'pelvis': (pitch, 0, 0), 'neck': (-10, 0, 6), 'head': (-20, 0, 8), 'jaw': (35, 0, 0)}
    for s, x in (('L', 1), ('R', -1)):
        rot[f'shoulder_{s}'] = (-50, -20 * x, 0)
        rot[f'elbow_{s}'] = (40, 0, 0)
        rot[f'hip_{s}'] = (-pitch * 0.85, 0, 0)
        rot[f'hock_{s}'] = (-pitch * 0.15 + 10, 0, 0)
    return rot, [f'hock_{s}' for s in 'LR'], 0.0


def idle(frame, n=1):
    rot = PLAN.walk_legs(0.0, 0.2)
    rot.update({'neck': (12, 0, 0), 'head': (4, 0, 0), 'jaw': (6, 0, 0)})
    return rot, None, 0.0


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt, 'idle': idle}


def pose_for(anim, frame, yaw, adj=None):
    rot, planted, lift = ANIMS[anim](frame)
    return PLAN.pose(rot, planted, lift, yaw, adj)


PARAMS = {a: PLAN.params(tail_bones=(0,)) for a in ANIMS}
