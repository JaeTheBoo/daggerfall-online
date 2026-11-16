"""A were-creature's body from a made model (wereprep.py's asset, beasts/models/) in place of the shared body's
sculpted one: its skin skinned on the forge's were skeleton, its joints where the model's bones stand. Its lope and
swipe are baked from a made clip (wereclips.py); its hurt and its coat are the shared body's (were.py). Its own parts
are the shaggy mane Daggerfall's were-creatures wear from the crown down the back, red eyes and the wound's blood;
its claws are faces of its skin, picked by place.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y)."""
import json
import math
import os

import bpy
import numpy as np

import were
from beastkit import Piece, Skin, hang, rigid, roughen
from biped import Biped
from body import blob, blob_mesh

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'models')
CLIPS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'were-clips.json')
SPINE = ('pelvis', 'spine', 'chest', 'neck', 'head')
LIMB = {'leg': ('hip', 'knee', 'ankle', 'toe'), 'arm': ('shoulder', 'elbow', 'wrist', 'finger')}
CLAW = 0.82   # a hand's or a foot's faces past this share of the way from its wrist or ankle to its tip are claw
MANE = 16          # the mane's clumps, from the crown down the back
MANE_FOOT = 1.3    # the height its last clump hangs to, metres: the small of the back
MANE_SINK = 0.02   # each clump's middle this far inside the back, so it stands out of it by its own depth
# the hurt: an arm hangs at rest, so a turn about Y swings it out to the side (the left's way is -Y) and the elbow's
# the same way bends its forearm up
HURT = {'pelvis': (5, 0, 0), 'chest': (-10, 0, 0), 'neck': (-15, 0, 0), 'head': (-30, 0, 0), 'jaw': (30, 0, 0),
        'shoulder_L': (-10, -75, 0), 'elbow_L': (0, -100, 0), 'shoulder_R': (-10, 75, 0), 'elbow_R': (0, 100, 0),
        'hip_L': (0, -6, 0), 'hip_R': (0, 6, 0)}


def load(name):
    """A model's table (its joints, tips and source) and its mesh arrays."""
    return json.load(open(os.path.join(HERE, f'{name}.json'))), np.load(os.path.join(HERE, f'{name}.npz'))


def members(piece):
    """The joints whose weights make a piece of the skin, for the shape table (beastshape.py)."""
    if piece in ('trunk', 'head'):
        return list(SPINE[:4]) if piece == 'trunk' else ['head']
    kind, s = piece.split('_')
    return [f'{j}_{s}' for j in LIMB[kind][:3]]


def back_line(co):
    """The back's line down the spine: each height's backmost point within 3 cm of the middle, heights 2 cm apart."""
    mid = co[np.abs(co[:, 0]) < 0.03]
    zs = np.arange(1.0, 2.1, 0.02)
    ys = np.array([mid[np.abs(mid[:, 2] - z) < 0.015, 1].max() if (np.abs(mid[:, 2] - z) < 0.015).any() else np.nan
                   for z in zs])
    ok = ~np.isnan(ys)
    return zs, np.interp(zs, zs[ok], ys[ok])


