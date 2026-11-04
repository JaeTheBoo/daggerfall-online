"""The medium fighter's keyed poses: walk (4), attack (6), hurt (1), idle (1) and bow (4) frames, as the classic
class sprites' records hold them, and the forge's own past them (`OWN`): death (5) and the body fallen (1), parry
(3), war cry (4) and a breathing idle (4). One animation serves all five views; the view only turns the body.

Rotations are degrees about the joint's rest axes (+X left, +Y back, +Z up): a thigh or arm swings forward on -X,
a knee bends on +X, an elbow on -X, the trunk leans forward on +X; a left limb spreads out on -Y, a right on +Y.
Points given in body space are in the root's frame: the ground under the body, facing -Y."""
import json
import math
import os

from mathutils import Matrix, Vector

from gear import SWORD_TIP, bow_tips
from rig import Pose, reach, rest, solve_arm

# A frame's fitted adjustment (fit.py): joint rotations added to its keys ('rot'), the body's turn ('turn'), the axe
# grip and haft ('grip', 'haft', body space), the attack's fist and axe head on screen ('fist', 'head'), the axe's
# roll about its haft in degrees ('roll'), the fist's place along it ('slide', metres), and each solved elbow's
# swivel ('elbow_L', 'elbow_R', degrees), and the bow's draw ('draw', metres). Keyed '<anim>:<view>:<frame>'.
FIT = {}
WEAPON = ['axe']   # the weapon the spec names (load_spec): an axe or a long sword, both held in two hands to strike
# a record whose frames run in another order than the keys': (anim, view) -> the keyed frame each of its frames takes
KEYS = {}
_adj = {}
_gap = [0.0]   # metres the second hand on the axe falls short of the haft, this frame (pose_for gives it as 'gap')


def load_fit(path):
    FIT.clear()
    if os.path.exists(path):
        FIT.update(json.load(open(path)))


def load_spec(spec):
    """Each record's `keys`: Daggerfall's woman steps off on another foot in some views, so her frame takes another
    keyed frame there. A record without them takes its own frames' keys."""
    KEYS.clear()
    WEAPON[0] = spec.get('weapon', 'axe')
    for rec in spec['records']:
        if rec.get('keys'):
            KEYS[(rec['anim'], rec['view'])] = list(rec['keys'])


def _plus(a, key):
    d = _adj.get(key)
    return Vector(a) + Vector(d) if d else Vector(a)

SOLE = [Vector((0, 0.04, -0.085)), Vector((0, -0.13, -0.08)), Vector((0, -0.19, -0.075))]
FIST = 0.075   # wrist to the middle of a closed fist


# the cloth that swings with the legs, rigid on the pelvis: each panel toward the front (-1) or the back (1), and the
# share of a thigh's swing it takes. A thigh swung forward lifts the front panel; one swung back pushes the back
CLOTH = {'loin_front': -1.0, 'loin_back': 1.0}
CLOTH_SWING = 0.55


def hinge(co):
    """A hanging panel's hinge: the middle of its top edge, in its own coordinates."""
    import numpy as np
    co = np.asarray(co)
    top = co[:, 2].max()
    return (0.0, float(co[co[:, 2] > top - 0.01, 1].mean()), float(top))


def cloth(name, W, at):
    """The turn a cloth panel takes about its hinge `at` (its own coordinates) for the thighs in `W`, the joints'
    world matrices: a 4x4 to lay after its joint's. None for a part that does not swing."""
    import numpy as np
    side = CLOTH.get(name)
    if side is None:
        return None
    P = np.linalg.inv(np.array(W['pelvis']))
    swings = []
    for s in 'LR':
        hip = (P @ np.array(W[f'thigh_{s}']))[:3, 3]
        knee = (P @ np.array(W[f'shin_{s}']))[:3, 3]
        d = knee - hip
        swings.append(math.atan2(-d[1], -d[2]))   # the thigh's swing forward from hanging straight down
    a = max(0.0, max(swings) if side < 0 else -min(swings)) * CLOTH_SWING
    th = a * (1.0 if side > 0 else -1.0)   # about +X: the panel's foot toward the back for the back panel
    c, sn = math.cos(th), math.sin(th)
    R = np.array([[1, 0, 0, 0], [0, c, -sn, 0], [0, sn, c, 0], [0, 0, 0, 1.0]])
    T, Ti = np.eye(4), np.eye(4)
    T[:3, 3], Ti[:3, 3] = at, [-v for v in at]
    return T @ R @ Ti


def frame_matrix(origin, z_dir, x_dir):
    z = Vector(z_dir).normalized()
    x = Vector(x_dir)
    x = (x - x.project(z)).normalized()
    y = z.cross(x)
    m = Matrix((x, y, z)).transposed().to_4x4()
    m.translation = Vector(origin)
    return m


def root_matrix(pose):
    return pose.world()['root']


def grounded(pose):
    """Lower or lift the root so the lowest sole point touches the ground."""
    W = pose.world()
    low = min((W[f'foot_{s}'] @ p).z for s in 'LR' for p in SOLE)
    pose.root_loc.z -= low
    return pose


def _along(j, child, t, r):
    """A probe a share `t` of the way down joint `j`'s segment toward `child`'s head, `r` metres round."""
    return (j, (rest(child) - rest(j)) * t, r)


