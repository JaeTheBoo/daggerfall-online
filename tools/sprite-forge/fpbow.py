"""The first-person bow (WEAPON09.CIF): the bow, its string, an arrow and both arms, one part posed as one picture.

The part's space is the bow's: its root the grip's middle, its axis +Z up the upper limb, the string toward -Y (the
archer), +X to the archer's right. The bow is braced: each limb bends back as an arc until the string, straight between
the tips, stands `brace` from the grip. Drawn, the limbs bend further so the string keeps its length, the nock pulled
back `draw` of `draw_len`. The arrow lies from the nock over the bow hand, left of the stave; the right hand's hooked
fingers hold the string at the nock. Both arms are the one arm every first-person hand wears (fparm.py): the left fist
round the grip, the right hand drawing. An arm or the arrow taken away (`hand_r`, `arrow` under a half) shrinks to a
point, so every pose keeps the part's vertices."""
import math

import numpy as np

import fparm
import fphand

# the bow's sizes: a long bow by default, Daggerfall's (a short bow is shorter, recurved: BOW_TYPES)
SHAPE = {
    'bow_len': 0.8,      # metres from the grip to each tip, along the limb
    'bow_w': 0.034,      # a limb's width at the grip
    'bow_t': 0.024,      # its thickness, back to belly
    'brace': 0.16,       # the braced string's distance from the grip
    'draw_len': 0.25,    # how far back a full draw pulls the nock past the brace
    'recurve': 0.0,      # radians the last share of each limb turns forward
    'grip_len': 0.11,    # the wrap's length
    'fist_z': 0.0,       # where the bow fist's middle sits up the wrap
    'rest_z': 0.0,       # and where the arrow lies on it, over the fist
    'draw_hand': 1.0,    # the drawing arm's size about the nock: Daggerfall paints the near hand as big as the far
    'arrow_len': 0.46,   # nock to point: at full draw its point reaches the bow, as Daggerfall's
    'hand': 1.0,         # the gloved hands' size (the arm's own)
    'arm_r': 1.0,        # the sleeves' girth
    'cuff': 1.8,         # the gloves' cuff
    'thumb': 1.0,
}
# a bow type's own bow over the long bow's fitted one: its limbs' length and width a share of the long bow's, and its
# tips' recurve; the hands, the draw and the arrow stay the archive's, so every type plays the same shot
BOW_TYPES = {
    'Long': {},
    'Short': {'bow_len': 0.5, 'bow_w': 0.85, 'recurve': 0.7},
}
SCALED = ('bow_len', 'bow_w')   # a type's shares; the rest of its values stand as they are


def typed(S, kind):
    """Shape `S` as bow type `kind` draws it."""
    own = BOW_TYPES[kind]
    return {**S, **{k: S[k] * v if k in SCALED else v for k, v in own.items()}}
AXIS = 0.8   # metres up the axis a pose aims along: every bow type's, so a short bow stands where the long bow does
MATS = fparm.mats() + ('wood', 'wrap', 'string', 'shaft', 'fletch', 'head', 'collar')
WOOD, WRAP, STRING, SHAFT, FLETCH, HEAD, COLLAR = range(len(fparm.mats()), len(MATS))
# (name, the fit's step, its bounds, the prior's unit, its rest): the draw, the arrow and the drawing hand there or
# not, the drawing arm's swing from the arrow's line, the bow arm's turn about the grip, each hand's joints
JOINTS = (
    ('draw', 0.04, (0.0, 1.0), 0.3, 0.0),
    ('arrow', 0.0, (0.0, 1.0), 1.0, 1.0),
    ('hand_r', 0.0, (0.0, 1.0), 1.0, 1.0),
    ('r_yaw', 4.0, (-70.0, 70.0), 20.0, 0.0),     # the drawing forearm out to the right (about the stave's axis)
    ('r_pitch', 4.0, (-70.0, 70.0), 20.0, 0.0),   # and up (about the bow's width)
    ('r_roll', 6.0, (-90.0, 90.0), 30.0, 0.0),    # turned about itself
    ('r_knuckle', 6.0, (-20.0, 100.0), 30.0, 15.0),
    ('r_fold', 6.0, (-10.0, 115.0), 30.0, 85.0),
    ('r_thumb_in', 6.0, (-45.0, 95.0), 30.0, 40.0),
    ('r_thumb_bend', 6.0, (-15.0, 85.0), 30.0, 30.0),
    ('l_turn', 4.0, (-90.0, 90.0), 20.0, 0.0),    # the bow arm about the stave
    ('l_lean', 4.0, (-90.0, 90.0), 20.0, 0.0),    # and up or down from square to it
)
REST = {j[0]: j[4] for j in JOINTS}
FIST = dict(fphand.FIST)   # the bow hand's grip
RINGS = 24                 # rings along each limb
SHAFT_R = 0.0055   # the arrow's shaft: as thick as Daggerfall paints it


