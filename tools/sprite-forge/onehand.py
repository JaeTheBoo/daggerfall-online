"""The forge's one-handed fighting: a sword in the right fist and a shield on the left arm (the guard, the march, the
slash and the block), or a sword in each fist (the twin guard, march and slash). Daggerfall draws neither, so each is
keyed in body space, as the idle and the walk are, the same in every view.

A shield is set by where it stands: its middle, the way its face looks and its up. The left fist is solved onto the
handle behind its middle, and the shield is laid where the fist holds it, so it never floats off the hand. A second
sword is held as the first is, mirrored. What the left hand holds goes to the gear as `off`, its own frame as the
weapon's: for a sword, the grip at the origin and the blade up +Z; for a shield, its middle at the origin, +Z its up
and -Y the way its face looks.

Points and ways are in body space, as poses.py's: the ground under the body, +X its left, -Y ahead, +Z up."""
from mathutils import Vector

import poses

ONEHAND = {'guard': 1, 'march': 4, 'slash': 6, 'block': 1, 'twinguard': 1, 'twinmarch': 4, 'twinslash': 6}
SHIELDED = ('guard', 'march', 'slash', 'block')   # the shield's animations
TWIN = ('twinguard', 'twinmarch', 'twinslash')    # the second sword's
HANDLE = 0.06    # the fist behind the shield's middle, metres
BLADE = (-0.9, -0.1, 0.1)   # a sword's flat as carried: its edges fore and aft

# a fighter's guard: the left foot ahead, the knees bent, the chest turned a little to the right so the shield leads
GUARD = {'pelvis': (0, 0, -8), 'spine': (6, 0, 4), 'chest': (4, 0, 6), 'neck': (2, 0, -4), 'head': (-6, 0, -6),
         'thigh_L': (-22, -8, -12), 'shin_L': (18, 0, 0), 'foot_L': (2, 0, 10),
         'thigh_R': (14, 10, 16), 'shin_R': (22, 0, 0), 'foot_R': (-4, 0, -14)}

# the sword: (the right fist, the blade's line up from it), in the guard, the march and each key of the slash; a cut
# from high over the right shoulder down across the body to the left, and back to the guard
SWORD_GUARD = ((-0.24, -0.30, 1.02), (0.05, -0.55, 0.83))
SWORD_MARCH = ((-0.30, -0.16, 0.92), (-0.08, -0.72, 0.69))
SLASH = [((-0.30, 0.02, 1.52), (-0.2, 0.6, 0.75)),
         ((-0.24, -0.14, 1.72), (0.0, 0.2, 1.0)),
         ((-0.14, -0.46, 1.45), (0.2, -0.9, 0.3)),
         ((0.06, -0.50, 1.06), (0.45, -0.7, -0.5)),
         ((0.10, -0.40, 0.96), (0.6, -0.4, -0.6)),
         ((-0.20, -0.32, 1.04), (0.0, -0.5, 0.85))]
SLASH_TURN = [-16, -20, -6, 18, 22, 6]    # the chest's turn through the cut, degrees: wound back, then thrown through
SLASH_LEAN = [-2, 0, 6, 10, 8, 3]

# the shield: (its middle, the way its face looks, its up)
SHIELD_GUARD = ((0.20, -0.42, 1.12), (0.15, -1.0, 0.0), (0.0, 0.0, 1.0))
SHIELD_MARCH = ((0.26, -0.32, 1.06), (0.35, -1.0, 0.0), (0.0, 0.0, 1.0))
SHIELD_SLASH = [((0.20, -0.42, 1.12), (0.15, -1.0, 0.0), (0.0, 0.0, 1.0))] * 2 + \
               [((0.26, -0.34, 1.08), (0.4, -1.0, 0.0), (0.0, 0.0, 1.0))] * 3 + \
               [((0.20, -0.42, 1.12), (0.15, -1.0, 0.0), (0.0, 0.0, 1.0))]
SHIELD_BLOCK = ((0.08, -0.44, 1.46), (0.05, -1.0, 0.25), (0.0, 0.25, 1.0))
SWORD_BLOCK = ((-0.30, -0.06, 1.05), (-0.1, -0.4, 0.9))


def _mirror(key):
    """A right fist's key as the left's: across the body's middle."""
    (x, y, z), (a, b, c) = key
    return (-x, y, z), (-a, b, c)


def _stance(extra, yaw, turn=0.0, lean=0.0):
    rot = dict(GUARD)
    rot['chest'] = (rot['chest'][0] + lean, rot['chest'][1], rot['chest'][2] + turn)
    rot.update(extra)
    return poses.stance(rot, yaw)