# the body's bulk as spheres on its joints (joint, offset from its head at rest, radius): what touches the ground
# when the body is down on a knee or lying, as no sole does
BULK = [('head', Vector((0, -0.03, 0.12)), 0.12), ('neck', Vector((0, 0, 0.02)), 0.07),
        ('chest', Vector((0, 0.01, 0.08)), 0.15), ('spine', Vector((0, 0.01, 0.06)), 0.13),
        ('pelvis', Vector((0, 0.01, -0.03)), 0.13)]
for _s in 'LR':
    BULK += [_along(f'uarm_{_s}', f'farm_{_s}', 0.0, 0.08), _along(f'uarm_{_s}', f'farm_{_s}', 0.5, 0.06),
             _along(f'farm_{_s}', f'hand_{_s}', 0.0, 0.05), _along(f'farm_{_s}', f'hand_{_s}', 0.5, 0.045),
             (f'hand_{_s}', Vector((0, 0, -0.07)), 0.045),
             _along(f'thigh_{_s}', f'shin_{_s}', 0.5, 0.085), _along(f'shin_{_s}', f'foot_{_s}', 0.0, 0.065),
             _along(f'shin_{_s}', f'foot_{_s}', 0.5, 0.055)]


ARM_JOINTS = ('uarm', 'farm', 'hand')


def lowest(pose, arms=True):
    """The height of the body's lowest point: its soles' or its bulk's, the arms' too unless `arms` is false."""
    W = pose.world()
    soles = min((W[f'foot_{s}'] @ p).z for s in 'LR' for p in SOLE)
    bulk = [(j, c, r) for j, c, r in BULK if arms or j[:4] not in ARM_JOINTS]
    return min(soles, min((W[j] @ c).z - r for j, c, r in bulk))


def grounded_body(pose, arms=False):
    """Lower or lift the root so the body's lowest point touches the ground: a knee, a hip or a chest as readily as
    a sole. The arms are left out, as the animation lays them after (`lay_arm`)."""
    pose.root_loc.z -= lowest(pose, arms)
    return pose


def floor_matrix(pose):
    """The ground under the body, turned as it is: the root's frame at the ground's height, however far
    `grounded_body` sank the root to bring a knee or the chest down."""
    return Matrix.Translation((pose.root_loc.x, pose.root_loc.y, 0.0)) @ Matrix.Rotation(math.radians(pose.yaw), 4, 'Z')


def on_floor(pose, at):
    """A point given over the ground under the body (metres right, back and up), in the root's frame."""
    return root_matrix(pose).inverted() @ (floor_matrix(pose) @ Vector(at))


def lay_arm(pose, side, to, pole, at=None):
    """Arm `side` laid out: its wrist `to` (x, y) from its shoulder over the ground and `at` metres up (the
    shoulder's height if None), the elbow toward `pole`, both turned as the body is."""
    rot = floor_matrix(pose).to_3x3()
    shoulder = pose.world()[f'uarm_{side}'].translation
    wrist = shoulder + rot @ Vector((to[0], to[1], 0.0))
    wrist.z = shoulder.z if at is None else at
    flat = rot @ Vector((to[0], to[1], 0.0)).normalized()   # the hand laid on along the arm's line, its back up
    solve_arm(pose, side, wrist, rot @ Vector(pole), hand_dir=flat, hand_up=(0, 0, 1))


def grip(pose, side, at, haft, pole, knuckles=None):
    """Close the `side` fist around a haft at body-space point `at` running along `haft`: the arm solved to it, the
    elbow toward `pole`. The fist's long axis is the forearm's line squared to the haft, or `knuckles` if given.
    Gives the grip as held (world), the haft's direction and how far short of `at` the fist fell: a grip past the
    arm's reach is held where the straight arm puts the fist, so what it holds never floats off the hand."""
    R = root_matrix(pose)
    rot = R.to_3x3()
    at_w = R @ Vector(at)
    haft_w = (rot @ Vector(haft)).normalized()
    W = pose.world()
    shoulder = W[f'uarm_{side}'].translation
    k = (rot @ Vector(knuckles)) if knuckles is not None else (at_w - shoulder)
    k = (k - k.project(haft_w)).normalized()
    wrist = at_w - k * FIST
    short = max(0.0, (wrist - shoulder).length - reach(side))
    if short:
        wrist = shoulder + (wrist - shoulder).normalized() * reach(side)
        at_w = wrist + k * FIST
    pole_w = rot @ Vector(pole)
    swivel = _adj.get(f'elbow_{side}')
    if swivel:   # the elbow turned about the shoulder-to-wrist line
        pole_w = Matrix.Rotation(math.radians(swivel), 3, (wrist - shoulder).normalized()) @ pole_w
    solve_arm(pose, side, wrist, pole_w, hand_dir=k, hand_up=haft_w.cross(k))
    return at_w, haft_w, short


def axe_at(pose, grip_at, haft, blade_up, left_at=None, pole_r=(-1, 0.3, -0.5), pole_l=(1, 0.3, -0.5),
           knuckles_r=None, knuckles_l=None):
    """The axe held by its haft at `grip_at` (right fist), the head along `haft`, blades along `blade_up`; with
    `left_at` (a distance up the haft) the left fist holds it too."""
    grip_at, haft = _plus(grip_at, 'grip'), _plus(haft, 'haft')
    at_w, haft_w, _ = grip(pose, 'R', grip_at, haft, pole_r, knuckles_r)
    if left_at is not None:   # up the haft from where the right fist holds it
        _, _, short = grip(pose, 'L', root_matrix(pose).inverted() @ (at_w + haft_w * left_at), haft, pole_l, knuckles_l)
        _gap[0] += short
    rot = root_matrix(pose).to_3x3()
    blade = rot @ Vector(blade_up)
    if _adj.get('roll'):
        blade = Matrix.Rotation(math.radians(_adj['roll']), 3, haft_w) @ blade
    # 'slide': the fist further down the haft (+) or up it, so the axe reaches further or less
    return frame_matrix(at_w - haft_w * _adj.get('slide', 0.0), haft_w, blade)


