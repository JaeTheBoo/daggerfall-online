"""The first-person forge's hand: a left hand that opens and closes, under the arm's garments (fparm.py).

Each finger, the thumb and the palm are their own piece, each a tube shaped by numbers with the fingers straight
(`meshes`). A pose bends them by turning their vertices about their joints, each turned by its share of the joint's
angle where the joint's bend blends, so a knuckle bends as a tube does (`pose`). The fitter and the renderer bend the same mesh the same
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
# a punch's: the same joints held to a fist (the thumb across the fingers' middle joints), the wrist free
FIST = {'knuckle': 88.0, 'fold': 100.0, 'spread': 0.0, 'thumb_in': 55.0, 'thumb_bend': 45.0, 'wrist': 0.0, 'tilt': 0.0}
FIST_JOINTS = tuple((n, step / 2, ((FIST[n] - 15.0, FIST[n] + 15.0) if n not in ('wrist', 'tilt') else lim), unit,
                     FIST[n]) for n, step, lim, unit, _ in JOINTS)


def _unit(v):
    v = np.asarray(v, dtype=np.float64)
    return v / np.linalg.norm(v)


def _fan(deg):
    a = math.radians(deg)
    return np.array([math.sin(a), 0.0, math.cos(a)])


def _knuckle(i):
    return np.array([FINGER_X[i], -0.002, WRIST + KNUCKLES - FINGER_BACK[i]])


def _gauss(s, at, width):
    return np.exp(-0.5 * ((s - at) / width) ** 2)


def _tube(a, way, up, s, w, h, lift=None, wl=None, hb=None, drop=0.0, power=2.6, n=24):
    """A tube along the line from `a` the way `way`, its rings at distances `s`: each a superellipse (`power`: 2 round,
    more squarer) `w` to each side (`wl` the -side's, else `w`) and `h` up (`hb` down, else `h`), its back lifted by
    `lift` (a knuckle's bump: on the back alone) and its middle `drop` below the line. Both ends closed. Returns
    (vertices, triangles)."""
    way = _unit(way)
    up = _unit(np.asarray(up, float) - way * (np.asarray(up, float) @ way))
    side = np.cross(up, way)
    th = np.linspace(0.0, 2 * np.pi, n, endpoint=False)
    c, sn = np.cos(th), np.sin(th)
    ex, ey = np.sign(c) * np.abs(c) ** (2 / power), np.sign(sn) * np.abs(sn) ** (2 / power)
    wl = w if wl is None else wl
    hb = h if hb is None else hb
    lift = np.zeros_like(s) if lift is None else lift
    rows = []
    for k in range(len(s)):
        x = np.where(c > 0, w[k], wl[k]) * ex
        y = np.where(sn > 0, h[k] + lift[k] * np.maximum(sn, 0.0) ** 2, hb[k]) * ey - drop
        rows.append(a + np.outer(np.full(n, s[k]), way) + np.outer(x, side) + np.outer(y, up))
    v = np.concatenate(rows + [(a + way * s[0])[None], (a + way * s[-1])[None]])
    tris = []
    for k in range(len(s) - 1):
        for j in range(n):
            p, q = k * n + j, k * n + (j + 1) % n
            tris += [(p, q, q + n), (p, q + n, p + n)]
    first, last = len(v) - 2, len(v) - 1
    for j in range(n):
        tris += [(first, (j + 1) % n, j), (last, (len(s) - 1) * n + j, (len(s) - 1) * n + (j + 1) % n)]
    return v, np.array(tris, dtype=np.int64)


def _rounded(s, end, r):
    """How much of a tube's girth is left toward its rounded end at `end`, over its last `r`: a quarter circle."""
    t = np.clip((s - (end - r)) / r, 0.0, 1.0)
    return np.sqrt(np.maximum(1.0 - t * t, 0.0)) * 0.97 + 0.03


def _finger(i):
    """One finger straight along its fan, in a thick glove: a little flatter than round, a proud knuckle where it
    leaves the hand, each joint a rounded bump on its back with a slight waist past it, tapering to a rounded tip."""
    r, (L1, L2, L3) = FINGER_R[i], FINGER_LEN[i]
    end = L1 + L2 + L3
    s = np.concatenate([np.linspace(-0.02, end - 0.9 * r, 44), end - 0.9 * r + 0.9 * r * np.sin(np.linspace(0.08, 1.0, 10) * np.pi / 2)])
    g = (np.interp(s, [-0.02, -0.008, 0.0, L1, L1 + L2, end], [0.9, 1.04, 1.04, 0.95, 0.89, 0.84])
         + 0.07 * _gauss(s, 0.0, 0.004) + 0.045 * _gauss(s, L1, 0.0035) + 0.035 * _gauss(s, L1 + L2, 0.003)
         - 0.035 * _gauss(s, L1 + 0.008, 0.003) - 0.03 * _gauss(s, L1 + L2 + 0.006, 0.0025))
    w = r * g * _rounded(s, end, 0.9 * r)
    lift = r * (0.3 * _gauss(s, 0.0, 0.005) + 0.14 * _gauss(s, L1, 0.004) + 0.1 * _gauss(s, L1 + L2, 0.0035))
    return _tube(_knuckle(i), _fan(FINGER_FAN[i]), (0.0, 1.0, 0.0), s, w, 0.82 * w, lift=lift, drop=0.05 * r)


def _thumb():
    """The thumb, in the glove: a broad root in the heel of the hand, its two joints bumps on its back, a rounded
    tip."""
    a = np.array([THUMB_ROOT[0], THUMB_ROOT[1], WRIST + THUMB_ROOT[2]])
    d = _unit(THUMB_WAY)
    Lm, Lp, Ld = THUMB_LEN
    end = Lm + Lp + Ld
    s = np.concatenate([np.linspace(-0.014, end - 0.012, 40), end - 0.012 + 0.012 * np.sin(np.linspace(0.08, 1.0, 10) * np.pi / 2)])
    g = np.interp(s, [-0.014, 0.012, Lm, Lm + Lp, end], [1.25, 1.18, 0.9, 0.82, 0.76]) + 0.05 * _gauss(s, Lm, 0.004)
    w = THUMB_R[0] * g * _rounded(s, end, 0.012)
    lift = THUMB_R[0] * (0.12 * _gauss(s, Lm, 0.005) + 0.1 * _gauss(s, Lm + Lp, 0.004))
    return _tube(a, d, (-0.55, 0.8, 0.0), s, w, 0.85 * w, lift=lift)


def _palm():
    """The wrist and the hand: a broad, flat slab, squarer than round, widening from the wrist to the knuckles and
    thinning, its back gently domed, the thumb's pad full under its thumb side, rounded off where the fingers leave
    it."""
    z = np.linspace(-0.024, KNUCKLES - 0.01, 40)
    u = z / KNUCKLES
    end = 1.0 - 0.01 / KNUCKLES
    roll = _rounded(u, end, 0.3)
    w = np.interp(u, [-0.3, 0.0, 0.7, 1.0], [0.033, 0.034, 0.044, 0.045]) * (0.72 + 0.28 * roll)
    wl = w + 0.007 * _gauss(u, 0.35, 0.2)          # the thumb's pad, on its side
    h = np.interp(u, [-0.3, 0.0, 0.6, 1.0], [0.023, 0.022, 0.017, 0.016]) * (0.3 + 0.7 * roll)
    hb = h + 0.004 * _gauss(u, 0.45, 0.25)          # the palm's own pads
    return _tube(np.array([0.0, 0.0, WRIST]), (0.0, 0.0, 1.0), (0.0, 1.0, 0.0), z, w, h, wl=wl, hb=hb,
                 lift=0.004 * _gauss(u, 0.55, 0.3), power=3.2, n=32)


PIECES = ('palm', 'thumb', 'f0', 'f1', 'f2', 'f3')


def meshes():
    """Each piece's mesh, straight, by name: (vertices, triangles). Fingers and thumb are their own, so a groove stays
    between them; where each leaves the palm is a glove's seam."""
    return {'palm': _palm(), 'thumb': _thumb(), **{f'f{i}': _finger(i) for i in range(4)}}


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
    out['thumb'] = {'on': piece == PIECES.index('thumb'), 'way': d, 'cmc': a, 'mcp': a + d * Lm, 'ip': a + d * (Lm + Lp),
                    'w': [_smooth((s + 0.012 * hand_k) / (0.016 * hand_k)), _smooth((s - Lm + b) / (2 * b)),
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