def _join(pieces):
    """Meshes as one: each piece (vertices, triangles, a material for all its triangles or one each)."""
    vs, ts, ms, base = [], [], [], 0
    for v, t, m in pieces:
        vs.append(np.asarray(v, float))
        ts.append(np.asarray(t, np.int64) + base)
        ms.append(np.broadcast_to(np.asarray(m, np.int64), (len(t),)))
        base += len(v)
    return np.concatenate(vs), np.concatenate(ts), np.concatenate(ms)


def _bend(S, theta, n=RINGS):
    """One limb from the grip (t 0) to its tip (t 1), bent `theta` radians as an arc, its last share recurved forward:
    (points (n, 2) as (y, z), each ring's angle back from +Z)."""
    t = np.linspace(0.0, 1.0, n)
    rc = S['recurve'] * np.clip((t - 0.72) / 0.28, 0.0, 1.0) ** 2
    ang = theta * t - rc
    step = S['bow_len'] / (n - 1)
    dz, dy = np.cos(ang) * step, -np.sin(ang) * step
    z = np.concatenate([[0.0], np.cumsum((dz[1:] + dz[:-1]) / 2)])
    y = np.concatenate([[0.0], np.cumsum((dy[1:] + dy[:-1]) / 2)])
    return np.stack([y, z], axis=1), ang


def _theta_for(S, f, lo=0.0, hi=2.5):
    """The bend whose `f(points)` is zero, by halving (f rises with the bend)."""
    for _ in range(48):
        mid = (lo + hi) / 2
        if f(_bend(S, mid)[0]) > 0:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2


def bow_curve(S, draw):
    """The limb's bend at `draw`: braced, the tip `brace` behind the grip; drawn, bent until the string reaches the nock
    at its length. Gives (points, angles, the nock's distance behind the grip)."""
    braced = _theta_for(S, lambda p: -p[-1, 0] - S['brace'])
    tip = _bend(S, braced)[0][-1]
    half = tip[1]   # the braced string's half-length
    back = S['brace'] + max(0.0, draw) * S['draw_len']
    theta = braced if draw <= 0 else _theta_for(
        S, lambda p: half - math.hypot(p[-1, 1], back + p[-1, 0]), lo=braced)
    pts, ang = _bend(S, theta)
    return pts, ang, back


def _limbs(S, draw):
    """Both limbs and the grip's wrap: (vertices, triangles, material a triangle)."""
    from fpmodel import loft
    pts, ang, _ = bow_curve(S, draw)
    out = []
    t = np.linspace(0.0, 1.0, len(pts))
    a = S['bow_w'] / 2 * (1.0 - 0.6 * t)
    b = S['bow_t'] / 2 * (1.0 - 0.45 * t)
    for sign in (1.0, -1.0):   # the upper limb, then the lower mirrored through the grip
        c = np.stack([np.zeros(len(pts)), pts[:, 0], sign * pts[:, 1]], axis=1)
        u = np.tile([1.0, 0.0, 0.0], (len(pts), 1))
        w = np.stack([np.zeros(len(pts)), np.cos(ang), sign * np.sin(ang)], axis=1)   # the limb's own back
        v, q = loft(c, u, w, a, b, n=10, caps=(False, True))
        out.append((v, q, WOOD))
    g = S['grip_len'] / 2
    z = np.linspace(-g, g, 16)
    along = lambda zz: (np.zeros(len(zz)), np.zeros(len(zz)), zz)   # noqa: E731
    v, q = loft(np.stack(along(z), axis=1), np.tile([1.0, 0.0, 0.0], (16, 1)), np.tile([0.0, 1.0, 0.0], (16, 1)),
                np.full(16, S['bow_w'] * 0.54), np.full(16, S['bow_t'] * 0.66), n=16, caps=(True, True))
    out.append((v, q, WRAP))
    for end in (-1.0, 1.0):   # a rounded collar binding each end of the wrap, as Daggerfall's dark rings are
        cz = np.linspace(-1.0, 1.0, 9)
        bulge = np.sqrt(np.clip(1.0 - cz ** 2, 0.0, 1.0))
        v, q = loft(np.stack(along(end * g + cz * 0.011), axis=1), np.tile([1.0, 0.0, 0.0], (9, 1)),
                    np.tile([0.0, 1.0, 0.0], (9, 1)), S['bow_w'] * (0.54 + 0.18 * bulge),
                    S['bow_t'] * (0.66 + 0.22 * bulge), n=16, caps=(True, True))
        out.append((v, q, COLLAR))
    return _join(out), pts


