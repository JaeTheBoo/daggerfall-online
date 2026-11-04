"""The were-creatures' shared body (the werewolf, the wereboar): a hunched beast-man near two metres tall on the
two-legged plan (biped.py), running on its toes with its hocks raised, long clawed arms, a shaggy mane from its crown
down its back, and a thin tail. A creature module gives its head - the path and rows of its muzzle, its ears, its teeth
or tusks - and its coat; `Were` gives the rest.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y): a limb hanging down swings
forward on -X and a knee bends on +X; the trunk, neck or head pitches forward on +X."""
import math

import numpy as np

import materials
from beastkit import hang, rigid, tube
from biped import Biped
from body import blob, blob_mesh

LIMBS = {'hip': (0.17, 0.0, 1.0), 'knee': (0.23, -0.15, 0.68), 'ankle': (0.25, 0.12, 0.38),
         'shoulder': (0.3, -0.08, 1.55), 'elbow': (0.44, -0.02, 1.22), 'wrist': (0.45, -0.12, 0.92)}
SPINE = {'pelvis': (0.0, 1.05), 'spine': (-0.03, 1.28), 'chest': (-0.08, 1.5), 'neck': (-0.14, 1.68),
         'head': (-0.2, 1.75), 'jaw': (-0.3, 1.67)}
TRUNK = ([(0, 0.03, 0.9), (0, 0.0, 1.05), (0, -0.03, 1.28), (0, -0.08, 1.5), (0, -0.14, 1.7)],
         [(0.0, 0.14, 0.1, 0.1), (0.15, 0.19, 0.12, 0.13), (0.4, 0.17, 0.12, 0.12), (0.7, 0.27, 0.17, 0.16),
          (0.88, 0.31, 0.14, 0.15), (1.0, 0.11, 0.1, 0.1)])
LEG = [(0.0, 0.14, 0.14, 0.14), (0.3, 0.11, 0.11, 0.11), (0.45, 0.075, 0.075, 0.075), (0.7, 0.06, 0.06, 0.06),
       (0.8, 0.06, 0.06, 0.06), (1.0, 0.04, 0.025, 0.025)]
ARM = [(0.0, 0.11, 0.11, 0.11), (0.3, 0.085, 0.085, 0.085), (0.5, 0.065, 0.065, 0.065), (0.75, 0.06, 0.06, 0.06),
       (0.88, 0.055, 0.055, 0.055), (1.0, 0.035, 0.03, 0.03)]


def coat(dark, light, mane_dark, mane_light):
    """A were-creature's materials: its fur (barely mottled: its muscles shade it), its lighter streaked mane, claws,
    red eyes and teeth."""
    mats = {
        'fur': materials.speckle('fur', dark, light, scale=34.0, at=0.42, rough=0.8, metal=0.0),
        'mane': materials.speckle('mane', mane_dark, mane_light, scale=50.0, at=0.4, rough=0.8, metal=0.0),
        'claw': materials.plain('claw', (0.03, 0.025, 0.02), rough=0.3, spec=0.6),
        'eye': materials.plain('eye', (0.4, 0.008, 0.0), rough=0.2, spec=0.7),
        'tooth': materials.plain('tooth', (0.62, 0.6, 0.52), rough=0.3, spec=0.6),
        'mouth': materials.plain('mouth', (0.18, 0.03, 0.03), rough=0.5, spec=0.3),
        'blood': materials.plain('blood', (0.35, 0.0, 0.0), rough=0.4, spec=0.5),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    b = mats['eye'].node_tree.nodes['Principled BSDF']
    b.inputs['Emission Color'].default_value = (0.5, 0.01, 0.0, 1)
    b.inputs['Emission Strength'].default_value = 0.6
    return mats


# colour classes in the reference (`ref_class`): 1 shadow, 2 the fur's brown, 3 the mane's lit tan, 4 the teeth
CLASS = {'fur': 2, 'mane': 3, 'tooth': 4}
GRADE_RGB = ('fur', 'mane')


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    lo = np.minimum(np.minimum(r, g), b)
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(r > g + 15) & (g > b + 5) & (r > 60)] = 2
    out[(r > 150) & (g > 95) & (r > b + 60)] = 3
    out[(lo > 140)] = 4
    return out


