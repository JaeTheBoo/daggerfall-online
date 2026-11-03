"""The first-person forge's weapons, made from numbers: each part a mesh in its own space (the root at the origin, the
axis up +Z), built the same way for the renderer (`build`) and for the fitter (`triangles`), so what is fitted is what
is drawn. Their sizes are the archive's fitted shape (`<spec>-shape.json`).

The long blade (WEAPON04.CIF): a flat double-edged blade, its edges bevelled and a fuller down its middle from the guard,
narrowing a little toward a long point and sweeping a little toward one edge. Each face is its own strip, flat across and
smooth along, so each takes the lamp's light as Daggerfall's faces do. Only the blade shows: the classic frames cut it
off at the screen's foot, below the guard.

The fists (WEAPON10.CIF): the punches are a right fist in a leather glove with a flared cuff, on a forearm in a grey
sleeve, its root the elbow. The kicks are a right leg: a slouched leather boot with its cuff turned down, its foot bent
at the ankle, over laced leggings, its root the knee."""
import json
import math
import os

import numpy as np

import fphand

COMMON = {
    'focal': 300.0,      # the eye's focal length, in the screen's pixels
    'aspect': 1.0,       # how much taller than wide a screen pixel draws a thing
}
BLADE = {
    'blade_len': 1.0,    # metres from the guard to the point
    'blade_w': 0.06,     # the blade's width at the guard
    'blade_t': 0.32,     # its thickness, ridge to ridge, over its width
    'narrow': 0.8,       # its width where the point begins, over the width at the guard
    'tip': 0.3,          # the share of its length the point takes
    'tip_k': 1.5,        # the point's profile: 1 straight sides, more a fuller point
    'curve': 0.0,        # how far the point sweeps toward one edge, over the length
    'bevel': 0.3,        # the share of each half of the width its edge's bevel takes
    'fuller_w': 0.3,     # the fuller's half-width, over the blade's half-width
    'fuller_d': 0.6,     # the fuller's depth, over the blade's half-thickness
    'fuller_len': 0.62,  # the share of the length the fuller runs from the guard
    'fuller_floor': 0.8,  # the fuller's floor's half-width over its own: near 1, its walls stand steep
}
FISTS = {
    'arm_r': 1.0,        # the sleeve's girth
    'fist': 1.0,         # the gloved fist's size, cuff and all
    'boot_r': 1.0,       # the boot's and the leggings' girth
    'foot': 1.0,         # the foot's length
    'ankle': 100.0,      # degrees between the shin and the foot
}
CLIMB = {
    'arm_r': 1.0,        # the sleeve's girth
    'hand': 1.0,         # the gloved hand's size, cuff and all
}
SHAPE = {}
ROWS = 64   # rings along the blade
WRIST, KNUCKLES = 0.27, 0.137   # elbow to wrist, and wrist to the fist's front (at fist 1)
FIST_GROW = (1.24, 1.24, 1.1)   # the fist's blobs, drawn at a bare hand's size, grown to the gloved fist's (x, y, z)
SHIN = 0.42                     # knee to ankle


def load_shape(path, weapon):
    SHAPE.clear()
    SHAPE.update(defaults(weapon))
    if os.path.exists(path):
        SHAPE.update(json.load(open(path)))


def defaults(weapon):
    return {**COMMON, **WEAPONS[weapon]['shape']}


def write_shape(path, shape):
    with open(path, 'w') as fh:
        fh.write(json.dumps({k: round(float(v), 4) for k, v in shape.items()}, indent=1) + '\n')


def parts(weapon):
    """The weapon's parts, the first its default."""
    return list(WEAPONS[weapon]['parts'])


def length(weapon, S=None, part=None):
    """How far a part reaches from its root to its far end: the length a pose aims along."""
    S = S or SHAPE
    return WEAPONS[weapon]['length'](S, part or parts(weapon)[0])


