"""The giant spider (TEXTURE.261): a green-legged hunter two and a half metres across its legs. A small green
cephalothorax carries a cluster of red eyes and two fangs; a dark round abdomen, mottled red on top, rides behind it
on a waist of its own. Eight jointed legs rise high to the knee and reach down to the ground. Each leg is skinned
along its own four bones; the body parts are rigid.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the spider faces -Y). A leg is keyed by its
own turns (arthropod.py `Leg.turn`): swung forward along the ground, its femur raised, its knee and ankle bent."""
import math

import numpy as np

import materials
from arthropod import Leg, ground
from beastkit import Piece, Pose, Skeleton, Skin, hang, rigid, tube
from body import blob, blob_mesh

LEG_BEARING = (40.0, 75.0, 108.0, 140.0)   # each leg's bearing, degrees round from forward toward its side
LEG_ROOT_Y = (-0.30, -0.22, -0.13, -0.04)  # where along the cephalothorax each leg is set
THORAX_Z = 0.50
# its legs are thick, as Daggerfall's are: a femur a quarter of a metre across at the hip
LEG_RADII = ((0.0, 0.1256), (0.4, 0.1040), (0.43, 0.1112), (0.75, 0.0861), (0.78, 0.0753), (1.0, 0.0179))
# Daggerfall's spider carries its knees a metre up and far out from its body, and drops each leg straight down from
# the knee to the ground: a long femur rising gently, a short steep tibia, a foot standing under it
LEGS = {(s, k): Leg(f'{s}{k}', s, 'thorax', (0.12 * (1 if s == 'L' else -1), LEG_ROOT_Y[k], THORAX_Z - 0.02),
                    LEG_BEARING[k], (1.0, 0.45, 0.47), rise=0.4, fall=0.92, reach=0.03, radii=LEG_RADII)
        for s in 'LR' for k in range(4)}


JOINTS = {
    'root': (None, (0.0, 0.0, 0.0)),
    'thorax': ('root', (0.0, -0.15, THORAX_Z)),
    'abdomen': ('thorax', (0.0, 0.08, 0.53)),
}
for s in 'LR':
    JOINTS[f'fang_{s}'] = ('thorax', (0.045 * (1 if s == 'L' else -1), -0.41, 0.46))
for leg in LEGS.values():
    JOINTS.update(leg.joints())
SKELETON = Skeleton(JOINTS)
# the cephalothorax, a domed shield narrowing to the head; the abdomen, a great egg on its waist at the pedicel
THORAX_PATH = [(0, 0.06, 0.50), (0, -0.15, 0.54), (0, -0.36, 0.50), (0, -0.44, 0.46)]
THORAX = [(0.0, 0.10, 0.08, 0.06), (0.25, 0.19, 0.11, 0.09), (0.6, 0.17, 0.10, 0.08), (0.9, 0.11, 0.07, 0.06),
          (1.0, 0.04, 0.03, 0.03)]
ABDOMEN_PATH = [(0, 0.06, 0.52), (0, 0.22, 0.58), (0, 0.47, 0.61), (0, 0.70, 0.56), (0, 0.78, 0.51)]
ABDOMEN = [(0.0, 0.0830, 0.0664, 0.0664), (0.15, 0.3653, 0.3155, 0.3155), (0.45, 0.4815, 0.4483, 0.4151),
           (0.8, 0.3653, 0.3487, 0.3321), (1.0, 0.0664, 0.0664, 0.0664)]


def rest(j):
    return SKELETON.rest(j)


