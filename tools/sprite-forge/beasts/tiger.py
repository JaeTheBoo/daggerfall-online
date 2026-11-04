"""The sabertooth tiger (TEXTURE.260): a lean striped cat three metres from nose to rump and a metre and a half at the
shoulder, with two long ivory sabers. One fused skin covers trunk, head and legs; the tail is skinned along its own
bones; the jaw, the sabers, the ears and the eyes are rigid. Its coat is orange banded across with black.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the tiger faces -Y): a limb hanging down
swings forward on -X; a trunk, neck or head pitches nose-down on +X; the tail rises on +X."""
import math

import numpy as np
from mathutils import Vector

import materials
from beastkit import Piece, Pose, Skeleton, Skin, chain_weights, fuse, hang, rigid, tube, weights_over
from body import blob, blob_mesh, ramp
from shapes import loft

TAIL = 6
TAIL_STEP = 0.17
JOINTS = {
    'root': (None, (0.0, 0.0, 0.0)),
    'pelvis': ('root', (0.0, 1.05, 1.15)),
    'spine': ('pelvis', (0.0, 0.3, 1.18)),
    'chest': ('spine', (0.0, -0.55, 1.12)),
    'neck': ('chest', (0.0, -0.88, 1.2)),
    'head': ('neck', (0.0, -1.08, 1.3)),
    'jaw': ('head', (0.0, -1.12, 1.17)),
}
for k in range(TAIL):
    JOINTS[f'tail_{k}'] = ('pelvis' if k == 0 else f'tail_{k - 1}', (0.0, 1.38 + TAIL_STEP * k, 1.18 - 0.1 * k))
for s, x in (('L', 1.0), ('R', -1.0)):
    JOINTS.update({
        f'shoulder_{s}': ('chest', (0.2 * x, -0.62, 1.02)),
        f'elbow_{s}': (f'shoulder_{s}', (0.22 * x, -0.5, 0.62)),
        f'wrist_{s}': (f'elbow_{s}', (0.2 * x, -0.62, 0.12)),
        f'hip_{s}': ('pelvis', (0.22 * x, 1.0, 1.02)),
        f'knee_{s}': (f'hip_{s}', (0.25 * x, 0.68, 0.62)),
        f'hock_{s}': (f'knee_{s}', (0.22 * x, 1.02, 0.3)),
    })
SKELETON = Skeleton(JOINTS)
PAW_TIP = (0.0, -0.14, -0.1)
TOE_TIP = (0.0, -0.2, -0.28)
BODY_JOINTS = ['pelvis', 'spine', 'chest', 'neck', 'head'] + [
    f'{j}_{s}' for s in 'LR' for j in ('shoulder', 'elbow', 'wrist', 'hip', 'knee', 'hock')]
TAIL_JOINTS = ['pelvis'] + [f'tail_{k}' for k in range(TAIL)]

TRUNK_PATH = [(0, 1.34, 1.12), (0, 1.0, 1.17), (0, 0.3, 1.1), (0, -0.55, 1.06), (0, -0.86, 1.16)]
TRUNK = [(0.0, 0.05, 0.05, 0.05), (0.06, 0.2, 0.17, 0.22), (0.16, 0.27, 0.21, 0.3), (0.45, 0.24, 0.18, 0.28),
         (0.72, 0.3, 0.22, 0.4), (0.9, 0.23, 0.2, 0.28), (1.0, 0.19, 0.18, 0.2)]
HEAD_PATH = [(0, -0.84, 1.26), (0, -1.04, 1.33), (0, -1.24, 1.28), (0, -1.42, 1.2)]
HEAD = [(0.0, 0.2, 0.17, 0.18), (0.35, 0.25, 0.19, 0.19), (0.7, 0.16, 0.13, 0.14), (0.92, 0.1, 0.09, 0.09),
        (1.0, 0.04, 0.04, 0.04)]
FORE = [(0.0, 0.15, 0.16, 0.16), (0.3, 0.12, 0.13, 0.13), (0.5, 0.09, 0.09, 0.09), (0.82, 0.07, 0.07, 0.07),
        (0.9, 0.08, 0.06, 0.06), (1.0, 0.06, 0.035, 0.035)]
