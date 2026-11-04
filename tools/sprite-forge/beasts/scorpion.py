"""The giant scorpion (TEXTURE.275): an armoured hunter over five metres from claw to sting. A long flat body of plated
segments rides a metre off the ground on eight thin jointed legs; two great pincers reach forward on their own arms,
and a tail of five segments and a sting arches up behind it. Every part is the same burnt orange. The legs and the
tail are skinned along their own bones; the body, the arms and the claws are rigid.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the scorpion faces -Y). The game shows every
one of its records flipped (seed.mjs `flipsInverted`), so its specs mark each side view `mirror`."""
import math

import numpy as np
from mathutils import Vector

import materials
from arthropod import Leg, ground
from beastkit import Piece, Pose, Skeleton, Skin, chain_weights, hang, rigid, tube

BODY_Z = 0.8
LEG_BEARING = (55.0, 80.0, 102.0, 125.0)
LEG_ROOT_Y = (-0.55, -0.22, 0.12, 0.45)
LEG_RADII = ((0.0, 0.05), (0.4, 0.04), (0.43, 0.044), (0.75, 0.032), (0.78, 0.028), (1.0, 0.008))
LEGS = {(s, k): Leg(f'{s}{k}', s, 'body', (0.26 * (1 if s == 'L' else -1), LEG_ROOT_Y[k], BODY_Z - 0.08),
                    LEG_BEARING[k], (0.7, 0.7, 0.45), rise=0.5, fall=0.85, reach=0.12, radii=LEG_RADII)
        for s in 'LR' for k in range(4)}
TAIL = 6   # five segments and the sting's bulb
TAIL_STEP = 0.36

JOINTS = {
    'root': (None, (0.0, 0.0, 0.0)),
    'body': ('root', (0.0, 0.0, BODY_Z)),
}
for k in range(TAIL):   # the tail at rest runs back low, a little rising: its keys arch it up
    JOINTS[f'tail_{k}'] = ('body' if k == 0 else f'tail_{k - 1}',
                           (0.0, 1.25 + TAIL_STEP * 0.95 * k, BODY_Z + 0.08 + TAIL_STEP * 0.3 * k))
for s in 'LR':
    x = 1.0 if s == 'L' else -1.0
    JOINTS.update({
        f'arm_{s}': ('body', (0.22 * x, -1.2, BODY_Z)),
        f'wrist_{s}': (f'arm_{s}', (0.55 * x, -1.6, BODY_Z - 0.05)),
        f'claw_{s}': (f'wrist_{s}', (0.48 * x, -2.15, BODY_Z - 0.05)),
    })
for leg in LEGS.values():
    JOINTS.update(leg.joints())
SKELETON = Skeleton(JOINTS)
# the body: the head's shield and seven plated segments, flat and broad, tapering into the tail
BODY_PATH = [(0, -1.32, BODY_Z), (0, -0.9, BODY_Z + 0.02), (0, 0.0, BODY_Z + 0.05), (0, 0.9, BODY_Z + 0.04),
             (0, 1.32, BODY_Z + 0.06)]
BODY = [(0.0, 0.14, 0.08, 0.06), (0.1, 0.30, 0.14, 0.12), (0.4, 0.38, 0.19, 0.16), (0.7, 0.36, 0.18, 0.15),
        (0.92, 0.22, 0.13, 0.11), (1.0, 0.15, 0.09, 0.08)]


def rest(j):
    return SKELETON.rest(j)


def palette():
    mats = {
        'shell': materials.speckle('shell', (0.11, 0.035, 0.008), (0.28, 0.1, 0.03), scale=14.0, at=0.45, rough=0.35,
                                   metal=0.0),
        'sting': materials.plain('sting', (0.05, 0.02, 0.008), rough=0.25, spec=0.7),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    return mats


# colour classes in the reference (`ref_class`): 1 dark, 2 the shell's orange
CLASS = {'shell': 2}
GRADE_RGB = ('shell',)   # lit orange and deep shadow alike: graded onto every pixel under it


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(r > g + 20) & (g > b) & (r > 70)] = 2
    return out