def _tube(pts, r, n=6):
    """A thin tube along a polyline."""
    from fpmodel import loft
    pts = np.asarray(pts, float)
    d = np.gradient(pts, axis=0)
    d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-12
    ref = np.where(np.abs(d[:, [0]]) < 0.9, [[1.0, 0.0, 0.0]], [[0.0, 1.0, 0.0]])
    u = np.cross(d, ref)
    u /= np.linalg.norm(u, axis=1, keepdims=True) + 1e-12
    w = np.cross(d, u)
    rr = np.broadcast_to(np.asarray(r, float), (len(pts),))
    return loft(pts, u, w, rr, rr, n=n)


def nock_point(S, draw):
    """Where the arrow's nock sits on the string: `back` behind the grip, level with the arrow's rest."""
    _, _, back = bow_curve(S, draw)
    return np.array([0.0, -back, rest_point(S)[2]])


def rest_point(S):
    """Where the arrow lies over the bow hand: left of the stave, on the fist's top."""
    return np.array([-(S['bow_w'] / 2 + SHAFT_R + 0.002), 0.0, S['rest_z']])


def _arrow(S, draw):
    """The arrow from the nock over the rest: its shaft, its point and its three vanes."""
    nock = nock_point(S, draw)
    d = rest_point(S) - nock
    d /= np.linalg.norm(d)
    L = S['arrow_len']
    shaft = _tube([nock + d * s for s in np.linspace(0.0, L - 0.04, 6)], SHAFT_R)
    side = np.cross(d, [0.0, 0.0, 1.0])
    side /= np.linalg.norm(side)
    up = np.cross(side, d)
    tip = nock + d * L
    base = nock + d * (L - 0.05)
    head = np.array([tip, base + side * 0.011, base + up * 0.004, base - side * 0.011, base - up * 0.004,
                     base - d * 0.008])
    hq = np.array([[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 1], [5, 2, 1], [5, 3, 2], [5, 4, 3], [5, 1, 4]])
    vanes = []
    for k in range(3):   # three vanes a third of a turn apart, the cock feather out to the left
        a = math.pi / 2 + k * 2 * math.pi / 3
        out = side * math.cos(a) + up * math.sin(a)
        p0, p1 = nock + d * 0.02, nock + d * 0.16   # broad vanes, as Daggerfall's green fletching is
        vv = np.array([p0, p1, p1 + out * 0.006, p0 + d * 0.035 + out * 0.024, p0 + out * 0.005])
        vanes.append((vv, np.array([[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 2, 1], [0, 3, 2], [0, 4, 3]]), FLETCH))
    return _join([(shaft[0], shaft[1], SHAFT), (head, hq, HEAD)] + vanes)


def _string(S, pts, draw):
    """The string from the upper tip through the nock to the lower tip."""
    tip = np.array([0.0, pts[-1, 0], pts[-1, 1]])
    low = tip * np.array([1.0, 1.0, -1.0])
    nock = nock_point(S, draw)
    path = [tip + (nock - tip) * s for s in np.linspace(0.0, 1.0, 5)] + \
           [nock + (low - nock) * s for s in np.linspace(0.0, 1.0, 5)[1:]]
    return _tube(path, 0.0017, n=4)


_ARMS = {}
_HOLLOWS = {}   # a hand posed and its tunnel, by its pose's joints


def _rest_arm(S, side):
    key = (S['hand'], S['arm_r'], S.get('cuff'), S.get('thumb'), side)
    if key not in _ARMS:
        _ARMS[key] = fparm.arm(S['hand'], S['arm_r'], side, cuff=S.get('cuff'), thumb=S.get('thumb'))
    return _ARMS[key]


def _normals(v, q):
    """Each vertex's outward normal, its faces' weighed by their areas."""
    a, b, c = v[q[:, 0]], v[q[:, 1]], v[q[:, 2]]
    fn = np.cross(b - a, c - a)
    n = np.zeros_like(v)
    for k in range(3):
        np.add.at(n, q[:, k], fn)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


