"""Scratch: the one-handed set's key poses for the owner's review, drawn by the forge's own layers.py without
touching the repo. Each attack is five keys: guard, wind-up, hit, follow-through, back toward guard.

Body space (poses.py): the ground under the body, +X its left, -Y ahead, +Z up. A sword key is (the right fist, the
blade's line up from it). A left key is where the empty left fist sits. Turn: the chest's turn, degrees, + to the left
(the right shoulder forward). Lean: + forward.

    python3.13 -I k1h.py <out dir> <anims>      (run from /home/user/sprites, FORGE_LOOKS set to a scratch index)
"""
import os
import sys

FORGE = '/home/user/sprites/tools/sprite-forge'
sys.path.insert(0, FORGE)
out, anims = sys.argv[1], sys.argv[2]
sys.argv = ['layers.py', '--body', 'male', '--out', out, '--anims', anims, '--layers', 'body,sword_steel']

import layers  # noqa: E402
import onehand  # noqa: E402
import poses  # noqa: E402

GUARD_SWORD = ((-0.22, -0.36, 1.06), (0.1, -0.62, 0.78))
GUARD_LEFT = (0.22, -0.20, 1.05)
BACK = {'thigh_L': (-16, -8, -12), 'shin_L': (10, 0, 0), 'thigh_R': (8, 10, 16), 'shin_R': (30, 0, 0)}
MID = {'thigh_L': (-26, -8, -12), 'shin_L': (24, 0, 0), 'thigh_R': (18, 10, 16), 'shin_R': (16, 0, 0)}
LUNGE = {'thigh_L': (-34, -8, -12), 'shin_L': (34, 0, 0), 'thigh_R': (26, 10, 16), 'shin_R': (8, 0, 0)}

# each key: (sword, left fist, turn, lean, legs)
GUARD = (GUARD_SWORD, GUARD_LEFT, 0, 0, {})
KEYS = {
    # 1. overhead: raised over the right shoulder, blade back behind the head; brought straight down in front at
    # arm's length; through low ahead; back up toward the guard
    'k1h_overhead': [
        GUARD,
        (((-0.18, 0.02, 1.78), (0.0, 0.55, 0.84)), (0.18, -0.32, 1.25), -10, -6, BACK),
        (((-0.08, -0.60, 1.36), (0.30, -0.90, -0.30)), (0.24, 0.05, 1.00), 6, 10, LUNGE),
        (((0.06, -0.50, 1.06), (0.50, -0.62, -0.60)), (0.26, 0.08, 0.98), 12, 14, LUNGE),
        (((-0.20, -0.40, 1.12), (0.08, -0.75, 0.66)), (0.22, -0.12, 1.02), 2, 4, MID),
    ],
    # 2. side cut: drawn back out to the right at the shoulder, the chest wound right; swept flat across the front at
    # chest height, the arm long; carried through to the left; back toward the guard
    'k1h_side': [
        GUARD,
        (((-0.48, -0.04, 1.40), (-0.55, 0.75, 0.35)), (0.10, -0.34, 1.20), -32, 0, BACK),
        (((-0.06, -0.62, 1.28), (0.80, -0.58, 0.05)), (0.26, 0.04, 1.02), 6, 8, LUNGE),
        (((0.30, -0.46, 1.20), (0.90, 0.30, -0.05)), (0.28, 0.10, 1.00), 30, 10, LUNGE),
        (((-0.18, -0.40, 1.10), (0.10, -0.75, 0.65)), (0.22, -0.12, 1.02), 4, 4, MID),
    ],
    # 3. thrust: drawn back by the right ribs, the point ahead, the chest wound right; driven straight out in a lunge,
    # the right shoulder leading; held a beat as it comes back; back toward the guard
    'k1h_thrust': [
        GUARD,
        (((-0.26, 0.04, 1.18), (0.22, -0.97, 0.05)), (0.14, -0.38, 1.28), -22, -2, BACK),
        (((-0.10, -0.70, 1.26), (0.22, -0.975, 0.0)), (0.26, 0.12, 1.02), 18, 12, LUNGE),
        (((-0.12, -0.62, 1.22), (0.22, -0.97, -0.08)), (0.26, 0.10, 1.02), 14, 10, LUNGE),
        (((-0.20, -0.42, 1.10), (0.08, -0.80, 0.60)), (0.22, -0.12, 1.02), 4, 4, MID),
    ],
}


# an in-between a blend would get wrong: the side cut's blade swings round the right side between its wind-up and its
# hit, where a blend of two lines pointing nearly opposite ways would turn it over the top
BETWEEN = {('k1h_side', 1): (((-0.38, -0.45, 1.36), (-0.75, -0.55, 0.20)), (0.18, -0.16, 1.10), -14, 4, MID)}


def _lerp(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def _unit(v):
    n = sum(x * x for x in v) ** 0.5
    return tuple(x / n for x in v)


def blend(a, b, t=0.5):
    (sa, la), lefta, ta, lna, lga = a
    (sb, lb), leftb, tb, lnb, lgb = b
    joints = set(lga) | set(lgb)
    legs = {j: _lerp(lga.get(j, onehand.GUARD[j]), lgb.get(j, onehand.GUARD[j]), t) for j in joints}
    return ((_lerp(sa, sb, t), _unit(_lerp(la, lb, t))), _lerp(lefta, leftb, t), ta + (tb - ta) * t,
            lna + (lnb - lna) * t, legs)


def frames_of(name):
    keys, out = KEYS[name], []
    for i, k in enumerate(keys):
        out.append(k)
        if i + 1 < len(keys):
            out.append(BETWEEN.get((name, i)) or blend(k, keys[i + 1]))
    return out   # 9: the keys at 0, 2, 4 (the hit), 6, 8


FRAMES = {name: frames_of(name) for name in KEYS}


def move(name):
    def frame_of(frame, view, yaw):
        sword, left, turn, lean, legs = FRAMES[name][frame]
        p = onehand._stance(legs, yaw, turn, lean)
        poses.grip(p, 'L', left, (0.0, -0.3, 1.0), (1, 0.3, -0.5))   # the empty left fist where the key sets it
        return p, {'axe': onehand.sword(p, 'R', sword), 'fist': {'L': True, 'R': True}}
    return frame_of


for name in KEYS:
    poses.ANIMS[name] = move(name)
    poses.FISTS[name] = 'LR'
    layers.ANIMS[name] = len(FRAMES[name])

layers.main()
