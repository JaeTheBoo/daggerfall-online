"""The imp (TEXTURE.256): a lean green creature six tenths of a metre tall, horned and red-eyed, its legs hanging as
it flies on bat wings two metres across. Its body is upright: a torso skinned over the pelvis and chest, and two-bone
arms and legs skinned along their joints. Each wing is an arm and four fingers with a membrane back to the shoulder
blade (wing.py). It casts as it strikes: a spark of lightning grows before its chest through the attack, a part the
pose sizes. It flies: nothing grounds it.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the imp faces -Y): a turn about X swings a
limb back on + and forward on -."""
import math

import numpy as np
from mathutils import Matrix

import materials
from beastkit import Piece, Pose, Skeleton, Skin, chain_weights, hang, rigid, tube, weights_over
from body import blob, blob_mesh
from wing import Wing

FLIES = True
Z = 1.0          # the pelvis
HZ = Z + 0.2     # the head's middle
WZ = Z + 0.12    # the wings' root, at the shoulder blades
FINGERS = 4
WING = Wing(shoulder=(0.05, 0.05, WZ), elbow=(0.3, 0.1, WZ + 0.03), wrist=(0.56, 0.02, WZ + 0.05),
            tips=[(1.16, -0.02, WZ + 0.04), (1.07, 0.26, WZ + 0.02), (0.83, 0.45, WZ), (0.53, 0.5, WZ - 0.01)],
            hip=(0.04, 0.1, WZ - 0.08), foot=(0.12, 0.28, WZ - 0.06), body='chest', leg='blade', camber=0.06,
            scallop=0.14, bone_r=(0.018, 0.014, 0.011, 0.009, 0.003), step=0.012)
# the limbs at rest (the left; the right mirrors them): joint by joint to the hand's and the foot's ends
ARM = [(0.085, 0.0, Z + 0.125), (0.12, -0.01, Z + 0.02), (0.115, -0.05, Z - 0.07), (0.11, -0.07, Z - 0.1)]
ARM_R = [(0.0, 0.022), (0.3, 0.016), (0.62, 0.011), (0.82, 0.013), (1.0, 0.004)]
LEG = [(0.045, 0.0, Z - 0.02), (0.05, -0.06, Z - 0.15), (0.05, 0.0, Z - 0.27), (0.05, -0.035, Z - 0.33)]
LEG_R = [(0.0, 0.036), (0.3, 0.026), (0.42, 0.022), (0.55, 0.025), (0.8, 0.013), (1.0, 0.005)]
TORSO_PATH = [(0, 0.005, Z - 0.05), (0, 0.0, Z), (0, 0.0, Z + 0.07), (0, -0.005, Z + 0.155)]
# rows (t, half width, front, back): narrow at the crotch, a lean waist, the chest broadest, the neck
TORSO = [(0.0, 0.045, 0.035, 0.035), (0.2, 0.07, 0.045, 0.045), (0.45, 0.06, 0.042, 0.04), (0.75, 0.09, 0.055, 0.05),
         (0.92, 0.06, 0.04, 0.04), (1.0, 0.03, 0.03, 0.03)]

JOINTS = {
    'root': (None, (0.0, 0.0, 0.0)),
    'pelvis': ('root', (0.0, 0.0, Z)),
    'chest': ('pelvis', (0.0, 0.0, Z + 0.07)),
    'head': ('chest', (0.0, -0.01, Z + 0.15)),
    'wound': ('head', (0.02, -0.045, HZ + 0.035)),
    'spark': ('chest', (-0.04, -0.17, Z + 0.06)),
}
for s in 'LR':
    m = lambda p: Wing.mirror(p, s)   # noqa: E731
    JOINTS.update(WING.joints(s, 'chest'))
    JOINTS[f'blade_{s}'] = ('chest', m(WING.foot))
    JOINTS.update({f'arm_{s}': ('chest', m(ARM[0])), f'fore_{s}': (f'arm_{s}', m(ARM[1])),
                   f'thigh_{s}': ('pelvis', m(LEG[0])), f'shin_{s}': (f'thigh_{s}', m(LEG[1]))})
SKELETON = Skeleton(JOINTS)


def rest(j):
    return SKELETON.rest(j)