HIND = [(0.0, 0.15, 0.17, 0.17), (0.25, 0.13, 0.14, 0.14), (0.4, 0.08, 0.08, 0.08), (0.65, 0.055, 0.055, 0.055),
        (0.72, 0.06, 0.045, 0.045), (0.92, 0.06, 0.035, 0.035), (1.0, 0.04, 0.02, 0.02)]
TAIL_R = (0.055, 0.03)


def rest(j):
    return SKELETON.rest(j)


def stripes(name, coat, stripe, bands=12.0):
    """A cat's coat: black bands across the body (the rest place's Y), wavering and broken by noise."""
    m, b = materials._principled(name, coat, rough=0.7, spec=0.3)
    nt, L = m.node_tree, m.node_tree.links
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type, at.attribute_name = 'GEOMETRY', 'rest'
    wave = nt.nodes.new('ShaderNodeTexWave')
    wave.wave_type, wave.bands_direction, wave.wave_profile = 'BANDS', 'Y', 'SIN'
    wave.inputs['Scale'].default_value = bands / 6.0
    wave.inputs['Distortion'].default_value = 6.0
    wave.inputs['Detail'].default_value = 2.0
    L.new(at.outputs['Vector'], wave.inputs['Vector'])
    ramp_ = nt.nodes.new('ShaderNodeValToRGB')
    ramp_.color_ramp.elements[0].position, ramp_.color_ramp.elements[0].color = 0.2, (*stripe, 1)
    ramp_.color_ramp.elements[1].position, ramp_.color_ramp.elements[1].color = 0.3, (*coat, 1)
    L.new(wave.outputs['Fac'], ramp_.inputs['Fac'])
    L.new(ramp_.outputs['Color'], b.inputs['Base Color'])
    return m


