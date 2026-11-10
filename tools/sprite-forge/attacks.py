"""The forge's own melee attacks: two more for each kind of melee weapon, beside Daggerfall's own (poses.py `attack`).
A one-handed blade (the class sword, a dagger, a mace) thrusts and cuts backhand; a two-handed weapon (the axe, a flail,
a warhammer) chops overhead and sweeps from the side; a staff thrusts and strikes overhead. Daggerfall draws one swing
a class, so these are the owner's departure from it (Sprite-Forge.md).

Each is six frames, as Daggerfall's are, laid so its class's frame tables (DFU EnemyBasics `PrimaryAttackAnimFrames`)
strike where they strike in Daggerfall's own: a blade at frames 2 and 5 (the archer's), a two-handed weapon at frame 2
(the fighter's), a staff at frames 3 and 5 (the mage's). Frames 0 and 1 wind up, so a five-frame record that drops
frame 1 (the guard's, TEXTURE.399) still winds up first.

Each body is keyed on its own, in body space, and every view shows it turned, as the forge's one-handed fighting is
(onehand.py). The weapon's line never points at the eye at a blow: each is laid across the body far enough to read
from the front and from behind. The feet are set on the ground and the legs solved to them, so a foot that stays
planted stays put from frame to frame; a foot steps only where the key moves it.

A key: `hips` the pelvis's place over the ground (x, y, drop, metres) and its turn (x, y, z degrees); the trunk's
turns; `feet` each ball's place on the ground (x, y), its toe turned out and its heel lifted (degrees); the right
fist and the weapon's line from it (body space), its edge (the way its blade, an axe's broad bit, a hammer's face or a
staff's knob side looks); `left` how far up the haft the left fist holds it (none: the left arm swings free, `arm`).
Points and ways are in body space, as poses.py's: +X the body's left, -Y ahead, +Z up."""
import math

from mathutils import Matrix, Quaternion, Vector

import poses
from gear import STAFF_FIST, STAFF_HANDS
from poses import SOLE
from rig import Pose
from riding import solve_leg

# each attack, its frames and the class weapon it swings: the kind whose Daggerfall attack it varies
ATTACKS = {'attack_sword_thrust': 6, 'attack_sword_backhand': 6, 'attack_axe_chop': 6, 'attack_axe_sweep': 6,
           'attack_staff_thrust': 6, 'attack_staff_overhead': 6}
KIND = {a: a.split('_')[1] for a in ATTACKS}
# Daggerfall's attack each varies, and the forge's two beside it, in the order a record's frames hold them
VARIANTS = {f'attack_{k}': [a for a in ATTACKS if KIND[a] == k] for k in ('sword', 'axe', 'staff')}

KNEE = (0.25, -1.0, 0.0)   # a knee bends forward and a little out
BLOW = {'sword': (2, 5), 'axe': (2,), 'staff': (3, 5)}   # the frames that land, as each kind's class strikes


def _turn(yaw):
    return Matrix.Rotation(math.radians(yaw), 3, 'Z')


def plant(p, side, ball, out=0.0, heel=0.0):
    """Foot `side` set on the ground: its ball at body-space (x, y), its toe turned `out` degrees, its heel lifted
    `heel` degrees about the ball. The leg is solved to it, the knee bent forward; the foot is laid so its lowest
    sole point is on the ground."""
    R = _turn(p.yaw)
    q = (Quaternion((0.0, 0.0, 1.0), math.radians(p.yaw + (out if side == 'L' else -out)))
         @ Quaternion((1.0, 0.0, 0.0), math.radians(heel)))
    M = q.to_matrix()
    low = min((M @ s).z for s in SOLE)
    ankle = R @ Vector((ball[0], ball[1], 0.0)) - M @ SOLE[1]
    ankle.z = -low
    sign = 1.0 if side == 'L' else -1.0
    solve_leg(p, side, ankle, R @ Vector((KNEE[0] * sign, KNEE[1], KNEE[2])))
    W = p.world()
    p.quat[f'foot_{side}'] = W[f'shin_{side}'].to_quaternion().inverted() @ q
    return p


def stand(k, yaw):
    """The body of key `k`: the hips at their place, the trunk turned, each foot planted."""
    hx, hy, drop, *turn = k['hips']
    rot = {'pelvis': tuple(turn), **{j: k[j] for j in ('spine', 'chest', 'neck', 'head') if j in k}}
    rot.update(k.get('arm', {}))
    p = Pose(rot, root_loc=_turn(yaw) @ Vector((hx, hy, -drop)), yaw=yaw)
    for s in 'LR':
        x, y, out, heel = k['feet'][s]
        plant(p, s, (x, y), out, heel)
    return p


def edge_of(k):
    """The way the weapon's edge looks: the key's own, or the way its blow sweeps it, round `axis` (the edge leads)."""
    if 'axis' in k:
        e = Vector(k['axis']).cross(Vector(k['line']))
        if e.length > 1e-3:
            return tuple(e.normalized())
    return k['edge']


WRING = 75.0   # degrees an elbow may stand off where its fist's palm sets it (poses.py `wrung_pole`)
HANDS = {'axe': 0.10, 'sword': 0.0, 'staff': 0.30}   # the nearest the second fist comes up the haft to the first