class Were:
    """A were-creature: the shared body with the head a creature module gives. `head` is (path, rows) for the plan's
    head piece; `ears(put, M)` and `teeth(put, M)` hang its own parts."""

    def __init__(self, head, ears, teeth):
        self.plan = Biped(spine=SPINE, limbs=LIMBS, foot=(0.0, -0.16, -0.36), hand=(0.0, -0.05, -0.14), trunk=TRUNK,
                          head=head, leg=LEG, arm=ARM, nape=(0.05, 0.3), decimate=0.08)
        self.skel = self.plan.skel
        self.skel.joints['wound'] = ('head', (0.0, -0.3, 1.82))
        self.skel.order.append('wound')
        self.ears, self.teeth = ears, teeth

    def build(self, M):
        skins, parts = [self.plan.build([M['fur']])], []
        skel = self.skel

        def put(ob, joint, rides=None):
            hang(parts, skel, ob, joint, rides)
        self.ears(put, M)
        self.teeth(put, M)
        for x in (1, -1):
            put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.06 * x, -0.33, 1.8), (0.016, 0.01, 0.01))],
                                             res=0.004), M['eye']), 'head', 'head')
        # the mane: tufts from the crown down the neck and back, longest over the shoulders, swept back
        for k in range(16):
            t = k / 15
            y, z = -0.22 + 0.32 * t, 1.84 - 0.55 * t
            for x in ((-1, 1) if 2 < k < 13 else (0,)):
                root = (0.05 * x, y + 0.08, z)
                n = 0.18 + 0.1 * math.sin(math.pi * t)
                tip = (0.1 * x, y + 0.08 + n * 0.8, z + n * 0.35 - 0.05 * t)
                joint = 'head' if k < 3 else 'neck' if k < 6 else 'chest' if k < 11 else 'spine'
                put(rigid(f'tuft{k}{x}', tube(f'tuft{k}{x}', [root, tip], [(0.0, 0.045, 0.045, 0.045),
                                                                          (1.0, 0.006, 0.006, 0.006)], n=6,
                                              up=(1, 0, 0), step=0.015), M['mane']), joint, 'trunk')
        # the tail, thin, curling up behind
        tail = [(0, 0.12, 0.98), (0, 0.3, 1.0), (0, 0.45, 1.08), (0, 0.55, 1.2)]
        put(rigid('tail', tube('tail', tail, [(0.0, 0.03, 0.03, 0.03), (1.0, 0.01, 0.01, 0.01)], n=8, up=(1, 0, 0),
                               step=0.015), M['fur']), 'pelvis', 'trunk')
        for s, x in (('L', 1.0), ('R', -1.0)):
            for joint, tip, reach in ((f'wrist_{s}', self.plan.hand, 0.07), (f'ankle_{s}', self.plan.foot, 0.05)):
                end = np.array(self.plan.rest(joint)[:]) + np.array((tip[0] * x, tip[1], tip[2]))
                for k, d in enumerate((-0.03, 0.0, 0.03)):
                    a = end + np.array((d, 0.0, 0.0))
                    b = a + np.array((d * 0.5, -reach, -0.03))
                    put(rigid(f'claw_{joint}{k}', tube(f'claw_{joint}{k}', [tuple(a), tuple(b)],
                                                       [(0.0, 0.01, 0.01, 0.01), (1.0, 0.002, 0.002, 0.002)], n=6,
                                                       up=(0, 0, 1), step=0.01), M['claw']), joint)
        put(rigid('blood', blob_mesh('blood', [blob(skel.rest('wound')[:], (0.05, 0.03, 0.03))], res=0.012),
                  M['blood']), 'wound')
        return skins, parts

    def _hunch(self, rot):
        rot.update({'pelvis': (25, 0, 0), 'spine': (10, 0, 0), 'chest': (10, 0, 0), 'neck': (-22, 0, 0),
                    'head': (-14, 0, 0), 'jaw': (12, 0, 0)})
        return rot

    def walk(self, frame, n=4):
        """Its lope: long strides on its toes, the arms swung low and forward."""
        rot = self._hunch(self.plan.walk(frame / n, hip=32, knee=50, ankle=20, arm=24, elbow=30))
        for s in 'LR':
            rot[f'hip_{s}'] = (rot[f'hip_{s}'][0] - 20, 0, 0)
            rot[f'shoulder_{s}'] = (rot[f'shoulder_{s}'][0] - 25, 0, 0)
        return rot, None, 0.0, {'wound': 0.0}

    # the swipe over its three frames: both arms raised, raked down, followed through; the jaws open wide
    SWIPE = [(-110, -40, 35), (-40, -20, 45), (10, -15, 25)]   # the arms' raise, the elbows' bend, the jaw

    def attack(self, frame, n=3):
        rot, _, _, _ = self.walk(0, 4)
        rot.update(self.plan.walk(0.0, 0.3))
        raise_, elbow, jaw = self.SWIPE[frame]
        for s, x in (('L', 1.0), ('R', -1.0)):
            rot.update({f'shoulder_{s}': (raise_, -15 * x, 0), f'elbow_{s}': (elbow, 0, 0)})
            rot[f'hip_{s}'] = (rot[f'hip_{s}'][0] - 20, 0, 0)
            rot[f'knee_{s}'] = (rot[f'knee_{s}'][0] + 25, 0, 0)
        rot.update({'pelvis': (15, 0, 0), 'jaw': (jaw, 0, 0)})
        return rot, None, 0.0, {'wound': 0.0}

    def hurt(self, frame, n=1):
        rot, _, _, _ = self.walk(1, 4)
        rot.update({'pelvis': (5, 0, 0), 'chest': (-10, 0, 8), 'neck': (-20, 0, 10), 'head': (-20, 0, 0),
                    'jaw': (30, 0, 0)})
        return rot, None, 0.0, {'wound': 1.0}

    def anims(self):
        return {'walk': self.walk, 'attack': self.attack, 'hurt': self.hurt}

    def pose_for(self, anim, frame, yaw, adj=None):
        rot, planted, lift, scales = self.anims()[anim](frame)
        return self.plan.pose(rot, planted, lift, yaw, adj, scales)

    def params(self):
        return {a: self.plan.params() for a in self.anims()}