def _march_legs(frame):
    legs = poses.WALK_LEGS[frame % 2] if frame < 2 else poses._mirror_legs(poses.WALK_LEGS[frame % 2], stride=0.9)
    lead_left = frame in (0, 1)
    return {**legs, 'pelvis': (0, 0, -5 if lead_left else 4), 'spine': (8, 0, 0),
            'chest': (3, 0, 3 if lead_left else -2), 'neck': (6, 0, 0), 'head': (-8, 3, 0)}


def sword(p, side, key, blade=BLADE):
    """A sword in the `side` fist at `key` (the fist, the blade's line), as the gear's frame."""
    (at, way) = key
    if side == 'R':
        return poses.axe_at(p, at, way, blade, pole_r=(-1, 0.6, -0.3))
    at_w, way_w, _ = poses.grip(p, 'L', at, way, (1, 0.6, -0.3))
    rot = poses.root_matrix(p).to_3x3()
    return poses.frame_matrix(at_w, way_w, rot @ Vector((-blade[0], blade[1], blade[2])))


def shield(p, key):
    """The shield on the left arm, its middle at `key`'s (its middle, the way its face looks, its up): the fist on the
    handle behind it, across the shield, and the shield laid where the fist holds it, as the gear's frame."""
    mid, face, up = (Vector(v) for v in key)
    face, up = face.normalized(), (up - up.project(face)).normalized()
    across = up.cross(face)   # +X of the shield's own frame, so its -Y looks out of its face
    at_w, _, _ = poses.grip(p, 'L', tuple(mid - face * HANDLE), tuple(across), (1, 0.3, -0.5),
                            knuckles=tuple(face))   # the forearm comes in behind it, the fist on the handle
    rot = poses.root_matrix(p).to_3x3()
    face_w, up_w = rot @ face, rot @ up
    return poses.frame_matrix(at_w + face_w * HANDLE, up_w, up_w.cross(face_w))


FISTS = {'L': True, 'R': True}


def guard(frame, view, yaw):
    p = _stance({}, yaw)
    return p, {'axe': sword(p, 'R', SWORD_GUARD), 'off': shield(p, SHIELD_GUARD), 'fist': dict(FISTS)}


def march(frame, view, yaw):
    p = poses.stance(_march_legs(frame), yaw)
    bob = Vector((0.0, 0.0, (0.0, 0.015, 0.0, 0.015)[frame]))
    at, way = SWORD_MARCH
    mid, face, up = SHIELD_MARCH
    return p, {'axe': sword(p, 'R', (tuple(Vector(at) + bob), way)),
               'off': shield(p, (tuple(Vector(mid) + bob), face, up)), 'fist': dict(FISTS)}


def slash(frame, view, yaw):
    p = _stance({}, yaw, SLASH_TURN[frame], SLASH_LEAN[frame])
    return p, {'axe': sword(p, 'R', SLASH[frame]), 'off': shield(p, SHIELD_SLASH[frame]), 'fist': dict(FISTS)}


def block(frame, view, yaw):
    p = _stance({'chest': (2, 0, 12)}, yaw)
    return p, {'axe': sword(p, 'R', SWORD_BLOCK), 'off': shield(p, SHIELD_BLOCK), 'fist': dict(FISTS)}


def twinguard(frame, view, yaw):
    p = _stance({'chest': (4, 0, 0)}, yaw)
    return p, {'axe': sword(p, 'R', SWORD_GUARD), 'off': sword(p, 'L', _mirror(SWORD_GUARD)), 'fist': dict(FISTS)}


def twinmarch(frame, view, yaw):
    p = poses.stance(_march_legs(frame), yaw)
    bob = Vector((0.0, 0.0, (0.0, 0.015, 0.0, 0.015)[frame]))
    at, way = SWORD_MARCH
    right = (tuple(Vector(at) + bob), way)
    return p, {'axe': sword(p, 'R', right), 'off': sword(p, 'L', _mirror(right)), 'fist': dict(FISTS)}


def twinslash(frame, view, yaw):
    """The right sword cuts (the slash's keys 1 to 3) while the left holds its guard, then the left cuts the same way
    mirrored while the right comes back to its guard."""
    if frame < 3:
        p = _stance({'chest': (4, 0, SLASH_TURN[frame + 1])}, yaw)
        return p, {'axe': sword(p, 'R', SLASH[frame + 1]), 'off': sword(p, 'L', _mirror(SWORD_GUARD)),
                   'fist': dict(FISTS)}
    p = _stance({'chest': (4, 0, -SLASH_TURN[frame - 2])}, yaw)
    return p, {'axe': sword(p, 'R', SWORD_GUARD), 'off': sword(p, 'L', _mirror(SLASH[frame - 2])), 'fist': dict(FISTS)}


ANIMS = {'guard': guard, 'march': march, 'slash': slash, 'block': block, 'twinguard': twinguard,
         'twinmarch': twinmarch, 'twinslash': twinslash}
poses.ANIMS.update(ANIMS)
poses.FISTS.update({a: 'LR' for a in ANIMS})