def held(p, k, kind):
    """The weapon in the right fist at the key's place over the ground (the hips' own frame moves with them), the left
    fist on it too where the key holds it two-handed: as far up the haft as the key says where the arm reaches, else
    slid down toward the right fist, as a wound-up grip draws the hands together. Each elbow stands where its fist
    leaves the forearm least wrung."""
    hx, hy, drop = k['hips'][:3]
    fist = tuple(Vector(k['fist']) - Vector((hx, hy, -drop)))
    left = k.get('left', STAFF_HANDS if kind == 'staff' else None)
    poles = {'pole_r': k.get('pole_r', (-1, 0.3, -0.5)), 'pole_l': k.get('pole_l', (1, 0.3, -0.5)), 'wring': WRING}
    slide = STAFF_FIST if kind == 'staff' else 0.0
    if left is None:
        return poses.axe_at(p, fist, k['line'], edge_of(k), slide=slide, **{n: v for n, v in poles.items() if n != 'pole_l'})
    steps = max(1, round((left - HANDS[kind]) / 0.02))
    for i in range(steps + 1):
        at = left - (left - HANDS[kind]) * i / steps
        poses._gap[0] = 0.0
        m = poses.axe_at(p, fist, k['line'], edge_of(k), left_at=at, slide=slide, **poles)
        if poses._gap[0] < 0.005:
            break
    return m


def keyed(anim):
    """Animation `anim` as keyed for the body posed, the whole body turned in each view as the view's `TURN` says."""
    def move(frame, view, yaw):
        k = KEYS[anim][poses.BODY[0]][frame]
        p = stand(k, yaw + TURN[anim][view])
        gear = {'axe': held(p, k, KIND[anim])}
        gear['fist'] = {'L': k.get('left') is not None or KIND[anim] == 'staff', 'R': True}
        return p, gear
    return move


def K(hips, trunk, feet, fist, line, **kw):
    """A key: the hips (x, y, drop, turn x, y, z), the trunk's turns (spine, chest, neck, head), the feet, the right
    fist and the weapon's line from it; `edge` or `axis`, `left`, `arm`, `pole_r`, `pole_l` as the module says."""
    spine, chest, neck, head = trunk
    return dict(hips=hips, spine=spine, chest=chest, neck=neck, head=head, feet=feet, fist=fist, line=line, **kw)


def F(l, r):
    """The feet: each ball's (x, y), its toe turned out and its heel lifted, left and right."""
    return {'L': l, 'R': r}


def free(clav, uarm, farm):
    """The free left arm's turns."""
    return {'clav_L': clav, 'uarm_L': uarm, 'farm_L': farm}


UP = (0.0, 0.0, 1.0)   # a thrust's edge: the blade's flat stood upright, broad to the side views