def palette():
    plain = materials.plain
    mats = {
        'coat': stripes('coat', (0.42, 0.14, 0.02), (0.012, 0.008, 0.006)),
        'saber': plain('saber', (0.62, 0.58, 0.48), rough=0.3, spec=0.6),
        'eye': plain('eye', (0.35, 0.3, 0.02), rough=0.2, spec=0.7),
        'nose': plain('nose', (0.05, 0.02, 0.02), rough=0.4, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    return mats


# colour classes in the reference (`ref_class`): 1 the stripes and shadow, 2 the coat's orange, 3 the sabers' ivory
CLASS = {'coat': 2, 'saber': 3}
GRADE_RGB = ('coat',)


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(r > g + 25) & (g > b + 10) & (r > 90)] = 2
    out[(np.minimum(np.minimum(r, g), b) > 150) & (np.maximum(np.maximum(r, g), b) - np.minimum(np.minimum(r, g), b) < 50)] = 3
    return out


def _leg(s, x, kind):
    if kind == 'fore':
        top, mid, low = rest(f'shoulder_{s}'), rest(f'elbow_{s}'), rest(f'wrist_{s}')
        tip = low + Vector((PAW_TIP[0] * x, PAW_TIP[1], PAW_TIP[2]))
        return [top + Vector((-0.04 * x, 0, 0.1)), top, mid, low, tip]
    top, mid, low = rest(f'hip_{s}'), rest(f'knee_{s}'), rest(f'hock_{s}')
    tip = low + Vector((TOE_TIP[0] * x, TOE_TIP[1], TOE_TIP[2]))
    return [top + Vector((-0.05 * x, 0, 0.1)), top, mid, low, tip]


def _head_weights(p):
    neck = ramp(p[:, 1], -1.0, -0.92)
    return weights_over(BODY_JOINTS, ['neck', 'head'], np.stack([neck, 1 - neck], axis=1))


def build(M):
    """The tiger's meshes: (skins, rigid parts as (object, joint))."""
    j = BODY_JOINTS
    bones = [rest(n)[:] for n in ('pelvis', 'spine', 'chest', 'neck', 'head')]
    pieces = [Piece('trunk', tube('trunk', TRUNK_PATH, TRUNK, n=44),
                    lambda p: weights_over(j, ['pelvis', 'spine', 'chest', 'neck'], chain_weights(p, bones, 0.15)),
                    TRUNK_PATH, rows=[r[0] for r in TRUNK]),
              Piece('head', tube('head', HEAD_PATH, HEAD, n=36), _head_weights, HEAD_PATH,
                    size=('head_s', rest('head')[:]))]
    for s, x in (('L', 1.0), ('R', -1.0)):
        for kind, table, names in (('fore', FORE, ('shoulder', 'elbow', 'wrist')), ('hind', HIND, ('hip', 'knee', 'hock'))):
            pts = [p[:] for p in _leg(s, x, kind)]
            bj = [f'{n}_{s}' for n in names]
            parent = 'chest' if kind == 'fore' else 'pelvis'
            pieces.append(Piece(f'{kind}_{s}', tube(f'{kind}_{s}', pts, table, n=24, up=(0, -1, 0)),
                                lambda p, pts=pts, bj=bj, parent=parent: weights_over(
                                    j, [parent] + bj, chain_weights(p, pts, 0.05)), pts))
    body = fuse(SKELETON, 'body', pieces, j, [M['coat']])
    tail_pts = [(0, 1.3, 1.16)] + [rest(f'tail_{k}')[:] for k in range(TAIL)] + [
        (0, 1.38 + TAIL_STEP * TAIL, 1.18 - 0.1 * TAIL)]
    r0, r1 = TAIL_R
    rows = [(t, r0 + (r1 - r0) * t, r0 + (r1 - r0) * t, r0 + (r1 - r0) * t) for t in np.linspace(0, 1, 6)]
    tail_me = tube('tail', tail_pts, rows, n=14)
    bones_t = [rest('pelvis')[:]] + [rest(f'tail_{k}')[:] for k in range(TAIL)] + [tail_pts[-1]]
    tail = Skin(SKELETON, 'tail', tail_me, M['coat'], TAIL_JOINTS,
                chain_weights(np.array([v.co[:] for v in tail_me.vertices]), bones_t, 0.08))
    tail.pieces = [Piece('tail', None, None, bones_t)]
    parts = []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    put(rigid('jaw', loft('jaw', (0, -1.0, 1.17), (0, -1.36, 1.12), [(0, 0.1, 0.05), (0.6, 0.08, 0.04), (1, 0.04, 0.02)],
                          M['coat'], n=12)), 'jaw', 'head')
    for x in (1, -1):
        # the sabers: long, curved a little back, from the upper jaw to below the chin
        put(rigid(f'saber_{x}', tube(f'saber_{x}', [(0.07 * x, -1.33, 1.18), (0.075 * x, -1.36, 1.05),
                                                     (0.07 * x, -1.33, 0.92)],
                                     [(0.0, 0.028, 0.02, 0.02), (0.6, 0.02, 0.015, 0.015), (1.0, 0.004, 0.004, 0.004)],
                                     n=10, up=(0, -1, 0)), M['saber']), 'head', 'head')
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob((0.13 * x, -0.97, 1.46), (0.05, 0.02, 0.05),
                                                           along=(0.3 * x, -0.4, 1.0))], res=0.006), M['coat']),
            'head', 'head')
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.1 * x, -1.2, 1.36), (0.025, 0.03, 0.018))], res=0.004),
                  M['eye']), 'head', 'head')
    put(rigid('nose', blob_mesh('nose', [blob((0, -1.43, 1.24), (0.04, 0.025, 0.03))], res=0.005), M['nose']),
        'head', 'head')
    return [body, tail], parts


SOLES = {f'wrist_{s}': [Vector((0, PAW_TIP[1], PAW_TIP[2] - 0.02))] for s in 'LR'}
SOLES.update({f'hock_{s}': [Vector((0, 0, -0.27)), Vector((0, TOE_TIP[1], TOE_TIP[2] - 0.02))] for s in 'LR'})


def grounded(p, joints=None):
    W = p.world()
    p.root_loc.z -= min((W[j] @ q).z for j, qs in SOLES.items() if joints is None or j in joints for q in qs)
    return p


def _tail(droop, lift=0.0, sway=0.0):
    out = {'tail_0': (lift, 0, sway)}
    for k in range(1, TAIL):
        out[f'tail_{k}'] = (-droop, 0, sway * 0.5)
    return out