def build(M):
    """The scorpion's meshes: (skins, rigid parts as (object, joint))."""
    skins, parts = [], []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    for leg in LEGS.values():
        skins.append(leg.skin(SKELETON, M['shell'], n=10))
    sk = Skin(SKELETON, 'body', tube('body', BODY_PATH, BODY, n=32), M['shell'], ['body'], None)
    sk.pieces = [Piece('body', None, None, BODY_PATH, rows=[r[0] for r in BODY])]
    skins.append(sk)
    # the tail: five beaded segments, tapering, and the sting's bulb and barb, skinned along its bones
    pts = [(0, 1.1, BODY_Z + 0.04)] + [rest(f'tail_{k}')[:] for k in range(TAIL)]
    end = rest(f'tail_{TAIL - 1}') + Vector((0, 0.18, 0.06))
    pts.append(end[:])
    beads = []
    for i in range(TAIL + 1):   # each segment swells between its joints
        t0, t1 = i / (TAIL + 1), (i + 1) / (TAIL + 1)
        r = 0.13 - 0.012 * i
        beads += [(t0 + 0.02, r * 0.75), ((t0 + t1) / 2, r), (t1 - 0.01, r * 0.8)]
    rows = [(t, r, r, r) for t, r in beads]
    tail_me = tube('tail', pts, rows, n=16)
    joints = ['body'] + [f'tail_{k}' for k in range(TAIL)]
    w = chain_weights(np.array([v.co[:] for v in tail_me.vertices]), pts, 0.04)
    tail = Skin(SKELETON, 'tail', tail_me, M['shell'], joints, w)
    tail.pieces = [Piece('tail', None, None, pts)]
    skins.append(tail)
    # the sting, a hooked barb off the bulb
    b0 = rest(f'tail_{TAIL - 1}') + Vector((0, 0.3, 0.05))
    barb = tube('sting', [b0[:], (b0 + Vector((0, 0.12, -0.02)))[:], (b0 + Vector((0, 0.2, -0.14)))[:]],
                [(0.0, 0.05, 0.05, 0.05), (0.5, 0.03, 0.03, 0.03), (1.0, 0.004, 0.004, 0.004)], n=10)
    put(rigid('sting', barb, M['sting']), f'tail_{TAIL - 1}')
    for s in 'LR':   # each pincer: the arm, the hand swollen round the fixed finger, and the moving finger
        x = 1.0 if s == 'L' else -1.0
        a, w_, c = rest(f'arm_{s}'), rest(f'wrist_{s}'), rest(f'claw_{s}')
        arm = tube(f'arm_{s}', [a[:], ((a + w_) / 2 + Vector((0.08 * x, 0, 0.05)))[:], w_[:]],
                   [(0.0, 0.08, 0.08, 0.08), (0.5, 0.07, 0.07, 0.07), (1.0, 0.06, 0.06, 0.06)], n=12)
        put(rigid(f'arm_{s}', arm, M['shell']), f'arm_{s}')
        hand = tube(f'hand_{s}', [w_[:], ((w_ + c) / 2)[:], c[:], (c + Vector((0.02 * x, -0.3, 0.0)))[:]],
                    [(0.0, 0.1, 0.09, 0.09), (0.3, 0.22, 0.16, 0.15), (0.62, 0.15, 0.11, 0.11), (1.0, 0.03, 0.03, 0.03)],
                    n=16)
        put(rigid(f'hand_{s}', hand, M['shell']), f'wrist_{s}')
        finger = tube(f'finger_{s}', [c[:], (c + Vector((-0.06 * x, -0.16, 0.02)))[:], (c + Vector((-0.04 * x, -0.32,
                                                                                                    0.0)))[:]],
                      [(0.0, 0.07, 0.07, 0.07), (0.5, 0.05, 0.05, 0.05), (1.0, 0.008, 0.008, 0.008)], n=10)
        put(rigid(f'finger_{s}', finger, M['shell']), f'claw_{s}')
    return skins, parts