# ---- the one-handed blade: a sword, a dagger, a mace -----------------------------------------------------------
# The thrust: from the guard, drawn back onto the rear leg, a lunge onto the bent right knee, the blade driven ahead
# and a little across to the left, the free arm flung back; back to the guard, drawn back high, and a second thrust
# at the head.
_GUARD_FEET = F((0.16, 0.18, 18, 0), (-0.14, -0.16, 8, 0))
_LUNGE_FEET = F((0.16, 0.18, 26, 26), (-0.16, -0.56, 12, 0))
SWORD_THRUST_M = [
    K((0.0, 0.02, 0.04, 0, 0, -20), ((6, 0, -10), (4, 0, -12), (2, 0, 10), (-6, 0, 14)),
      F((0.16, 0.18, 18, 0), (-0.14, -0.16, 8, 0)), (-0.22, -0.3, 0.98), (0.3, -0.8, 0.52), edge=(0.0, 0.0, 1.0),
      arm=free((0, -4, 0), (6, -24, 0), (-40, 0, 10))),
    K((0.02, 0.08, 0.07, 0, 0, -32), ((2, 0, -14), (0, 0, -16), (2, 0, 16), (-4, 0, 18)),
      F((0.16, 0.18, 18, 0), (-0.14, -0.16, 8, 0)), (-0.28, 0.12, 0.97), (0.3, -0.9, 0.3), edge=(0.0, 0.0, 1.0),
      pole_r=(-1.0, 0.6, -0.3), arm=free((0, -6, 0), (20, -30, 0), (-60, 0, 10))),
    K((-0.006, -0.222, 0.165, 4, 0, -36), ((12, 0, -12), (8, 0, -8), (-4, 0, 16), (-10, 0, 20)),
      F((0.16, 0.18, 26, 26), (-0.16, -0.56, 12, 0)), (-0.182, -0.973, 1.031), (0.447, -0.872, 0.2),
      edge=(0.0, 0.0, 1.0), pole_r=(-0.92, 0.29, -0.26), pole_l=(0.08, 0.98, 0.19),
      arm=free((0, -10, 0), (40, -46, 0), (-14, 0, 0))),
    K((-0.02, -0.08, 0.08, 2, 0, -24), ((8, 0, -10), (4, 0, -12), (2, 0, 10), (-6, 0, 14)),
      F((0.16, 0.18, 26, 26), (-0.16, -0.56, 12, 0)), (-0.26, -0.42, 1.02), (0.32, -0.84, 0.44),
      edge=(0.0, 0.0, 1.0), arm=free((0, -4, 0), (12, -26, 0), (-46, 0, 10))),
    K((0.001, 0.014, 0.123, 0, 0, -30), ((0, 0, -14), (-2, 0, -23.1), (2, 0, 14), (-4, 0, 16)),
      F((0.16, 0.18, 26, 26), (-0.16, -0.56, 12, 0)), (-0.352, 0.06, 1.275), (0.524, -0.815, 0.247),
      edge=(0.0, 0.0, 1.0), pole_r=(0.19, 0.98, 0.1), pole_l=(0.41, 0.32, -0.85),
      arm=free((0, -6, 0), (24, -32, 0), (-64, 0, 10))),
    K((-0.025, -0.207, 0.181, 4, 0, -34), ((10, 0, -12), (6, 0, 2.6), (-6, 0, 14), (-12, 0, 18)),
      F((0.16, 0.18, 26, 26), (-0.16, -0.56, 12, 0)), (-0.162, -0.982, 1.349), (0.641, -0.706, 0.303),
      edge=(0.0, 0.0, 1.0), pole_r=(-0.68, 0.19, -0.71), pole_l=(0.92, -0.17, -0.35),
      arm=free((0, -10, 0), (46, -50, 0), (-10, 0, 0))),
]
SWORD_THRUST_F = [
    K((0.0, 0.02, 0.036, 0, 0, -25), ((5.1, 0, -7.5), (3.4, 0, -9), (2, 0, 10), (-6, 4, 14)),
      F((0.12, 0.18, 22, 0), (-0.105, -0.16, 12, 0)), (-0.202, -0.3, 0.98), (0.3, -0.8, 0.52), edge=(0.0, 0.0, 1.0),
      arm=free((0, -2, 0), (6, -13.2, 0), (-46, 0, 10))),
    K((0.024, 0.08, 0.063, 0, 0, -40), ((1.7, 0, -10.5), (0, 0, -12), (2, 0, 16), (-4, 4, 18)),
      F((0.12, 0.18, 22, 0), (-0.105, -0.16, 12, 0)), (-0.258, 0.12, 0.97), (0.3, -0.9, 0.3), edge=(0.0, 0.0, 1.0),
      pole_r=(-0.7, 0.6, -0.3), arm=free((0, -3, 0), (20, -16.5, 0), (-66, 0, 10))),
    K((0.031, -0.249, 0.148, 4, 0, -45), ((10.2, 0, -9), (6.8, 0, -5.3), (-4, 0, 16), (-10, 4, 20)),
      F((0.12, 0.18, 30, 26), (-0.12, -0.56, 16, 0)), (-0.181, -0.975, 1.03), (0.428, -0.869, 0.249),
      edge=(0.0, 0.0, 1.0), pole_r=(-0.85, 0.45, -0.27), pole_l=(0.06, 0.9, 0.44),
      arm=free((0, -5, 0), (40, -25.3, 0), (-20, 0, 0))),
    K((-0.024, -0.08, 0.072, 2, 0, -30), ((6.8, 0, -7.5), (3.4, 0, -9), (2, 0, 10), (-6, 4, 14)),
      F((0.12, 0.18, 30, 26), (-0.12, -0.56, 16, 0)), (-0.239, -0.42, 1.02), (0.32, -0.84, 0.44),
      edge=(0.0, 0.0, 1.0), arm=free((0, -2, 0), (12, -14.3, 0), (-52, 0, 10))),
    K((0.005, -0.01, 0.137, 0, 0, -37.5), ((0, 0, -10.5), (-1.7, 0, -14.8), (2, 0, 14), (-4, 4, 16)),
      F((0.12, 0.18, 30, 26), (-0.12, -0.56, 16, 0)), (-0.321, 0.042, 1.256), (0.53, -0.82, 0.216),
      edge=(0.0, 0.0, 1.0), pole_r=(0.37, 0.91, -0.2), pole_l=(0.21, 0.41, -0.89),
      arm=free((0, -3, 0), (24, -17.6, 0), (-70, 0, 10))),
    K((-0.002, -0.18, 0.185, 4, 0, -42.5), ((8.5, 0, -9), (5.1, 0, 4.2), (-6, 0, 14), (-12, 4, 18)),
      F((0.12, 0.18, 30, 26), (-0.12, -0.56, 16, 0)), (-0.163, -0.983, 1.346), (0.6, -0.76, 0.249),
      edge=(0.0, 0.0, 1.0), pole_r=(-0.52, 0.21, -0.83), pole_l=(0.89, -0.01, -0.45),
      arm=free((0, -5, 0), (46, -27.5, 0), (-16, 0, 0))),
]

