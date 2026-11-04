"""The wereboar (TEXTURE.269): a tan beast-man on the were-creatures' shared body (were.py), with a boar's short broad
snout ending in a flat disc, two ivory tusks curving up from its lower jaw, drooping ears and red eyes.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y)."""
import were
from beastkit import rigid, tube
from body import blob, blob_mesh
from were import CLASS, GRADE_RGB, ref_class  # noqa: F401

# the boar's head: a heavy skull and a short broad snout ending flat
HEAD = ([(0, -0.12, 1.74), (0, -0.25, 1.76), (0, -0.36, 1.71), (0, -0.45, 1.67)],
        [(0.0, 0.11, 0.1, 0.1), (0.3, 0.12, 0.1, 0.1), (0.75, 0.08, 0.07, 0.07), (0.95, 0.065, 0.06, 0.06),
         (1.0, 0.04, 0.04, 0.04)])


def _ears(put, M):
    for x in (1, -1):
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob((0.1 * x, -0.16, 1.84), (0.05, 0.014, 0.035),
                                                           along=(1.0 * x, 0.2, -0.3))], res=0.008), M['fur']),
            'head', 'head')


def _teeth(put, M):
    put(rigid('jaw', tube('jaw', [(0, -0.2, 1.67), (0, -0.34, 1.63), (0, -0.43, 1.62)],
                          [(0.0, 0.08, 0.035, 0.035), (1.0, 0.05, 0.025, 0.025)], n=12, step=0.012), M['fur']),
        'jaw', 'head')
    for x in (1, -1):   # the tusks: from the lower jaw out, up and back
        put(rigid(f'tusk_{x}', tube(f'tusk_{x}', [(0.05 * x, -0.4, 1.63), (0.08 * x, -0.43, 1.69),
                                                   (0.09 * x, -0.4, 1.74)],
                                    [(0.0, 0.014, 0.014, 0.014), (1.0, 0.003, 0.003, 0.003)], n=8, up=(0, -1, 0),
                                    step=0.01), M['tooth']), 'jaw', 'head')


KIND = were.Were(HEAD, _ears, _teeth)
SKELETON = KIND.skel


def rest(j):
    return SKELETON.rest(j)


def palette():
    return were.coat((0.09, 0.055, 0.025), (0.26, 0.17, 0.08), (0.18, 0.11, 0.05), (0.5, 0.34, 0.16))


def build(M):
    return KIND.build(M)


ANIMS = KIND.anims()


def pose_for(anim, frame, yaw, adj=None):
    return KIND.pose_for(anim, frame, yaw, adj)


PARAMS = KIND.params()