def _blade(S):
    """The blade: flat, its edges bevelled, a fuller down its middle from the guard. Each face is its own strip, flat
    across and smooth along: the edge bevels, the flats, the fuller's walls and its floor, on both sides."""
    s = np.linspace(0.0, 1.0, ROWS + 1)
    start = 1.0 - S['tip']
    u = np.clip((s - start) / max(S['tip'], 1e-6), 0.0, 1.0)
    shoulder = 1.0 - (1.0 - S['narrow']) * np.minimum(s / max(start, 1e-6), 1.0)
    hw = S['blade_w'] * shoulder * (1.0 - u ** max(S['tip_k'], 0.2)) / 2
    ht = hw * S['blade_t']
    z = s * S['blade_len']
    sweep = S['curve'] * S['blade_len'] * s * s
    # the fuller runs from the guard, its groove shallowing to nothing over its last fifth
    end = max(S['fuller_len'], 1e-3)
    fade = np.clip((end - s) / (0.2 * end), 0.0, 1.0)
    gd = ht * S['fuller_d'] * fade * fade * (3 - 2 * fade)
    fw = hw * S['fuller_w']
    # one quarter of the section, from the edge in toward the middle, on the front (-Y, the eye's side at roll 0)
    quarter = [(hw, 0 * ht), (hw * (1 - S['bevel']), ht), (fw, ht), (fw * S['fuller_floor'], ht - gd), (0 * hw, ht - gd)]
    verts, quads = [], []
    for sx, sy in ((1, -1), (-1, -1), (-1, 1), (1, 1)):
        for (ax, ay), (bx, by) in zip(quarter, quarter[1:]):
            base = sum(len(x) for x in verts)
            a = np.stack([sweep + sx * ax, sy * ay, z], axis=1)
            b = np.stack([sweep + sx * bx, sy * by, z], axis=1)
            strip = np.empty((2 * (ROWS + 1), 3))
            strip[0::2], strip[1::2] = a, b
            verts.append(strip)
            flip = (sx * sy) > 0   # every strip's faces wound the same way round the section
            for i in range(ROWS):
                p = base + 2 * i
                quads.append((p, p + 1, p + 3, p + 2) if flip else (p, p + 2, p + 3, p + 1))
    # the root's end closed, so a blade cut off at the screen's foot never shows its inside
    ring = np.array([[sweep[0] + sx * x[0], sy * y[0], 0.0] for sx, sy in ((1, -1), (-1, -1), (-1, 1), (1, 1))
                     for x, y in (quarter if sx * sy < 0 else quarter[::-1])])
    base = sum(len(x) for x in verts)
    verts.append(np.vstack([ring, [[sweep[0], 0.0, 0.0]]]))
    mid = base + len(ring)
    q = np.array(quads, dtype=np.int64)
    tris = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]],
                           [(mid, base + k, base + (k + 1) % len(ring)) for k in range(len(ring))]])
    return np.concatenate(verts), tris, np.zeros(len(tris), dtype=np.int64)


def loft(centres, u, w, a, b, n=28, caps=(False, False), swell=None):
    """A tube of rings: ring i about `centres[i]`, its radius `a[i]` along `u[i]` and `b[i]` along `w[i]`, the rings'
    points run round from `u`. `swell(i, theta)` adds to the radii (a fold, a wrinkle). Answers (vertices, triangles)."""
    th = np.linspace(0, 2 * np.pi, n, endpoint=False)
    rows = []
    for i, c in enumerate(centres):
        k = 1.0 + (swell(i, th) if swell else 0.0)
        rows.append(c + np.outer(a[i] * k * np.cos(th), u[i]) + np.outer(b[i] * k * np.sin(th), w[i]))
    v = np.concatenate(rows)
    tris = []
    for i in range(len(rows) - 1):
        for j in range(n):
            p, q = i * n + j, i * n + (j + 1) % n
            tris += [(p, q, q + n), (p, q + n, p + n)]
    for end, (on, i) in enumerate(zip(caps, (0, len(rows) - 1))):
        if on:
            mid = len(v)
            v = np.vstack([v, centres[i]])
            for j in range(n):
                p, q = i * n + j, i * n + (j + 1) % n
                tris.append((mid, q, p) if end == 0 else (mid, p, q))
    return v, np.array(tris, dtype=np.int64)


def _axis_loft(z, a, b, n=28, caps=(False, False), swell=None, x=0.0, y=0.0):
    """A tube up +Z: rings at heights `z`, radius `a` across X and `b` across Y."""
    c = np.stack([np.full(len(z), x), np.full(len(z), y), z], axis=1)
    u = np.tile([1.0, 0.0, 0.0], (len(z), 1))
    w = np.tile([0.0, 1.0, 0.0], (len(z), 1))
    return loft(c, u, w, np.asarray(a, float), np.asarray(b, float), n, caps, swell)


def _folds(depth, along, around, seed):
    """A cloth's or a leather's folds: swells rising and falling up the tube and round it."""
    rng = np.random.default_rng(seed)
    waves = [(rng.uniform(0.6, 1.4) * along, rng.uniform(0, 2 * np.pi), rng.integers(1, around + 1),
              rng.uniform(0, 2 * np.pi)) for _ in range(4)]

    def swell(i, th):
        return depth * sum(np.sin(k * i * 0.2 + p) * np.cos(m * th + q) for k, p, m, q in waves) / len(waves)
    return swell


_MESH = {}   # a metaball part's mesh, made once in Blender: (vertices, triangles)


def _blob_mesh(name, blobs, res):
    """A metaball's mesh as arrays, made once a process (the fitter's and the renderer's alike)."""
    if name not in _MESH:
        import bpy
        from body import blob_mesh
        me = blob_mesh(f'fp_{name}', blobs(), res=res)
        me.calc_loop_triangles()
        v = np.array([x.co[:] for x in me.vertices], dtype=np.float64).reshape(-1, 3)
        t = np.array([x.vertices[:] for x in me.loop_triangles], dtype=np.int64).reshape(-1, 3)
        bpy.data.meshes.remove(me)
        _MESH[name] = (v, t)
    return _MESH[name]