# The backhand: from the guard the blade is drawn across the body to the left shoulder, then cut out to the right,
# level, backhand; carried on up over the right shoulder, and cut down across the body to the left hip
_BACK_FEET = F((0.18, -0.10, 22, 0), (-0.16, 0.14, 10, 0))
SWORD_BACKHAND_M = [
    K((0.0, 0.0, 0.05, 0, 0, -10), ((6, 0, -6), (4, 0, -8), (2, 0, 6), (-6, 0, 8)),
      F((0.18, -0.1, 22, 0), (-0.16, 0.14, 10, 0)), (-0.22, -0.3, 0.99), (0.2, -0.82, 0.54), axis=(0.0, 0.0, -1.0),
      arm=free((0, -4, 0), (6, -22, 0), (-40, 0, 10))),
    K((0.033, 0.051, 0.044, 0, 0, 24), ((4, 0, 14), (2, 0, 8.4), (0, 0, -16), (-6, 0, -16)),
      F((0.18, -0.1, 22, 0), (-0.16, 0.14, 10, 0)), (0.201, -0.157, 1.196), (0.461, 0.593, 0.66),
      axis=(0.0, 0.0, -1.0), pole_r=(-0.82, -0.02, 0.57), pole_l=(-0.01, 0.3, 0.95),
      arm=free((0, -4, 0), (-10, -30, 0), (-30, 0, 10))),
    K((-0.04, -0.06, 0.1, 4, 0, -26), ((8, 0, -16), (4, 0, -20), (0, 0, 18), (-8, 0, 20)),
      F((0.18, -0.1, 22, 0), (-0.16, 0.14, 10, 0)), (-0.44, -0.46, 1.14), (-0.78, -0.58, 0.12),
      axis=(0.0, 0.0, -1.0), pole_r=(-0.2, 0.6, -0.8), arm=free((0, -10, 0), (24, -50, 0), (-20, 0, 10))),
    K((-0.05, 0.0, 0.08, 2, 0, -34), ((4, 0, -18), (2, 0, -22), (0, 0, 20), (-8, 0, 22)),
      F((0.18, -0.1, 22, 0), (-0.16, 0.14, 10, 0)), (-0.51, -0.12, 1.34), (-0.62, 0.34, 0.7), axis=(0.0, 0.0, -1.0),
      pole_r=(-0.2, 0.6, -0.8), arm=free((0, -8, 0), (30, -44, 0), (-30, 0, 10))),
    K((-0.021, 0.054, 0.09, 0, 0, -28), ((-2, 0, -14), (-4, 0, -21.9), (2, 0, 14), (-4, 0, 16)),
      F((0.18, -0.1, 22, 0), (-0.16, 0.14, 10, 0)), (-0.334, 0.052, 1.555), (-0.042, 0.747, 0.664),
      axis=(1.0, 0.4, 0.3), pole_r=(-0.9, 0.13, 0.41), pole_l=(0.56, -0.13, 0.82),
      arm=free((0, -6, 0), (20, -30, 0), (-50, 0, 10))),
    K((0.032, -0.061, 0.124, 4, 0, 14), ((14, 0, 10), (10, 0, 8.7), (-4, 0, -8), (-10, 0, -8)),
      F((0.18, -0.1, 22, 0), (-0.16, 0.14, 10, 0)), (0.062, -0.6, 0.793), (0.737, -0.515, -0.439),
      axis=(1.0, 0.4, 0.3), pole_r=(0.15, -0.79, -0.59), pole_l=(0.69, -0.31, 0.65),
      arm=free((0, -6, 0), (-6, -30, 0), (-30, 0, 10))),
]
SWORD_BACKHAND_F = [
    K((0.0, 0.0, 0.045, 0, 0, -12.5), ((5.1, 0, -4.5), (3.4, 0, -6), (2, 0, 6), (-6, 4, 8)),
      F((0.135, -0.1, 26, 0), (-0.12, 0.14, 14, 0)), (-0.202, -0.3, 0.99), (0.2, -0.82, 0.54), axis=(0.0, 0.0, -1.0),
      arm=free((0, -2, 0), (6, -12.1, 0), (-46, 0, 10))),
    K((0.04, 0.051, 0.039, 0, 0, 30), ((3.4, 0, 10.5), (1.7, 0, 0.8), (0, 0, -16), (-6, 4, -16)),
      F((0.135, -0.1, 26, 0), (-0.12, 0.14, 14, 0)), (0.186, -0.151, 1.199), (0.407, 0.594, 0.694),
      axis=(0.0, 0.0, -1.0), pole_r=(-0.93, -0.04, 0.36), pole_l=(-0.01, 0.3, 0.95),
      arm=free((0, -2, 0), (-10, -16.5, 0), (-36, 0, 10))),
    K((-0.048, -0.06, 0.09, 4, 0, -32.5), ((6.8, 0, -12), (3.4, 0, -15), (0, 0, 18), (-8, 4, 20)),
      F((0.135, -0.1, 26, 0), (-0.12, 0.14, 14, 0)), (-0.405, -0.46, 1.14), (-0.78, -0.58, 0.12),
      axis=(0.0, 0.0, -1.0), pole_r=(-0.14, 0.6, -0.8), arm=free((0, -5, 0), (24, -27.5, 0), (-26, 0, 10))),
    K((-0.06, 0.0, 0.072, 2, 0, -42.5), ((3.4, 0, -13.5), (1.7, 0, -16.5), (0, 0, 20), (-8, 4, 22)),
      F((0.135, -0.1, 26, 0), (-0.12, 0.14, 14, 0)), (-0.469, -0.12, 1.34), (-0.62, 0.34, 0.7),
      axis=(0.0, 0.0, -1.0), pole_r=(-0.14, 0.6, -0.8), arm=free((0, -4, 0), (30, -24.2, 0), (-36, 0, 10))),
    K((-0.025, 0.054, 0.081, 0, 0, -35), ((-1.7, 0, -10.5), (-3.4, 0, -16.4), (2, 0, 14), (-4, 4, 16)),
      F((0.135, -0.1, 26, 0), (-0.12, 0.14, 14, 0)), (-0.307, 0.052, 1.555), (-0.042, 0.747, 0.664),
      axis=(1.0, 0.4, 0.3), pole_r=(-0.63, 0.13, 0.41), pole_l=(0.39, -0.13, 0.82),
      arm=free((0, -3, 0), (20, -16.5, 0), (-56, 0, 10))),
    K((0.038, -0.061, 0.111, 4, 0, 17.5), ((11.9, 0, 7.5), (8.5, 0, 6.5), (-4, 0, -8), (-10, 4, -8)),
      F((0.135, -0.1, 26, 0), (-0.12, 0.14, 14, 0)), (0.057, -0.6, 0.793), (0.737, -0.515, -0.439),
      axis=(1.0, 0.4, 0.3), pole_r=(0.1, -0.79, -0.59), pole_l=(0.48, -0.31, 0.65),
      arm=free((0, -3, 0), (-6, -16.5, 0), (-36, 0, 10))),
]

