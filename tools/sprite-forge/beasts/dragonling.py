"""The dragonling (TEXTURE.289, and its twin 295): a small purple dragon two and a half metres across its wings, horned,
red-eyed, with clawed legs and a long tail that curls under it. Its wings are membranes on arms and three fingers
(wing.py). It breathes fire as it strikes: a ball of flame grows at its jaws through the attack (a joint the pose
sizes). It flies: nothing grounds it.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the dragonling faces -Y)."""
import math

import numpy as np

import materials
from beastkit import Piece, Pose, Skeleton, Skin, chain_weights, hang, rigid, tube, weights_over
from body import blob, blob_mesh
from wing import Wing

FLIES = True
Z = 1.2
TAIL = 6
WING = Wing(shoulder=(0.08, -0.06, Z + 0.08), elbow=(0.42, 0.02, Z + 0.12), wrist=(0.76, -0.04, Z + 0.1),
            tips=[(1.26, -0.06, Z + 0.12), (1.16, 0.26, Z + 0.06), (0.86, 0.44, Z + 0.02)],
            hip=(0.08, 0.22, Z - 0.04), foot=(0.13, 0.28, Z - 0.3), body='chest', leg='thigh', camber=0.07,
            bone_r=(0.03, 0.022, 0.018, 0.014, 0.004), step=0.012)
JOINTS = {
    'root': (None, (0.0, 0.0, 0.0)),
    'pelvis': ('root', (0.0, 0.2, Z)),
    'chest': ('pelvis', (0.0, -0.1, Z + 0.04)),
    'neck': ('chest', (0.0, -0.22, Z + 0.1)),
    'head': ('neck', (0.0, -0.4, Z + 0.26)),
    'jaw': ('head', (0.0, -0.46, Z + 0.22)),
    'flame': ('head', (0.0, -0.78, Z + 0.12)),
}
for k in range(TAIL):
    JOINTS[f'tail_{k}'] = ('pelvis' if k == 0 else f'tail_{k - 1}', (0.0, 0.3 + 0.14 * k, Z - 0.03 - 0.06 * k))
for s, x in (('L', 1.0), ('R', -1.0)):
    JOINTS.update(WING.joints(s, 'chest'))
    JOINTS.update({f'thigh_{s}': ('pelvis', (0.1 * x, 0.2, Z - 0.06)), f'shin_{s}': (f'thigh_{s}', (0.14 * x, 0.08, Z - 0.24)),
                   f'arm_{s}': ('chest', (0.08 * x, -0.14, Z - 0.04))})
SKELETON = Skeleton(JOINTS)
SPINE = ['pelvis', 'chest', 'neck', 'head']
BODY_PATH = [(0, 0.34, Z - 0.02), (0, 0.2, Z), (0, -0.1, Z + 0.04), (0, -0.25, Z + 0.12), (0, -0.38, Z + 0.24)]
BODY = [(0.0, 0.05, 0.05, 0.05), (0.15, 0.11, 0.1, 0.11), (0.45, 0.13, 0.12, 0.13), (0.8, 0.07, 0.07, 0.07),
        (1.0, 0.06, 0.06, 0.06)]


def rest(j):
    return SKELETON.rest(j)


def palette():
    mats = {
        'hide': materials.speckle('hide', (0.12, 0.04, 0.09), (0.3, 0.12, 0.22), scale=24.0, at=0.42, rough=0.55,
                                  metal=0.0),
        'wing': materials.speckle('wing', (0.1, 0.035, 0.08), (0.24, 0.09, 0.18), scale=10.0, at=0.45, rough=0.55,
                                  metal=0.0),
        'horn': materials.plain('horn', (0.45, 0.43, 0.42), rough=0.35, spec=0.6),
        'eye': materials.plain('eye', (0.4, 0.008, 0.0), rough=0.2, spec=0.7),
        'fire': materials.speckle('fire', (0.4, 0.07, 0.01), (1.0, 0.5, 0.08), scale=14.0, at=0.4, rough=0.8,
                                  metal=0.0),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    for name, glow, strength in (('eye', (0.5, 0.01, 0.0, 1), 0.6), ('fire', (1.0, 0.32, 0.03, 1), 0.5)):
        b = mats[name].node_tree.nodes['Principled BSDF']
        b.inputs['Emission Color'].default_value = glow
        b.inputs['Emission Strength'].default_value = strength
    return mats


# colour classes in the reference (`ref_class`): 1 shadow, 2 the hide's purple, 3 the fire, 4 the horns' grey
CLASS = {'hide': 2, 'wing': 2, 'fire': 3, 'horn': 4}
GRADE_RGB = ('hide', 'wing')


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(r > g + 25) & (b > g + 10) & (r > 70)] = 2
    out[(r > 180) & (g > 70) & (b < 90) & (r > b + 90)] = 3
    out[(np.minimum(np.minimum(r, g), b) > 120) & (np.maximum(np.maximum(r, g), b) - np.minimum(np.minimum(r, g), b) < 35)] = 4
    return out