def _legs(phase, stride=1.0):
    """The walk: each foot forward through half the cycle, back on the ground through the other, the near hind leg a
    quarter behind its fore leg."""
    rot = {}
    for s, off in (('L', 0.0), ('R', 0.5)):
        for kind, extra in (('fore', 0.0), ('hind', 0.25)):
            ph = 2 * math.pi * (phase + off + extra)
            swing, lift = math.cos(ph) * stride, max(0.0, math.sin(ph)) * stride
            if kind == 'fore':
                rot[f'shoulder_{s}'] = (-22 * swing, 0, 0)
                rot[f'elbow_{s}'] = (30 * lift, 0, 0)
                rot[f'wrist_{s}'] = (-25 * lift, 0, 0)
            else:
                rot[f'hip_{s}'] = (-20 * swing, 0, 0)
                rot[f'knee_{s}'] = (-15 * lift, 0, 0)
                rot[f'hock_{s}'] = (25 * lift - 8 * swing, 0, 0)
    return rot


def walk(frame, n=4):
    rot = _legs(frame / n)
    rot.update({'neck': (6, 0, 0), 'head': (4, 0, 0), 'jaw': (10, 0, 0)})
    rot.update(_tail(6, lift=-10, sway=6 * math.sin(2 * math.pi * frame / n)))
    return rot, None, 0.0


# the pounce: crouched low, springing off the hind legs, stretched out in the air, landing on the forepaws, and up
ATTACK = [  # (pelvis pitch, fore swing, hind swing, crouch, jaw, lift)
    (6, 10, -10, 0.25, 20, 0.0), (-8, -30, 25, 0.15, 30, 0.0), (-4, -70, 55, 0.0, 40, 0.45),
    (2, -75, 60, 0.0, 40, 0.5), (8, -35, 30, 0.1, 30, 0.1), (2, -5, 5, 0.05, 15, 0.0)]


def attack(frame, n=6):
    pitch, fore, hind, crouch, jaw, lift = ATTACK[frame]
    rot = {'pelvis': (pitch, 0, 0), 'neck': (-6, 0, 0), 'jaw': (jaw, 0, 0)}
    for s in 'LR':
        rot[f'shoulder_{s}'] = (fore, 0, 0)
        rot[f'elbow_{s}'] = (60 * crouch, 0, 0)
        rot[f'hip_{s}'] = (hind - 60 * crouch, 0, 0)
        rot[f'knee_{s}'] = (-90 * crouch, 0, 0)
        rot[f'hock_{s}'] = (90 * crouch + hind * 0.3, 0, 0)
    rot.update(_tail(4, lift=-5))
    return rot, None, lift


def hurt(frame, n=1):
    rot = {'pelvis': (-4, 0, 0), 'neck': (-16, 0, 6), 'head': (-10, 0, 8), 'jaw': (30, 0, 0)}
    rot.update(_legs(0.15, 0.4))
    rot.update(_tail(4, lift=8, sway=12))
    return rot, None, 0.0


def idle(frame, n=1):
    rot = {'neck': (4, 0, 0), 'head': (2, 0, 0), 'jaw': (12, 0, 0)}
    rot.update(_legs(0.0, 0.2))
    rot.update(_tail(8, lift=-12, sway=10))
    return rot, None, 0.0


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt, 'idle': idle}


def pose_for(anim, frame, yaw, adj=None):
    adj = adj or {}
    rot, planted, lift = ANIMS[anim](frame)
    for j, d in adj.get('rot', {}).items():
        rot[j] = tuple(a + b for a, b in zip(rot.get(j, (0, 0, 0)), d))
    p = Pose(SKELETON, rot, yaw=yaw + adj.get('turn', 0.0))
    grounded(p, planted)
    p.root_loc.z += lift + adj.get('lift', 0.0)
    return p


_TRUNK_P = [('pelvis', 0, 5), ('pelvis', 1, 4), ('pelvis', 2, 5), ('spine', 0, 5), ('spine', 2, 5), ('chest', 0, 5),
            ('chest', 2, 5), ('neck', 0, 7), ('neck', 2, 7), ('head', 0, 7), ('head', 1, 6), ('head', 2, 7), ('jaw', 0, 8)]
_LEG_P = [p for s in 'LR' for p in [(f'shoulder_{s}', 0, 8), (f'shoulder_{s}', 1, 5), (f'elbow_{s}', 0, 10),
                                    (f'wrist_{s}', 0, 10), (f'hip_{s}', 0, 8), (f'hip_{s}', 1, 5), (f'knee_{s}', 0, 10),
                                    (f'hock_{s}', 0, 10)]]
_TAIL_P = [(f'tail_{k}', a, 10) for k in (0, 2, 4) for a in (0, 2)]
PARAMS = {a: _TRUNK_P + _LEG_P + _TAIL_P for a in ANIMS}