# ---- the two-handed weapon: the axe, a flail, a warhammer -----------------------------------------------------
# The chop: raised over the head, cocked back behind it, the back arched; brought straight down in front onto the
# blow, the knees giving under it; on down to the ground, pulled up at the right side and raised again
_CHOP_FEET = F((0.16, -0.16, 18, 0), (-0.17, 0.14, 12, 0))
CHOP = (1.0, 0.0, 0.0)   # the chop's arc turns about the body's left: up, ahead, down
AXE_CHOP_M = [
    K((0.004, 0.038, 0.061, 0, 0, -6), ((-4, 0, -4), (-6, 0, -10.6), (-4, 0, 4), (2, 0, 4)),
      F((0.16, -0.16, 18, 0), (-0.17, 0.14, 12, 0)), (-0.061, -0.023, 1.77), (0.126, 0.633, 0.764),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(-0.52, 0.37, -0.78), pole_l=(0.8, 0.24, -0.55)),
    K((0.022, 0.092, 0.061, -4, 0, -8), ((-10, 0, -4), (-8, 0, -1.9), (-6, 0, 4), (4, 0, 4)),
      F((0.16, -0.16, 18, 0), (-0.17, 0.14, 12, 0)), (-0.017, 0.089, 1.738), (-0.128, 0.904, 0.408),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(-0.89, 0.32, -0.32), pole_l=(0.27, 0.12, 0.95)),
    K((-0.026, -0.096, 0.129, 6, 0, -4), ((14, 0, -2), (10, 0, -18.6), (-8, 0, 2), (-14, 0, 2)),
      F((0.16, -0.16, 18, 0), (-0.17, 0.14, 12, 0)), (-0.069, -0.512, 1.018), (0.261, -0.956, 0.132),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(-0.69, -0.52, -0.5), pole_l=(-0.17, 0.48, 0.86)),
    K((-0.053, -0.066, 0.153, 10, 0, -4), ((20, 0, -2), (14, 0, -9.1), (-12, 0, 2), (-18, 0, 2)),
      F((0.16, -0.16, 18, 0), (-0.17, 0.14, 12, 0)), (-0.025, -0.425, 0.703), (0.094, -0.65, -0.754),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(-0.2, 0.93, 0.3), pole_l=(0.91, 0.1, -0.4)),
    K((0.0, -0.04, 0.1, 4, 0, -14), ((8, 0, -6), (6, 0, -8), (-4, 0, 6), (-8, 0, 6)),
      F((0.16, -0.16, 18, 0), (-0.17, 0.14, 12, 0)), (-0.24, -0.26, 1.06), (-0.34, -0.32, 0.88),
      axis=(0.0, -1.0, 0.0), left=0.2),
    K((0.034, 0.043, 0.053, 0, 0, -8), ((-4, 0, -4), (-6, 0, -11.3), (-4, 0, 4), (2, 0, 4)),
      F((0.16, -0.16, 18, 0), (-0.17, 0.14, 12, 0)), (-0.12, -0.102, 1.679), (0.228, 0.599, 0.767),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(-0.31, 0.41, -0.85), pole_l=(-0.64, -0.7, 0.32)),
]
AXE_CHOP_F = [
    K((0.007, 0.061, 0.067, 0, 0, -7.5), ((-3.4, 0, -3), (-5.1, 0, -9.5), (-4, 0, 4), (2, 4, 4)),
      F((0.12, -0.16, 22, 0), (-0.128, 0.14, 16, 0)), (-0.055, -0.023, 1.762), (0.168, 0.619, 0.767),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(-0.44, 0.32, -0.84), pole_l=(0.69, 0.17, -0.7)),
    K((0.029, 0.119, 0.04, -4, 0, -10), ((-8.5, 0, -3), (-6.8, 0, -1.4), (-6, 0, 4), (4, 4, 4)),
      F((0.12, -0.16, 22, 0), (-0.128, 0.14, 16, 0)), (-0.01, 0.103, 1.742), (0.005, 0.906, 0.423),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(-0.62, 0.32, -0.32), pole_l=(0.21, 0.31, 0.93)),
    K((-0.02, -0.095, 0.094, 6, 0, -5), ((11.9, 0, -1.5), (8.5, 0, -20), (-8, 0, 2), (-14, 4, 2)),
      F((0.12, -0.16, 22, 0), (-0.128, 0.14, 16, 0)), (-0.069, -0.516, 1.014), (0.38, -0.925, 0.011),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(0.2, -0.82, -0.53), pole_l=(0.6, 0.21, 0.77)),
    K((-0.064, -0.066, 0.137, 10, 0, -5), ((17, 0, -1.5), (11.9, 0, -6.9), (-12, 0, 2), (-18, 4, 2)),
      F((0.12, -0.16, 22, 0), (-0.128, 0.14, 16, 0)), (-0.023, -0.425, 0.703), (0.094, -0.65, -0.754),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(-0.14, 0.93, 0.3), pole_l=(0.64, 0.1, -0.4)),
    K((0.0, -0.04, 0.09, 4, 0, -17.5), ((6.8, 0, -4.5), (5.1, 0, -6), (-4, 0, 6), (-8, 4, 6)),
      F((0.12, -0.16, 22, 0), (-0.128, 0.14, 16, 0)), (-0.221, -0.26, 1.06), (-0.34, -0.32, 0.88),
      axis=(0.0, -1.0, 0.0), left=0.2),
    K((0.042, 0.07, 0.025, 0, 0, -10), ((-3.4, 0, -3), (-5.1, 0, -7.6), (-4, 0, 4), (2, 4, 4)),
      F((0.12, -0.16, 22, 0), (-0.128, 0.14, 16, 0)), (-0.125, -0.109, 1.675), (0.202, 0.602, 0.772),
      axis=(1.0, 0.0, 0.0), left=0.2, pole_r=(-0.46, 0.26, -0.85), pole_l=(-0.51, -0.86, -0.09)),
]

