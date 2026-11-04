"""The giant bat (TEXTURE.258): wings near three metres across on a small furred body, a fanged face with red eyes and
tall ears. Each wing is an arm - humerus, forearm, a hand of four long fingers - with a membrane stretched from the
fingertips back to the body and the leg, its trailing edge scalloped between the tips. The membrane is skinned to the
bones at its corners, so it bends as the fingers spread and fold; the bones, body, head and ears are rigid or skinned
on their joints. It flies: nothing grounds it.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the bat faces -Y). A wing's beat is its
shoulder turned about the body's long axis (`beat`): up on + for either wing."""
import math

import bmesh
import bpy
import numpy as np
from mathutils import Vector

import materials
from beastkit import Piece, Pose, Skeleton, Skin, hang, rigid, tube
from body import blob, blob_mesh

FLIES = True   # its place is fitted across and up and down (beastfit.flies)
BODY_Z = 1.2
FINGERS = 4
# a wing at rest, spread level (the left; the right mirrors it): the arm's joints, and each finger's tip
SHOULDER, ELBOW, WRIST = (0.07, -0.06, BODY_Z + 0.03), (0.36, 0.02, BODY_Z + 0.05), (0.72, -0.08, BODY_Z + 0.05)
TIPS = [(1.36, -0.14, BODY_Z + 0.04), (1.3, 0.24, BODY_Z + 0.02), (1.0, 0.46, BODY_Z), (0.62, 0.46, BODY_Z)]
HIP, FOOT = (0.08, 0.16, BODY_Z - 0.02), (0.16, 0.34, BODY_Z - 0.04)
CAMBER = 0.09   # metres the membrane sags between its bones at most: seen head on, a wing is a band, not a line

JOINTS = {
    'root': (None, (0.0, 0.0, 0.0)),
    'body': ('root', (0.0, 0.0, BODY_Z)),
    'head': ('body', (0.0, -0.15, BODY_Z + 0.04)),
    'jaw': ('head', (0.0, -0.2, BODY_Z - 0.01)),
}
for s, x in (('L', 1.0), ('R', -1.0)):
    m = lambda p, x=x: (p[0] * x, p[1], p[2])   # noqa: E731
    JOINTS.update({f'shoulder_{s}': ('body', m(SHOULDER)), f'elbow_{s}': (f'shoulder_{s}', m(ELBOW)),
                   f'wrist_{s}': (f'elbow_{s}', m(WRIST)), f'leg_{s}': ('body', m(HIP))})
    for k in range(FINGERS):
        JOINTS[f'finger{k}_{s}'] = (f'wrist_{s}', m(WRIST))
SKELETON = Skeleton(JOINTS)


def rest(j):
    return SKELETON.rest(j)


def palette():
    mats = {
        'fur': materials.speckle('fur', (0.05, 0.025, 0.012), (0.14, 0.07, 0.03), scale=40.0, at=0.42, rough=0.85,
                                 metal=0.0),
        'wing': materials.speckle('wing', (0.13, 0.06, 0.03), (0.24, 0.11, 0.05), scale=12.0, at=0.45, rough=0.6,
                                  metal=0.0),
        'bone': materials.plain('bone', (0.2, 0.1, 0.05), rough=0.5, spec=0.4),
        'eye': materials.plain('eye', (0.4, 0.008, 0.0), rough=0.2, spec=0.7),
        'fang': materials.plain('fang', (0.6, 0.58, 0.52), rough=0.3, spec=0.6),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    b = mats['eye'].node_tree.nodes['Principled BSDF']
    b.inputs['Emission Color'].default_value = (0.5, 0.01, 0.0, 1)
    b.inputs['Emission Strength'].default_value = 0.6
    return mats


# colour classes in the reference (`ref_class`): 1 shadow, 2 the eyes' red, 3 the fangs' white, 4 the lit membrane
CLASS = {'eye': 2, 'fang': 3, 'wing': 4}
GRADE_RGB = ('wing', 'fur')


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(r > g + 20) & (g > b) & (r > 90)] = 4
    out[(r > 120) & (g < 60) & (b < 60)] = 2
    out[(np.minimum(np.minimum(r, g), b) > 150) & (np.maximum(np.maximum(r, g), b) - np.minimum(np.minimum(r, g), b) < 40)] = 3
    return out