def stance(rot, yaw, ground=grounded):
    rot = dict(rot)
    for j, d in _adj.get('rot', {}).items():
        rot[j] = tuple(a + b for a, b in zip(rot.get(j, (0, 0, 0)), d))
    p = Pose(rot, yaw=yaw + _adj.get('turn', 0.0))
    ground(p)
    return p


def idle(frame, view, yaw):
    # the weight on one leg, its hip a little out and the spine set back over it, the axe's shoulder a little lower,
    # the head tilted and turned a few degrees: no two sides alike, as no one stands
    p = stance({
        'pelvis': (0, 3, 10), 'spine': (4, -2, -4), 'chest': (2, 0, -4), 'neck': (6, 0, 2), 'head': (-8, 4, 3),
        'thigh_R': (-15, 14, 14), 'shin_R': (8, 0, 0), 'foot_R': (8, 0, -8),
        'thigh_L': (25, -2, -10), 'shin_L': (16, 0, 0), 'foot_L': (4, 0, 8),
        'clav_L': (0, -6, 0), 'uarm_L': (4, -12, 0), 'farm_L': (-12, 0, 8),
        'clav_R': (0, 3, 0),
    }, yaw)
    grip_at, haft = IDLE_AXE.get(view, IDLE_AXE[None])
    axe = axe_at(p, grip_at, haft, (-0.7, 0.1, 0.7), pole_r=(-1, 0.6, -0.3))
    return p, {'axe': axe}


# the idle's axe, by view: carried forward and level, but in the front view the classic frame lets it hang down and
# out to the ground, which no single carry shows from every side
IDLE_AXE = {None: ((-0.26, -0.22, 0.86), (-0.18, -1.0, 0.13)),
            0: ((-0.26, -0.16, 0.84), (-0.5, -0.45, -0.75))}


# walk: contact, passing, contact, passing - the left leg leads on frame 0
WALK_LEGS = [
    {'thigh_L': (-24, -5, -6), 'shin_L': (6, 0, 0), 'foot_L': (-6, 0, 6),
     'thigh_R': (20, 5, 6), 'shin_R': (22, 0, 0), 'foot_R': (10, 0, -6)},
    {'thigh_L': (-4, -5, -6), 'shin_L': (4, 0, 0), 'foot_L': (2, 0, 6),
     'thigh_R': (-14, 5, 6), 'shin_R': (48, 0, 0), 'foot_R': (-6, 0, -6)},
]


def _mirror_legs(legs, stride=1.0):
    """The other foot's step: the legs mirrored, the thighs' swing scaled by `stride`."""
    out = {}
    for j, (x, y, z) in legs.items():
        out[j.replace('_L', '_X').replace('_R', '_L').replace('_X', '_R')] = (x * stride if 'thigh' in j else x, -y, -z)
    return out


def walk(frame, view, yaw):
    # the right foot's step is not the left's mirror: a little shorter, the foot turned out a little more, the hips
    # and chest twisting a little less; the free arm swings back less than forward, the head keeps a slight tilt and
    # the axe's shoulder sits lower, so the walk does not move like a mirror
    legs = WALK_LEGS[frame % 2] if frame < 2 else _mirror_legs(WALK_LEGS[frame % 2], stride=0.9)
    lead_left = frame in (0, 1)
    if not lead_left:
        x, y, z = legs['foot_R']
        legs['foot_R'] = (x, y, z - 3)
    swing = (16 if frame == 0 else -12 if frame == 2 else 0)
    p = stance({
        'pelvis': (0, 0, -5 if lead_left else 4), 'spine': (8, 0, 0), 'chest': (3, 0, 3 if lead_left else -2),
        'neck': (6, 0, 0), 'head': (-8, 3, 0),
        'clav_L': (0, -6, 0), 'uarm_L': (swing, -15, 0), 'farm_L': (-16, 0, 8), 'clav_R': (0, 4, 0),
        **legs}, yaw)
    bob = (0.0, 0.015, 0.0, 0.015)[frame]
    axe = axe_at(p, (-0.31, -0.10, 0.86 + bob), (-0.10, -1.0, 0.02), (-0.7, 0.1, 0.7))
    return p, {'axe': axe}