# The sweep: drawn back past the right hip, the trunk wound round to the right; swept level across in front onto
# the blow, the trunk unwinding; carried on round to the left, brought up before the body and back to the right
SWEEP = (0.0, 0.0, 1.0)   # the sweep's arc turns about up: from the right, ahead, round to the left
_SWEEP_FEET = F((0.22, -0.16, 22, 0), (-0.22, 0.14, 14, 0))
AXE_SWEEP_M = [
    K((-0.05, 0.047, 0.109, 0, 0, -20), ((4, 0, -14), (2, 0, -24.8), (0, 0, 16), (-6, 0, 18)),
      F((0.22, -0.16, 22, 0), (-0.22, 0.14, 14, 0)), (-0.367, 0.115, 1.068), (-0.56, 0.591, 0.581),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.42, 0.49, -0.76), pole_l=(0.28, -0.93, 0.26)),
    K((-0.092, 0.083, 0.097, 0, 0, -28), ((2, 0, -20), (0, 0, -49), (0, 0, 22), (-6, 0, 24)),
      F((0.22, -0.16, 22, 0), (-0.22, 0.14, 14, 0)), (-0.408, 0.267, 1.053), (-0.351, 0.729, 0.587),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.2, 0.3, -0.93), pole_l=(0.4, 0.4, -0.8)),
    K((0.007, -0.093, 0.108, 6, 0, 6), ((10, 0, 6), (6, 0, -18.4), (-4, 0, -6), (-10, 0, -8)),
      F((0.22, -0.16, 22, 0), (-0.22, 0.14, 14, 0)), (-0.115, -0.543, 0.895), (0.535, -0.837, 0.115),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.5, 0.2, -0.85), pole_l=(0.4, 0.1, -0.9)),
    K((0.048, -0.038, 0.108, 4, 0, 26), ((8, 0, 18), (4, 0, 12.4), (-2, 0, -18), (-8, 0, -20)),
      F((0.22, -0.16, 22, 0), (-0.22, 0.14, 14, 0)), (0.321, -0.327, 0.912), (0.877, 0.418, 0.238),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.57, -0.69, -0.45), pole_l=(0.7, 0.2, -0.7)),
    K((0.02, -0.02, 0.08, 2, 0, 6), ((4, 0, 4), (2, 0, 4), (0, 0, -4), (-6, 0, -4)),
      F((0.22, -0.16, 22, 0), (-0.22, 0.14, 14, 0)), (0.0, -0.34, 1.2), (0.2, -0.34, 0.92), axis=(0.0, 0.0, 1.0),
      left=0.2),
    K((-0.028, 0.034, 0.008, 0, 0, -14), ((2, 0, -10), (0, 0, -10.9), (0, 0, 12), (-6, 0, 12)),
      F((0.22, -0.16, 22, 0), (-0.22, 0.14, 14, 0)), (-0.279, -0.017, 1.271), (-0.308, 0.141, 0.941),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.03, 0.96, -0.28), pole_l=(-0.61, -0.06, 0.79)),
]
AXE_SWEEP_F = [
    K((-0.08, 0.067, 0.116, 0, 0, -25), ((3.4, 0, -10.5), (1.7, 0, -20.1), (0, 0, 16), (-6, 4, 18)),
      F((0.165, -0.16, 26, 0), (-0.165, 0.14, 18, 0)), (-0.353, 0.07, 1.074), (-0.562, 0.581, 0.589),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.19, 0.5, -0.84), pole_l=(-0.03, -0.89, 0.46)),
    K((-0.088, 0.109, 0.08, 0, 0, -35), ((1.7, 0, -15), (0, 0, -40.6), (0, 0, 22), (-6, 4, 24)),
      F((0.165, -0.16, 26, 0), (-0.165, 0.14, 18, 0)), (-0.395, 0.259, 1.063), (-0.359, 0.82, 0.445),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.2, 0.3, -0.93), pole_l=(0.4, 0.4, -0.8)),
    K((-0.001, -0.143, 0.095, 6, 0, 7.5), ((8.5, 0, 4.5), (5.1, 0, -13.3), (-4, 0, -6), (-10, 4, -8)),
      F((0.165, -0.16, 26, 0), (-0.165, 0.14, 18, 0)), (-0.115, -0.532, 0.888), (0.494, -0.864, 0.094),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.5, 0.2, -0.85), pole_l=(0.4, 0.1, -0.9)),
    K((0.058, -0.038, 0.097, 4, 0, 32.5), ((6.8, 0, 13.5), (3.4, 0, 9.3), (-2, 0, -18), (-8, 4, -20)),
      F((0.165, -0.16, 26, 0), (-0.165, 0.14, 18, 0)), (0.296, -0.327, 0.912), (0.877, 0.418, 0.238),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.4, -0.69, -0.45), pole_l=(0.7, 0.2, -0.7)),
    K((0.024, -0.02, 0.072, 2, 0, 7.5), ((3.4, 0, 3), (1.7, 0, 3), (0, 0, -4), (-6, 4, -4)),
      F((0.165, -0.16, 26, 0), (-0.165, 0.14, 18, 0)), (0.0, -0.34, 1.2), (0.2, -0.34, 0.92), axis=(0.0, 0.0, 1.0),
      left=0.2),
    K((-0.051, 0.033, 0.0, 0, 0, -17.5), ((1.7, 0, -7.5), (0, 0, -6.8), (0, 0, 12), (-6, 4, 12)),
      F((0.165, -0.16, 26, 0), (-0.165, 0.14, 18, 0)), (-0.261, -0.025, 1.273), (-0.325, 0.124, 0.938),
      axis=(0.0, 0.0, 1.0), left=0.2, pole_r=(-0.05, 0.75, -0.65), pole_l=(-0.48, -0.05, 0.87)),
]