def _membrane(s, M, n=6):
    """A wing's membrane: triangles between the body, the arm, each finger and the leg, each split `n` a side, every
    point weighted to the joints at its triangle's corners by its own shares. The edge between two fingertips (and from
    the last finger to the foot) bows in toward the body."""
    x = 1.0 if s == 'L' else -1.0
    m = lambda p: np.array((p[0] * x, p[1], p[2]))   # noqa: E731
    sh, el, wr = m(SHOULDER), m(ELBOW), m(WRIST)
    tips = [m(t) for t in TIPS]
    hip, foot = m(HIP), m(FOOT)
    j = {'sh': 'body', 'el': f'shoulder_{s}', 'wr': f'elbow_{s}', 'hip': 'body', 'foot': f'leg_{s}'}
    j.update({f't{k}': f'finger{k}_{s}' for k in range(FINGERS)})
    pts = {'sh': sh, 'el': el, 'wr': wr, 'hip': hip, 'foot': foot}
    pts.update({f't{k}': t for k, t in enumerate(tips)})
    tris = [('wr', 't0', 't1'), ('wr', 't1', 't2'), ('wr', 't2', 't3'), ('wr', 't3', 'el'), ('el', 't3', 'foot'),
            ('el', 'foot', 'hip'), ('el', 'hip', 'sh')]
    scallop = {('t0', 't1'), ('t1', 't2'), ('t2', 't3'), ('t3', 'foot')}   # the trailing edges, bowed inward
    joints = sorted(set(j.values()))
    verts, faces, weights = [], [], []
    for a, b, c in tris:
        idx = {}
        for i in range(n + 1):
            for k in range(n + 1 - i):
                u, v = i / n, k / n
                w = 1 - u - v
                p = w * pts[a] + u * pts[b] + v * pts[c]
                if i + k == n and (b, c) in scallop:   # on the edge b-c: bow it toward the wrist
                    p = p + (pts['wr'] - p) * 0.16 * math.sin(math.pi * v / max(u + v, 1e-9))
                p = p - np.array((0, 0, CAMBER * 27 * w * u * v))   # the membrane bellies down between its bones
                wt = np.zeros(len(joints))
                for share, corner in ((w, a), (u, b), (v, c)):
                    wt[joints.index(j[corner])] += share
                idx[(i, k)] = len(verts)
                verts.append(p)
                weights.append(wt)
        for i in range(n):
            for k in range(n - i):
                faces.append((idx[(i, k)], idx[(i + 1, k)], idx[(i, k + 1)]))
                if k < n - i - 1:
                    faces.append((idx[(i + 1, k)], idx[(i + 1, k + 1)], idx[(i, k + 1)]))
    me = bpy.data.meshes.new(f'wing_{s}')
    me.from_pydata([tuple(v) for v in verts], [], faces)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bm.to_mesh(me)
    bm.free()
    co = np.array([v.co[:] for v in me.vertices])
    # weights for the merged points: the nearest of the built points' (duplicates carry the same shares)
    W = np.array(weights)
    V = np.array(verts)
    near = np.argmin(((co[:, None, :] - V[None]) ** 2).sum(-1), axis=1)
    me.shade_smooth()
    sk = Skin(SKELETON, f'wing_{s}', me, M['wing'], joints, W[near])
    sk.pieces = [Piece('wing', None, None, [rest(f'wrist_{s}')[:]])]
    return sk