# The attack, keyed per view as the classic records draw it: the body turns differently in each view (its back to
# the viewer at the wind-up from the side), so one motion turned five ways cannot match them. A key is
# (turn, fist, axe head, depth, crouch, lean, blades): the turn in degrees past the view's angle; the right fist and
# the axe head's centre as the viewer sees them (metres right and up from the ground under the body); how far the
# head sits away from the viewer (+) or toward them (-) when the axe is foreshortened; and blades 'face' (seen flat)
# or 'edge'.
AXE_REACH = 0.62   # grip to the axe head's centre
ATTACK = {
    0: [(0, (-0.22, 1.70), (0.05, 2.02), 1, 0.0, -4, 'face'),
        (0, (-0.12, 1.76), (-0.05, 2.14), 1, 0.0, -4, 'face'),
        (-15, (-0.30, 1.10), (-0.95, 1.42), 0, 0.04, 8, 'face'),
        (-30, (0.05, 1.08), (0.05, 0.55), -1, 0.12, 20, 'edge'),
        (-20, (0.50, 0.84), (0.56, 1.32), -1, 0.08, 14, 'face'),
        (0, (0.18, 1.66), (0.36, 2.02), 1, 0.0, -4, 'face')],
    1: [(0, (-0.50, 1.80), (0.14, 2.06), 0, 0.0, -4, 'face'),
        (0, (-0.58, 1.66), (-0.14, 2.12), 1, 0.0, -4, 'face'),
        (0, (-0.60, 1.18), (-1.04, 1.40), -1, 0.04, 8, 'face'),
        (0, (-0.20, 0.82), (-0.69, 1.18), -1, 0.12, 18, 'edge'),
        (20, (0.34, 0.92), (0.66, 1.30), -1, 0.08, 12, 'face'),
        (0, (-0.06, 1.74), (0.34, 2.08), 1, 0.0, -4, 'face')],
    2: [(-90, (-0.26, 1.74), (0.30, 2.00), 0, 0.0, -4, 'face'),
        (-90, (-0.32, 1.62), (0.18, 2.02), 0, 0.0, -4, 'face'),
        (0, (-0.56, 1.28), (-0.80, 1.36), -1, 0.04, 8, 'face'),
        (30, (-0.42, 0.88), (-0.86, 1.18), 0, 0.12, 18, 'edge'),
        (80, (-0.18, 0.76), (0.40, 1.28), -1, 0.08, 12, 'face'),
        (-60, (-0.26, 1.70), (0.24, 1.98), 0, 0.0, -4, 'face')],
    3: [(-45, (0.16, 1.72), (0.21, 2.0), 1, 0.0, -4, 'face'),
        (-45, (0.13, 1.68), (0.30, 1.98), 1, 0.0, -4, 'face'),
        (45, (0.10, 1.36), (0.167, 0.739), 1, 0.04, 8, 'edge'),
        (45, (-0.34, 0.86), (-0.68, 1.20), -1, 0.12, 14, 'face'),
        (45, (-0.55, 0.86), (-0.037, 0.353), 1, 0.12, 18, 'edge'),
        (0, (-0.40, 1.68), (-0.19, 1.98), 1, 0.0, -4, 'face')],
    4: [(0, (0.24, 1.66), (-0.08, 2.03), 1, 0.0, -4, 'face'),
        (0, (0.34, 1.74), (0.30, 2.08), 1, 0.0, -4, 'face'),
        (0, (0.21, 1.28), (0.84, 1.48), 1, 0.04, 8, 'edge'),
        (0, (0.0, 0.92), (0.05, 0.85), 1, 0.12, 20, 'edge'),
        (20, (-0.44, 0.88), (-0.60, 1.22), 1, 0.08, 12, 'face'),
        (0, (-0.32, 1.80), (-0.44, 2.06), 1, 0.0, -4, 'face')],
}


# The long sword's attack, keyed as the axe's: (turn, fist, the blade's point, depth, crouch, lean, blades). Measured from
# where Daggerfall's archers show the hilt and the point on screen.
SWORD_ATTACK = {
    0: [(0, (-0.506, 0.953), (-1.227, 1.273), 0, 0.04, 4, 'face'),
        (0, (-0.406, 0.809), (-1.303, 0.857), 0, 0.04, 4, 'face'),
        (0, (-0.409, 1.161), (-1.29, 1.161), 0, 0.04, 4, 'face'),
        (0, (-0.208, 1.626), (-0.448, 1.706), 1, 0.04, 4, 'face'),
        (0, (0.466, 1.546), (0.562, 1.866), -1, 0.04, 4, 'edge'),
        (0, (0.256, 1.065), (0.785, 1.241), 0, 0.04, 4, 'face')],
    1: [(0, (-0.306, 1.033), (-0.53, 1.273), 0, 0.04, 4, 'face'),
        (0, (-0.401, 0.889), (-0.689, 0.889), -1, 0.04, 4, 'face'),
        (0, (-0.485, 1.177), (-0.886, 1.161), -1, 0.04, 4, 'face'),
        (0, (-0.496, 1.546), (-0.977, 1.658), -1, 0.04, 4, 'face'),
        (0, (0.812, 1.786), (1.004, 1.898), 0, 0.04, 4, 'face'),
        (0, (0.812, 1.786), (1.004, 1.898), 0, 0.04, 4, 'edge')],
    2: [(0, (-0.096, 0.921), (-0.128, 0.761), 1, 0.04, 4, 'edge'),
        (0, (-0.096, 0.921), (-0.128, 0.761), -1, 0.04, 4, 'face'),
        (0, (0.424, 0.809), (0.424, 0.649), 0, 0.04, 4, 'edge'),
        (0, (-0.537, 1.434), (-1.018, 1.594), -1, 0.04, 4, 'face'),
        (0, (0.472, 1.754), (0.905, 1.962), 0, 0.04, 4, 'face'),
        (0, (0.416, 0.745), (0.448, 0.601), 0, 0.04, 4, 'face')],
    3: [(0, (0.57, 0.921), (1.163, 1.225), 0, 0.04, 4, 'face'),
        (0, (0.419, 0.857), (1.076, 0.857), -1, 0.04, 4, 'face'),
        (0, (0.415, 1.113), (0.719, 1.113), -1, 0.04, 4, 'face'),
        (0, (0.415, 1.113), (0.719, 1.113), 1, 0.04, 4, 'edge'),
        (0, (-0.275, 1.578), (-0.019, 1.834), 0, 0.04, 4, 'face'),
        (0, (0.001, 0.937), (-0.704, 1.193), -1, 0.04, 4, 'face')],
    4: [(0, (0.505, 0.921), (1.258, 1.241), -1, 0.04, 4, 'face'),
        (0, (0.432, 0.841), (1.297, 0.841), -1, 0.04, 4, 'edge'),
        (0, (0.378, 1.097), (1.115, 1.097), -1, 0.04, 4, 'face'),
        (0, (0.378, 1.097), (1.115, 1.097), -1, 0.04, 4, 'edge'),
        (0, (-0.444, 1.466), (-0.556, 1.947), 1, 0.04, 4, 'edge'),
        (0, (-0.258, 1.033), (-0.691, 1.161), -1, 0.04, 4, 'face')],
}