# the gloved fist's fingers, index to little: across the knuckles (x), how far back each knuckle sits, each's girth
FINGER_X = (0.034, 0.012, -0.011, -0.032)
FINGER_BACK = (0.0, -0.002, 0.005, 0.013)
FINGER_R = (0.0122, 0.0128, 0.0122, 0.0108)   # touching their neighbours, a crease left between each


def _fist_blobs():
    """The gloved right fist's blobs, in the forearm's space: the wrist at WRIST, the back of the hand toward +Y, the
    thumb toward +X. Each finger is a knuckle and three joints: the first runs forward and down from the knuckle, making
    the fist's flat front, the second curls back under, the third tucks into the palm. The thumb runs out from the palm
    and lies across the second joints of the first two fingers, leaving the hollow Daggerfall's fist shows on its thumb
    side. The leather is thick, so every part is a little fuller than a bare hand's."""
    from body import blob, seg
    z0 = WRIST
    out = [
        blob((0.0, -0.002, z0 + 0.002), (0.041, 0.031, 0.03)),           # the wrist
        blob((0.0, 0.009, z0 + 0.046), (0.047, 0.022, 0.05)),            # the back of the hand
        blob((0.002, -0.012, z0 + 0.04), (0.045, 0.02, 0.042)),          # the palm the fingertips press into
        blob((0.033, -0.022, z0 + 0.03), (0.024, 0.026, 0.034)),         # the thumb's pad
        blob((-0.03, -0.012, z0 + 0.05), (0.02, 0.02, 0.035)),           # the heel of the hand, little finger's side
    ]
    for x, back, r in zip(FINGER_X, FINGER_BACK, FINGER_R):
        zk = z0 + 0.09 - back
        out.append(blob((x, 0.016, zk - 0.002), (r * 1.15, r * 1.1, r * 1.1)))          # the knuckle
        out.append(seg((x, 0.012, zk + 0.006), (x, -0.02, zk + 0.024), r))               # first joint, the front
        out.append(blob((x, -0.021, zk + 0.023), (r * 1.05, r * 1.05, r * 1.05)))        # its knuckle
        out.append(seg((x, -0.022, zk + 0.022), (x, -0.046, zk + 0.002), r * 0.95))      # second, curled back
        out.append(seg((x, -0.046, zk + 0.002), (x * 0.95, -0.036, zk - 0.018), r * 0.85))   # third, pressed to the palm
    out += [seg((0.042, -0.016, z0 + 0.014), (0.047, -0.036, z0 + 0.047), 0.016),        # the thumb's root
            seg((0.047, -0.036, z0 + 0.047), (0.033, -0.053, z0 + 0.066), 0.0145),      # its first joint
            seg((0.033, -0.053, z0 + 0.066), (0.008, -0.056, z0 + 0.076), 0.013)]       # lying across the fingers
    return out


def _fist(S):
    """The punch: the sleeve, and the glove - a long gauntlet flaring toward the elbow, and the fist (materials 0, 1)."""
    k, r = S['fist'], S['arm_r']
    wrist = np.array([0.0, 0.0, WRIST])
    open_z = WRIST - 0.072 * k   # the gauntlet's open end
    z = np.linspace(0.0, open_z + 0.02, 28)
    t = z / WRIST
    sleeve = lambda t: (0.06 - 0.014 * t) * r   # noqa: E731   # baggy toward the elbow
    sv, st = _axis_loft(z, sleeve(t), sleeve(t) * 0.88, caps=(True, False), n=40,
                        swell=lambda i, th: _sleeve_folds(z[i], th))
    # the gauntlet: its rim turned in onto the sleeve, so no opening shows, flaring out, then in to the wrist
    lip = sleeve(open_z / WRIST)
    gz = np.array([open_z - 0.004, open_z, open_z + 0.015, WRIST - 0.04 * k, WRIST - 0.02 * k, WRIST, WRIST + 0.02 * k])
    ga = np.array([lip * 1.01, 0.056 * k, 0.054 * k, 0.05 * k, 0.047 * k, 0.044 * k, 0.04 * k])
    gb = np.array([lip * 0.89, 0.05 * k, 0.048 * k, 0.043 * k, 0.039 * k, 0.034 * k, 0.03 * k])
    gv, gt = _axis_loft(gz, ga, gb, n=36)
    hv, ht = _blob_mesh('fist', _fist_blobs, 0.0024)
    hv = wrist + (hv - wrist) * np.array(FIST_GROW) * k   # the glove's fist, wider than its cuff
    return _join([(sv, st, 0), (gv, gt, 1), (hv, ht, 1)])


def _foot_blobs():
    """The boot's ankle and foot, in the foot's own frame: the ankle at the origin, the toe along +Z, the instep +Y, the
    width X. A slouched boot's: the ankle round and wide, the foot a wedge from a broad heel to a narrow toe."""
    from body import blob
    return [
        blob((0.0, 0.0, 0.0), (0.07, 0.064, 0.066)),         # the ankle, the shaft's foot
        blob((0.0, -0.026, -0.042), (0.056, 0.05, 0.048)),   # the heel
        blob((0.0, -0.012, 0.06), (0.062, 0.05, 0.075)),     # the instep
        blob((0.0, -0.026, 0.14), (0.062, 0.04, 0.07)),      # the ball of the foot
        blob((0.0, -0.03, 0.205), (0.05, 0.03, 0.05)),       # the toe
    ]


