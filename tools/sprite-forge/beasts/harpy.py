"""The harpy (TEXTURE.268): a woman's head and long grey-black hair on a dark feathered body, bird's legs ending in
long talons, and feathered wings near three metres across, dark purple and green above and pink-grey beneath. Each
wing is an arm and five feathers' rays fanned from the wrist, its vane stretched back to the flank (wing.py). The
torso is skinned over the chest and hips, the legs along their joints; the head, the hair and the talons are rigid.
It flies: nothing grounds it.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the harpy faces -Y). At rest it lies level,
as it flies; a turn about X pitches it (head down on +)."""
import math

import numpy as np

import materials
from beastkit import Piece, Pose, Skeleton, Skin, chain_weights, hang, rigid, tube, weights_over
from body import blob, blob_mesh
from wing import Wing

FLIES = True
Z = 1.3
FINGERS = 5
WING = Wing(shoulder=(0.12, -0.2, Z + 0.06), elbow=(0.45, -0.1, Z + 0.08), wrist=(0.8, -0.22, Z + 0.08),
            tips=[(1.36, -0.2, Z + 0.06), (1.3, 0.14, Z + 0.04), (1.05, 0.38, Z + 0.02), (0.73, 0.46, Z),
                  (0.42, 0.42, Z)],
            hip=(0.1, 0.05, Z), foot=(0.14, 0.28, Z - 0.02), body='chest', leg='flank', camber=0.05, scallop=0.03,
            bone_r=(0.032, 0.024, 0.02, 0.012, 0.004), step=0.015, faces_up=True)
TORSO_PATH = [(0, -0.36, Z + 0.05), (0, -0.22, Z + 0.03), (0, 0.0, Z), (0, 0.2, Z - 0.02), (0, 0.32, Z - 0.03)]
# rows (t, half width, up, down): the neck, the chest broadest, the waist, the hips, the tail's stub
TORSO = [(0.0, 0.06, 0.06, 0.06), (0.2, 0.16, 0.1, 0.11), (0.5, 0.12, 0.09, 0.09), (0.78, 0.15, 0.1, 0.1),
         (1.0, 0.05, 0.04, 0.04)]
# a leg at rest (the left), trailing back as it flies: hip, knee, ankle and the foot's ball
LEG = [(0.1, 0.18, Z - 0.04), (0.11, 0.42, Z - 0.16), (0.11, 0.72, Z - 0.12), (0.11, 0.82, Z - 0.12)]
LEG_R = [(0.0, 0.07), (0.3, 0.05), (0.42, 0.035), (0.8, 0.024), (1.0, 0.03)]

JOINTS = {
    'root': (None, (0.0, 0.0, 0.0)),
    'chest': ('root', (0.0, -0.1, Z)),
    'neck': ('chest', (0.0, -0.32, Z + 0.05)),
    'head': ('neck', (0.0, -0.42, Z + 0.1)),
    'wound': ('head', (0.0, -0.52, Z + 0.08)),
    'hips': ('chest', (0.0, 0.15, Z)),
}
for s in 'LR':
    m = (lambda x: (lambda p: (p[0] * x, p[1], p[2])))(1.0 if s == 'L' else -1.0)
    JOINTS.update(WING.joints(s, 'chest'))
    JOINTS[f'flank_{s}'] = ('hips', m(WING.foot))
    JOINTS.update({f'thigh_{s}': ('hips', m(LEG[0])), f'shin_{s}': (f'thigh_{s}', m(LEG[1])),
                   f'foot_{s}': (f'shin_{s}', m(LEG[2]))})
SKELETON = Skeleton(JOINTS)


def rest(j):
    return SKELETON.rest(j)