def attack(frame, view, yaw):
    sword = WEAPON[0] == 'sword'
    turn, fist, head, depth, crouch, lean, blades = (SWORD_ATTACK if sword else ATTACK)[view][frame]
    fist, head = tuple(_plus(fist, 'fist')), tuple(_plus(head, 'head'))
    bend = crouch * 220
    p = stance({
        'pelvis': (0, 0, 0), 'spine': (lean * 0.5, 0, 0), 'chest': (lean * 0.5, 0, 0), 'neck': (4, 0, 0),
        'head': (-6 - lean * 0.4, 0, 0),
        'thigh_L': (-14 - bend * 0.5, -14, -14), 'shin_L': (10 + bend, 0, 0), 'foot_L': (4 - bend * 0.5, 0, 10),
        'thigh_R': (16 - bend * 0.5, 14, 12), 'shin_R': (12 + bend, 0, 0), 'foot_R': (2 - bend * 0.5, 0, -8),
    }, yaw + turn)
    # screen to body space: the root turned by the yaw; the fist sits a little in front of the trunk
    R = root_matrix(p)
    to_body = R.inverted().to_3x3()
    fwd = R.to_3x3() @ Vector((0, -1, 0))
    fist_w = Vector((fist[0], 0, fist[1])) + Vector((fwd.x, fwd.y, 0)) * 0.28
    span = Vector((head[0] - fist[0], 0, head[1] - fist[1]))
    reach = SWORD_TIP if sword else AXE_REACH
    lift = max(reach ** 2 - span.length_squared, 0.0) ** 0.5
    haft_w = (span + Vector((0, lift * depth, 0))).normalized()
    if blades == 'face':
        blade_w = haft_w.cross(Vector((0, 1, 0)))
        if blade_w.length < 1e-3:
            blade_w = Vector((1, 0, 0))
    else:
        blade_w = Vector((0, 1, 0))
    # two hands: up the axe's haft, or under the sword's guard toward its pommel
    axe = axe_at(p, R.inverted() @ fist_w, to_body @ haft_w, to_body @ blade_w, left_at=-0.09 if sword else 0.20)
    return p, {'axe': axe}


def hurt(frame, view, yaw):
    """Knocked back: thrown onto the left leg, the right knee kicked up, the free arm flung straight out to the side,
    the axe raised high and back over the right shoulder."""
    p = stance({
        'pelvis': (-12, 0, 0), 'spine': (-16, 0, 4), 'chest': (-14, 0, 4), 'neck': (-8, 0, 0), 'head': (-20, 0, 0),
        'thigh_R': (-62, 12, 12), 'shin_R': (72, 0, 0), 'foot_R': (-10, 0, -6),
        'thigh_L': (12, -6, -8), 'shin_L': (10, 0, 0), 'foot_L': (2, 0, 6),
        'clav_L': (0, -14, 0), 'uarm_L': (-12, -82, 0), 'farm_L': (-6, 0, 0),
        'clav_R': (0, 16, 0),
    }, yaw)
    axe = axe_at(p, (-0.36, 0.04, 1.44), (-0.8, 0.22, 0.8), (1, 0, 0.8), pole_r=(-1, 0.3, -0.5))
    return p, {'axe': axe}


# The bow: full draw, held, loose, lowered. The archer stands side-on to the shot, the bow arm out along the body's
# left (+X) toward the target, in every view; drawn, that arm is straight. Keys: (left fist, bow's up direction, draw
# in metres, arrow nocked)
BOW_KEYS = [
    ((0.86, -0.04, 1.47), (0.0, 0.0, 1.0), 0.58, True),
    ((0.86, -0.04, 1.48), (0.04, 0.0, 1.0), 0.60, True),
    ((0.60, -0.10, 1.34), (0.35, 0.0, 1.0), 0.02, False),
    ((0.36, -0.22, 1.02), (0.8, 0.0, 0.6), 0.0, False),
]
BOW_TURN = -90   # the body's front a quarter turn right of the shot