def palette():
    mats = {
        'skin': materials.speckle('skin', (0.02, 0.06, 0.012), (0.1, 0.24, 0.04), scale=30.0, at=0.42, rough=0.6,
                                  metal=0.0),
        'wing': materials.speckle('wing', (0.1, 0.035, 0.012), (0.3, 0.12, 0.04), scale=10.0, at=0.45, rough=0.55,
                                  metal=0.0),
        'horn': materials.plain('horn', (0.03, 0.03, 0.028), rough=0.4, spec=0.5),
        'eye': materials.plain('eye', (0.4, 0.008, 0.0), rough=0.2, spec=0.7),
        'spark': materials.plain('spark', (0.8, 0.9, 1.0), rough=0.8, spec=0.1),
        'arc': materials.plain('arc', (0.3, 0.5, 1.0), rough=0.8, spec=0.1),
        'blood': materials.plain('blood', (0.35, 0.0, 0.0), rough=0.4, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    for name, glow, strength in (('eye', (0.5, 0.01, 0.0, 1), 0.6), ('spark', (0.7, 0.85, 1.0, 1), 4.0),
                                 ('arc', (0.3, 0.55, 1.0, 1), 2.5)):
        b = mats[name].node_tree.nodes['Principled BSDF']
        b.inputs['Emission Color'].default_value = glow
        b.inputs['Emission Strength'].default_value = strength
    return mats


# colour classes in the reference (`ref_class`): 1 shadow, 2 the skin's green, 3 the membrane, 4 the lightning
CLASS = {'skin': 2, 'wing': 3, 'spark': 4, 'arc': 4}
GRADE_RGB = ('skin', 'wing')


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(g > r + 12) & (g > b + 5)] = 2
    out[(r > g + 15) & (r > b + 25) & (r > 50)] = 3
    out[((b > r + 10) & (b > 120)) | (np.minimum(np.minimum(r, g), b) > 200)] = 4
    return out


def _limb(name, pts, radii, names, mat):
    """A limb skinned along its joints: a tube through `pts`, each stretch going with the joint `names` gives it."""
    me = tube(name, pts, [(t, r, r, r) for t, r in radii], n=12, up=(1, 0, 0))
    w = chain_weights(np.array([v.co[:] for v in me.vertices]), pts, 0.025)
    sk = Skin(SKELETON, name, me, mat, sorted(set(names)), weights_over(sorted(set(names)), names, w))
    sk.pieces = [Piece(name, None, None, pts)]
    return sk


def _arc(k, n=6):
    """One jagged bolt out from the spark's heart: a zigzag along its own direction."""
    c = rest('spark')
    a, e = 2 * math.pi * k / n + 0.4, 0.5 * math.sin(1.7 * k)
    d = np.array((math.cos(a) * math.cos(e), -0.35 * math.sin(e), math.sin(a) * math.cos(e)))
    side = np.cross(d, (0, 1, 0))
    side /= np.linalg.norm(side)
    pts = [np.array(c[:]) + d * (0.03 + 0.15 * t) + side * (0.025 * (-1) ** i if 0 < i < 4 else 0)
           for i, t in enumerate(np.linspace(0, 1, 5))]
    return tube(f'arc{k}', pts, [(0.0, 0.005, 0.005, 0.005), (1.0, 0.002, 0.002, 0.002)], n=6, up=(0, 1, 0))


def build(M):
    """The imp's meshes: (skins, rigid parts as (object, joint))."""
    skins, parts = [], []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    me = tube('torso', TORSO_PATH, TORSO, n=24, up=(0, -1, 0))
    pts = [(0, 0, Z - 0.05), (0, 0, Z + 0.07), (0, 0, Z + 0.16)]
    torso = Skin(SKELETON, 'torso', me, M['skin'], ['pelvis', 'chest'],
                 chain_weights(np.array([v.co[:] for v in me.vertices]), pts, 0.04))
    torso.pieces = [Piece('torso', None, None, TORSO_PATH, rows=[r[0] for r in TORSO])]
    skins.append(torso)
    head = [blob((0, -0.015, HZ), (0.05, 0.052, 0.055)), blob((0, -0.05, HZ - 0.03), (0.035, 0.03, 0.03)),
            blob((0, -0.045, HZ + 0.013), (0.045, 0.02, 0.018)), blob((0, -0.005, HZ - 0.05), (0.03, 0.03, 0.03))]
    put(rigid('head', blob_mesh('head', head, res=0.007), M['skin']), 'head')
    for x in (1, -1):
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob((0.062 * x, -0.005, HZ + 0.007), (0.008, 0.014, 0.036),
                                                           along=(1.0 * x, 0.2, 0.45))], res=0.003), M['skin']),
            'head')
        horn = [(0.03 * x, 0.0, HZ + 0.035), (0.075 * x, 0.0, HZ + 0.045), (0.105 * x, 0.01, HZ + 0.065),
                (0.115 * x, 0.015, HZ + 0.085)]
        put(rigid(f'horn_{x}', tube(f'horn_{x}', horn, [(0.0, 0.013, 0.013, 0.013), (1.0, 0.003, 0.003, 0.003)],
                                    n=8, up=(0, 1, 0)), M['horn']), 'head')
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.022 * x, -0.062, HZ + 0.005), (0.012, 0.008, 0.008))],
                                         res=0.002), M['eye']), 'head')
    for s in 'LR':
        m = lambda p: Wing.mirror(p, s)   # noqa: E731
        WING.bones(s, put, M['skin'])
        skins.append(WING.membrane(SKELETON, s, M['wing']))
        skins.append(_limb(f'arm_{s}', [m(p) for p in ARM], ARM_R, [f'arm_{s}', f'fore_{s}', f'fore_{s}'], M['skin']))
        skins.append(_limb(f'leg_{s}', [m(p) for p in LEG], LEG_R, [f'thigh_{s}', f'shin_{s}', f'shin_{s}'],
                           M['skin']))
    # the spell: a white heart and its bolts before the chest, sized by the pose (0 when it casts none)
    put(rigid('spark', blob_mesh('spark', [blob(rest('spark')[:], (0.045, 0.04, 0.045))], res=0.007), M['spark']),
        'spark')
    for k in range(6):
        put(rigid(f'arc{k}', _arc(k), M['arc']), 'spark')
    # a wound on the brow, shown only as it is struck
    put(rigid('blood', blob_mesh('blood', [blob(rest('wound')[:], (0.03, 0.02, 0.022))], res=0.003), M['blood']),
        'wound')
    return skins, parts