def _feathers(name, top, under, scale=40.0):
    """Feathers dark above and pale beneath: two mottled ramps, the one the camera meets by which side it sees."""
    m = materials.speckle(name, top[0], top[1], scale=scale, at=0.45, rough=0.6, metal=0.0)
    nt = m.node_tree
    b = nt.nodes['Principled BSDF']
    over = b.inputs['Base Color'].links[0].from_socket
    noise = next(n for n in nt.nodes if n.type == 'TEX_NOISE')
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.45, (*under[0], 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.6, (*under[1], 1)
    nt.links.new(noise.outputs['Fac'], ramp.inputs['Fac'])
    geo = nt.nodes.new('ShaderNodeNewGeometry')
    mix = nt.nodes.new('ShaderNodeMix')
    mix.data_type = 'RGBA'
    nt.links.new(geo.outputs['Backfacing'], mix.inputs['Factor'])
    nt.links.new(over, mix.inputs['A'])
    nt.links.new(ramp.outputs['Color'], mix.inputs['B'])
    nt.links.new(mix.outputs['Result'], b.inputs['Base Color'])
    return m


def palette():
    mats = {
        'body': materials.speckle('body', (0.03, 0.025, 0.012), (0.1, 0.08, 0.035), scale=36.0, at=0.42, rough=0.7,
                                  metal=0.0),
        'wing': _feathers('wing', ((0.04, 0.03, 0.06), (0.09, 0.11, 0.06)), ((0.2, 0.15, 0.19), (0.36, 0.25, 0.32))),
        'bone': materials.plain('bone', (0.3, 0.19, 0.08), rough=0.5, spec=0.4),
        'skin': materials.plain('skin', (0.4, 0.22, 0.14), rough=0.5, spec=0.4),
        'hair': materials.speckle('hair', (0.025, 0.025, 0.028), (0.16, 0.16, 0.17), scale=60.0, at=0.5, rough=0.5,
                                  metal=0.0),
        'talon': materials.plain('talon', (0.05, 0.04, 0.03), rough=0.3, spec=0.6),
        'blood': materials.plain('blood', (0.35, 0.0, 0.0), rough=0.4, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    return mats


# colour classes in the reference (`ref_class`): 1 shadow and the dark body, 2 the tan of the wings' arms and the
# legs, 3 the pale undersides of the feathers, 4 the hair's grey
CLASS = {'bone': 2, 'skin': 2, 'wing': 3, 'hair': 4}
GRADE_RGB = ('body', 'wing', 'hair')


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    lo, hi = np.minimum(np.minimum(r, g), b), np.maximum(np.maximum(r, g), b)
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(r > b + 35) & (g > b + 10) & (r > 100)] = 2
    out[(r > g + 12) & (b > g + 8) & (r > 100)] = 3
    out[(hi - lo < 18) & (lo > 70)] = 4
    return out


def _limb(name, pts, radii, names, mat):
    me = tube(name, pts, [(t, r, r, r) for t, r in radii], n=12, up=(1, 0, 0), step=0.015)
    w = chain_weights(np.array([v.co[:] for v in me.vertices]), pts, 0.03)
    joints = sorted(set(names))
    sk = Skin(SKELETON, name, me, mat, joints, weights_over(joints, names, w))
    sk.pieces = [Piece(name, None, None, pts)]
    return sk


def build(M):
    """The harpy's meshes: (skins, rigid parts as (object, joint))."""
    skins, parts = [], []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    me = tube('torso', TORSO_PATH, TORSO, n=24, step=0.015)
    torso = Skin(SKELETON, 'torso', me, M['body'], ['chest', 'hips'],
                 chain_weights(np.array([v.co[:] for v in me.vertices]),
                               [(0, -0.4, Z), (0, 0.15, Z), (0, 0.35, Z)], 0.06))
    torso.pieces = [Piece('torso', None, None, TORSO_PATH, rows=[r[0] for r in TORSO])]
    skins.append(torso)
    face = [blob((0, -0.48, Z + 0.12), (0.065, 0.075, 0.085)), blob((0, -0.53, Z + 0.08), (0.04, 0.04, 0.04))]
    put(rigid('face', blob_mesh('face', face, res=0.012), M['skin']), 'head')
    hair = [blob((0, -0.44, Z + 0.17), (0.09, 0.1, 0.08)), blob((0, -0.36, Z + 0.12), (0.1, 0.12, 0.08)),
            blob((0.075, -0.47, Z + 0.04), (0.04, 0.06, 0.15)), blob((-0.075, -0.47, Z + 0.04), (0.04, 0.06, 0.15)),
            blob((0, -0.3, Z + 0.07), (0.12, 0.1, 0.06))]
    put(rigid('hair', blob_mesh('hair', hair, res=0.012), M['hair']), 'head')
    for s in 'LR':
        x = 1.0 if s == 'L' else -1.0
        m = lambda p: (p[0] * x, p[1], p[2])   # noqa: E731
        WING.bones(s, put, M['bone'])
        skins.append(WING.membrane(SKELETON, s, M['wing']))
        skins.append(_limb(f'leg_{s}', [m(p) for p in LEG], LEG_R, [f'thigh_{s}', f'shin_{s}', f'foot_{s}'],
                           M['bone']))
        ball = m(LEG[3])
        # three long toes ahead and one behind, each ending in a dark talon
        for k, (dx, dy, dz) in enumerate(((0.05, 0.12, -0.03), (0.0, 0.14, -0.04), (-0.05, 0.12, -0.03),
                                          (0.0, -0.1, -0.02))):
            end = (ball[0] + dx * x, ball[1] + dy, ball[2] + dz)
            hook = (end[0], end[1] + 0.03 * (1 if dy > 0 else -1), end[2] - 0.04)
            put(rigid(f'toe_{s}{k}', tube(f'toe_{s}{k}', [ball, end], [(0.0, 0.018, 0.018, 0.018),
                                                                      (1.0, 0.011, 0.011, 0.011)], n=8,
                                          up=(0, 0, 1), step=0.015), M['bone']), f'foot_{s}')
            put(rigid(f'talon_{s}{k}', tube(f'talon_{s}{k}', [end, hook], [(0.0, 0.011, 0.011, 0.011),
                                                                           (1.0, 0.002, 0.002, 0.002)], n=6,
                                            up=(1, 0, 0), step=0.01), M['talon']), f'foot_{s}')
    put(rigid('blood', blob_mesh('blood', [blob(rest('wound')[:], (0.04, 0.03, 0.03))], res=0.012), M['blood']),
        'wound')
    return skins, parts


# the flap, as Daggerfall's front view shows it: wings raised high in a V, level with the tips hung, swept down and
# back, coming up with the hands hung down. Each frame's beat, fold, spread, curl and sweep (Wing.flap)
FLAP = [(75, 0, 0, -5, 0), (0, 0, 0, 15, 0), (-55, 15, -6, 20, 25), (-20, 25, -4, 45, 15)]


def _body(frame, n):
    rot = {'chest': (0, 0, 0), 'neck': (10, 0, 0), 'head': (-20, 0, 0), 'hips': (5, 0, 0)}
    for s in 'LR':
        sway = 5 * math.sin(2 * math.pi * frame / n)
        rot.update({f'thigh_{s}': (sway, 0, 0), f'shin_{s}': (-sway, 0, 0), f'foot_{s}': (20, 0, 0)})
    return rot


def walk(frame, n=4):
    rot = _body(frame, n)
    for s in 'LR':
        rot.update(Wing.flap(s, *FLAP[frame % 4], fingers=FINGERS))
    return rot, {'wound': 0.0}


STRIKE = [30, 55, 70, 45]   # the legs swung forward under it, talons first, frame by frame


def attack(frame, n=4):
    rot, _ = walk(frame, n)
    for s, x in (('L', 1.0), ('R', -1.0)):
        rot.update({f'thigh_{s}': (-STRIKE[frame], 0, 12 * x), f'shin_{s}': (STRIKE[frame] * 0.4, 0, 0),
                    f'foot_{s}': (-10, 0, 0)})
    return rot, {'wound': 0.0}


def hurt(frame, n=1):
    rot = _body(0, 1)
    rot.update({'neck': (-15, 0, 15), 'head': (-30, 0, 10)})
    rot.update(Wing.flap('L', 55, 0, 0, -5, 0, fingers=FINGERS))
    rot.update(Wing.flap('R', -40, 15, -6, 25, 10, fingers=FINGERS))
    return rot, {'wound': 1.0}


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt}
# Daggerfall draws its harpy upright seen from before and behind, and level seen from any other side: its keyed
# pitch follows the view
UPRIGHT = -70.0


def pose_for(anim, frame, yaw, adj=None):
    adj = adj or {}
    rot, scales = ANIMS[anim](frame)
    c = rot.get('chest', (0, 0, 0))
    rot['chest'] = (c[0] + UPRIGHT * abs(math.cos(math.radians(yaw))) ** 8, c[1], c[2])
    for j, d in adj.get('rot', {}).items():
        rot[j] = tuple(a + b for a, b in zip(rot.get(j, (0, 0, 0)), d))
    p = Pose(SKELETON, rot, yaw=yaw + adj.get('turn', 0.0), scales=scales)
    p.root_loc.z += adj.get('lift', 0.0)
    return p


_WING_P = [p for s in 'LR' for p in [(f'shoulder_{s}', 0, 8), (f'shoulder_{s}', 1, 10), (f'shoulder_{s}', 2, 8),
                                     (f'elbow_{s}', 2, 10), (f'wrist_{s}', 1, 10), (f'wrist_{s}', 2, 10)]]
_LEG_P = [p for s in 'LR' for p in [(f'thigh_{s}', 0, 10), (f'thigh_{s}', 2, 8), (f'shin_{s}', 0, 10)]]
PARAMS = {a: [('chest', 0, 8), ('chest', 1, 6), ('chest', 2, 6), ('neck', 0, 8), ('head', 0, 8)] + _LEG_P + _WING_P
          for a in ANIMS}