def bow(frame, view, yaw):
    at, up, draw, nocked = BOW_KEYS[frame]
    at, up = _plus(at, 'grip'), _plus(up, 'haft')
    draw = max(0.0, draw + _adj.get('draw', 0.0))   # how far the string is drawn back, the fit's to lengthen
    p = stance({
        'pelvis': (0, 0, 0), 'spine': (2, 0, 0), 'chest': (0, 0, 0),
        'neck': (4, 0, 30), 'head': (-6, 0, 30),
        'thigh_L': (-16, -12, -10), 'shin_L': (8, 0, 0), 'foot_L': (6, 0, 14),
        'thigh_R': (18, 12, 8), 'shin_R': (12, 0, 0), 'foot_R': (2, 0, -8),
        'clav_R': (0, 4, 0),
    }, yaw + BOW_TURN)
    R = root_matrix(p)
    rot = R.to_3x3()
    at_w, up_w, _ = grip(p, 'L', at, up, (0.2, 1, -0.6), knuckles=(1, 0, 0))
    bow_m = frame_matrix(at_w, up_w, rot @ Vector((0, 1, 0)))
    string_rest = bow_m @ (sum(bow_tips(), Vector()) / 2)   # the braced string's middle
    back = (rot @ Vector((-1, 0, 0))).normalized()
    held, _, _ = grip(p, 'R', R.inverted() @ (string_rest + back * (draw + 0.03)), (0, 0, 1), (-1, 0.4, 0.5),
                      knuckles=(1, 0, 0))
    # nocked, the string is where the fist holds it; loosed, the fist has let it go
    nock = held - back * 0.03 if nocked else string_rest + back * draw
    # the limbs bend as far as the string is drawn back from its rest
    gear = {'bow': bow_m, 'nock': nock, 'draw': max(0.0, (nock - string_rest).dot(back))}
    if nocked:
        gear['arrow'] = nock - back * 0.80
    return p, gear


# The forge's own animations, which Daggerfall has none of: each one's frame count. They are keyed here alone, with
# no classic record to fit them to, so every view shows one motion turned. 'fallen' is the death's last frame alone:
# the body as it lies once it has fallen, which a body the game lays down without its fall wears
OWN = {'death': 5, 'fallen': 1, 'parry': 3, 'warcry': 4, 'breathe': 4}


def _weapon_reach():
    """Grip to the weapon's far end, a little sunk in the ground: the sword's point, the axe's spike."""
    return (SWORD_TIP if WEAPON[0] == 'sword' else 0.92) - 0.03


def dropped(pose, at, along, lift=0.03):
    """The weapon let go, lying flat on the ground: its grip at `at` (x, y over the ground under the body), its
    business end along `along`, its blades or flats down. `lift` is half the weapon's thickness."""
    F = floor_matrix(pose)
    z = (F.to_3x3() @ Vector((along[0], along[1], 0))).normalized()
    return frame_matrix(F @ Vector((at[0], at[1], lift)), z, Vector((0, 0, 1)).cross(z))


# Death: struck, down on the right knee leaning on the planted weapon, slipping off it, down on the chest, still.
# The body falls about its hips (the pelvis), so the fallen body lies over the spot it stood on. A fallen body's
# arms are laid on the ground (`DEATH_ARMS`), as no turn of the shoulder alone lays them flat
DEATH = [
    {'pelvis': (-4, 0, -8), 'spine': (-10, 2, -4), 'chest': (-12, 2, -6), 'neck': (-4, 0, 0), 'head': (-24, 8, -10),
     'thigh_L': (-18, -6, -8), 'shin_L': (34, 0, 0), 'foot_L': (-14, 0, 8),
     'thigh_R': (-8, 8, 10), 'shin_R': (24, 0, 0), 'foot_R': (-14, 0, -8),
     'clav_L': (0, -4, 0), 'clav_R': (0, 8, 0)},
    {'pelvis': (6, 0, 6), 'spine': (14, 0, 0), 'chest': (12, 0, -4), 'neck': (16, 0, 0), 'head': (14, -8, 8),
     'thigh_L': (-106, -10, -10), 'shin_L': (100, 0, 0), 'foot_L': (0, 0, 10),
     'thigh_R': (-2, 6, 6), 'shin_R': (96, 0, 0), 'foot_R': (70, 0, -6),
     'clav_L': (0, -2, 0), 'uarm_L': (-30, -10, 10), 'farm_L': (-40, 0, 0), 'clav_R': (0, 4, 0)},
    {'pelvis': (40, -12, 14), 'spine': (14, -4, 0), 'chest': (8, -4, -4), 'neck': (8, 0, 0), 'head': (-14, -6, 10),
     'thigh_L': (-80, -14, -10), 'shin_L': (90, 0, 0), 'foot_L': (10, 0, 10),
     'thigh_R': (-34, 8, 6), 'shin_R': (100, 0, 0), 'foot_R': (60, 0, -6),
     'clav_L': (0, -10, 0), 'clav_R': (0, 6, 0)},
    {'pelvis': (82, -6, 18), 'spine': (6, 0, 0), 'chest': (2, 0, 0), 'neck': (-16, 0, 0), 'head': (-16, 0, 30),
     'thigh_L': (4, -10, -50), 'shin_L': (36, 0, 0), 'foot_L': (40, 0, 10),
     'thigh_R': (2, 8, 30), 'shin_R': (20, 0, 0), 'foot_R': (45, 0, -6),
     'clav_L': (0, -10, 0), 'clav_R': (0, 10, 0)},
    {'pelvis': (90, -2, 24), 'spine': (2, 0, 0), 'chest': (0, 0, 0), 'neck': (-20, 0, 0), 'head': (-12, 0, 70),
     'thigh_L': (0, -18, -75), 'shin_L': (24, 0, 0), 'foot_L': (50, 0, 10),
     'thigh_R': (0, 6, 55), 'shin_R': (6, 0, 0), 'foot_R': (60, 0, -6),
     'clav_L': (0, -14, 0), 'clav_R': (0, 6, 0)},
]
# each fallen frame's arms: side -> (wrist from the shoulder over the ground, elbow's pole, wrist's height)
DEATH_ARMS = {
    2: {'L': ((0.30, -0.42), (1, 0, 0.2), 0.06), 'R': ((-0.12, -0.10), (-1, 0.4, 0.3), None)},
    3: {'L': ((0.32, -0.36), (1, 0.2, 0.3), 0.05), 'R': ((-0.22, 0.34), (-0.3, 0, 1), 0.05)},
    4: {'L': ((0.22, -0.50), (1, 0, 0.2), 0.045), 'R': ((-0.36, 0.22), (-0.3, 0, 1), 0.045)},
}


