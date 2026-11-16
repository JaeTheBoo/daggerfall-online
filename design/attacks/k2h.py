"""Scratch: the two-handed set's key poses and in-betweens for the owner's review (overhead chop, wide side sweep,
head-first drive), drawn by the forge's own layers.py without touching the repo.

Both hands hold the weapon. The right fist's key sets where it is and the weapon's line up from it; the left closes
on the weapon below the right: for a haft (an axe, a warhammer, a flail) the right slides up it and the left takes its
foot, the hands 0.28 m apart; for a long sword as a claymore, the left takes the hilt 0.10 m under the right. The
weapon's edge leads its stroke.

Body space (poses.py): +X the body's left, -Y ahead, +Z up. Turn: the chest's, + to the left. Lean: + forward.

    K2H_HOLD=haft|hilt python3.13 -I k2h.py <out dir> <anims> <weapon layer>   (from /home/user/sprites)
"""
import os
import sys

FORGE = '/home/user/sprites/tools/sprite-forge'
sys.path.insert(0, FORGE)
out, anims, weapon = sys.argv[1], sys.argv[2], sys.argv[3]
sys.argv = ['layers.py', '--body', 'male', '--out', out, '--anims', anims, '--layers', f'body,{weapon}']

import layers  # noqa: E402
import onehand  # noqa: E402
import poses  # noqa: E402
from mathutils import Vector  # noqa: E402  (Blender's, once layers has loaded it)

# (slide: how far the weapon's own grip lies below the right fist; gap: the left fist below the right), metres
HOLD = {'haft': (0.28, 0.28), 'hilt': (0.0, 0.10)}[os.environ.get('K2H_HOLD', 'haft')]

BACK = {'thigh_L': (-16, -8, -12), 'shin_L': (10, 0, 0), 'thigh_R': (8, 10, 16), 'shin_R': (30, 0, 0)}
MID = {'thigh_L': (-26, -8, -12), 'shin_L': (24, 0, 0), 'thigh_R': (18, 10, 16), 'shin_R': (16, 0, 0)}
LUNGE = {'thigh_L': (-34, -8, -12), 'shin_L': (34, 0, 0), 'thigh_R': (26, 10, 16), 'shin_R': (8, 0, 0)}