SOLE = -0.034   # the sole's plane in the foot's frame: below it the blobs are pressed flat


def _foot_form(v):
    """The blended foot made a boot's: its sole pressed flat, its toe a little narrowed, thinned and turned up."""
    v = v.copy()
    low = v[:, 1] < SOLE
    v[low, 1] = SOLE + (v[low, 1] - SOLE) * 0.25
    t = np.clip((v[:, 2] - 0.11) / 0.14, 0.0, 1.0) ** 1.5
    v[:, 0] *= 1.0 - 0.22 * t   # a round, blunt toe, not a point
    v[:, 1] = SOLE + (v[:, 1] - SOLE) * (1.0 - 0.3 * t) + 0.015 * t
    return v


_SLEEVE = [(k, m, p, a) for k, m, p, a in zip(np.random.default_rng(14).uniform(18, 70, 6),
                                              np.random.default_rng(15).choice([-2, -1, 1, 2], 6),
                                              np.random.default_rng(16).uniform(0, 2 * np.pi, 6),
                                              np.random.default_rng(17).uniform(0.5, 1.0, 6))]


def _sleeve_folds(z, th):
    """A loose sleeve's folds: broad swells and narrow creases running slantwise round the arm, at odd angles."""
    wave = sum(a * (1.0 - 2.0 * np.abs(np.sin(k * z + m * th + p))) for k, m, p, a in _SLEEVE) / len(_SLEEVE)
    return 0.07 * wave + 0.04 * np.sin(z * 11.0 + 0.8 * np.cos(th))


_CREASES = [(k, m, p, a) for k, m, p, a in zip(np.random.default_rng(4).uniform(45, 120, 5),
                                               np.random.default_rng(5).choice([-2, -1, 1, 2], 5),
                                               np.random.default_rng(6).uniform(0, 2 * np.pi, 5),
                                               np.random.default_rng(7).uniform(0.5, 1.0, 5))]


def _creases(i, th, z, near):
    """The boot's creases: folds running slantwise round the shaft at odd angles, sharp-bottomed as soft leather's
    are, deepest by the ankle (`near`, 0 to 1 there) and slack up the shaft."""
    wave = sum(a * (1.0 - 2.0 * np.abs(np.sin(k * z + m * th + p))) for k, m, p, a in _CREASES) / len(_CREASES)
    return (0.035 + 0.07 * near) * wave


def _boot(S):
    """The kick: the laced leggings, the boot's turned-down cuff and its slouched, creased shaft, and the ankle and foot
    bent `ankle` degrees from the shin (materials 3, 2). The leg's front is -Y: the laces' side and the toe's."""
    r = S['boot_r']
    z = np.linspace(0.0, 0.14, 12)
    lv, lt = _axis_loft(z, 0.07 * r * np.ones(len(z)), 0.064 * r * np.ones(len(z)), caps=(True, False), n=36)
    cz = np.array([0.1, 0.108, 0.125, 0.15, 0.172, 0.18])
    ca = np.array([0.071, 0.088, 0.094, 0.093, 0.088, 0.078]) * r
    cv, ct = _axis_loft(cz, ca, ca * 0.93, n=36)
    z = np.linspace(0.17, SHIN, 60)
    near = np.clip((z - 0.22) / (SHIN - 0.22), 0.0, 1.0)
    bv, bt = _axis_loft(z, (0.086 - 0.012 * near) * r, (0.078 - 0.01 * near) * r, n=48,
                        swell=lambda i, th: _creases(i, th, z[i], near[i]) + _folds(0.05, 0.5, 2, 2)(i, th))
    a = math.radians(S['ankle'])
    f = np.array([0.0, -math.sin(a), math.cos(a)])            # heel to toe
    up = np.array([0.0, 0.0, -1.0]) - f * (-f[2])               # the instep, toward the knee
    up /= np.linalg.norm(up)
    side = np.cross(up, f)
    fv, ft = _blob_mesh('foot', _foot_blobs, 0.003)
    fv = _foot_form(fv)
    k = S['foot']
    ankle = np.array([0.0, 0.0, SHIN])
    fv = ankle + np.outer(fv[:, 0] * r, side) + np.outer(fv[:, 1] * r, up) + np.outer(fv[:, 2] * k, f)
    return _join([(lv, lt, 3), (cv, ct, 2), (bv, bt, 2), (fv, ft, 2)])