def _hollow(v, n, on):
    """The middle of a closed hand's tunnel across its width (X): in the slice through the middle fingers, the point
    in the open air (its nearest surface faces it) farthest from the hand, inside the slice's outline."""
    from scipy.spatial import Delaunay, cKDTree
    x0 = np.median(v[on, 0])
    sl = on & (np.abs(v[:, 0] - x0) < 0.004)
    pts, nrm = v[sl][:, 1:], n[sl][:, 1:]
    hull, tree = Delaunay(pts), cKDTree(pts)
    lo, hi = pts.min(axis=0), pts.max(axis=0)
    gy, gz = np.meshgrid(np.linspace(lo[0], hi[0], 60), np.linspace(lo[1], hi[1], 60))
    cand = np.stack([gy.ravel(), gz.ravel()], axis=1)
    cand = cand[hull.find_simplex(cand) >= 0]
    r, i = tree.query(cand)
    air = ((cand - pts[i]) * nrm[i]).sum(axis=1) > 0
    k = int(np.argmax(np.where(air, r, -1.0)))
    return np.array([x0, *cand[k]])


def _rot(axis, deg):
    a = math.radians(deg)
    x, y, z = np.asarray(axis, float) / np.linalg.norm(axis)
    c, s = math.cos(a), math.sin(a)
    return np.array([[c + x * x * (1 - c), x * y * (1 - c) - z * s, x * z * (1 - c) + y * s],
                     [y * x * (1 - c) + z * s, c + y * y * (1 - c), y * z * (1 - c) - x * s],
                     [z * x * (1 - c) - y * s, z * y * (1 - c) + x * s, c + z * z * (1 - c)]])


# the arms' spaces to the bow's: the bow fist's index side up the stave, its forearm toward the target; the drawing
# hand's thumb side up, its back out to the right, its forearm from behind toward the string
TO_BOW_L = np.array([[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]])   # rows: bow X, Y, Z of arm (x, y, z)
TO_BOW_R = np.array([[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]])


def _arm_in_bow(S, side, pose, at, turn):
    """An arm posed (its hand's joints from `pose`) and laid in the bow's space: its hand's hollow on `at`, then turned
    by `turn` (a rotation in the bow's space about `at`)."""
    v, q, m = _rest_arm(S, side)
    k, c = S['hand'], S.get('cuff') or S['hand']
    key = (side, k, c, S['arm_r'], S.get('thumb'), len(v), tuple(sorted(pose.items())))
    if key not in _HOLLOWS:   # the hand posed and its tunnel found once a pose of its joints
        vp = fparm.posed(v, {**fphand.FIST, **pose}, k, side, c)
        piece = fparm._RIGS[(k, c, len(v))]['piece']
        fingers = np.isin(piece, [fphand.PIECES.index(f) for f in ('f1', 'f2')])   # the index and middle fingers
        if len(_HOLLOWS) > 64:
            _HOLLOWS.clear()
        _HOLLOWS[key] = (vp, _hollow(vp, _normals(vp, q), fingers | (piece == fphand.PIECES.index('palm'))))
    vp, h = _HOLLOWS[key]
    R = TO_BOW_L if side == 'L' else TO_BOW_R
    return ((vp - h) @ R.T) @ turn.T + at, q, m


def scene(S, pose=None):
    """The whole picture at `pose`'s joints (its rest where it has none): (vertices, triangles, material a triangle)."""
    p = {**REST, **(pose or {})}
    draw = float(np.clip(p['draw'], 0.0, 1.0))
    (bv, bq, bm), pts = _limbs(S, draw)
    sv, sq = _string(S, pts, draw)
    av, aq, am = _arrow(S, draw)
    if p['arrow'] < 0.5:
        av = np.repeat(rest_point(S)[None], len(av), axis=0)
    turn_l = _rot([0, 0, 1], p['l_turn']) @ _rot([1, 0, 0], p['l_lean'])
    lv, lq, lm = _arm_in_bow(S, 'L', FIST, np.array([0.0, 0.0, S['fist_z']]), turn_l)
    right = {'knuckle': p['r_knuckle'], 'fold': p['r_fold'], 'thumb_in': p['r_thumb_in'],
             'thumb_bend': p['r_thumb_bend'], 'spread': 0.0, 'wrist': 0.0, 'tilt': 0.0}
    turn_r = _rot([0, 0, 1], -p['r_yaw']) @ _rot([1, 0, 0], p['r_pitch']) @ _rot([0, 1, 0], p['r_roll'])
    nock = nock_point(S, draw)
    rv, rq, rm = _arm_in_bow(S, 'R', right, nock, turn_r)
    rv = nock + (rv - nock) * S['draw_hand']
    if p['hand_r'] < 0.5:
        rv = np.repeat(nock[None], len(rv), axis=0)
    return _join([(bv, bq, bm), (sv, sq, STRING), (av, aq, am), (lv, lq, lm), (rv, rq, rm)])