# ---- the staff ----------------------------------------------------------------------------------------------
# The thrust: held as a spear, the right fist back and the left forward; drawn back, driven out, and lunged into a
# jab at the chest; then a jab low, at the legs
_STAFF_FEET = F((0.15, -0.20, 16, 0), (-0.15, 0.14, 12, 0))
STAFF_THRUST_M = [
    K((0.043, -0.007, 0.045, 0, 0, -16), ((6, 0, -8), (4, 0, -9.7), (0, 0, 8), (-6, 0, 10)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.184, 0.067, 0.97), (0.254, -0.822, 0.51),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.42, -0.1, -0.9), pole_l=(0.96, -0.05, -0.28)),
    K((0.034, 0.085, 0.088, 0, 0, -24), ((2, 0, -12), (0, 0, -14.9), (0, 0, 12), (-4, 0, 14)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.206, 0.347, 1.004), (0.116, -0.932, 0.345),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.43, -0.61, 0.67), pole_l=(0.94, -0.35, 0.04)),
    K((0.034, -0.041, 0.069, 2, 0, -20), ((6, 0, -10), (4, 0, -15.8), (0, 0, 10), (-6, 0, 12)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.182, 0.038, 1.008), (0.386, -0.921, 0.05),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.55, -0.47, -0.69), pole_l=(0.87, -0.19, 0.45)),
    K((-0.026, -0.156, 0.101, 6, 0, -22), ((12, 0, -10), (8, 0, -9.4), (-4, 0, 12), (-10, 0, 14)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.115, -0.563, 0.998), (0.47, -0.87, 0.148),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.47, -0.86, -0.19), pole_l=(0.26, 0.92, -0.29)),
    K((-0.011, -0.058, 0.08, 2, 0, -18), ((6, 0, -8), (4, 0, -16.2), (0, 0, 8), (-6, 0, 10)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.16, -0.126, 0.958), (0.332, -0.943, -0.009),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.87, -0.01, 0.48), pole_l=(0.8, 0.03, -0.6)),
    K((0.001, -0.175, 0.135, 8, 0, -20), ((14, 0, -8), (10, 0, -12.5), (-6, 0, 10), (-12, 0, 12)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.139, -0.435, 0.792), (0.361, -0.881, -0.305),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.44, -0.62, -0.64), pole_l=(0.59, -0.66, -0.47)),
]
STAFF_THRUST_F = [
    K((0.051, -0.007, 0.041, 0, 0, -20), ((5.1, 0, -6), (3.4, 0, -7.3), (0, 0, 8), (-6, 4, 10)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.169, 0.067, 0.97), (0.254, -0.822, 0.51),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.29, -0.1, -0.9), pole_l=(0.67, -0.05, -0.28)),
    K((0.04, 0.085, 0.079, 0, 0, -30), ((1.7, 0, -9), (0, 0, -11.2), (0, 0, 12), (-4, 4, 14)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.19, 0.347, 1.004), (0.116, -0.932, 0.345),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.3, -0.61, 0.67), pole_l=(0.66, -0.35, 0.04)),
    K((0.04, -0.041, 0.062, 2, 0, -25), ((5.1, 0, -7.5), (3.4, 0, -11.8), (0, 0, 10), (-6, 4, 12)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.167, 0.038, 1.008), (0.386, -0.921, 0.05),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.39, -0.47, -0.69), pole_l=(0.61, -0.19, 0.45)),
    K((-0.031, -0.156, 0.091, 6, 0, -27.5), ((10.2, 0, -7.5), (6.8, 0, -7), (-4, 0, 12), (-10, 4, 14)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.106, -0.563, 0.998), (0.47, -0.87, 0.148),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.33, -0.86, -0.19), pole_l=(0.18, 0.92, -0.29)),
    K((-0.013, -0.058, 0.072, 2, 0, -22.5), ((5.1, 0, -6), (3.4, 0, -12.1), (0, 0, 8), (-6, 4, 10)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.147, -0.126, 0.958), (0.332, -0.943, -0.009),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.61, -0.01, 0.48), pole_l=(0.56, 0.03, -0.6)),
    K((0.002, -0.175, 0.122, 8, 0, -25), ((11.9, 0, -6), (8.5, 0, -9.4), (-6, 0, 10), (-12, 4, 12)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.124, -0.439, 0.788), (0.437, -0.864, -0.251),
      edge=(1.0, 0.3, 0.0), pole_r=(-0.33, -0.68, -0.66), pole_l=(0.43, -0.79, -0.44)),
]