def _climb_arm(S):
    """The climbing arm: a pale linen sleeve, and over it a leather gauntlet glove on the left hand (fphand.py: a pose
    bends its fingers). The gauntlet's cuff flares from the wrist over the sleeve, wrinkled where it bunches at the wrist,
    and ends in a rolled rim turned in onto the sleeve. Materials 0, 1."""
    k, r = S['hand'], S['arm_r']
    open_z = WRIST - 0.08 * k   # the cuff's open end
    z = np.linspace(0.0, open_z + 0.02, 28)
    t = z / WRIST
    sleeve = lambda t: (0.052 - 0.032 * t) * r   # noqa: E731   # loose toward the elbow, close at the wrist
    sv, st = _axis_loft(z, sleeve(t), sleeve(t) * 0.88, caps=(True, False), n=40,
                        swell=lambda i, th: _sleeve_folds(z[i], th))
    lip = sleeve(open_z / WRIST)
    # the cuff's profile from its rim to the hand: (height over the rim, across, deep)
    prof = np.array([(-0.004, lip * 1.02 / k, lip * 0.9 / k), (-0.001, 0.042, 0.036), (0.004, 0.045, 0.038),
                     (0.011, 0.042, 0.035), (0.03, 0.04, 0.032), (0.055, 0.037, 0.028), (0.07, 0.036, 0.027),
                     (0.08, 0.035, 0.026), (0.092, 0.035, 0.025)])
    gz = np.linspace(prof[0, 0], prof[-1, 0], 30)
    ga = np.interp(gz, prof[:, 0], prof[:, 1]) * k
    gb = np.interp(gz, prof[:, 0], prof[:, 2]) * k
    gz = open_z + gz * k
    bunch = np.clip((gz - open_z - 0.02 * k) / (0.06 * k), 0.0, 1.0)   # wrinkles bunch toward the wrist
    gv, gt = _axis_loft(gz, ga, gb, n=40, swell=lambda i, th: bunch[i] * _cuff_wrinkles(gz[i], th))
    wrist = np.array([0.0, 0.0, WRIST])
    out, piece = [(sv, st, 0), (gv, gt, 1)], [np.full(len(sv) + len(gv), -1)]
    for i, (name, blobs) in enumerate(fphand.pieces().items()):
        hv, ht = _blob_mesh(f'climb_{name}', blobs, 0.0022)
        out.append((wrist + (hv - wrist) * k, ht, 1))
        piece.append(np.full(len(hv), i))
    v, q, m = _join(out)
    _RIGS[('climbarm', 'arm', k, len(v))] = fphand.rig(v, np.concatenate(piece), k)
    return v, q, m


def _cuff_wrinkles(z, th):
    """A gauntlet's cuff wrinkles: soft rings round it, a little slanted, as leather bunches at a bent wrist."""
    return 0.06 * np.sin(z * 260.0 + 0.6 * np.cos(th) + 0.4 * np.sin(2 * th)) + 0.02 * np.sin(z * 520.0 + th)


_RIGS = {}   # (weapon, part, hand size, vertices) -> a jointed part's rig, made with its mesh


def _join(pieces):
    vs, ts, ms, base = [], [], [], 0
    for v, t, m in pieces:
        vs.append(v)
        ts.append(t + base)
        ms.append(np.full(len(t), m, dtype=np.int64))
        base += len(v)
    return np.concatenate(vs), np.concatenate(ts), np.concatenate(ms)


WEAPONS = {
    'longblade': {'parts': {'blade': _blade}, 'mats': ('blade',), 'shape': BLADE,
                  'length': lambda S, part: S['blade_len'],
                  'girth': lambda S, part: S['blade_w'] * (0.6 + 0.4 * S['narrow']),
                  'root_r': lambda S, part: S['blade_w'] / 2},
    'fists': {'parts': {'fist': _fist, 'boot': _boot}, 'mats': ('sleeve', 'glove', 'boot', 'legging'), 'shape': FISTS,
              'length': lambda S, part: WRIST + KNUCKLES * S['fist'] if part == 'fist' else SHIN,
              'girth': lambda S, part: 0.12 * S['fist'] if part == 'fist' else 0.17 * S['boot_r'],
              'root_r': lambda S, part: 0.06 * S['arm_r'] if part == 'fist' else 0.075 * S['boot_r'],
              'joints': {'boot': (('bend', 8.0, (-45.0, 45.0), 25.0, 0.0),)}},
    'climbarm': {'parts': {'arm': _climb_arm}, 'mats': ('linen', 'gauntlet'), 'shape': CLIMB,
                 'length': lambda S, part: WRIST + 0.088 * S['hand'],
                 'girth': lambda S, part: 0.1 * S['arm_r'],
                 'root_r': lambda S, part: 0.052 * S['arm_r'],
                 'joints': {'arm': fphand.JOINTS}},
}


def girth(weapon, S=None, part=None):
    """About how wide a part draws across its root's end, metres: what a seed reads its depth from."""
    S = S or SHAPE
    return WEAPONS[weapon]['girth'](S, part or parts(weapon)[0])


def root_radius(weapon, S=None, part=None):
    """How far a part reaches round its root, metres: the hand rule keeps that much of it off the screen too."""
    S = S or SHAPE
    return WEAPONS[weapon]['root_r'](S, part or parts(weapon)[0])