# the flap, as Daggerfall's front view shows it: wings raised in a V, level, hanging down and back with their
# hands curled in about the body, then out level with the hands hung down. Each frame's beat, fold and spread
# (Wing.beat), curl (the hand bent down from the arm) and sweep (the whole wing swung back)
FLAP = [(45, 0, 0, -5, 0), (0, 0, 0, 8, 0), (-65, 20, -8, 35, 35), (-22, 25, -4, 70, 20)]


def _wing(s, beat, fold, spread, curl, sweep):
    """Wing `s` beaten, folded and spread (Wing.beat), its hand curled down and the whole of it swept back: the sweep
    is about the body's crosswise axis, after the beat."""
    x = 1.0 if s == 'L' else -1.0
    rot = Wing.beat(s, beat, fold, spread, fingers=FINGERS)
    r = Matrix.Rotation(math.radians(sweep), 3, 'X') @ Matrix.Rotation(math.radians(-beat * x), 3, 'Y')
    r = r.to_euler('XYZ')
    rot[f'shoulder_{s}'] = tuple(math.degrees(a) for a in r)
    w = rot[f'wrist_{s}']
    rot[f'wrist_{s}'] = (w[0], w[1] + curl * x, w[2])
    return rot


def _body(frame, n):
    rot = {'pelvis': (0, 0, 0), 'chest': (-4, 0, 0), 'head': (4, 0, 0)}
    for s, x in (('L', 1.0), ('R', -1.0)):
        sway = 6 * math.sin(2 * math.pi * frame / n)
        rot.update({f'thigh_{s}': (-10 + sway, 0, 0), f'shin_{s}': (15 - sway, 0, 0),
                    f'arm_{s}': (-10, 0, 8 * x), f'fore_{s}': (-15, 0, 0)})
    return rot


def walk(frame, n=4):
    rot = _body(frame, n)
    for s in 'LR':
        rot.update(_wing(s, *FLAP[frame % 4]))
    return rot, {'spark': 0.0, 'wound': 0.0}


SPARK = [0.0, 0.3, 0.6, 1.0]   # the spell's size frame by frame, as it gathers and bursts


def attack(frame, n=4):
    rot, _ = walk(frame, n)
    for s, x in (('L', 1.0), ('R', -1.0)):
        rot.update({f'arm_{s}': (-50, 0, -10 * x), f'fore_{s}': (-40, 0, 0)})
    rot['chest'] = (6, 0, 0)
    return rot, {'spark': SPARK[frame], 'wound': 0.0}


def hurt(frame, n=1):
    rot = _body(0, 1)
    rot.update({'chest': (12, 0, 0), 'head': (18, 0, 8)})
    for s in 'LR':
        rot.update(_wing(s, -55, 0, -6, 50, 0))   # flung out and down about it in a ring
    return rot, {'spark': 0.0, 'wound': 1.0}


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt}


def pose_for(anim, frame, yaw, adj=None):
    adj = adj or {}
    rot, scales = ANIMS[anim](frame)
    for j, d in adj.get('rot', {}).items():
        rot[j] = tuple(a + b for a, b in zip(rot.get(j, (0, 0, 0)), d))
    p = Pose(SKELETON, rot, yaw=yaw + adj.get('turn', 0.0), scales=scales)
    p.root_loc.z += adj.get('lift', 0.0)
    return p


_WING_P = [p for s in 'LR' for p in [(f'shoulder_{s}', 0, 8), (f'shoulder_{s}', 1, 10), (f'shoulder_{s}', 2, 8),
                                     (f'elbow_{s}', 2, 10), (f'wrist_{s}', 1, 10), (f'wrist_{s}', 2, 10)]]
_LIMB_P = [p for s in 'LR' for p in [(f'thigh_{s}', 0, 10), (f'shin_{s}', 0, 10), (f'arm_{s}', 0, 12),
                                     (f'arm_{s}', 1, 10), (f'fore_{s}', 0, 12)]]
PARAMS = {a: [('pelvis', 0, 6), ('pelvis', 1, 6), ('pelvis', 2, 6), ('chest', 0, 6), ('head', 0, 8),
              ('head', 2, 8)] + _LIMB_P + _WING_P for a in ANIMS}