def build(M):
    """The dragonling's meshes: (skins, rigid parts as (object, joint))."""
    skins, parts = [], []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    me = tube('body', BODY_PATH, BODY, n=24, step=0.012)
    bones = [rest(j)[:] for j in SPINE]
    body = Skin(SKELETON, 'body', me, M['hide'], SPINE[:3],
                weights_over(SPINE[:3], SPINE[:3], chain_weights(np.array([v.co[:] for v in me.vertices]), bones, 0.06)))
    body.pieces = [Piece('body', None, None, BODY_PATH, rows=[r[0] for r in BODY])]
    skins.append(body)
    tpts = [(0, 0.26, Z - 0.01)] + [rest(f'tail_{k}')[:] for k in range(TAIL)] + [(0, 0.3 + 0.14 * TAIL, Z - 0.03 - 0.06 * TAIL)]
    tme = tube('tail', tpts, [(t, 0.05 - 0.042 * t, 0.05 - 0.042 * t, 0.05 - 0.042 * t) for t in np.linspace(0, 1, 6)],
               n=12, step=0.012)
    tail = Skin(SKELETON, 'tail', tme, M['hide'], ['pelvis'] + [f'tail_{k}' for k in range(TAIL)],
                chain_weights(np.array([v.co[:] for v in tme.vertices]), [rest('pelvis')[:]] + tpts[1:], 0.05))
    tail.pieces = [Piece('tail', None, None, tpts)]
    skins.append(tail)
    head = [blob((0, -0.44, Z + 0.28), (0.07, 0.09, 0.065)), blob((0, -0.55, Z + 0.25), (0.045, 0.07, 0.04))]
    put(rigid('head', blob_mesh('head', head, res=0.01), M['hide']), 'head')
    put(rigid('jaw', blob_mesh('jaw', [blob((0, -0.54, Z + 0.2), (0.035, 0.07, 0.02))], res=0.008), M['hide']), 'jaw')
    for x in (1, -1):
        put(rigid(f'horn_{x}', tube(f'horn_{x}', [(0.04 * x, -0.4, Z + 0.33), (0.08 * x, -0.33, Z + 0.43),
                                                   (0.12 * x, -0.3, Z + 0.47)],
                                    [(0.0, 0.016, 0.016, 0.016), (1.0, 0.003, 0.003, 0.003)], n=8), M['horn']), 'head')
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.045 * x, -0.52, Z + 0.3), (0.014, 0.014, 0.012))],
                                         res=0.003), M['eye']), 'head')
    for s, x in (('L', 1.0), ('R', -1.0)):
        WING.bones(s, put, M['wing'])
        skins.append(WING.membrane(SKELETON, s, M['wing']))
        th, sh = rest(f'thigh_{s}'), rest(f'shin_{s}')
        put(rigid(f'thigh_{s}', tube(f'thigh_{s}', [th[:], sh[:]], [(0.0, 0.05, 0.05, 0.05), (1.0, 0.03, 0.03, 0.03)],
                                     n=10), M['hide']), f'thigh_{s}')
        foot = (sh.x, sh.y - 0.1, sh.z - 0.12)
        put(rigid(f'shin_{s}', tube(f'shin_{s}', [sh[:], foot], [(0.0, 0.03, 0.03, 0.03), (1.0, 0.015, 0.015, 0.015)],
                                    n=8), M['hide']), f'shin_{s}')
        for k, d in enumerate((-0.03, 0.0, 0.03)):
            put(rigid(f'talon_{s}{k}', tube(f'talon_{s}{k}', [foot, (foot[0] + d, foot[1] - 0.06, foot[2] - 0.02)],
                                            [(0.0, 0.008, 0.008, 0.008), (1.0, 0.002, 0.002, 0.002)], n=6), M['horn']),
                f'shin_{s}')
        a = rest(f'arm_{s}')
        put(rigid(f'arm_{s}', tube(f'arm_{s}', [a[:], (a.x, a.y - 0.06, a.z - 0.14)],
                                   [(0.0, 0.025, 0.025, 0.025), (1.0, 0.012, 0.012, 0.012)], n=8), M['hide']),
            f'arm_{s}')
    # the breath: a ball of flame and its licks at the jaws, sized by the pose (0 when it breathes none)
    fire = [blob((0, -0.95, Z + 0.12), (0.32, 0.34, 0.28)), blob((0.12, -1.14, Z + 0.18), (0.17, 0.18, 0.15)),
            blob((-0.11, -1.16, Z + 0.04), (0.16, 0.17, 0.14)), blob((0, -0.72, Z + 0.12), (0.12, 0.14, 0.1))]
    put(rigid('fire', blob_mesh('fire', fire, res=0.018), M['fire']), 'flame')
    return skins, parts


