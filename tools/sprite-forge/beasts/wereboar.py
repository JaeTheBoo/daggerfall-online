"""The wereboar (TEXTURE.269): a tan beast-man on the werewolf model's body (weremodel.py), its wolf's head cut away
for a boar's: a heavy skull and short blunt snout ending in a pink-grey disc, two thick grey tusks hooking up and back
from its lower jaw, drooping ears and red eyes.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y)."""
import materials
import were
import weremodel
from beastkit import rigid, tube
from body import blob, blob_mesh
from were import CLASS, GRADE_RAMP, GRADE_RGB, LIGHT_MODEL, RAMP_CLASSES, RAMP_WHOLE, ref_class  # noqa: F401

BODY = 'werewolf'
_J = weremodel.load(BODY)[0]['joints']
_HX, _HY, _HZ = _J['head']


SIZE = 0.75   # the boar's head drawn this size about its joint: Daggerfall's is no bigger than its werewolf's


def _at(y, z, x=0.0):
    """A place given from the boar's head joint (its skull's root), in rest space, at the head's size."""
    return (SIZE * x, _HY + SIZE * y, _HZ + SIZE * z)


def _r(*radii):
    """Radii at the head's size."""
    return tuple(SIZE * r for r in radii)


# the boar's head: a heavy skull from inside the neck's top, a short blunt snout ahead and a little down
HEAD = ([_at(0.08, -0.04), _at(-0.02, 0.0), _at(-0.14, 0.0), _at(-0.23, -0.04), _at(-0.29, -0.07)],
        [(0.0, *_r(0.12, 0.11, 0.11)), (0.3, *_r(0.15, 0.12, 0.11)), (0.7, *_r(0.1, 0.08, 0.08)),
         (0.93, *_r(0.08, 0.07, 0.07)), (1.0, *_r(0.06, 0.06, 0.06))])
EYES = _at(-0.16, 0.05, 0.075)
JAW = _at(-0.1, -0.08)[1:]


def head(put, M):
    path, rows = HEAD
    put(rigid('skull', tube('skull', path, rows, n=24, up=(0, -1, 0), step=0.012), M['fur']), 'head', 'head')
    for x in (1, -1):   # drooping ears
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob(_at(-0.04, 0.09, 0.1 * x), _r(0.05, 0.014, 0.035),
                                                           along=(1.0 * x, 0.2, -0.3))], res=0.008), M['fur']),
            'head', 'head')
    put(rigid('jaw', tube('jaw', [_at(-0.03, -0.09), _at(-0.13, -0.11), _at(-0.2, -0.12)],
                          [(0.0, *_r(0.08, 0.035, 0.035)), (1.0, *_r(0.06, 0.025, 0.025))], n=12, step=0.012), M['fur']),
        'jaw', 'head')
    put(rigid('snout', blob_mesh('snout', [blob(_at(-0.3, -0.07), _r(0.07, 0.015, 0.06))], res=0.006), M['snout']),
        'head', 'head')
    for x in (1, -1):   # the tusks: thick, from the jaw's corners out, up and back
        put(rigid(f'tusk_{x}', tube(f'tusk_{x}', [_at(-0.17, -0.12, 0.07 * x), _at(-0.19, -0.06, 0.1 * x),
                                                   _at(-0.14, -0.01, 0.1 * x)],
                                    [(0.0, *_r(0.025, 0.025, 0.025)), (1.0, *_r(0.006, 0.006, 0.006))], n=8, up=(0, -1, 0),
                                    step=0.01), M['tooth']), 'jaw', 'head')


CROWN = _at(0.0, 0.11)[2]   # where its mane starts: the top of the boar's skull

KIND = weremodel.ModelWere(BODY, EYES, JAW, CROWN, head=(weremodel.head_cut, head))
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