# each key: ((the right fist, the weapon's line), the way its edge faces, turn, lean, legs). The guard: the weapon
# held ready across the front, its head up by the right shoulder, clear of the face
GUARD = (((-0.14, -0.34, 1.16), (-0.30, -0.40, 0.87)), (0.0, -0.9, -0.41), 0, 0, {})
KEYS = {
    # 1. overhead chop: raised high over the head in both hands, its head behind; brought over and down at arm's
    # length, a little across the body; through to the left of the front leg at the knee; back toward the guard
    'k2h_overhead': [
        GUARD,
        (((-0.12, -0.02, 1.86), (-0.12, 0.62, 0.78)), (0.0, -0.78, 0.62), -6, -6, BACK),
        (((-0.08, -0.58, 1.30), (0.18, -0.92, -0.34)), (0.0, 0.34, -0.92), 4, 14, LUNGE),
        (((0.08, -0.44, 1.02), (0.60, -0.50, -0.62)), (0.0, 0.62, -0.50), 12, 16, LUNGE),
        (((-0.12, -0.40, 1.10), (0.15, -0.62, 0.77)), (0.0, -0.77, 0.62), 2, 4, MID),
    ],
    # 2. wide side sweep: drawn back past the right hip, the chest wound right; swung round the right side and flat
    # across the front at the waist, the arms long; carried round to the left; back toward the guard
    'k2h_side': [
        GUARD,
        (((-0.40, 0.02, 1.18), (-0.65, 0.70, 0.30)), (-0.70, -0.65, 0.0), -38, 2, BACK),
        (((-0.04, -0.56, 1.10), (0.78, -0.62, 0.02)), (0.62, 0.78, 0.0), 6, 10, LUNGE),
        (((0.30, -0.38, 1.10), (0.92, 0.30, -0.05)), (-0.30, 0.92, 0.0), 34, 10, LUNGE),
        (((-0.12, -0.40, 1.10), (0.15, -0.62, 0.77)), (0.0, -0.77, 0.62), 4, 4, MID),
    ],
    # 3. head-first drive: drawn back to the right side, level, the head ahead; driven straight out at the chest in
    # a lunge, both arms long; held a beat as it comes back; back toward the guard
    'k2h_thrust': [
        GUARD,
        (((-0.06, -0.46, 1.06), (0.10, -0.99, 0.05)), (0.0, 0.0, 1.0), -14, -2, BACK),
        (((-0.04, -0.70, 1.20), (0.12, -0.99, 0.0)), (0.0, 0.0, 1.0), 10, 14, LUNGE),
        (((-0.04, -0.64, 1.16), (0.12, -0.98, -0.12)), (0.0, 0.0, 1.0), 8, 12, LUNGE),
        (((-0.12, -0.40, 1.10), (0.15, -0.62, 0.77)), (0.0, -0.77, 0.62), 4, 4, MID),
    ],
}
# an in-between a blend would get wrong: the sweep swings round the right side between its wind-up and its hit
BETWEEN = {('k2h_side', 1): (((-0.34, -0.36, 1.14), (-0.80, -0.55, 0.10)), (0.55, -0.80, 0.0), -16, 6, MID),
           # the chop at its top, straight over the head in the same plane, so it never turns across the face
           ('k2h_overhead', 1): (((-0.10, -0.30, 1.86), (-0.03, -0.25, 0.97)), (0.0, -0.97, -0.25), -2, 4, MID)}


def _lerp(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def _unit(v):
    n = sum(x * x for x in v) ** 0.5
    return tuple(x / n for x in v)


def blend(a, b, t=0.5):
    (sa, la), ea, ta, lna, lga = a
    (sb, lb), eb, tb, lnb, lgb = b
    legs = {j: _lerp(lga.get(j, onehand.GUARD[j]), lgb.get(j, onehand.GUARD[j]), t) for j in set(lga) | set(lgb)}
    return ((_lerp(sa, sb, t), _unit(_lerp(la, lb, t))), _unit(_lerp(ea, eb, t)), ta + (tb - ta) * t,
            lna + (lnb - lna) * t, legs)


def frames_of(name):
    keys, out = KEYS[name], []
    for i, k in enumerate(keys):
        out.append(k)
        if i + 1 < len(keys):
            out.append(BETWEEN.get((name, i)) or blend(k, keys[i + 1]))
    return out   # 9: the keys at 0, 2, 4 (the hit), 6, 8


FRAMES = {name: frames_of(name) for name in KEYS}


def held(p, key, edge):
    """The weapon in both fists: the right at `key`, the weapon slid down through it by the hold's slide, the left
    closed on it the hold's gap below the right."""
    slide, gap = HOLD
    at, way = key
    M = poses.axe_at(p, at, way, edge, pole_r=(-1, 0.6, -0.3))
    w = Vector(M.col[2][:3]).normalized()
    right = M.translation.copy()
    M.translation = right - w * slide
    R = poses.root_matrix(p).inverted()
    poses.grip(p, 'L', tuple(R @ (right - w * gap)), tuple(R.to_3x3() @ w), (1, 0.3, -0.5))
    return M


def move(name):
    def frame_of(frame, view, yaw):
        key, edge, turn, lean, legs = FRAMES[name][frame]
        p = onehand._stance(legs, yaw, turn, lean)
        return p, {'axe': held(p, key, edge), 'fist': {'L': True, 'R': True}}
    return frame_of


for name in KEYS:
    poses.ANIMS[name] = move(name)
    poses.FISTS[name] = 'LR'
    layers.ANIMS[name] = len(FRAMES[name])

layers.main()