# the flap, as Daggerfall's front view shows it: wings raised high in a V, level, swept down, coming up
FLAP = [(45, 0, 0), (0, 0, 0), (-45, 25, -6), (-12, 10, -3)]   # beat, fold, spread


def _body(frame, n):
    rot = {'neck': (-15, 0, 0), 'head': (20, 0, 0), 'jaw': (12, 0, 0)}
    rot.update({f'tail_{k}': (12 + 4 * k, 0, 6 * math.sin(2 * math.pi * frame / n + k)) for k in range(TAIL)})
    for s in 'LR':
        rot[f'thigh_{s}'] = (30, 0, 0)
        rot[f'shin_{s}'] = (-40, 0, 0)
    return rot


def walk(frame, n=4):
    beat, fold, spread = FLAP[frame % 4]
    rot = _body(frame, n)
    for s in 'LR':
        rot.update(Wing.beat(s, beat, fold, spread, fingers=3))
    return rot, 0.0


BREATH = [(0.35, 25), (1.0, 45), (0.95, 45), (0.3, 30)]   # the flame's size and the jaw's gape, frame by frame


def attack(frame, n=4):
    rot, _ = walk(frame, n)
    size, gape = BREATH[frame]
    rot.update({'jaw': (gape, 0, 0), 'head': (12, 0, 0)})
    return rot, size


def hurt(frame, n=1):
    rot = _body(0, 1)
    rot.update({'head': (-15, 0, 10), 'neck': (-25, 0, 0), 'jaw': (30, 0, 0)})
    for s in 'LR':
        rot.update(Wing.beat(s, 25, 10, 0, fingers=3))
    return rot, 0.0


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt}


def pose_for(anim, frame, yaw, adj=None):
    adj = adj or {}
    rot, flame = ANIMS[anim](frame)
    for j, d in adj.get('rot', {}).items():
        rot[j] = tuple(a + b for a, b in zip(rot.get(j, (0, 0, 0)), d))
    p = Pose(SKELETON, rot, yaw=yaw + adj.get('turn', 0.0), scales={'flame': flame})
    p.root_loc.z += adj.get('lift', 0.0)
    return p


_WING_P = [p for s in 'LR' for p in [(f'shoulder_{s}', 0, 8), (f'shoulder_{s}', 1, 10), (f'shoulder_{s}', 2, 8),
                                     (f'elbow_{s}', 2, 10), (f'wrist_{s}', 1, 10), (f'wrist_{s}', 2, 10)]]
PARAMS = {a: [('pelvis', 0, 6), ('pelvis', 1, 6), ('pelvis', 2, 6), ('neck', 0, 8), ('neck', 2, 8), ('head', 0, 8),
              ('jaw', 0, 8)] + [(f'tail_{k}', ax, 10) for k in (0, 2, 4) for ax in (0, 2)] + _WING_P for a in ANIMS}
