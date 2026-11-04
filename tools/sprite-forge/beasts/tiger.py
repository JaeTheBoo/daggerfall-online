"""The sabertooth tiger (TEXTURE.260): a lean striped cat three metres from nose to rump and a metre and a half at the
shoulder, with two long ivory sabers. One fused skin covers trunk, head and legs; the tail is skinned along its own
bones; the jaw, the sabers, the ears and the eyes are rigid. Its coat is orange banded across with black.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the tiger faces -Y): a limb hanging down
swings forward on -X; a trunk, neck or head pitches nose-down on +X; the tail rises on +X."""
import math

import numpy as np

import materials
from beastkit import Piece, hang, rigid, tube
from body import blob, blob_mesh
from quadruped import Quadruped
from shapes import loft

PLAN = Quadruped(
    spine={'pelvis': (1.05, 1.15), 'spine': (0.3, 1.18), 'chest': (-0.55, 1.12), 'neck': (-0.88, 1.2),
           'head': (-1.08, 1.3), 'jaw': (-1.12, 1.17)},
    legs={'shoulder': (0.2, -0.62, 1.02), 'elbow': (0.22, -0.5, 0.62), 'wrist': (0.2, -0.62, 0.12),
          'hip': (0.22, 1.0, 1.02), 'knee': (0.25, 0.68, 0.62), 'hock': (0.22, 1.02, 0.3)},
    tail=(6, (1.38, 1.18), (0.17, 0.1), (0.055, 0.03)), tail_from=(0, 1.3, 1.16),
    paw=(0.0, -0.14, -0.1), toe=(0.0, -0.2, -0.28),
    trunk=([(0, 1.34, 1.12), (0, 1.0, 1.17), (0, 0.3, 1.1), (0, -0.55, 1.06), (0, -0.86, 1.16)],
           [(0.0, 0.05, 0.05, 0.05), (0.06, 0.2, 0.17, 0.22), (0.16, 0.27, 0.21, 0.3), (0.45, 0.24, 0.18, 0.28),
            (0.72, 0.3, 0.22, 0.4), (0.9, 0.23, 0.2, 0.28), (1.0, 0.19, 0.18, 0.2)]),
    head=([(0, -0.84, 1.26), (0, -1.04, 1.33), (0, -1.24, 1.28), (0, -1.42, 1.2)],
          [(0.0, 0.2, 0.17, 0.18), (0.35, 0.25, 0.19, 0.19), (0.7, 0.16, 0.13, 0.14), (0.92, 0.1, 0.09, 0.09),
           (1.0, 0.04, 0.04, 0.04)]),
    fore=[(0.0, 0.15, 0.16, 0.16), (0.3, 0.12, 0.13, 0.13), (0.5, 0.09, 0.09, 0.09), (0.82, 0.07, 0.07, 0.07),
          (0.9, 0.08, 0.06, 0.06), (1.0, 0.06, 0.035, 0.035)],
    hind=[(0.0, 0.15, 0.17, 0.17), (0.25, 0.13, 0.14, 0.14), (0.4, 0.08, 0.08, 0.08), (0.65, 0.055, 0.055, 0.055),
          (0.72, 0.06, 0.045, 0.045), (0.92, 0.06, 0.035, 0.035), (1.0, 0.04, 0.02, 0.02)],
    nape=(-1.0, -0.92))
SKELETON = PLAN.skel


def rest(j):
    return SKELETON.rest(j)


def stripes(name, coat, stripe, bands=8.0, along='Y', width=(0.2, 0.3)):
    """A cat's coat: black bands across the body (square to the rest place's `along`), wavering and broken by noise,
    each band as wide as `width` (the wave's shares from black to coat)."""
    m, b = materials._principled(name, coat, rough=0.7, spec=0.3)
    nt, L = m.node_tree, m.node_tree.links
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type, at.attribute_name = 'GEOMETRY', 'rest'
    wave = nt.nodes.new('ShaderNodeTexWave')
    wave.wave_type, wave.bands_direction, wave.wave_profile = 'BANDS', along, 'SIN'
    wave.inputs['Scale'].default_value = bands / 6.0
    wave.inputs['Distortion'].default_value = 9.0
    wave.inputs['Detail'].default_value = 3.0
    L.new(at.outputs['Vector'], wave.inputs['Vector'])
    ramp_ = nt.nodes.new('ShaderNodeValToRGB')
    ramp_.color_ramp.elements[0].position, ramp_.color_ramp.elements[0].color = width[0], (*stripe, 1)
    ramp_.color_ramp.elements[1].position, ramp_.color_ramp.elements[1].color = width[1], (*coat, 1)
    L.new(wave.outputs['Fac'], ramp_.inputs['Fac'])
    L.new(ramp_.outputs['Color'], b.inputs['Base Color'])
    return m


