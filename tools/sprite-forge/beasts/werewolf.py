"""The werewolf (TEXTURE.264): a dark brown wolf-man, silvercrow101's werewolf model (CC BY 4.0, wereprep.py) on the
were-creatures' shared skeleton and moves (were.py, weremodel.py), with red eyes set where its muzzle meets its brow and its teeth bared in a snarl.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y)."""
import numpy as np

import were
import weremodel
from beastkit import cone, rigid
from body import blob, blob_mesh
from were import CLASS, GRADE_RGB, ref_class  # noqa: F401

EYES = (0.082, -0.478, 1.865)   # the left eye on the model's face, where the brow meets the muzzle
JAW = (-0.4, 1.74)   # the mouth's hinge (y, z): the model's mouth is closed, so nothing hangs on it

CROWN = 1.97   # where its mane starts: the crown between its ears
# its snarl: the lips' line along the muzzle (y, the muzzle's half-width there), the teeth a little inside it
LIP_Z = 1.747
LIP = ((-0.62, 0.059), (-0.58, 0.066), (-0.54, 0.068), (-0.5, 0.074), (-0.46, 0.093))


def snarl(put, M):
    """Daggerfall's werewolf snarls: a row of teeth bared along each lip, a long fang at each corner of its muzzle's
    front above and below, and the dark of its mouth behind them."""
    ys = np.linspace(LIP[0][0], LIP[-1][0], 7)
    for x in (1, -1):
        for k, y in enumerate(ys):
            w = float(np.interp(y, [p[0] for p in LIP], [p[1] for p in LIP])) - 0.004
            put(rigid(f'tooth_{x}{k}', cone(f'tooth_{x}{k}', (w * x, y, LIP_Z + 0.004), (w * x, y, LIP_Z - 0.012), 0.006),
                      M['tooth']), 'head', 'head')
        put(rigid(f'fang_up{x}', cone(f'fang_up{x}', (0.05 * x, -0.6, LIP_Z + 0.006), (0.052 * x, -0.605, LIP_Z - 0.03),
                                      0.009), M['tooth']), 'head', 'head')
        put(rigid(f'fang_lo{x}', cone(f'fang_lo{x}', (0.047 * x, -0.575, LIP_Z - 0.02), (0.05 * x, -0.58, LIP_Z + 0.006),
                                      0.008), M['tooth']), 'head', 'head')
        put(rigid(f'mouth_{x}', blob_mesh(f'mouth_{x}', [blob((0.055 * x, -0.53, LIP_Z), (0.012, 0.09, 0.007))],
                                          res=0.004), M['mouth']), 'head', 'head')


KIND = weremodel.ModelWere('werewolf', EYES, JAW, CROWN, parts=snarl)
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