def death(frame, view, yaw):
    p = stance(DEATH[frame], yaw, ground=grounded_body)
    for side, (to, pole, at) in DEATH_ARMS.get(frame, {}).items():
        lay_arm(p, side, to, pole, at)
    gear = {}
    if frame == 0:   # the free hand clutched to the wound; the weapon held loosely, out to the side and dipping
        solve_arm(p, 'L', p.world()['spine'] @ Vector((0.05, -0.22, 0.04)),
                  root_matrix(p).to_3x3() @ Vector((1, 0.4, -0.6)))
        gear['axe'] = axe_at(p, (-0.38, -0.10, 0.80), (-0.3, -0.55, -0.6), (-0.7, 0.1, 0.7), pole_r=(-1, 0.6, -0.3))
    elif frame == 1:   # planted point down before the right knee, the fist on its grip
        gear['axe'] = axe_at(p, on_floor(p, (-0.30, -0.40, _weapon_reach())), (0.04, 0.0, -1.0), (0.0, -1.0, 0.0),
                             pole_r=(-1, 0.2, -0.4))
    elif frame == 2:   # let go: toppling away to the right, its point still in the ground
        F = floor_matrix(p)
        up = (F.to_3x3() @ Vector((-0.55, 0.05, 0.6))).normalized()   # from the point toward the grip
        point = F @ Vector((-0.32, -0.42, 0.0))
        gear['axe'] = frame_matrix(point + up * _weapon_reach(), -up, F.to_3x3() @ Vector((0, -1, 0)))
    else:   # on the ground by the right hand
        gear['axe'] = dropped(p, (-0.52, -0.28), (-0.45, -0.9))
    gear['fist'] = {'L': False, 'R': frame < 2}
    return p, gear


def fallen(frame, view, yaw):
    return death(len(DEATH) - 1, view, yaw)


# Parry: the weapon thrown up across the body, the blow taken on it and the body driven back, then thrown off
PARRY = [
    {'pelvis': (0, 0, -10), 'spine': (-2, 0, -6), 'chest': (-2, 0, -6), 'neck': (4, 0, 6), 'head': (-8, 0, 8),
     'thigh_L': (-24, -12, -12), 'shin_L': (28, 0, 0), 'foot_L': (-4, 0, 12),
     'thigh_R': (18, 14, 12), 'shin_R': (30, 0, 0), 'foot_R': (-18, 0, -8)},
    {'pelvis': (-6, 0, -14), 'spine': (-8, 0, -6), 'chest': (-6, 0, -6), 'neck': (0, 0, 6), 'head': (-2, 0, 10),
     'thigh_L': (-30, -12, -12), 'shin_L': (40, 0, 0), 'foot_L': (-10, 0, 12),
     'thigh_R': (22, 14, 12), 'shin_R': (44, 0, 0), 'foot_R': (-26, 0, -8)},
    {'pelvis': (2, 0, 8), 'spine': (4, 0, 6), 'chest': (2, 0, 6), 'neck': (4, 0, -4), 'head': (-6, 0, -4),
     'thigh_L': (-22, -12, -12), 'shin_L': (24, 0, 0), 'foot_L': (-2, 0, 12),
     'thigh_R': (16, 14, 12), 'shin_R': (26, 0, 0), 'foot_R': (-14, 0, -8)},
]
# the weapon in each frame: (right fist, its line, its blades) in body space. The sword's blade rises across the
# face, edge out; the axe's haft is held level overhead in both fists
PARRY_HOLD = {
    'sword': [((-0.24, -0.40, 1.58), (0.78, -0.10, 0.62), (0.0, -1.0, 0.0)),
              ((-0.20, -0.32, 1.48), (0.88, -0.05, 0.46), (0.0, -1.0, 0.0)),
              ((-0.40, -0.34, 1.34), (-0.45, -0.50, 0.74), (-0.7, 0.0, 0.7))],
    'axe': [((-0.30, -0.30, 1.56), (1.0, 0.0, 0.12), (0.0, 0.0, 1.0)),
            ((-0.28, -0.24, 1.48), (1.0, 0.05, 0.05), (0.0, 0.0, 1.0)),
            ((-0.36, -0.30, 1.30), (0.4, -0.8, 0.45), (-0.7, 0.1, 0.7))],
}


def parry(frame, view, yaw):
    p = stance(PARRY[frame], yaw)
    at, line, blades = PARRY_HOLD['sword' if WEAPON[0] == 'sword' else 'axe'][frame]
    left = -0.09 if WEAPON[0] == 'sword' else 0.42
    axe = axe_at(p, at, line, blades, left_at=left, pole_r=(-1, 0.3, -0.6), pole_l=(1, 0.3, -0.6))
    return p, {'axe': axe}