def joints(weapon, part=None):
    """A part's joints beyond its place on the screen: (name, the fit's step, its bounds, the prior's unit, its rest), a
    number each a pose carries by name. The boot bends its ankle (`bend`, degrees, opening it past the shape's `ankle`);
    the climbing arm bends its fingers, thumb and wrist (fphand.JOINTS)."""
    return WEAPONS[weapon].get('joints', {}).get(part or parts(weapon)[0], ())


def _ankle(S=None):
    """The boot's ankle: (the first of the vertices that turn at it, its pivot, its axis, the leg's X)."""
    v, _, _, _ = arrays('fists', S, 'boot')
    return len(v) - len(_blob_mesh('foot', _foot_blobs, 0.003)[0]), np.array([0.0, 0.0, SHIN]), np.array([1.0, 0, 0])


def posed(weapon, part, v, pose, S=None):
    """A part's vertices `v` bent as `pose` bends its joints (fpstage.pose_matrix places the part; this bends it)."""
    part = part or parts(weapon)[0]
    if weapon == 'climbarm':
        k = (S or SHAPE)['hand']
        if ('climbarm', part, k, len(v)) not in _RIGS:
            arrays(weapon, S, part)
        return fphand.pose(v, _RIGS[('climbarm', part, k, len(v))], pose)
    bend = pose.get('bend', 0.0) if joints(weapon, part) else 0.0
    if not bend:
        return v
    start, pivot, axis = _ankle(S)
    a = math.radians(bend)
    c, s = math.cos(a), math.sin(a)
    x, y, z = axis
    R = np.array([[c + x * x * (1 - c), x * y * (1 - c) - z * s, x * z * (1 - c) + y * s],
                  [y * x * (1 - c) + z * s, c + y * y * (1 - c), y * z * (1 - c) - x * s],
                  [z * x * (1 - c) - y * s, z * y * (1 - c) + x * s, c + z * z * (1 - c)]])
    out = v.copy()
    out[start:] = pivot + (v[start:] - pivot) @ R.T
    return out


def arrays(weapon, S=None, part=None):
    """A part's (vertices, faces, material index a face) and the weapon's material names."""
    W = WEAPONS[weapon]
    v, q, m = W['parts'][part or parts(weapon)[0]](S or SHAPE)
    return v, q, m, W['mats']


def triangles(weapon, classes, S=None, part=None):
    """A part's triangles for the fitter: (vertices, triangles, class a triangle). `classes` maps a material to the
    reference's class (5 the dyed band, 1 the rest)."""
    v, q, m, mats = arrays(weapon, S, part)
    if q.shape[1] == 4:
        q, m = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]]), np.concatenate([m, m])
    cls = np.array([classes.get(n, 1) for n in mats], dtype=np.int8)[m]
    return v, q, cls


def build(weapon, M, S=None):
    """Each of the weapon's parts as a Blender object wearing materials `M` (by name): {part: object}."""
    import bpy
    out = {}
    for part in parts(weapon):
        v, q, m, mats = arrays(weapon, S, part)
        me = bpy.data.meshes.new(f'{weapon}_{part}')
        me.from_pydata(v.tolist(), [], q.tolist())
        for n in mats:
            me.materials.append(M[n])
        me.polygons.foreach_set('material_index', m.tolist())
        me.update()
        me.shade_smooth()
        attr = me.attributes.new('rest', 'FLOAT_VECTOR', 'POINT')   # the patterns read it: they ride the part
        attr.data.foreach_set('vector', v.astype(np.float32).ravel())
        ob = bpy.data.objects.new(f'{weapon}_{part}', me)
        bpy.context.scene.collection.objects.link(ob)
        out[part] = ob
    return out


def palette():
    """The weapons' materials. A metal is grey: in the game every grey is the metal the dye recolours. The sleeve is
    drawn in that band too, so it is grey, and dyed as Daggerfall's is."""
    import materials
    return {
        'blade': _diffuse(materials.speckle('blade', (0.57, 0.57, 0.57), (0.6, 0.6, 0.6), scale=900.0, at=0.45,
                                            rough=0.9, metal=0.0)),
        'sleeve': _diffuse(materials.speckle('sleeve', (0.47, 0.47, 0.47), (0.56, 0.56, 0.56), scale=220.0, at=0.45,
                                             rough=0.95, metal=0.0)),
        'glove': _leather('glove', (0.28, 0.19, 0.07), (0.35, 0.24, 0.1), scale=40.0, rough=0.38, crease=0.72,
                          period=0.04, width=0.1, bump=0.25, ridge_lift=0.05),
        'boot': _leather('boot', (0.17, 0.05, 0.025), (0.32, 0.14, 0.06), scale=45.0, rough=0.5, crease=0.2,
                         period=0.03, width=0.2, bump=0.9, ridge_lift=0.16, patches=0.06),
        'legging': _laced('legging', (0.5, 0.4, 0.22), (0.08, 0.055, 0.03)),
        # the climbing arm's pale sleeve, folded slantwise every few pixels as the climbing paintings draw it
        'linen': _leather('linen', (0.52, 0.52, 0.52), (0.64, 0.64, 0.64), scale=30.0, rough=0.95, crease=0.55,
                          period=0.008, width=0.24, bump=0.3, ridge_lift=0.12, patches=None, distortion=4.0,
                          rings=0.0),
        # the climbing arm's gauntlet: mottled, finely creased, with a satin sheen on its knuckles
        'gauntlet': _leather('gauntlet', (0.22, 0.14, 0.055), (0.4, 0.27, 0.12), scale=70.0, rough=0.5, crease=0.62,
                             period=0.022, width=0.12, bump=0.4, ridge_lift=0.08, patches=0.05),
    }


