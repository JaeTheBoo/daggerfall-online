"""Scratch: the dual-wield set's key poses and in-betweens for the owner's review (both blades down crossing, right
then left side cuts, alternating jabs), drawn by the forge's own layers.py without touching the repo.

A blade in each fist, each keyed as the one-handed set's: (the fist, the blade's line up from it). The guard is the
pair's own (onehand.py TWIN_GUARD), the V the game's twin idle stands in, so each blow starts and ends there.

Body space (poses.py): +X the body's left, -Y ahead, +Z up. Turn: the chest's, + to the left. Lean: + forward.

    python3.13 -I k2w.py <out dir> <anims> <right layer> <left layer>   (from /home/user/sprites)
"""
import sys

FORGE = '/home/user/sprites/tools/sprite-forge'
sys.path.insert(0, FORGE)
out, anims, right, left = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
sys.argv = ['layers.py', '--body', 'male', '--out', out, '--anims', anims, '--layers', f'body,{right},{left}']

import layers  # noqa: E402
import onehand  # noqa: E402
import poses  # noqa: E402

BACK = {'thigh_L': (-16, -8, -12), 'shin_L': (10, 0, 0), 'thigh_R': (8, 10, 16), 'shin_R': (30, 0, 0)}
MID = {'thigh_L': (-26, -8, -12), 'shin_L': (24, 0, 0), 'thigh_R': (18, 10, 16), 'shin_R': (16, 0, 0)}
LUNGE = {'thigh_L': (-34, -8, -12), 'shin_L': (34, 0, 0), 'thigh_R': (26, 10, 16), 'shin_R': (8, 0, 0)}

# each key: (the right blade, the left blade, turn, lean, legs)
GUARD = (onehand.TWIN_GUARD[0], onehand.TWIN_GUARD[1], 0, 0, onehand.TWIN_LEGS)
KEYS = {
    # 1. both down, crossing: both raised high over the head in a V, the blades back; brought down together so they
    # cross in an X before the chest; carried on down, still crossed, to the knees; back to the guard
    'k2w_overhead': [
        GUARD,
        (((-0.20, 0.00, 1.80), (-0.25, 0.50, 0.83)), ((0.20, 0.00, 1.80), (0.25, 0.50, 0.83)), 0, -6, BACK),
        (((-0.13, -0.55, 1.36), (0.40, -0.88, -0.25)), ((0.13, -0.55, 1.34), (-0.40, -0.88, -0.25)), 0, 12, LUNGE),
        (((-0.12, -0.52, 1.08), (0.45, -0.72, -0.52)), ((0.12, -0.52, 1.06), (-0.45, -0.72, -0.52)), 0, 14, LUNGE),
        (((-0.26, -0.32, 1.06), (-0.30, -0.60, 0.74)), ((0.24, -0.36, 1.02), (0.35, -0.65, 0.67)), 0, 4, MID),
    ],
    # 2. right then left: the right drawn back out to the right at the shoulder, the left held ahead; the right swept
    # flat across the front while the left draws back out to the left; the left swept back across the other way while
    # the right comes back; back to the guard
    'k2w_side': [
        GUARD,
        (((-0.48, -0.04, 1.40), (-0.55, 0.75, 0.35)), ((0.24, -0.40, 1.10), (0.35, -0.70, 0.62)), -30, 0, BACK),
        (((-0.06, -0.62, 1.28), (0.80, -0.58, 0.05)), ((0.42, -0.06, 1.38), (0.55, 0.75, 0.35)), 16, 8, LUNGE),
        (((-0.28, -0.26, 1.10), (-0.30, -0.62, 0.72)), ((0.06, -0.62, 1.26), (-0.80, -0.58, 0.05)), -14, 8, LUNGE),
        (((-0.28, -0.28, 1.06), (-0.38, -0.56, 0.73)), ((0.26, -0.36, 1.00), (0.42, -0.63, 0.65)), -2, 4, MID),
    ],
    # 3. alternating jabs: both drawn back by the ribs, the points ahead; the right driven out, the left kept back;
    # the left driven out as the right comes back; back to the guard
    'k2w_thrust': [
        GUARD,
        (((-0.24, 0.02, 1.18), (0.20, -0.97, 0.05)), ((0.24, 0.02, 1.16), (-0.20, -0.97, 0.05)), 0, -2, BACK),
        (((-0.10, -0.68, 1.26), (0.18, -0.98, 0.0)), ((0.24, 0.00, 1.16), (-0.20, -0.97, 0.05)), 16, 10, LUNGE),
        (((-0.24, 0.00, 1.18), (0.20, -0.97, 0.05)), ((0.10, -0.66, 1.24), (-0.18, -0.98, 0.0)), -14, 10, LUNGE),
        (((-0.28, -0.28, 1.06), (-0.38, -0.56, 0.73)), ((0.26, -0.36, 1.00), (0.42, -0.63, 0.65)), -2, 4, MID),
    ],
}
# in-betweens a blend would get wrong: the overhead's top, both straight up; each side cut's blade swinging round its
# own side, where a blend of two lines pointing nearly opposite ways would turn it over the top
BETWEEN = {
    ('k2w_overhead', 1): (((-0.15, -0.26, 1.86), (-0.05, -0.25, 0.97)), ((0.15, -0.26, 1.86), (0.05, -0.25, 0.97)),
                          0, 4, MID),
    ('k2w_side', 1): (((-0.38, -0.45, 1.36), (-0.75, -0.55, 0.20)), ((0.34, -0.22, 1.24), (0.55, 0.05, 0.83)),
                      -6, 4, MID),
    ('k2w_side', 2): (((-0.18, -0.46, 1.18), (0.30, -0.75, 0.58)), ((0.36, -0.42, 1.32), (0.75, -0.55, 0.20)),
                      2, 8, LUNGE),
}


def _lerp(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def _unit(v):
    n = sum(x * x for x in v) ** 0.5
    return tuple(x / n for x in v)


def _blade(a, b, t):
    return (_lerp(a[0], b[0], t), _unit(_lerp(a[1], b[1], t)))


def blend(a, b, t=0.5):
    ra, la, ta, lna, lga = a
    rb, lb, tb, lnb, lgb = b
    legs = {j: _lerp(lga.get(j, onehand.GUARD[j]), lgb.get(j, onehand.GUARD[j]), t) for j in set(lga) | set(lgb)}
    return (_blade(ra, rb, t), _blade(la, lb, t), ta + (tb - ta) * t, lna + (lnb - lna) * t, legs)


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
        r, l, turn, lean, legs = FRAMES[name][frame]
        p = onehand._stance(legs, yaw, turn, lean)
        return p, {'axe': onehand.sword(p, 'R', r), 'off': onehand.sword(p, 'L', l), 'fist': {'L': True, 'R': True}}
    return frame_of


for name in KEYS:
    poses.ANIMS[name] = move(name)
    poses.FISTS[name] = 'LR'
    layers.ANIMS[name] = len(FRAMES[name])
onehand.TWIN = onehand.TWIN + tuple(KEYS)   # the left blade's layer is drawn in the pair's moves

layers.main()
