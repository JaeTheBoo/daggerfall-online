"""The first-person forge's climbing arm: a gloved left hand that opens and closes, on a forearm in a grey sleeve.

Each finger, the thumb and the palm are their own blended pieces, made once in Blender with the fingers straight. A
pose bends them by turning their vertices about their joints, each turned by its share of the joint's angle where the
joint's bend blends, so a knuckle bends as a tube does (`pose`). The fitter and the renderer bend the same mesh the same
way. The arm's space is fpmodel's: the elbow at the origin, the forearm up +Z to the wrist at WRIST, the back of the
hand +Y, the thumb toward -X (a left hand, its back to the eye, has its thumb on the right)."""
import math

import numpy as np

WRIST = 0.27   # elbow to wrist
KNUCKLES = 0.088   # wrist to the middle finger's knuckle, at hand 1

# the fingers, index to little: across the knuckles, how far back each knuckle sits, each joint's length, each's girth
# and its fan from the middle (degrees about Y)
FINGER_X = (-0.03, -0.0105, 0.0095, 0.028)
FINGER_BACK = (0.004, 0.0, 0.004, 0.014)
FINGER_LEN = ((0.042, 0.025, 0.021), (0.046, 0.029, 0.023), (0.043, 0.027, 0.022), (0.034, 0.02, 0.019))
FINGER_R = (0.0119, 0.0123, 0.0118, 0.0105)   # a thick glove's: pressed together
FINGER_FAN = (-3.0, -1.0, 1.0, 4.0)
SPREAD_SHARE = (-1.5, -0.5, 0.5, 1.5)   # each finger's share of the pose's `spread`
DIP_SHARE = 0.75                        # the last joint bends this share of the middle one's angle
# the thumb: its root in the palm by the wrist, its rest way (out to the side and forward, a little under the palm),
# its three bones and their girths
THUMB_ROOT = (-0.022, -0.01, 0.012)
THUMB_WAY = (-0.62, -0.25, 0.75)
THUMB_LEN = (0.04, 0.031, 0.027)
THUMB_R = (0.019, 0.0162, 0.0145)
THUMB_TOWARD = (0.5, -0.8, 0.2)         # the way its bend curls it: across the palm and under it
BLEND = (0.008, 0.006, 0.005)           # how far each side of a knuckle, middle joint and last joint the bend blends
WRIST_BLEND = 0.014

# the pose's joints beyond the arm's place: (name, the fit's step, its bounds, the prior's unit, its rest), degrees
JOINTS = (
    ('knuckle', 12.0, (-20.0, 100.0), 30.0, 0.0),     # the fingers' knuckles, bent toward the palm
    ('fold', 12.0, (-10.0, 115.0), 30.0, 0.0),        # their middle joints (the last joints follow, DIP_SHARE)
    ('spread', 3.0, (-6.0, 16.0), 10.0, 0.0),         # the fingers fanned apart
    ('thumb_in', 10.0, (-30.0, 95.0), 30.0, 0.0),     # the thumb turned from beside the palm to under it
    ('thumb_bend', 10.0, (-15.0, 85.0), 30.0, 0.0),   # its two joints bent
    ('wrist', 8.0, (-70.0, 70.0), 25.0, 0.0),         # the wrist bent toward the palm
    ('tilt', 6.0, (-35.0, 35.0), 20.0, 0.0),          # and toward the little finger
)


def _unit(v):
    v = np.asarray(v, dtype=np.float64)
    return v / np.linalg.norm(v)


def _fan(deg):
    a = math.radians(deg)
    return np.array([math.sin(a), 0.0, math.cos(a)])


def _knuckle(i):
    return np.array([FINGER_X[i], -0.002, WRIST + KNUCKLES - FINGER_BACK[i]])


def _finger_blobs(i):
    """One finger straight along its fan: its knuckle, three joints and their knuckles, a little fuller in the glove."""
    from body import blob, seg
    d, r = _fan(FINGER_FAN[i]), FINGER_R[i]
    a = _knuckle(i)
    up = np.array([0.0, 1.0, 0.0])
    out = [blob(tuple(a + d * 0.002 + up * 0.007), (r * 1.15, r * 0.95, r * 1.2))]   # the knuckle, standing proud
    for k, (L, rk) in enumerate(zip(FINGER_LEN[i], (r, r * 0.93, r * 0.85))):
        b = a + d * L
        out.append(seg(tuple(a), tuple(b), rk, rk * 0.92))
        if k < 2:   # the joint's knuckle, rounded on the back
            out.append(blob(tuple(b + up * 0.0025), (rk * 1.04, rk * 0.92, rk * 1.05)))
        a = b
    return out


def _thumb_blobs():
    from body import blob, seg
    d = _unit(THUMB_WAY)
    a = np.array([THUMB_ROOT[0], THUMB_ROOT[1], WRIST + THUMB_ROOT[2]])
    out = [blob(tuple(a + d * 0.014), (0.022, 0.019, 0.028), along=tuple(d))]   # the thumb's root, a full pad
    for k, (L, r) in enumerate(zip(THUMB_LEN, THUMB_R)):
        b = a + d * L
        out.append(seg(tuple(a), tuple(b), r, r * 0.9))
        if k:
            out.append(blob(tuple(b), (r, r * 0.95, r)))
        a = b
    return out