def palette():
    plain, speckle = materials.plain, materials.speckle
    mats = {
        'leg': plain('leg', (0.02, 0.06, 0.03), rough=0.35, spec=0.6),
        'thorax': plain('thorax', (0.025, 0.07, 0.035), rough=0.35, spec=0.6),
        'abdomen': speckle('abdomen', (0.01, 0.012, 0.008), (0.16, 0.05, 0.025), scale=5.0, at=0.5, rough=0.4,
                           metal=0.0),
        'eye': plain('eye', (0.4, 0.008, 0.0), rough=0.2, spec=0.7),
        'fang': plain('fang', (0.25, 0.18, 0.12), rough=0.35, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    b = mats['eye'].node_tree.nodes['Principled BSDF']
    b.inputs['Emission Color'].default_value = (0.5, 0.01, 0.0, 1)
    b.inputs['Emission Strength'].default_value = 0.6
    return mats


# colour classes in the reference (`ref_class`): 1 dark, 2 the eyes' red, 3 the legs' green, 4 the abdomen's brown-red
CLASS = {'eye': 2, 'leg': 3, 'thorax': 3, 'abdomen': 4}
GRADE_RGB = ('leg', 'thorax', 'abdomen')   # lit green and deep shadow alike: graded onto every pixel under them


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(g > r + 6) & (g > b) & (g > 30)] = 3
    out[(r > g + 15) & (r > 45)] = 4
    out[(r > 110) & (g < 60) & (b < 60)] = 2
    return out


def build(M):
    """The spider's meshes: (skins, rigid parts as (object, joint))."""
    skins, parts = [], []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    for leg in LEGS.values():
        skins.append(leg.skin(SKELETON, M['leg']))
        # a knob at the knee, where the bones meet
        put(rigid(f'knob_{leg.name}', blob_mesh(f'knob_{leg.name}', [blob(leg.knee[:], (0.058, 0.058, 0.058))],
                                                res=0.006), M['leg']), f'knee_{leg.name}')
    for name, path, rows in (('thorax', THORAX_PATH, THORAX), ('abdomen', ABDOMEN_PATH, ABDOMEN)):
        sk = Skin(SKELETON, name, tube(name, path, rows, n=30), M[name], [name], None)
        sk.pieces = [Piece(name, None, None, path, rows=[r[0] for r in rows])]
        skins.append(sk)
    for x in (1, -1):   # the eyes: two great ones forward, two smaller above them
        for k, (ex, ey, ez, er) in enumerate(((0.045, -0.43, 0.51, 0.028), (0.07, -0.40, 0.55, 0.02))):
            put(rigid(f'eye_{x}{k}', blob_mesh(f'eye_{x}{k}', [blob((ex * x, ey, ez), (er, er, er))], res=0.003),
                      M['eye']), 'thorax')
    for s in 'LR':
        x = 1.0 if s == 'L' else -1.0
        f0 = rest(f'fang_{s}')
        fang = tube(f'fang_{s}', [f0[:], (f0.x + 0.005 * x, f0.y - 0.05, f0.z - 0.08), (f0.x - 0.02 * x, f0.y - 0.03,
                                                                                         f0.z - 0.17)],
                    [(0.0, 0.035, 0.035, 0.035), (0.5, 0.025, 0.025, 0.025), (1.0, 0.004, 0.004, 0.004)], n=10,
                    up=(0, -1, 0))
        put(rigid(f'fang_{s}', fang, M['fang']), f'fang_{s}')
    return skins, parts


GROUPS = {('L', 0): 0, ('R', 1): 0, ('L', 2): 0, ('R', 3): 0, ('R', 0): 1, ('L', 1): 1, ('R', 2): 1, ('L', 3): 1}


def walk(frame, n=8):
    """The alternating tetrapod: four legs swing forward lifted while the other four push back on the ground."""
    rot = {}
    for (s, k), g in GROUPS.items():
        ph = 2 * math.pi * (frame / n + 0.5 * g)
        rot.update(LEGS[s, k].turn(swing=14 * math.cos(ph), raise_=10 * max(0.0, math.sin(ph))))
    rot['thorax'] = (0, 0, 3 * math.sin(2 * math.pi * frame / n))
    rot['abdomen'] = (2 * math.sin(4 * math.pi * frame / n), 0, -3 * math.sin(2 * math.pi * frame / n))
    return rot


# the strike: braced, reared back with the forelegs raised and the fangs spread, the lunge, and down
ATTACK = [(0, 0, 0, 0), (-8, 25, 15, 10), (-16, 45, 25, 20), (-12, 35, 20, 15), (6, -5, 0, -15), (2, 0, 0, 0)]


def attack(frame, n=6):
    pitch, fore, mid, fang = ATTACK[frame]
    rot = {'thorax': (pitch, 0, 0), 'abdomen': (-pitch * 0.6, 0, 0)}
    for s in 'LR':
        x = 1.0 if s == 'L' else -1.0
        rot.update(LEGS[s, 0].turn(swing=fore * 0.3, raise_=fore, knee=-fore * 0.4))
        rot.update(LEGS[s, 1].turn(raise_=mid, knee=-mid * 0.3))
        rot.update(LEGS[s, 2].turn(raise_=-pitch * 0.5))
        rot.update(LEGS[s, 3].turn(raise_=-pitch * 0.8))
        rot[f'fang_{s}'] = (fang, 0, -fang * 0.5 * x)
    return rot


def hurt(frame, n=1):
    rot = {'thorax': (-6, 0, 4), 'abdomen': (4, 0, -6)}
    for (s, k) in GROUPS:
        rot.update(LEGS[s, k].turn(raise_=12 if k < 2 else 4, knee=8))
    return rot


def idle(frame, n=1):
    rot = {'thorax': (2, 0, 0)}
    for (s, k) in GROUPS:
        rot.update(LEGS[s, k].turn(raise_=-4, knee=4))
    return rot


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt, 'idle': idle}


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
_BODY_P = [('thorax', 0, 5), ('thorax', 1, 4), ('thorax', 2, 5), ('abdomen', 0, 6), ('abdomen', 2, 6)]
PARAMS = {a: _BODY_P + _LEG_P for a in ('walk', 'hurt', 'idle')}
PARAMS['attack'] = _BODY_P + _LEG_P + [('fang_L', 0, 8), ('fang_R', 0, 8)]