# War cry: the weapon raised high in the right fist, the head thrown back to roar, then shaken at the foe with the
# free fist, and down again
WARCRY = [
    {'pelvis': (0, 0, 6), 'spine': (-2, 0, 0), 'chest': (-4, 0, 4), 'neck': (0, 0, 0), 'head': (-10, 0, 4),
     'thigh_L': (-20, -12, -12), 'shin_L': (14, 0, 0), 'foot_L': (2, 0, 12),
     'thigh_R': (14, 14, 12), 'shin_R': (16, 0, 0), 'foot_R': (-2, 0, -8),
     'clav_L': (0, -6, 0), 'uarm_L': (-20, -30, 0), 'farm_L': (-70, 0, 0), 'clav_R': (0, 10, 0)},
    {'pelvis': (-4, 0, 8), 'spine': (-8, 0, 2), 'chest': (-10, 0, 4), 'neck': (-6, 0, 0), 'head': (-26, 0, 6),
     'thigh_L': (-24, -14, -12), 'shin_L': (18, 0, 0), 'foot_L': (2, 0, 12),
     'thigh_R': (16, 16, 12), 'shin_R': (20, 0, 0), 'foot_R': (-4, 0, -8),
     'clav_L': (0, -16, 0), 'uarm_L': (-30, -70, 0), 'farm_L': (-90, 0, 0), 'clav_R': (0, 20, 0)},
    {'pelvis': (2, 0, 2), 'spine': (2, 0, -2), 'chest': (-6, 0, -2), 'neck': (2, 0, 0), 'head': (-8, 0, -4),
     'thigh_L': (-26, -14, -12), 'shin_L': (22, 0, 0), 'foot_L': (2, 0, 12),
     'thigh_R': (18, 16, 12), 'shin_R': (24, 0, 0), 'foot_R': (-4, 0, -8),
     'clav_L': (0, -12, 0), 'uarm_L': (-36, -56, 0), 'farm_L': (-124, 0, 0), 'clav_R': (0, 22, 0)},
    {'pelvis': (0, 0, 6), 'spine': (0, 0, 0), 'chest': (-2, 0, 4), 'neck': (2, 0, 0), 'head': (-12, 0, 4),
     'thigh_L': (-20, -12, -12), 'shin_L': (14, 0, 0), 'foot_L': (2, 0, 12),
     'thigh_R': (14, 14, 12), 'shin_R': (16, 0, 0), 'foot_R': (-2, 0, -8),
     'clav_L': (0, -6, 0), 'uarm_L': (-10, -24, 0), 'farm_L': (-50, 0, 0), 'clav_R': (0, 8, 0)},
]
# the right fist and the weapon's line: raised, high, shaken higher, lowered
WARCRY_HOLD = [((-0.40, -0.18, 1.62), (-0.15, -0.2, 1.0)), ((-0.36, -0.08, 2.02), (-0.08, 0.05, 1.0)),
               ((-0.30, -0.16, 2.04), (0.22, -0.25, 1.0)), ((-0.38, -0.20, 1.40), (-0.25, -0.45, 0.85))]


def warcry(frame, view, yaw):
    p = stance(WARCRY[frame], yaw)
    at, line = WARCRY_HOLD[frame]
    axe = axe_at(p, at, line, (-1.0, 0.0, 0.0), pole_r=(-1, 0.4, -0.2))
    return p, {'axe': axe, 'fist': {'L': True, 'R': True}}


# The idle breathing: the fitted idle (a frame of Daggerfall's) as its first frame, then in, held and out again. The
# chest lifts and opens, the shoulders rise with it, the head settles back, and the weapon rides up a little
BREATH = [0.0, 0.6, 1.0, 0.45]


def breathe(frame, view, yaw):
    global _adj
    _adj = FIT.get(f'idle:{view}:0', {})
    b = BREATH[frame]
    rot = {j: tuple(v) for j, v in _adj.get('rot', {}).items()}
    for j, d in {'spine': (-1.2, 0, 0), 'chest': (-2.4, 0, 0), 'neck': (1.2, 0, 0), 'head': (1.6, 0, 0),
                 'clav_L': (0, -2.5, 0), 'clav_R': (0, 2.5, 0)}.items():
        rot[j] = tuple(a + b * c for a, c in zip(rot.get(j, (0, 0, 0)), d))
    _adj = {**_adj, 'rot': rot, 'grip': tuple(Vector(_adj.get('grip', (0, 0, 0))) + Vector((0, 0, 0.012 * b)))}
    return idle(0, view, yaw)


ANIMS = {'idle': idle, 'walk': walk, 'attack': attack, 'hurt': hurt, 'bow': bow,
         'death': death, 'fallen': fallen, 'parry': parry, 'warcry': warcry, 'breathe': breathe}


# which fists close round a grip: the axe's right hand (both hands in the attack), the bow's and the string's
FISTS = {'idle': 'R', 'walk': 'R', 'hurt': 'R', 'attack': 'LR', 'bow': 'LR', 'parry': 'LR', 'breathe': 'R'}


def pose_for(anim, frame, view, yaw, adj=None):
    global _adj
    _adj = adj if adj is not None else FIT.get(f'{anim}:{view}:{frame}', {})
    _gap[0] = 0.0
    pose, gear = ANIMS[anim](KEYS.get((anim, view), range(frame + 1))[frame], view, yaw)
    _adj = {}
    gear['gap'] = _gap[0]
    gear.setdefault('fist', {s: s in FISTS.get(anim, '') for s in 'LR'})   # an animation may open a fist itself
    return pose, gear