# The overhead: raised in both fists, cocked back over the head, brought down in front onto the knob's blow; up to
# the right and cut down across to the left
STAFF_OVERHEAD_M = [
    K((0.043, -0.007, 0.045, 0, 0, -16), ((6, 0, -8), (4, 0, -9.7), (0, 0, 8), (-6, 0, 10)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.184, 0.067, 0.97), (0.254, -0.822, 0.51),
      axis=(1.0, 0.0, 0.0), pole_r=(-0.42, -0.1, -0.9), pole_l=(0.96, -0.05, -0.28)),
    K((0.046, 0.077, 0.049, -2, 0, -10), ((0, 0, -6), (-2, 0, -9.1), (-2, 0, 6), (0, 0, 6)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.226, 0.022, 1.288), (0.379, -0.459, 0.803),
      axis=(1.0, 0.0, 0.0), pole_r=(-0.48, 0.37, -0.79), pole_l=(-0.49, -0.6, 0.64)),
    K((0.01, 0.028, 0.037, -4, 0, -8), ((-8, 0, -4), (-8, 0, -4.9), (-6, 0, 4), (2, 0, 4)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.165, -0.134, 1.572), (0.293, 0.639, 0.711),
      axis=(1.0, 0.0, 0.0), pole_r=(-0.33, 0.57, -0.75), pole_l=(0.68, 0.6, 0.43)),
    K((-0.005, -0.094, 0.139, 6, 0, -8), ((14, 0, -4), (10, 0, -5.5), (-8, 0, 4), (-14, 0, 4)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.095, -0.412, 0.98), (0.184, -0.969, 0.165),
      axis=(1.0, 0.0, 0.0), pole_r=(-0.84, -0.17, 0.51), pole_l=(0.59, 0.41, -0.7)),
    K((0.004, -0.029, 0.054, 0, 0, -18), ((4, 0, -10), (2, 0, -9.5), (0, 0, 10), (-6, 0, 12)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.208, -0.053, 1.168), (-0.24, -0.387, 0.89),
      axis=(0.6, -0.6, 0.5), pole_r=(-0.7, 0.2, -0.2), pole_l=(0.33, -0.78, -0.53)),
    K((0.005, -0.163, 0.133, 6, 0, 4), ((12, 0, 6), (8, 0, -0.4), (-4, 0, -6), (-10, 0, -6)),
      F((0.15, -0.2, 16, 0), (-0.15, 0.14, 12, 0)), (-0.054, -0.382, 0.855), (0.699, -0.7, -0.149),
      axis=(0.6, -0.6, 0.5), pole_r=(-0.44, -0.64, -0.63), pole_l=(-0.9, 0.04, 0.43)),
]
STAFF_OVERHEAD_F = [
    K((0.051, -0.007, 0.041, 0, 0, -20), ((5.1, 0, -6), (3.4, 0, -7.3), (0, 0, 8), (-6, 4, 10)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.169, 0.067, 0.97), (0.254, -0.822, 0.51),
      axis=(1.0, 0.0, 0.0), pole_r=(-0.29, -0.1, -0.9), pole_l=(0.67, -0.05, -0.28)),
    K((0.039, 0.057, 0.039, -2, 0, -12.5), ((0, 0, -4.5), (-1.7, 0, -6.2), (-2, 0, 6), (0, 4, 6)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.21, 0.028, 1.263), (0.418, -0.465, 0.78),
      axis=(1.0, 0.0, 0.0), pole_r=(-0.45, 0.44, -0.63), pole_l=(-0.64, -0.5, 0.59)),
    K((0.02, 0.039, 0.043, -4, 0, -10), ((-6.8, 0, -3), (-6.8, 0, -3.7), (-6, 0, 4), (2, 4, 4)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.21, -0.109, 1.567), (0.157, 0.41, 0.898),
      axis=(1.0, 0.0, 0.0), pole_r=(-0.71, 0.32, -0.63), pole_l=(0.77, 0.33, 0.55)),
    K((-0.007, -0.101, 0.142, 6, 0, -10), ((11.9, 0, -3), (8.5, 0, -0.2), (-8, 0, 4), (-14, 4, 4)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.08, -0.426, 1.006), (0.146, -0.94, 0.308),
      axis=(1.0, 0.0, 0.0), pole_r=(-0.78, -0.25, 0.57), pole_l=(0.39, 0.36, -0.85)),
    K((0.014, -0.025, 0.046, 0, 0, -22.5), ((3.4, 0, -7.5), (1.7, 0, -7.1), (0, 0, 10), (-6, 4, 12)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.183, -0.053, 1.17), (-0.209, -0.366, 0.907),
      axis=(0.6, -0.6, 0.5), pole_r=(-0.7, 0.2, -0.2), pole_l=(0.2, -0.68, -0.7)),
    K((0.007, -0.163, 0.119, 6, 0, 5), ((10.2, 0, 4.5), (6.8, 0, -0.3), (-4, 0, -6), (-10, 4, -6)),
      F((0.112, -0.2, 20, 0), (-0.112, 0.14, 16, 0)), (-0.05, -0.382, 0.855), (0.699, -0.7, -0.149),
      axis=(0.6, -0.6, 0.5), pole_r=(-0.31, -0.64, -0.63), pole_l=(-0.63, 0.04, 0.43)),
]

# each animation's turn in each view, degrees past the view's own: Daggerfall turns its fighters view by view so a blow
# crosses the picture, never coming end on at the eye; one turn a view, so a planted foot stays planted
TURN = {'attack_sword_thrust': (20, -30, 0, 0, 20), 'attack_sword_backhand': (0, 0, 5, -35, 0),
        'attack_axe_chop': (20, -10, 0, 0, 30), 'attack_axe_sweep': (15, -30, 0, 0, 15),
        'attack_staff_thrust': (25, -20, 0, 0, 25), 'attack_staff_overhead': (25, -35, 0, 0, 30)}

KEYS = {
    'attack_sword_thrust': {'male': SWORD_THRUST_M, 'female': SWORD_THRUST_F},
    'attack_sword_backhand': {'male': SWORD_BACKHAND_M, 'female': SWORD_BACKHAND_F},
    'attack_axe_chop': {'male': AXE_CHOP_M, 'female': AXE_CHOP_F},
    'attack_axe_sweep': {'male': AXE_SWEEP_M, 'female': AXE_SWEEP_F},
    'attack_staff_thrust': {'male': STAFF_THRUST_M, 'female': STAFF_THRUST_F},
    'attack_staff_overhead': {'male': STAFF_OVERHEAD_M, 'female': STAFF_OVERHEAD_F},
}

ANIMS = {a: keyed(a) for a in ATTACKS}
poses.ANIMS.update(ANIMS)