def _palm_blobs():
    """The wrist, the back of the hand and the palm, the heel of the hand and the thumb's pad."""
    from body import blob
    z0 = WRIST
    return [
        blob((0.0, -0.002, z0 + 0.004), (0.036, 0.024, 0.03)),           # the wrist, in the glove's cuff
        blob((0.0, 0.003, z0 + 0.048), (0.043, 0.017, 0.05)),            # the back of the hand, broad and flat
        blob((0.001, -0.009, z0 + 0.044), (0.04, 0.016, 0.044)),         # the palm
        blob((0.025, -0.01, z0 + 0.038), (0.02, 0.017, 0.034)),          # the heel of the hand, little finger's side
        blob((-0.026, -0.014, z0 + 0.03), (0.02, 0.019, 0.03)),          # the thumb's pad
    ]


PIECES = ('palm', 'thumb', 'f0', 'f1', 'f2', 'f3')


def pieces():
    """Each piece's blobs, by name: blended within a piece, never across two (a groove stays between fingers)."""
    return {'palm': _palm_blobs, 'thumb': _thumb_blobs,
            **{f'f{i}': (lambda i=i: _finger_blobs(i)) for i in range(4)}}


def rig(v, piece, hand_k):
    """Each vertex's place on its piece's bones, from the hand's rest mesh `v` (the arm's space, the hand grown
    `hand_k` about the wrist) and the piece each vertex is (`piece`, an index into PIECES, -1 the forearm): what `pose`
    turns. Returns a dict of arrays."""
    wrist = np.array([0.0, 0.0, WRIST])
    grow = lambda p: wrist + (np.asarray(p) - wrist) * hand_k   # noqa: E731
    out = {'piece': piece, 'k': hand_k, 'wrist': wrist,
           'w_wrist': _smooth((v[:, 2] - (WRIST - WRIST_BLEND * hand_k)) / (2 * WRIST_BLEND * hand_k))}
    for i in range(4):
        d = _fan(FINGER_FAN[i])
        a = grow(_knuckle(i))
        s = (v - a) @ d
        L1, L2, _ = (x * hand_k for x in FINGER_LEN[i])
        b0, b1, b2 = (x * hand_k for x in BLEND)
        on = piece == PIECES.index(f'f{i}')
        out[f'f{i}'] = {'on': on, 'way': d, 'mcp': a, 'pip': a + d * L1, 'dip': a + d * (L1 + L2),
                        'w': [_smooth((s + b0) / (2 * b0)), _smooth((s - L1 + b1) / (2 * b1)),
                              _smooth((s - L1 - L2 + b2) / (2 * b2))]}
    d = _unit(THUMB_WAY)
    a = grow([THUMB_ROOT[0], THUMB_ROOT[1], WRIST + THUMB_ROOT[2]])
    s = (v - a) @ d
    Lm, Lp, _ = (x * hand_k for x in THUMB_LEN)
    b = BLEND[1] * hand_k
    out['thumb'] = {'on': piece == PIECES.index('thumb'), 'way': d, 'cmc': a, 'mcp': a + d * Lm,
                    'ip': a + d * (Lm + Lp),
                    'w': [_smooth((s + 0.01 * hand_k) / (0.02 * hand_k)), _smooth((s - Lm + b) / (2 * b)),
                          _smooth((s - Lm - Lp + b) / (2 * b))]}
    return out


def _smooth(x):
    x = np.clip(x, 0.0, 1.0)
    return x * x * (3.0 - 2.0 * x)


def _turn(v, pivot, axis, deg, w):
    """`v` turned about `axis` through `pivot`, each vertex by its weight `w` of `deg` degrees (Rodrigues')."""
    if not deg:
        return v
    a = np.radians(deg) * w
    k = _unit(axis)
    p = v - pivot
    c, s = np.cos(a)[:, None], np.sin(a)[:, None]
    return pivot + p * c + np.cross(k, p) * s + k * (p @ k)[:, None] * (1.0 - c)


def pose(v, R, P):
    """The rest mesh `v` bent to pose `P` (its JOINTS' values, degrees) by rig `R`: each finger's last, middle and first
    knuckles, the thumb's joints and its turn under the palm, then the wrist, each about its pivot at rest."""
    out = v.copy()
    get = lambda n: float(P.get(n, 0.0))   # noqa: E731
    knuckle, fold, spread = get('knuckle'), get('fold'), get('spread')
    for i in range(4):
        F = R[f'f{i}']
        on = F['on']
        if not on.any():
            continue
        x = out[on]
        flex = np.cross([0.0, 1.0, 0.0], F['way'])   # a finger's bend takes it toward the palm (-Y)
        x = _turn(x, F['dip'], flex, fold * DIP_SHARE, F['w'][2][on])
        x = _turn(x, F['pip'], flex, fold, F['w'][1][on])
        x = _turn(x, F['mcp'], flex, knuckle, F['w'][0][on])
        x = _turn(x, F['mcp'], [0.0, 1.0, 0.0], spread * SPREAD_SHARE[i], F['w'][0][on])
        out[on] = x
    T = R['thumb']
    on = T['on']
    if on.any():
        x = out[on]
        bend = np.cross(T['way'], _unit(THUMB_TOWARD))
        x = _turn(x, T['ip'], bend, get('thumb_bend') * 0.9, T['w'][2][on])
        x = _turn(x, T['mcp'], bend, get('thumb_bend'), T['w'][1][on])
        x = _turn(x, T['cmc'], [0.0, 0.0, 1.0], get('thumb_in'), T['w'][0][on])
        out[on] = x
    out = _turn(out, R['wrist'], [1.0, 0.0, 0.0], get('wrist'), R['w_wrist'])
    out = _turn(out, R['wrist'], [0.0, 1.0, 0.0], get('tilt'), R['w_wrist'])
    return out