def palette():
    plain = materials.plain
    mats = {
        'coat': stripes('coat', (0.42, 0.14, 0.02), (0.012, 0.008, 0.006)),
        # the face's stripes run across it, thin: bands along the body would ring it seen head on
        'face': stripes('face', (0.42, 0.14, 0.02), (0.012, 0.008, 0.006), bands=14.0, along='X', width=(0.1, 0.18)),
        'saber': plain('saber', (0.62, 0.58, 0.48), rough=0.3, spec=0.6),
        'eye': plain('eye', (0.35, 0.3, 0.02), rough=0.2, spec=0.7),
        'nose': plain('nose', (0.05, 0.02, 0.02), rough=0.4, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    return mats


# colour classes in the reference (`ref_class`): 1 the stripes and shadow, 2 the coat's orange, 3 the sabers' ivory
CLASS = {'coat': 2, 'face': 2, 'saber': 3}
GRADE_RGB = ('coat', 'face')


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(r > g + 25) & (g > b + 10) & (r > 90)] = 2
    out[(np.minimum(np.minimum(r, g), b) > 150) & (np.maximum(np.maximum(r, g), b) - np.minimum(np.minimum(r, g), b) < 50)] = 3
    return out


def build(M):
    """The tiger's meshes: (skins, rigid parts as (object, joint))."""
    # a cat's face: the ruffs of its cheeks, its brow over the eyes, the pad of its muzzle
    face = [blob((0.16 * x, -1.12, 1.2), (0.1, 0.11, 0.09)) for x in (1, -1)] + [
        blob((0, -1.19, 1.38), (0.12, 0.08, 0.05)), blob((0, -1.37, 1.18), (0.1, 0.08, 0.07))]
    cheeks = Piece('cheeks', blob_mesh('cheeks', face, res=0.008), PLAN.head_weights, [rest('head')[:]],
                   size=('head_s', rest('head')[:]))
    body, tail = PLAN.build([M['coat'], M['face']], extra=[cheeks],
                            pick=lambda c, a: 1 if a[1] + a[6] > 0.5 else 0)
    parts = []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    put(rigid('jaw', loft('jaw', (0, -1.0, 1.17), (0, -1.36, 1.12), [(0, 0.1, 0.05), (0.6, 0.08, 0.04), (1, 0.04, 0.02)],
                          M['face'], n=12)), 'jaw', 'head')
    for x in (1, -1):
        # the sabers: long, curved a little back, from the upper jaw to below the chin
        put(rigid(f'saber_{x}', tube(f'saber_{x}', [(0.07 * x, -1.33, 1.18), (0.075 * x, -1.36, 1.05),
                                                     (0.07 * x, -1.33, 0.92)],
                                     [(0.0, 0.028, 0.02, 0.02), (0.6, 0.02, 0.015, 0.015), (1.0, 0.004, 0.004, 0.004)],
                                     n=10, up=(0, -1, 0)), M['saber']), 'head', 'head')
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob((0.13 * x, -0.97, 1.46), (0.05, 0.02, 0.05),
                                                           along=(0.3 * x, -0.4, 1.0))], res=0.006), M['face']),
            'head', 'head')
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.1 * x, -1.2, 1.36), (0.025, 0.03, 0.018))], res=0.004),
                  M['eye']), 'head', 'head')
    put(rigid('nose', blob_mesh('nose', [blob((0, -1.43, 1.24), (0.04, 0.025, 0.03))], res=0.005), M['nose']),
        'head', 'head')
    return [body, tail], parts


def walk(frame, n=4):
    rot = PLAN.walk_legs(frame / n)
    rot.update({'neck': (6, 0, 0), 'head': (4, 0, 0), 'jaw': (10, 0, 0)})
    rot.update(PLAN.tail_pose(6, lift=-10, sway=6 * math.sin(2 * math.pi * frame / n)))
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
    rot.update(PLAN.tail_pose(4, lift=-5))
    return rot, None, lift


def hurt(frame, n=1):
    rot = {'pelvis': (-4, 0, 0), 'neck': (-16, 0, 6), 'head': (-10, 0, 8), 'jaw': (30, 0, 0)}
    rot.update(PLAN.walk_legs(0.15, 0.4))
    rot.update(PLAN.tail_pose(4, lift=8, sway=12))
    return rot, None, 0.0


def idle(frame, n=1):
    rot = {'neck': (4, 0, 0), 'head': (2, 0, 0), 'jaw': (12, 0, 0)}
    rot.update(PLAN.walk_legs(0.0, 0.2))
    rot.update(PLAN.tail_pose(8, lift=-12, sway=10))
    return rot, None, 0.0


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt, 'idle': idle}


def pose_for(anim, frame, yaw, adj=None):
    rot, planted, lift = ANIMS[anim](frame)
    return PLAN.pose(rot, planted, lift, yaw, adj)


PARAMS = {a: PLAN.params() for a in ANIMS}
