"""The wereboar (TEXTURE.269): a tan beast-man on the werewolf model's body (weremodel.py), its wolf's head cut away
for a boar's: a heavy skull and short blunt snout ending in a pink-grey disc, two thick grey tusks hooking up and back
from its lower jaw, drooping ears and red eyes.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y)."""
import numpy as np

import materials
import were
import weremodel
from beastkit import rigid, tube
from body import blob, blob_mesh
from were import CLASS, GRADE_RGB, ref_class  # noqa: F401

BODY = 'werewolf'
NECK_CUT = 0.04   # the model's head is cut away this far above its neck's joint, under the boar's skull
_J = weremodel.load(BODY)[0]['joints']
_HX, _HY, _HZ = _J['head']


def _at(y, z, x=0.0):
    """A place given from the boar's head joint (its skull's root), in rest space."""
    return (x, _HY + y, _HZ + z)


# the boar's head: a heavy skull from inside the neck's top, a short blunt snout ahead and a little down
HEAD = ([_at(0.08, -0.04), _at(-0.02, 0.0), _at(-0.14, 0.0), _at(-0.23, -0.04), _at(-0.29, -0.07)],
        [(0.0, 0.12, 0.11, 0.11), (0.3, 0.15, 0.12, 0.11), (0.7, 0.1, 0.08, 0.08), (0.93, 0.08, 0.07, 0.07),
         (1.0, 0.06, 0.06, 0.06)])
EYES = (0.075, _HY - 0.16, _HZ + 0.05)
JAW = (_HY - 0.1, _HZ - 0.08)


def cut(co):
    """The model's wolf's head: what stands above the neck's joint, ahead of the nape."""
    neck = np.array(_J['neck'])
    return (co[:, 2] > neck[2] + NECK_CUT) & (co[:, 1] < neck[1] + 0.12) & (np.abs(co[:, 0]) < 0.22)


def head(put, M):
    path, rows = HEAD
    put(rigid('skull', tube('skull', path, rows, n=24, up=(0, -1, 0), step=0.012), M['fur']), 'head', 'head')
    for x in (1, -1):   # drooping ears
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob(_at(-0.04, 0.09, 0.1 * x), (0.05, 0.014, 0.035),
                                                           along=(1.0 * x, 0.2, -0.3))], res=0.008), M['fur']),
            'head', 'head')
    put(rigid('jaw', tube('jaw', [_at(-0.03, -0.09), _at(-0.13, -0.11), _at(-0.2, -0.12)],
                          [(0.0, 0.08, 0.035, 0.035), (1.0, 0.06, 0.025, 0.025)], n=12, step=0.012), M['fur']),
        'jaw', 'head')
    put(rigid('snout', blob_mesh('snout', [blob(_at(-0.3, -0.07), (0.07, 0.015, 0.06))], res=0.006), M['snout']),
        'head', 'head')
    for x in (1, -1):   # the tusks: thick, from the jaw's corners out, up and back
        put(rigid(f'tusk_{x}', tube(f'tusk_{x}', [_at(-0.17, -0.12, 0.07 * x), _at(-0.19, -0.06, 0.1 * x),
                                                   _at(-0.14, -0.01, 0.1 * x)],
                                    [(0.0, 0.025, 0.025, 0.025), (1.0, 0.006, 0.006, 0.006)], n=8, up=(0, -1, 0),
                                    step=0.01), M['tooth']), 'jaw', 'head')


CROWN = _HZ + 0.11   # where its mane starts: the top of the boar's skull

KIND = weremodel.ModelWere(BODY, EYES, JAW, CROWN, head=(cut, head))
SKELETON = KIND.skel


def rest(j):
    return SKELETON.rest(j)


def palette():
    return were.coat((0.17, 0.11, 0.05), (0.18, 0.11, 0.05), (0.5, 0.34, 0.16),
                     extra={'snout': materials.plain('snout', (0.35, 0.25, 0.25), rough=0.6, spec=0.3)})


def build(M):
    return KIND.build(M)


ANIMS = KIND.anims()


def pose_for(anim, frame, yaw, adj=None):
    return KIND.pose_for(anim, frame, yaw, adj)


PARAMS = KIND.params()