GROUPS = {('L', 0): 0, ('R', 1): 0, ('L', 2): 0, ('R', 3): 0, ('R', 0): 1, ('L', 1): 1, ('R', 2): 1, ('L', 3): 1}


def _tail(curl, lift=0.0, sway=0.0):
    """The tail's bones: its root lifted `lift` degrees, each segment after curled `curl` degrees up and over."""
    out = {'tail_0': (lift, 0, sway)}
    for k in range(1, TAIL):
        out[f'tail_{k}'] = (curl, 0, sway * 0.4)
    return out


def _claws(spread=0.0, raise_=0.0, nip=0.0):
    rot = {}
    for s in 'LR':
        x = 1.0 if s == 'L' else -1.0
        rot[f'arm_{s}'] = (-raise_, 0, spread * x)
        rot[f'wrist_{s}'] = (0, 0, -spread * 0.5 * x)
        rot[f'claw_{s}'] = (0, 0, nip * x)
    return rot


def walk(frame, n=5):
    rot = {}
    for (s, k), g in GROUPS.items():
        ph = 2 * math.pi * (frame / n + 0.5 * g)
        rot.update(LEGS[s, k].turn(swing=12 * math.cos(ph), raise_=8 * max(0.0, math.sin(ph))))
    rot['body'] = (0, 0, 2 * math.sin(2 * math.pi * frame / n))
    rot.update(_tail(14, lift=0, sway=4 * math.sin(2 * math.pi * frame / n)))
    rot.update(_claws(spread=6, nip=8 * math.sin(2 * math.pi * frame / n)))
    return rot


# the sting: the tail drawn up over the back, the claws spread, the strike forward over the head, and back
ATTACK = [(14, 25, 8), (24, 40, 14), (30, 55, 18), (18, 35, 10)]


def attack(frame, n=4):
    curl, lift, spread = ATTACK[frame]
    rot = {}
    for (s, k) in GROUPS:
        rot.update(LEGS[s, k].turn(raise_=-4))
    rot.update(_tail(curl, lift=lift))
    rot.update(_claws(spread=spread, raise_=spread * 0.6, nip=spread))
    return rot


def hurt(frame, n=1):
    rot = {'body': (-4, 0, 3)}
    for (s, k) in GROUPS:
        rot.update(LEGS[s, k].turn(raise_=10 if k < 2 else 3, knee=8))
    rot.update(_tail(8, lift=10, sway=12))
    rot.update(_claws(spread=14, raise_=10))
    return rot


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt}


def pose_for(anim, frame, yaw, adj=None):
    adj = adj or {}
    rot = ANIMS[anim](frame)
    for j, d in adj.get('rot', {}).items():
        rot[j] = tuple(a + b for a, b in zip(rot.get(j, (0, 0, 0)), d))
    p = Pose(SKELETON, rot, yaw=yaw + adj.get('turn', 0.0))
    ground(p, LEGS.values())
    p.root_loc.z += adj.get('lift', 0.0)
    return p


_LEG_P = [p for leg in LEGS.values() for p in leg.params()]
_BODY_P = [('body', 0, 4), ('body', 1, 4), ('body', 2, 5)]
_TAIL_P = [(f'tail_{k}', a, 8) for k in (0, 1, 3, 5) for a in (0, 2)]
_CLAW_P = [(j, a, 8) for s in 'LR' for j in (f'arm_{s}', f'wrist_{s}') for a in (0, 2)] + [
    (f'claw_{s}', 2, 8) for s in 'LR']
PARAMS = {a: _BODY_P + _LEG_P + _TAIL_P + _CLAW_P for a in ANIMS}