def part(S):
    """The part at its rest, as fpmodel builds a part."""
    return scene(S)


def posed(v, pose, S):
    """The part at `pose`: the whole picture made again at its joints (its vertices are the rest's, one for one)."""
    out = scene(S, pose)[0]
    assert len(out) == len(v), 'every pose keeps the part\'s vertices'
    return out


# what fpfit.py --shape fits, its steps and bounds
SHAPE_KEYS = ('focal', 'bow_w', 'bow_t', 'brace', 'draw_len', 'arrow_len', 'grip_len', 'fist_z', 'rest_z', 'draw_hand',
              'hand')
SHAPE_STEP = {'bow_len': 0.04, 'bow_w': 0.003, 'bow_t': 0.003, 'brace': 0.01, 'draw_len': 0.02, 'recurve': 0.05,
              'grip_len': 0.008, 'arrow_len': 0.02, 'fist_z': 0.006, 'rest_z': 0.006, 'draw_hand': 0.04}
BOUNDS = {'bow_len': (0.3, 1.2), 'bow_w': (0.012, 0.07), 'bow_t': (0.01, 0.06), 'brace': (0.08, 0.3),
          'draw_len': (0.05, 0.7), 'recurve': (0.0, 1.2), 'grip_len': (0.06, 0.4), 'arrow_len': (0.2, 1.0),
          'fist_z': (-0.15, 0.15), 'rest_z': (-0.15, 0.15), 'draw_hand': (0.2, 1.2)}
# the reference's class each material is read against: the wrap and the point in the band the metal dye recolours
CLASSES = {'wrap': 5, 'head': 5, 'collar': 5, 'wood': 1, 'string': 1, 'shaft': 1, 'fletch': 1}


def palette():
    """The bow's materials, lit as the fitter lights them: the wood grained along its limbs, the grip's wrap, its
    collars and the arrow's point grey (the metal the dye recolours), the string, the shaft and the fletching plain."""
    import materials
    from fpmodel import _diffuse
    wood, b = materials._principled('wood', (0.3, 0.14, 0.05), rough=0.6)
    nt = wood.node_tree
    vec = materials._coords(wood, (260.0, 260.0, 9.0))   # the grain: fine streaks running the limb's length
    grain = nt.nodes.new('ShaderNodeTexNoise')
    grain.inputs['Scale'].default_value = 1.0
    grain.inputs['Detail'].default_value = 4.0
    grain.inputs['Distortion'].default_value = 0.6
    nt.links.new(vec, grain.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position = 0.35
    ramp.color_ramp.elements[0].color = (0.2, 0.08, 0.025, 1)
    ramp.color_ramp.elements[1].position = 0.65
    ramp.color_ramp.elements[1].color = (0.5, 0.27, 0.1, 1)
    nt.links.new(grain.outputs['Fac'], ramp.inputs['Fac'])
    nt.links.new(ramp.outputs['Color'], b.inputs['Base Color'])
    return {
        'wood': _diffuse(wood),
        # the wrap plain, so its shading is its greys, as Daggerfall's metal is
        'wrap': _diffuse(materials.speckle('wrap', (0.52, 0.52, 0.52), (0.58, 0.58, 0.58), scale=40.0, at=0.45,
                                           rough=0.9, metal=0.0)),
        'string': _diffuse(materials.plain('string', (0.55, 0.42, 0.28), rough=0.9)),
        'shaft': _diffuse(materials.plain('shaft', (0.36, 0.17, 0.07), rough=0.8)),
        'fletch': _diffuse(materials.plain('fletch', (0.08, 0.3, 0.06), rough=0.9)),
        'head': _diffuse(materials.plain('head', (0.6, 0.6, 0.6), rough=0.7)),
        'collar': _diffuse(materials.plain('collar', (0.36, 0.36, 0.36), rough=0.7)),
    }