def build(M):
    """The bat's meshes: (skins, rigid parts as (object, joint))."""
    skins, parts = [], []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    body = Skin(SKELETON, 'body', tube('body', [(0, 0.3, BODY_Z - 0.03), (0, 0.05, BODY_Z), (0, -0.12, BODY_Z + 0.03)],
                                         [(0.0, 0.03, 0.03, 0.03), (0.3, 0.1, 0.09, 0.1), (0.7, 0.11, 0.1, 0.1),
                                          (1.0, 0.07, 0.07, 0.07)], n=24), M['fur'], ['body'], None)
    body.pieces = [Piece('body', None, None, [(0, 0.05, BODY_Z)])]
    skins.append(body)
    head = [blob((0, -0.2, BODY_Z + 0.06), (0.085, 0.08, 0.08)), blob((0, -0.28, BODY_Z + 0.03), (0.05, 0.05, 0.045))]
    put(rigid('head', blob_mesh('head', head, res=0.006), M['fur']), 'head')
    put(rigid('jaw', blob_mesh('jaw', [blob((0, -0.26, BODY_Z - 0.01), (0.04, 0.05, 0.02))], res=0.005), M['fur']),
        'jaw')
    for x in (1, -1):
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob((0.07 * x, -0.17, BODY_Z + 0.16), (0.04, 0.012, 0.08),
                                                           along=(0.4 * x, -0.2, 1.0))], res=0.005), M['wing']), 'head')
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.04 * x, -0.27, BODY_Z + 0.08), (0.018, 0.015, 0.015))],
                                         res=0.003), M['eye']), 'head')
        put(rigid(f'fang_{x}', tube(f'fang_{x}', [(0.018 * x, -0.31, BODY_Z + 0.01), (0.02 * x, -0.315, BODY_Z - 0.05)],
                                     [(0.0, 0.009, 0.009, 0.009), (1.0, 0.002, 0.002, 0.002)], n=8, up=(0, -1, 0)),
                  M['fang']), 'head')
    for s, x in (('L', 1.0), ('R', -1.0)):
        m = lambda p, x=x: (p[0] * x, p[1], p[2])   # noqa: E731
        put(rigid(f'humerus_{s}', tube(f'humerus_{s}', [m(SHOULDER), m(ELBOW)], [(0.0, 0.035, 0.035, 0.035),
                                                                                (1.0, 0.025, 0.025, 0.025)], n=10),
                  M['bone']), f'shoulder_{s}')
        put(rigid(f'forearm_{s}', tube(f'forearm_{s}', [m(ELBOW), m(WRIST)], [(0.0, 0.025, 0.025, 0.025),
                                                                            (1.0, 0.02, 0.02, 0.02)], n=10),
                  M['bone']), f'elbow_{s}')
        for k, t in enumerate(TIPS):
            put(rigid(f'finger{k}_{s}', tube(f'finger{k}_{s}', [m(WRIST), m(t)], [(0.0, 0.016, 0.016, 0.016),
                                                                                (1.0, 0.005, 0.005, 0.005)], n=8),
                      M['bone']), f'finger{k}_{s}')
        put(rigid(f'leg_{s}', tube(f'leg_{s}', [m(HIP), m(FOOT)], [(0.0, 0.03, 0.03, 0.03), (1.0, 0.012, 0.012, 0.012)],
                                   n=8), M['fur']), f'leg_{s}')
        skins.append(_membrane(s, M))
    return skins, parts


def _wing(s, beat, fold=0.0, spread=0.0):
    """Wing `s` beaten `beat` degrees up (+) or down about the body's long axis, its elbow and wrist folded `fold`
    degrees toward the body, its fingers fanned `spread` degrees more (+) or closed."""
    x = 1.0 if s == 'L' else -1.0
    rot = {f'shoulder_{s}': (0, -beat * x, 0), f'elbow_{s}': (0, 0, fold * 0.6 * x),
           f'wrist_{s}': (0, -fold * 0.3 * x, fold * 0.5 * x)}
    for k in range(FINGERS):
        rot[f'finger{k}_{s}'] = (0, 0, spread * (k - 1.5) * 0.5 * x)
    return rot


# the flap, as Daggerfall's front view shows it: wings raised in a V, level, hanging down, coming up
FLAP = [(35, 0, 0), (0, 0, 0), (-50, 25, -8), (-15, 10, -4)]   # beat, fold, spread


def walk(frame, n=4):
    beat, fold, spread = FLAP[frame % 4]
    rot = {'body': (0, 0, 0), 'head': (-6, 0, 0), 'jaw': (15, 0, 0)}
    for s in 'LR':
        rot.update(_wing(s, beat, fold, spread))
        rot[f'leg_{s}'] = (20, 0, 0)
    return rot


def attack(frame, n=4):
    rot = walk(frame)
    rot.update({'head': (8, 0, 0), 'jaw': (35, 0, 0), 'body': (10, 0, 0)})
    return rot


def hurt(frame, n=1):
    rot = {'body': (-10, 0, 6), 'head': (-20, 0, 8), 'jaw': (30, 0, 0)}
    for s in 'LR':
        rot.update(_wing(s, 10, 0, 4))
    return rot


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt}


def pose_for(anim, frame, yaw, adj=None):
    adj = adj or {}
    rot = ANIMS[anim](frame)
    for j, d in adj.get('rot', {}).items():
        rot[j] = tuple(a + b for a, b in zip(rot.get(j, (0, 0, 0)), d))
    p = Pose(SKELETON, rot, yaw=yaw + adj.get('turn', 0.0))
    p.root_loc.z += adj.get('lift', 0.0)
    return p


_WING_P = [p for s in 'LR' for p in [(f'shoulder_{s}', 0, 8), (f'shoulder_{s}', 1, 10), (f'shoulder_{s}', 2, 8),
                                     (f'elbow_{s}', 2, 10), (f'wrist_{s}', 1, 10), (f'wrist_{s}', 2, 10)]]
PARAMS = {a: [('body', 0, 6), ('body', 1, 6), ('body', 2, 6), ('head', 0, 8), ('jaw', 0, 8)] + _WING_P for a in ANIMS}
