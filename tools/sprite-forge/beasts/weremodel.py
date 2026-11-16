"""A were-creature's body from a made model (wereprep.py's asset, beasts/models/) in place of the shared body's
sculpted one: its skin skinned on the forge's were skeleton, its joints where the model's bones stand. Its lope and
swipe are the shared body's keys (were.py), which stand in for Daggerfall's own frames and are fitted to them; the
moves Daggerfall has none of (its breath, its war cry, its gallop on all fours) are baked from made clips (wereclips.py,
weresprint.py). Its own parts are the mane Daggerfall's were-creatures wear (a crest of locks on a bed of the skin),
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
MANE_HEAD = 44     # the mane's locks on the back of the skull
MANE_BACK = 220    # its locks from the nape down the back
MANE_FOOT = 1.3    # the height its lowest locks root at: the middle of the back
MANE_LEN = 0.32    # a lock's length, metres, at the crown (shorter down the back)
MANE_SEED = 264
BLOOD_DROPS, BLOOD_SEED = 22, 7   # the wound's spray: its droplets, apart, each its own dot
BED_WIDE = 0.7     # the mane's bed reaches this share of the way to its locks' edge, so the locks hang over its border
NECK_CUT = 0.04    # a creature's own head stands in for the model's from this far above its neck's joint
JAW_CUT = 0.08     # and its jaw from this far below it
TAIL_BACK, TAIL_TOP = 0.2, 0.88   # the tail: behind the legs past this, below this (wereprep.py's own)
TAIL_RUN = -40.0   # degrees the gallop turns the tail at its root, laying it back along the level trunk
# the shared body's lope and swipe (were.py), keyed to Daggerfall's own frames, hunch the model as they hunch the forge's
# sculpted body, gentler: the model already carries its head low and forward
ARM_OUT = 25.0   # degrees the lope holds each arm out from the body (a turn about Y: the left's way is -Y)
HUNCH = {'pelvis': (12, 0, 0), 'spine': (5, 0, 0), 'chest': (5, 0, 0), 'neck': (-10, 0, 0), 'head': (-6, 0, 0),
         'jaw': (12, 0, 0)}
# the hurt: an arm hangs at rest, so a turn about Y swings it out to the side (the left's way is -Y) and the elbow's
# the same way bends its forearm up; the head stays up, facing ahead, as Daggerfall's does, the jaws wide
HURT = {'pelvis': (5, 0, 0), 'chest': (-10, 0, 0), 'neck': (-3, 0, 0), 'head': (-2, 0, 0), 'jaw': (30, 0, 0),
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


def tail_of(co):
    """The tail's vertices (rest, metres): behind the legs, below the buttocks, near the middle (wereprep.py's)."""
    return (co[:, 1] > TAIL_BACK) & (co[:, 2] < TAIL_TOP) & (np.abs(co[:, 0]) < 0.12)


def head_cut(co, J, w, names):
    """The model's own head, for a creature whose own stands in for it: what stands above the neck's joint, ahead of
    the nape; and its lower jaw and throat, which hang below that well ahead of the neck (the skin there that the
    head and neck carry, not the chest's)."""
    neck = np.array(J['neck'])
    mid = np.abs(co[:, 0]) < 0.22
    above = (co[:, 2] > neck[2] + NECK_CUT) & (co[:, 1] < neck[1] + 0.12)
    carried = w[:, [names.index('head'), names.index('neck')]].sum(axis=1) > 0.5
    jaw = (co[:, 2] > neck[2] - JAW_CUT) & (co[:, 1] < neck[1] - 0.12) & carried
    return mid & (above | jaw)


class ModelWere(were.Were):
    """The shared were body on the made model `name`: `eyes` the left eye's place on its face, `jaw` the mouth's
    hinge (y, z), `crown` the height its mane starts at. `head` may stand a creature's own head in for the model's
    (both creatures'): (cut, parts), where `cut(rest points, joints)` marks the model's head vertices dropped and
    `parts(put, M)` hangs the creature's own. `parts(put, M)` hangs any part of the creature's own beside them."""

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
        co = self.mesh['co'].astype(np.float64)
        root = co[tail_of(co) & (co[:, 2] > TAIL_TOP - 0.06)]
        self.skel.joints['tail'] = ('pelvis', tuple(root.mean(axis=0)) if len(root) else tuple(J['pelvis']))
        self.skel.order.append('tail')
        self.eyes, self.crown, self.head, self.extra = eyes, crown, head, parts
        self.clips = json.load(open(CLIPS))

    def _clip(self, anim, frame):
        frames = self.clips['anims'][anim]
        k = frames[frame % len(frames)]
        return {j: tuple(v) for j, v in k['rot'].items()}, k['lift']

    def _hunch(self, rot):
        rot.update(HUNCH)
        return rot

    def walk(self, frame, n=4):
        """The shared lope (were.py), its arms held out from the body (`ARM_OUT`), as Daggerfall's hang in an A."""
        rot, plant, lift, extra = super().walk(frame, n)
        for s, out in (('L', -ARM_OUT), ('R', ARM_OUT)):
            x, y, z = rot[f'shoulder_{s}']
            rot[f'shoulder_{s}'] = (x, y + out, z)
        return rot, plant, lift, extra

    def sprint(self, frame, n=6):
        """The sprint on all fours, baked from the wolf's run (weresprint.py): stood on whichever of its four paws
        is lowest (`pose_for`), then lifted as the wolf leaves the ground."""
        rot, lift = self._clip('sprint', frame)
        rot['tail'] = (TAIL_RUN, 0.0, 0.0)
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
        if anim == 'hurt':   # the blood sprays up, however far the trunk and head are thrown: its joint turned back
            pitch = sum(p.rot.get(j, (0.0, 0.0, 0.0))[0] for j in SPINE)
            x, y, z = p.rot.get('wound', (0.0, 0.0, 0.0))
            p.rot['wound'] = (x - pitch, y, z)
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
        claws high, the head up with the jaws open."""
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
        names = list(self.table['weights']) + ['tail']
        co = self.mesh['co'].astype(np.float64)
        faces = self.mesh['faces'].astype(np.int64)
        w = np.zeros((len(co), len(names)))   # summed: a vertex's unused slots name joint 0 with no weight
        np.add.at(w, (np.repeat(np.arange(len(co)), 4), self.mesh['idx'].astype(np.int64).ravel()),
                  self.mesh['w'].astype(np.float64).ravel())
        tail = tail_of(co)   # the tail rides a joint of its own at its root, still at rest but in the gallop
        w[tail] = 0.0
        w[tail, names.index('tail')] = 1.0
        if self.head is not None:
            keep = ~self.head[0](co, self.table['joints'], w, names)
            faces = faces[keep[faces].all(axis=1)]
        used = np.unique(faces)
        remap = np.full(len(co), -1)
        remap[used] = np.arange(len(used))
        co, w, faces = co[used], w[used], remap[faces]
        self.skin_co = co
        me = bpy.data.meshes.new('body')
        me.from_pydata(co.tolist(), [], faces.tolist())
        me.polygons.foreach_set('material_index', self._pick(co, faces, w, names).tolist())
        me.update()
        me.shade_smooth()
        sk = Skin(self.skel, 'body', me, [M['fur'], M['claw'], M['mane']], names, w)
        axes = self._axes()
        head = self.table['joints']['head']
        sk.pieces = [Piece(p, None, None, axis, size=('head_s', head) if p == 'head' else None)
                     for p, axis in axes.items()]
        sk.alpha = np.stack([w[:, [names.index(n) for n in members(p)]].sum(axis=1) for p in axes], axis=1)
        return sk

    def _pick(self, co, faces, w, names):
        """Each face's slot: 0 its fur, 1 a claw at a hand's or a foot's tip, 2 the mane's bed: the skin under the
        mane, so the back shows hair, not bare hide, between its locks."""
        J, tips = self.table['joints'], self.table['tips']
        c = co[faces].mean(axis=1)
        out = np.zeros(len(faces), dtype=np.int64)
        n = np.cross(co[faces[:, 1]] - co[faces[:, 0]], co[faces[:, 2]] - co[faces[:, 0]])
        n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
        if (n[:, :2] * (c[:, :2] - np.array((0.0, J['spine'][1])))).sum(axis=1).mean() < 0:
            n = -n   # each face's normal turned outward
        arm = w[:, [names.index(f'{j}_{s}') for j in ('shoulder', 'elbow', 'wrist') for s in 'LR']].sum(axis=1)
        z = c[:, 2]
        top = J['chest'][2] + 0.1
        bed = ((z > MANE_FOOT - 0.03) & (z < J['neck'][2] + NECK_CUT) & (arm[faces].mean(axis=1) < 0.5)
               & (np.abs(c[:, 0]) < BED_WIDE * self._mane_wide(z)) & ((n[:, 1] > 0.25) | ((z > top) & (n[:, 2] > 0.4))))
        out[bed] = 2
        for root, tip in (('wrist', 'finger'), ('ankle', 'toe')):
            for s in 'LR':
                a, b = np.array(J[f'{root}_{s}']), np.array(tips[f'{tip}_{s}'])
                d = b - a
                along = (c - a) @ d / (d @ d)
                near = np.linalg.norm(c - (a + np.outer(np.clip(along, 0, 1), d)), axis=1) < 0.12
                out[(along > CLAW) & near] = 1
        return out

    def _mane_wide(self, z):
        """How far either side of the spine the mane reaches at height `z`: broadest over the shoulders."""
        hz = self.table['joints']['head'][2]
        t = np.clip((hz - 0.04 - np.asarray(z)) / (hz - 0.04 - MANE_FOOT), 0.0, 1.0)
        return 0.05 + 0.13 * np.sin(np.pi * np.minimum(1.0, 0.25 + t * 1.3)) * (1.0 - 0.6 * t)

    def _mane(self, put, M):
        """The mane Daggerfall's were-creatures wear: a bushy crest of wavy locks from the crown down the nape, over
        the shoulders and along the back to its small, each rooted on the skin, rising off it and laid back and down,
        fanning out as it goes and thinning to its end. Seen side on it stands well above the back; from behind it
        covers the back to the waist. A lock rides the joint its root is on."""
        J = self.table['joints']
        co = self.skin_co
        rng = np.random.default_rng(MANE_SEED)
        hy, hz = J['head'][1], J['head'][2]
        locks = {'head': [], 'neck': [], 'chest': [], 'spine': []}

        def surface(x, z):
            near = co[(np.abs(co[:, 0] - x) < 0.025) & (np.abs(co[:, 2] - z) < 0.025)]
            return float(near[:, 1].max()) if len(near) else None

        def lock(joint, root, out, down, length, r0):
            out, down = np.array(out) / np.linalg.norm(out), np.array(down) / np.linalg.norm(down)
            ph = rng.uniform(0.0, 2 * math.pi, 2)
            path = []
            for j in range(8):
                u = j / 7
                p = (np.array(root) + length * (out * (0.6 * u - 0.25 * u * u) + down * (0.9 * u))
                     + np.array((root[0] * 0.25 * u + 0.015 * math.sin(9.0 * u + ph[0]), 0.0, 0.0))
                     + out * 0.012 * math.sin(7.0 * u + ph[1]))
                path.append(tuple(p))
            locks[joint].append((path, r0))

        for k in range(MANE_HEAD):   # over the back of the skull, from the crown to the nape
            t = (k + rng.uniform()) / MANE_HEAD
            x = rng.uniform(-1.0, 1.0) * (0.04 + 0.05 * t)
            root = (x, hy - 0.02 + 0.11 * t, self.crown - (self.crown - hz) * t)
            lock('head', root, (x * 1.5, 1.0, 0.35), (x, 0.35, -1.0), MANE_LEN * rng.uniform(0.8, 1.1), 0.015)
        top = J['chest'][2] + 0.1   # above this a root on the shoulders faces up as much as back
        for k in range(MANE_BACK):   # the nape, the shoulders and the back, broadest over the shoulders
            t = (k + rng.uniform()) / MANE_BACK
            z = hz - 0.04 - (hz - 0.04 - MANE_FOOT) * t
            x = rng.uniform(-1.0, 1.0) * float(self._mane_wide(z))
            y = surface(x, z)
            if y is None:
                continue
            up = 0.6 if z > top and abs(x) > 0.08 else 0.0
            joint = 'neck' if z > top else 'chest' if z > J['spine'][2] + 0.1 else 'spine'
            length = MANE_LEN * (0.8 - 0.35 * t) * rng.uniform(0.8, 1.15)
            lock(joint, (x, y - 0.01, z), (x * 0.8, 1.0, up), (x * 0.3, 0.25, -1.0), length, 0.011 + 0.006 * rng.uniform())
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
        # the wound: a spray of separate droplets flung up from the head, fanning out as they rise, as Daggerfall's
        w = np.array(self.skel.rest('wound')[:])
        rng = np.random.default_rng(BLOOD_SEED)
        drops = []
        for t in np.linspace(0.08, 1.0, BLOOD_DROPS):
            spread = 0.02 + 0.09 * t
            off = (rng.uniform(-1, 1) * spread, 0.1 * t + rng.uniform(-1, 1) * spread * 0.5, 0.32 * t)
            drops.append(blob(tuple(w + np.array(off)), (0.014 - 0.005 * t,) * 3))
        put(rigid('blood', blob_mesh('blood', drops, res=0.005), M['blood']), 'wound', 'head')
        return skins, parts
