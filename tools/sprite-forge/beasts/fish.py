"""The slaughterfish (TEXTURE.266): a teal, dark-spotted eel of a fish three and a half metres long, a crest of spines
along its back, and a mouth that opens into a dark cavern ringed with teeth. Its body is one tube skinned along a
spine of five joints, anchored at its middle so the head and the tail each bend from it; the jaw drops on its own
joint; the teeth, the spines, the fins and the eyes are rigid on the joints they ride. It swims: nothing grounds it.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; the fish faces -Y): a turn about Z swings a
joint's part of the body aside, about X pitches it (nose down on +X)."""
import math

import numpy as np

import materials
from beastkit import Piece, Pose, Skeleton, Skin, chain_weights, hang, rigid, tube, weights_over
from body import blob, blob_mesh

FLIES = True   # it hovers in the water: its place is fitted both ways (beastfit.flies)
Z = 1.0
SPINE_Y = (-1.2, -0.6, 0.0, 0.6, 1.2)   # body_0 (the head) to body_4 (the tail)
SNOUT, TAIL = -1.72, 1.78

JOINTS = {'root': (None, (0.0, 0.0, 0.0)), 'body_2': ('root', (0.0, SPINE_Y[2], Z))}
JOINTS['body_1'] = ('body_2', (0.0, SPINE_Y[1], Z))
JOINTS['body_0'] = ('body_1', (0.0, SPINE_Y[0], Z))
JOINTS['jaw'] = ('body_0', (0.0, -1.32, Z - 0.12))
JOINTS['body_3'] = ('body_2', (0.0, SPINE_Y[3], Z))
JOINTS['body_4'] = ('body_3', (0.0, SPINE_Y[4], Z))
SKELETON = Skeleton(JOINTS)
BODY_JOINTS = [f'body_{k}' for k in range(5)]
# the joint that carries each stretch of the body, snout to tail: the head forward of body_0, each stretch with the
# joint nearer the middle
OWNERS = ['body_0', 'body_1', 'body_2', 'body_2', 'body_3', 'body_4']
BODY_PATH = [(0, SNOUT, Z + 0.04)] + [(0, y, Z) for y in SPINE_Y] + [(0, TAIL, Z)]
BODY = [(0.0, 0.1, 0.12, 0.08), (0.04, 0.22, 0.24, 0.14), (0.1, 0.28, 0.27, 0.22), (0.25, 0.27, 0.25, 0.25),
        (0.5, 0.24, 0.22, 0.22), (0.75, 0.16, 0.15, 0.15), (0.92, 0.07, 0.07, 0.07), (1.0, 0.02, 0.02, 0.02)]


def rest(j):
    return SKELETON.rest(j)


def palette():
    mats = {
        'scale': materials.speckle('scale', (0.015, 0.05, 0.055), (0.12, 0.3, 0.32), scale=14.0, at=0.35, rough=0.4,
                                   metal=0.0),
        'mouth': materials.plain('mouth', (0.05, 0.03, 0.022), rough=0.9, spec=0.05),
        'tooth': materials.plain('tooth', (0.6, 0.5, 0.48), rough=0.3, spec=0.6),
        'fin': materials.plain('fin', (0.2, 0.28, 0.3), rough=0.5, spec=0.4),
        'eye': materials.plain('eye', (0.02, 0.02, 0.02), rough=0.2, spec=0.8),
    }
    for name, f in materials.TINT.items():
        if name in mats:
            materials.tint(mats[name], f)
    return mats


# colour classes in the reference (`ref_class`): 1 shadow, 2 the scales' teal, 3 the gums' red, 4 the teeth. The
# cavern of the mouth is dark, not red: it is shadow's
CLASS = {'scale': 2, 'fin': 2, 'tooth': 4}
GRADE_RGB = ('scale',)


def ref_class(rgb):
    r, g, b = (rgb[..., k].astype(int) for k in range(3))
    out = np.ones(rgb.shape[:-1], dtype=np.int8)
    out[(g > r + 15) & (b > r + 15) & (g > 50)] = 2
    out[(r > g + 25) & (r > b + 20) & (r > 50)] = 3
    out[(np.minimum(np.minimum(r, g), b) > 150)] = 4
    return out


def _body_weights(p):
    pts = [np.array(q) for q in BODY_PATH]
    return weights_over(BODY_JOINTS, OWNERS, chain_weights(p, pts, 0.15))


def _owner(y):
    """The joint that carries the body at `y`."""
    edges = [SNOUT] + list(SPINE_Y) + [TAIL]
    k = int(np.clip(np.searchsorted(edges, y) - 1, 0, len(OWNERS) - 1))
    return OWNERS[k]