def _rest_vector(nt):
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type = 'GEOMETRY'
    at.attribute_name = 'rest'
    return at.outputs['Vector']


def _leather(name, dark, light, scale, rough, crease=0.6, period=0.016, width=0.08, bump=0.5, ridge_lift=0.1,
             patches=0.08, distortion=9.0, rings=0.35):
    """Worn leather: its colour mottled between `dark` and `light`, crumpled by creases. A crease is a dark stroke a few
    pixels wide where one of two sets of wavy bands bottoms out: one set rings the part (about its own axis), the other
    runs slantwise, both bent about by noise as soft leather folds. `period` is the bands' spacing (metres), `width` the
    share of it a stroke takes, `crease` how dark a stroke falls (0 black, 1 none); each stroke is sunk in the bump, and
    `ridge_lift` lightens the fold's ridge beside it. The folds bunch in patches about `patches` metres across (None:
    folds everywhere), `distortion` bends them about (low: even bands, as cloth's), and `rings` is how dark the set
    ringing the part falls beside the slanted one (0: none)."""
    import bpy
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    L = nt.links
    b = nt.nodes['Principled BSDF']
    b.inputs['Roughness'].default_value = rough
    b.inputs['Specular IOR Level'].default_value = 0.3
    mp = nt.nodes.new('ShaderNodeMapping')
    mp.inputs['Scale'].default_value = (scale, scale, scale)
    L.new(_rest_vector(nt), mp.inputs['Vector'])
    blotch = nt.nodes.new('ShaderNodeTexNoise')
    blotch.inputs['Scale'].default_value = 0.6
    blotch.inputs['Detail'].default_value = 3.0
    L.new(mp.outputs['Vector'], blotch.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.3, (*dark, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.7, (*light, 1)
    L.new(blotch.outputs['Fac'], ramp.inputs['Fac'])

    def strokes(direction, at, distortion, ridge=False):
        """One set of creases: 1 on a stroke (on its fold's ridge, with `ridge`), falling to 0 off it."""
        wave = nt.nodes.new('ShaderNodeTexWave')
        wave.wave_type = 'BANDS'
        wave.bands_direction = direction
        wave.wave_profile = 'SIN'
        wave.inputs['Scale'].default_value = 2 * math.pi / 20.0 / (period * at)   # one band each `period` metres
        wave.inputs['Distortion'].default_value = distortion
        wave.inputs['Detail'].default_value = 3.0
        wave.inputs['Detail Scale'].default_value = 1.0
        L.new(_rest_vector(nt), wave.inputs['Vector'])
        line = nt.nodes.new('ShaderNodeMapRange')   # a band's trough is the stroke, its edges soft
        line.interpolation_type = 'SMOOTHSTEP'
        line.inputs['From Min'].default_value = 1.0 - width if ridge else width
        line.inputs['From Max'].default_value = 1.0 if ridge else 0.0
        L.new(wave.outputs['Fac'], line.inputs['Value'])
        return line.outputs['Result']
    # the folds run slantwise, bent about by noise; a faint second set rings the part
    slants, ringed = strokes('DIAGONAL', 1.0, distortion), strokes('Z', 1.5, distortion * 0.9)
    faint = nt.nodes.new('ShaderNodeMath')
    faint.operation = 'MULTIPLY'
    faint.inputs[1].default_value = rings
    L.new(ringed, faint.inputs[0])
    both = nt.nodes.new('ShaderNodeMath')
    both.operation = 'MAXIMUM'
    L.new(slants, both.inputs[0])
    L.new(faint.outputs[0], both.inputs[1])
    # the folds bunch in patches, as crumpled leather's do, with plain stretches of hide between
    folds = nt.nodes.new('ShaderNodeMath')
    folds.operation = 'MULTIPLY'
    L.new(both.outputs[0], folds.inputs[0])
    folds.inputs[1].default_value = 1.0
    if patches:
        patch = nt.nodes.new('ShaderNodeTexNoise')
        patch.inputs['Scale'].default_value = 1.0 / patches
        patch.inputs['Detail'].default_value = 1.0
        L.new(_rest_vector(nt), patch.inputs['Vector'])
        bunch = nt.nodes.new('ShaderNodeMapRange')
        bunch.interpolation_type = 'SMOOTHSTEP'
        bunch.inputs['From Min'].default_value = 0.45
        bunch.inputs['From Max'].default_value = 0.6
        L.new(patch.outputs['Fac'], bunch.inputs['Value'])
        L.new(bunch.outputs['Result'], folds.inputs[1])
    shade = nt.nodes.new('ShaderNodeMix')
    shade.data_type = 'RGBA'
    shade.blend_type = 'MULTIPLY'
    shade.inputs['B'].default_value = (crease, crease * 0.9, crease * 0.82, 1)
    L.new(folds.outputs[0], shade.inputs['Factor'])
    L.new(ramp.outputs['Color'], shade.inputs['A'])
    lift = nt.nodes.new('ShaderNodeMix')   # each fold's ridge catches the light beside its dark valley
    lift.data_type = 'RGBA'
    lift.blend_type = 'SCREEN'
    lift.inputs['B'].default_value = (ridge_lift * 1.0, ridge_lift * 0.8, ridge_lift * 0.55, 1)
    L.new(strokes('DIAGONAL', 1.0, distortion, ridge=True), lift.inputs['Factor'])
    L.new(shade.outputs['Result'], lift.inputs['A'])
    L.new(lift.outputs['Result'], b.inputs['Base Color'])
    sunk = nt.nodes.new('ShaderNodeBump')
    sunk.invert = True
    sunk.inputs['Strength'].default_value = bump
    sunk.inputs['Distance'].default_value = 0.004
    L.new(folds.outputs[0], sunk.inputs['Height'])
    L.new(sunk.outputs['Normal'], b.inputs['Normal'])
    return m


def _laced(name, cloth, cord):
    """Leggings laced up the front (-Y): cords crossing in an X ladder over a band down the shin, a bright eyelet at each
    turn of a cord down the band's edges, plain cloth round the rest."""
    import bpy
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    L = nt.links
    b = nt.nodes['Principled BSDF']
    b.inputs['Roughness'].default_value = 0.85
    b.inputs['Specular IOR Level'].default_value = 0.1
    xyz = nt.nodes.new('ShaderNodeSeparateXYZ')
    L.new(_rest_vector(nt), xyz.inputs[0])

    def op(kind, a, b_=None):
        n = nt.nodes.new('ShaderNodeMath')
        n.operation = kind
        for k, v in enumerate((a, b_)):
            if v is None:
                continue
            if isinstance(v, float):
                n.inputs[k].default_value = v
            else:
                L.new(v, n.inputs[k])
        return n.outputs[0]
    neg_y = op('MULTIPLY', xyz.outputs['Y'], -1.0)
    th = op('ARCTAN2', xyz.outputs['X'], neg_y)               # 0 down the front
    u = op('MULTIPLY', th, 5.0)
    v = op('MULTIPLY', xyz.outputs['Z'], 75.0)
    cross = op('MULTIPLY', op('ABSOLUTE', op('SINE', op('ADD', u, v))), op('ABSOLUTE', op('SINE', op('SUBTRACT', u, v))))
    on_cord = op('LESS_THAN', cross, 0.2)
    band = op('LESS_THAN', op('ABSOLUTE', th), 0.42)
    mix = nt.nodes.new('ShaderNodeMix')
    mix.data_type = 'RGBA'
    mix.inputs['A'].default_value = (*cloth, 1)
    mix.inputs['B'].default_value = (*cord, 1)
    L.new(op('MULTIPLY', on_cord, band), mix.inputs['Factor'])
    # the eyelets: bright rings down both edges of the band, one where each cord turns
    edge = op('MULTIPLY', op('GREATER_THAN', op('ABSOLUTE', th), 0.34), op('LESS_THAN', op('ABSOLUTE', th), 0.45))
    step = op('FRACT', op('ADD', op('MULTIPLY', xyz.outputs['Z'], 75.0 / (2 * np.pi)), 0.25))
    ring = op('MULTIPLY', edge, op('LESS_THAN', step, 0.3))
    eyelet = nt.nodes.new('ShaderNodeMix')
    eyelet.data_type = 'RGBA'
    eyelet.inputs['B'].default_value = (0.62, 0.64, 0.7, 1)
    L.new(mix.outputs['Result'], eyelet.inputs['A'])
    L.new(ring, eyelet.inputs['Factor'])
    L.new(eyelet.outputs['Result'], b.inputs['Base Color'])
    return m


def _cloth(m):
    """A material made a cloth: no metal in it."""
    for n in m.node_tree.nodes:
        if n.type == 'BSDF_PRINCIPLED':
            n.inputs['Metallic'].default_value = 0.0
    return m


def _diffuse(m):
    """A material lit as the fitter lights it (fpstage.shade): no metal, no sheen, so its light is the lamp's alone and
    the grade maps it onto Daggerfall's."""
    for n in m.node_tree.nodes:
        if n.type == 'BSDF_PRINCIPLED':
            n.inputs['Metallic'].default_value = 0.0
            n.inputs['Specular IOR Level'].default_value = 0.0
            n.inputs['Roughness'].default_value = 1.0
    return m
