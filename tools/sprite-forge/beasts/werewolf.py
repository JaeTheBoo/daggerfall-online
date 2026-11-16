"""The werewolf (TEXTURE.264): a dark brown wolf-man, silvercrow101's werewolf model (CC BY 4.0, wereprep.py) on the
were-creatures' shared skeleton and moves (were.py, weremodel.py), its long wolf's head cut away for Daggerfall's: a
broad heavy skull under a jutting brow, a short blunt muzzle, the jaws open in a snarl ringed with teeth, tall pointed
ears and red eyes set wide.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y)."""
import numpy as np

import were
import weremodel
from beastkit import cone, rigid
from body import blob, blob_mesh
from were import CLASS, GRADE_RAMP, GRADE_RGB, LIGHT_MODEL, RAMP_CLASSES, RAMP_WHOLE, ref_class  # noqa: F401

BODY = 'werewolf'
_J = weremodel.load(BODY)[0]['joints']
_HX, _HY, _HZ = _J['head']


def _at(y, z, x=0.0):
    """A place given from the head's joint (the skull's root), in rest space."""
    return (x, _HY + y, _HZ + z)


EYES = (0.05, _HY - 0.165, _HZ + 0.06)   # the left eye, under the brow where the muzzle starts
JAW = (_HY - 0.06, _HZ - 0.03)   # the mouth's hinge (y, z), at the back of the cheeks
CROWN = _HZ + 0.15   # where its mane starts: the crown between its ears
# the teeth's rings (centre y, z from the head's joint; half width, half depth): the upper row along the muzzle's
# lower edge, the lower along the jaw's upper edge, each round the mouth's front
UPPER = (-0.2, -0.02, 0.056, 0.095)
LOWER = (-0.18, -0.052, 0.048, 0.085)
TOOTH, FANG = (0.034, 0.0095), (0.055, 0.012)   # (length, root radius)


def _ring(ring, n=9, spread=78.0):
    """Places round the front of a ring, from one side to the other, and each one's turn from the front (degrees)."""
    y, z, hx, hy = ring
    for a in np.linspace(-spread, spread, n):
        r = np.radians(a)
        yield _at(y - hy * np.cos(r), z, hx * np.sin(r)), a


def head(put, M):
    """Daggerfall's werewolf's head: one sculpted mass (skull, brow, cheeks and muzzle), its open lower jaw on the jaw,
    the dark of the mouth between, a ring of teeth on each jaw with a long fang at each front corner, and tall ears."""
    skull = [blob(_at(-0.05, 0.07), (0.1, 0.1, 0.09)),             # the skull, broad and round
             blob(_at(0.01, 0.01), (0.085, 0.08, 0.08)),           # the nape, over the neck's cut
             blob(_at(-0.14, 0.1), (0.088, 0.035, 0.03)),          # the jutting brow
             blob(_at(-0.13, 0.02, 0.065), (0.05, 0.06, 0.05)),    # the cheeks
             blob(_at(-0.13, 0.02, -0.065), (0.05, 0.06, 0.05)),
             blob(_at(-0.21, 0.02), (0.065, 0.085, 0.045)),        # the muzzle, short and blunt
             blob(_at(-0.28, 0.025), (0.04, 0.03, 0.035))]
    put(rigid('skull', blob_mesh('skull', skull, res=0.008), M['fur']), 'head', 'head')
    put(rigid('nose', blob_mesh('nose', [blob(_at(-0.305, 0.045), (0.026, 0.016, 0.018))], res=0.004), M['claw']),
        'head', 'head')
    put(rigid('jaw', blob_mesh('jaw', [blob(_at(-0.15, -0.075), (0.056, 0.09, 0.022)),
                                       blob(_at(-0.07, -0.06), (0.06, 0.04, 0.03))], res=0.006), M['fur']),
        'jaw', 'head')
    put(rigid('mouth', blob_mesh('mouth', [blob(_at(-0.17, -0.035), (0.052, 0.085, 0.03))], res=0.006), M['mouth']),
        'head', 'head')
    for (row, joint, down) in ((UPPER, 'head', -1.0), (LOWER, 'jaw', 1.0)):
        for i, (p, a) in enumerate(_ring(row)):
            length, r = FANG if abs(abs(a) - 40.0) < 10.0 else TOOTH
            tip = (p[0], p[1], p[2] + down * length)
            put(rigid(f'tooth_{joint}{i}', cone(f'tooth_{joint}{i}', p, tip, r), M['tooth']), joint, 'head')
    for x in (1, -1):   # pointed ears, a little apart, leaning out, thick enough to read side on
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob(_at(-0.03, 0.16, 0.068 * x), (0.032, 0.028, 0.055),
                                                           along=(0.35 * x, 0.15, 1.0))], res=0.006), M['fur']),
            'head', 'head')


KIND = weremodel.ModelWere(BODY, EYES, JAW, CROWN, head=(weremodel.head_cut, head))
SKELETON = KIND.skel


def rest(j):
    return SKELETON.rest(j)


def palette():
    return were.coat((0.09, 0.05, 0.022), (0.1, 0.05, 0.02), (0.42, 0.24, 0.1))


def build(M):
    return KIND.build(M)


ANIMS = KIND.anims()


def pose_for(anim, frame, yaw, adj=None):
    return KIND.pose_for(anim, frame, yaw, adj)


PARAMS = KIND.params()