def build(M):
    """The fish's meshes: (skins, rigid parts as (object, joint))."""
    me = tube('body', BODY_PATH, BODY, n=40, step=0.015)   # a ring every 1.2 pixels at the nearest view
    body = Skin(SKELETON, 'body', me, M['scale'], BODY_JOINTS, _body_weights(np.array([v.co[:] for v in me.vertices])))
    body.pieces = [Piece('body', None, None, BODY_PATH, rows=[r[0] for r in BODY])]
    parts = []

    def put(ob, joint, rides=None):
        hang(parts, SKELETON, ob, joint, rides)
    # the mouth: a dark cavern under the snout, the lower jaw a curved shell hinged behind it
    put(rigid('maw', blob_mesh('maw', [blob((0, -1.6, Z - 0.1), (0.24, 0.08, 0.22))], res=0.008), M['mouth']),
        'body_0', 'body')
    jaw = tube('jaw', [(0, -1.32, Z - 0.13), (0, -1.55, Z - 0.17), (0, -1.68, Z - 0.13)],
               [(0.0, 0.22, 0.05, 0.05), (0.6, 0.2, 0.05, 0.05), (1.0, 0.14, 0.04, 0.04)], n=20)
    put(rigid('jaw', jaw, M['scale']), 'jaw', 'body')
    for k in range(9):   # a row of teeth along each rim, upper and lower
        a = math.pi * (0.15 + 0.7 * k / 8)
        x, y = 0.17 * math.cos(a), -1.62 - 0.05 * math.sin(a)
        put(rigid(f'tooth_up{k}', tube(f'tooth_up{k}', [(x, y, Z + 0.0), (x * 0.9, y - 0.01, Z - 0.14)],
                                       [(0.0, 0.016, 0.016, 0.016), (1.0, 0.003, 0.003, 0.003)], n=6,
                                       up=(0, -1, 0)), M['tooth']), 'body_0', 'body')
        put(rigid(f'tooth_lo{k}', tube(f'tooth_lo{k}', [(x, y + 0.03, Z - 0.16), (x * 0.9, y + 0.02, Z - 0.03)],
                                       [(0.0, 0.014, 0.014, 0.014), (1.0, 0.003, 0.003, 0.003)], n=6,
                                       up=(0, -1, 0)), M['tooth']), 'jaw', 'body')
    for k in range(13):   # the crest of spines along the back
        y = -1.15 + 1.9 * k / 12
        h = 0.28 - 0.12 * abs(k - 3) / 9
        top = float(np.interp(y, [SNOUT, -1.2, 0.0, 1.2, TAIL], [0.1, 0.27, 0.25, 0.15, 0.02]))
        put(rigid(f'spine{k}', tube(f'spine{k}', [(0, y, Z + top - 0.02), (0, y + 0.05, Z + top + h)],
                                    [(0.0, 0.018, 0.018, 0.018), (1.0, 0.003, 0.003, 0.003)], n=6, up=(0, -1, 0)),
                  M['fin']), _owner(y), 'body')
    for x in (1, -1):
        put(rigid(f'fin_{x}', blob_mesh(f'fin_{x}', [blob((0.3 * x, -0.95, Z - 0.08), (0.12, 0.08, 0.015),
                                                          along=(1.0 * x, 0.5, -0.4))], res=0.006), M['fin']),
            'body_0', 'body')
        put(rigid(f'eye_{x}', blob_mesh(f'eye_{x}', [blob((0.2 * x, -1.38, Z + 0.12), (0.03, 0.03, 0.03))], res=0.004),
                  M['eye']), 'body_0', 'body')
    put(rigid('tailfin', blob_mesh('tailfin', [blob((0, TAIL + 0.05, Z), (0.015, 0.14, 0.2))], res=0.006), M['fin']),
        'body_4', 'body')
    return [body], parts


def _swim(phase, amp=1.0):
    """The body's undulation at a share `phase` of a stroke: each joint swung aside a little later than the one before
    it, harder toward the tail."""
    rot = {}
    for k, gain in zip(range(5), (12, 10, 8, 18, 28)):
        rot[f'body_{k}'] = (0, 0, amp * gain * math.sin(2 * math.pi * phase - 0.9 * k))
    return rot


def walk(frame, n=6):
    rot = _swim(frame / n)
    rot['jaw'] = (35, 0, 0)   # it swims gaping, as Daggerfall's does
    return rot


JAW = [0, 10, 25, 40, 55, 60, 55, 40, 20, 5]   # the bite's gape over its ten frames


def attack(frame, n=10):
    rot = _swim(frame / n, 0.5)
    rot['jaw'] = (JAW[frame], 0, 0)
    rot['body_0'] = (rot['body_0'][0] - JAW[frame] * 0.15, 0, rot['body_0'][2])
    return rot


def hurt(frame, n=1):
    return {'body_0': (-15, 0, 0), 'body_1': (-10, 0, 0), 'body_3': (-15, 0, 0), 'body_4': (-25, 0, 0),
            'jaw': (30, 0, 0)}


ANIMS = {'walk': walk, 'attack': attack, 'hurt': hurt}


def pose_for(anim, frame, yaw, adj=None):
    adj = adj or {}
    rot = ANIMS[anim](frame)
    for j, d in adj.get('rot', {}).items():
        rot[j] = tuple(a + b for a, b in zip(rot.get(j, (0, 0, 0)), d))
    p = Pose(SKELETON, rot, yaw=yaw + adj.get('turn', 0.0))
    p.root_loc.z += adj.get('lift', 0.0)
    return p


PARAMS = {a: [(f'body_{k}', ax, 6) for k in range(5) for ax in (0, 2)] + [('body_2', 1, 6), ('jaw', 0, 8)]
          for a in ANIMS}