class ModelWere(were.Were):
    """The shared were body on the made model `name`: `eyes` the left eye's place on its face, `jaw` the mouth's
    hinge (y, z), `crown` the height its mane starts at. `head` may stand a creature's own head in for the model's
    (the wereboar's): (cut, parts), where `cut(rest points)` marks the model's head vertices dropped and
    `parts(put, M)` hangs the creature's own."""

    def __init__(self, name, eyes, jaw, crown, head=None):
        self.table, self.mesh = load(name)
        J, tips = self.table['joints'], self.table['tips']
        spine = {j: tuple(J[j][1:]) for j in SPINE}
        spine['jaw'] = jaw
        limbs = {j: tuple(J[f'{j}_L']) for chain in LIMB.values() for j in chain[:3]}
        self.plan = Biped(spine=spine, limbs=limbs, foot=tuple(np.subtract(tips['toe_L'], J['ankle_L'])),
                          hand=tuple(np.subtract(tips['finger_L'], J['wrist_L'])), trunk=None, head=None, leg=None,
                          arm=None, nape=None)
        self.skel = self.plan.skel
        for j, at in J.items():   # each side where the model's own bone stands, not the left's mirror
            self.skel.joints[j] = (self.skel.joints[j][0], tuple(at))
        self.skel.joints['wound'] = ('head', (0.0, J['head'][1] - 0.16, J['head'][2] + 0.15))
        self.skel.order.append('wound')
        self.eyes, self.crown, self.head = eyes, crown, head
        self.clips = json.load(open(CLIPS))

    def _clip(self, anim, frame):
        frames = self.clips['anims'][anim]
        k = frames[frame % len(frames)]
        return {j: tuple(v) for j, v in k['rot'].items()}, k['lift']

    def walk(self, frame, n=4):
        """The lope, baked from the clip's run (wereclips.py)."""
        rot, lift = self._clip('walk', frame)
        return rot, None, lift, {'wound': 0.0}

    def attack(self, frame, n=3):
        """The swipe, baked from the clip's first blow, planted on both feet."""
        rot, _ = self._clip('attack', frame)
        return rot, [f'ankle_{s}' for s in 'LR'], 0.0, {'wound': 0.0}

    def hurt(self, frame, n=1):
        """Struck: stood on both feet, the upper arms flung out to the sides and the forearms up by the head, the
        claws high, the head thrown back with the jaws open."""
        rot = dict(HURT)
        return rot, [f'ankle_{s}' for s in 'LR'], 0.0, {'wound': 1.0}

    def _axes(self):
        """Each piece's axis: the spine's joints, the neck to the crown, a limb's joints to its tip."""
        J, tips = self.table['joints'], self.table['tips']
        axes = {'trunk': [J[j] for j in SPINE[:4]], 'head': [J['neck'], J['head'], tips['crown']]}
        for kind, chain in LIMB.items():
            for s in 'LR':
                axes[f'{kind}_{s}'] = [J[f'{j}_{s}'] for j in chain[:3]] + [tips[f'{chain[3]}_{s}']]
        return axes

    def _skin(self, M):
        """The model's skin, weighted over its joints, cut where a creature's own head stands in for its own."""
        names = self.table['weights']
        co = self.mesh['co'].astype(np.float64)
        faces = self.mesh['faces'].astype(np.int64)
        w = np.zeros((len(co), len(names)))   # summed: a vertex's unused slots name joint 0 with no weight
        np.add.at(w, (np.repeat(np.arange(len(co)), 4), self.mesh['idx'].astype(np.int64).ravel()),
                  self.mesh['w'].astype(np.float64).ravel())
        if self.head is not None:
            keep = ~self.head[0](co)
            faces = faces[keep[faces].all(axis=1)]
        used = np.unique(faces)
        remap = np.full(len(co), -1)
        remap[used] = np.arange(len(used))
        co, w, faces = co[used], w[used], remap[faces]
        self.back = back_line(co)
        me = bpy.data.meshes.new('body')
        me.from_pydata(co.tolist(), [], faces.tolist())
        me.polygons.foreach_set('material_index', self._pick(co, faces).tolist())
        me.update()
        me.shade_smooth()
        sk = Skin(self.skel, 'body', me, [M['fur'], M['claw']], names, w)
        axes = self._axes()
        head = self.table['joints']['head']
        sk.pieces = [Piece(p, None, None, axis, size=('head_s', head) if p == 'head' else None)
                     for p, axis in axes.items()]
        sk.alpha = np.stack([w[:, [names.index(n) for n in members(p)]].sum(axis=1) for p in axes], axis=1)
        return sk

    def _pick(self, co, faces):
        """Each face's slot: 0 its fur, 1 a claw at a hand's or a foot's tip."""
        J, tips = self.table['joints'], self.table['tips']
        c = co[faces].mean(axis=1)
        out = np.zeros(len(faces), dtype=np.int64)
        for root, tip in (('wrist', 'finger'), ('ankle', 'toe')):
            for s in 'LR':
                a, b = np.array(J[f'{root}_{s}']), np.array(tips[f'{tip}_{s}'])
                d = b - a
                along = (c - a) @ d / (d @ d)
                near = np.linalg.norm(c - (a + np.outer(np.clip(along, 0, 1), d)), axis=1) < 0.12
                out[(along > CLAW) & near] = 1
        return out

    def _mane(self, put, M):
        """The mane: shaggy clumps from the crown down the back to its small, broadest over the shoulders, each riding
        the joint under it; a ruff at the cheeks and the throat, seen from before."""
        J = self.table['joints']
        zs, ys = self.back
        clumps = {'head': [], 'neck': [], 'chest': [], 'spine': []}
        for k in range(MANE):
            t = k / (MANE - 1)
            z = self.crown - (self.crown - MANE_FOOT) * t
            y = float(np.interp(z, zs, ys)) - MANE_SINK
            wide = 0.07 + 0.15 * math.sin(math.pi * min(1.0, t * 1.6))
            joint = ('head' if z > J['neck'][2] + 0.1 else 'neck' if z > J['chest'][2] + 0.08
                     else 'chest' if z > J['spine'][2] + 0.1 else 'spine')
            clumps[joint].append(blob((0.0, y, z), (wide, 0.08, 0.07)))
        hy, hz = J['head'][1], J['head'][2]
        for x in (1, -1):
            clumps['head'] += [blob((0.15 * x, hy + 0.02, hz + 0.02), (0.06, 0.06, 0.08)),
                               blob((0.1 * x, hy + 0.03, hz - 0.07), (0.05, 0.05, 0.06))]
        for joint, blobs in clumps.items():
            if blobs:
                me = roughen(blob_mesh(f'mane_{joint}', blobs, res=0.012), 0.025, 18.0, (1.0, 0.5, 1.0))
                put(rigid(f'mane_{joint}', me, M['mane']), joint, 'trunk' if joint != 'head' else 'head')

    def build(self, M):
        skins, parts = [self._skin(M)], []

        def put(ob, joint, rides=None):
            hang(parts, self.skel, ob, joint, rides)
        if self.head is not None:
            self.head[1](put, M)
        self._mane(put, M)
        ex, ey, ez = self.eyes
        for x in (1, -1):   # red eyes on the face
            put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((ex * x, ey, ez), (0.016, 0.012, 0.012))], res=0.003),
                      M['eye']), 'head', 'head')
        w = np.array(self.skel.rest('wound')[:])   # the wound: a column of droplets flung up from the head
        drops = [blob(tuple(w + np.array((0.015 * np.sin(5 * k), 0.13 * t, 0.3 * t))), (0.02 - 0.008 * t,) * 3)
                 for k, t in enumerate(np.linspace(0, 1, 14))]
        put(rigid('blood', blob_mesh('blood', drops, res=0.005), M['blood']), 'wound', 'head')
        return skins, parts
