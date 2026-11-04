"""The werewolf (TEXTURE.264): a dark brown beast-man on the were-creatures' shared body (were.py), with a wolf's long
muzzle, its jaws lined with fangs, tall pointed ears and red eyes.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y)."""
import were
from beastkit import rigid, tube
from body import blob, blob_mesh
from were import CLASS, GRADE_RGB, ref_class  # noqa: F401

# the wolf's head: the skull behind, the long muzzle ahead and a little down
HEAD = ([(0, -0.12, 1.74), (0, -0.25, 1.78), (0, -0.38, 1.73), (0, -0.5, 1.66)],
        [(0.0, 0.1, 0.1, 0.09), (0.3, 0.11, 0.1, 0.09), (0.7, 0.06, 0.05, 0.05), (1.0, 0.035, 0.03, 0.03)])


def _ears(put, M):
    for x in (1, -1):
        put(rigid(f'ear_{x}', blob_mesh(f'ear_{x}', [blob((0.07 * x, -0.17, 1.9), (0.03, 0.014, 0.065),
                                                           along=(0.3 * x, 0.15, 1.0))], res=0.008), M['fur']),
            'head', 'head')


def _teeth(put, M):
    put(rigid('jaw', tube('jaw', [(0, -0.2, 1.68), (0, -0.36, 1.64), (0, -0.48, 1.61)],
                          [(0.0, 0.07, 0.03, 0.03), (1.0, 0.03, 0.02, 0.02)], n=12, step=0.012), M['fur']),
        'jaw', 'head')
    put(rigid('mouth', blob_mesh('mouth', [blob((0, -0.38, 1.66), (0.05, 0.1, 0.02))], res=0.008), M['mouth']),
        'head', 'head')
    for x in (1, -1):
        for k in range(3):
            fx, fy = 0.03 * x, -0.48 + 0.06 * k
            put(rigid(f'fang_up{x}{k}', tube(f'fang_up{x}{k}', [(fx, fy, 1.67), (fx, fy, 1.62)],
                                             [(0.0, 0.009, 0.009, 0.009), (1.0, 0.002, 0.002, 0.002)], n=6,
                                             up=(0, -1, 0), step=0.01), M['tooth']), 'head', 'head')
            put(rigid(f'fang_lo{x}{k}', tube(f'fang_lo{x}{k}', [(fx, fy + 0.02, 1.62), (fx, fy + 0.02, 1.66)],
                                             [(0.0, 0.008, 0.008, 0.008), (1.0, 0.002, 0.002, 0.002)], n=6,
                                             up=(0, -1, 0), step=0.01), M['tooth']), 'jaw', 'head')


KIND = were.Were(HEAD, _ears, _teeth)
SKELETON = KIND.skel


def rest(j):
    return SKELETON.rest(j)


def palette():
    return were.coat((0.04, 0.025, 0.012), (0.15, 0.08, 0.035), (0.1, 0.05, 0.02), (0.42, 0.24, 0.1))


def build(M):
    return KIND.build(M)


ANIMS = KIND.anims()


def pose_for(anim, frame, yaw, adj=None):
    return KIND.pose_for(anim, frame, yaw, adj)


PARAMS = KIND.params()
