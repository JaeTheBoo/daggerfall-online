"""A were-creature's body from a made model (wereprep.py's asset, beasts/models/) in place of the shared body's
sculpted one: its skin skinned on the forge's were skeleton, its joints where the model's bones stand. Its lope and
swipe are the shared body's keys (were.py), which stand in for Daggerfall's own frames and are fitted to them; the
moves Daggerfall has none of (its breath, its war cry, its gallop on all fours) are baked from made clips (wereclips.py,
weresprint.py). Its own parts are the mane of long locks Daggerfall's were-creatures wear from the crown down the back,
red eyes and the wound's blood; its claws are faces of its skin, picked by place.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y)."""
import json
import math
import os

import bpy
import numpy as np
from mathutils import Vector

import were
from beastkit import Piece, Skin, hang, rigid, tube
from biped import Biped
from body import blob, blob_mesh

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'models')
CLIPS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'were-clips.json')
SPINE = ('pelvis', 'spine', 'chest', 'neck', 'head')
LIMB = {'leg': ('hip', 'knee', 'ankle', 'toe'), 'arm': ('shoulder', 'elbow', 'wrist', 'finger')}
CLAW = 0.82   # a hand's or a foot's faces past this share of the way from its wrist or ankle to its tip are claw
MANE = 44          # the mane's locks, their roots from the crown to the shoulders
MANE_LEN = 0.42    # a lock's length, metres, at the crown (shorter toward the shoulders)
MANE_LIFT = 0.035  # how far a lock lies off the back at its root
MANE_SEED = 264
# the shared body's lope and swipe (were.py), keyed to Daggerfall's own frames, hunch the model as they hunch the forge's
# sculpted body, gentler: the model already carries its head low and forward
HUNCH = {'pelvis': (12, 0, 0), 'spine': (5, 0, 0), 'chest': (5, 0, 0), 'neck': (-10, 0, 0), 'head': (-6, 0, 0),
         'jaw': (12, 0, 0)}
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
    `parts(put, M)` hangs the creature's own. `parts(put, M)` hangs any part of the creature's own beside them (the
    werewolf's fangs)."""

    def __init__(self, name, eyes, jaw, crown, head=None, parts=None):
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
        self.eyes, self.crown, self.head, self.extra = eyes, crown, head, parts
        self.clips = json.load(open(CLIPS))

    def _clip(self, anim, frame):
        frames = self.clips['anims'][anim]
        k = frames[frame % len(frames)]
        return {j: tuple(v) for j, v in k['rot'].items()}, k['lift']

    def _hunch(self, rot):
        rot.update(HUNCH)
        return rot

    def sprint(self, frame, n=6):
        """The sprint on all fours, baked from the wolf's run (weresprint.py): stood on whichever of its four paws
        is lowest (`pose_for`), then lifted as the wolf leaves the ground."""
        rot, lift = self._clip('sprint', frame)
        return rot, None, lift, {'wound': 0.0}

    def idle(self, frame, n=4):
        """Its idle, a breath on both feet, baked from the clip's own (the forge's own move `breathe`)."""
        rot, _ = self._clip('idle', frame)
        return rot, [f'ankle_{s}' for s in 'LR'], 0.0, {'wound': 0.0}

    def warcry(self, frame, n=4):
        """Its war cry, the clip's roar rising to the jaws' widest, on both feet."""
        rot, _ = self._clip('warcry', frame)
        return rot, [f'ankle_{s}' for s in 'LR'], 0.0, {'wound': 0.0}

    def anims(self):
        return {'walk': self.walk, 'attack': self.attack, 'hurt': self.hurt, 'sprint': self.sprint, 'idle': self.idle,
                'warcry': self.warcry}

    def pose_for(self, anim, frame, yaw, adj=None):
        p = super().pose_for(anim, frame, yaw, adj)
        if anim != 'sprint':
            return p
        W = p.world()   # its hands bear it as its feet do: stood on the lowest of the four, then lifted
        hand = Vector(self.plan.hand)
        low = min([(W[f'ankle_{s}'] @ q).z for s in 'LR' for q in self.plan.soles[f'ankle_{s}']]
                  + [(W[f'wrist_{s}'] @ Vector((hand.x * (1 if s == 'L' else -1), hand.y, hand.z))).z for s in 'LR'])
        p.root_loc.z += self._clip('sprint', frame)[1] - low
        return p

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
        """The mane Daggerfall's were-creatures wear: long locks from the crown, the nape and the shoulders, each laid
        back over the back and down it, a little apart from it, waving as it goes and thinning to its end; broadest
        over the shoulders. A lock rides the joint its root is on. A ruff of short locks frames the cheeks."""
        J = self.table['joints']
        zs, ys = self.back
        rng = np.random.default_rng(MANE_SEED)
        locks = {'head': [], 'neck': [], 'chest': []}
        for k in range(MANE):
            t = (k + rng.uniform(0.0, 1.0)) / MANE   # down from the crown: the roots' share of the way to the shoulders
            z0 = self.crown - (self.crown - J['chest'][2] - 0.08) * t
            wide = 0.03 + 0.15 * math.sin(math.pi * min(1.0, t * 1.4))
            x0 = rng.uniform(-1.0, 1.0) * wide
            length = MANE_LEN * (0.75 + 0.5 * rng.uniform()) * (1.0 - 0.3 * t)
            path = []
            for j in range(7):
                u = j / 6
                z = z0 - length * (0.25 + 0.75 * u) * u
                lift = MANE_LIFT * (1.0 - 0.6 * u)
                y = float(np.interp(z, zs, ys)) + lift + 0.04 * u * (1.0 - t)
                x = x0 * (1.0 + 0.6 * u) + 0.012 * math.sin(7.0 * u + k)
                path.append((x, y, z))
            joint = 'head' if z0 > J['neck'][2] + 0.1 else 'neck' if z0 > J['chest'][2] + 0.08 else 'chest'
            locks[joint].append((path, 0.02 + 0.012 * rng.uniform()))
        hy, hz = J['head'][1], J['head'][2]
        for x in (1, -1):   # the ruff: short locks swept back from the cheeks
            for k in range(4):
                a = (0.13 * x, hy - 0.02 + 0.03 * k, hz - 0.06 + 0.04 * k)
                locks['head'].append(([a, (a[0] + 0.04 * x, a[1] + 0.06, a[2] - 0.03),
                                       (a[0] + 0.05 * x, a[1] + 0.12, a[2] - 0.08)], 0.02))
        for joint, ls in locks.items():
            for i, (path, r0) in enumerate(ls):
                me = tube(f'lock_{joint}{i}', path, [(0.0, r0, r0 * 0.7, r0 * 0.7), (1.0, 0.004, 0.003, 0.003)],
                          n=6, up=(0, -1, 0), step=0.012)
                put(rigid(f'lock_{joint}{i}', me, M['mane']), joint, 'trunk' if joint != 'head' else 'head')

    def build(self, M):
        skins, parts = [self._skin(M)], []

        def put(ob, joint, rides=None):
            hang(parts, self.skel, ob, joint, rides)
        if self.head is not None:
            self.head[1](put, M)
        if self.extra is not None:
            self.extra(put, M)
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
