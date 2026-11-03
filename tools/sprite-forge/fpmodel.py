"""The first-person forge's weapons, made from numbers: each part a mesh in its own space (the root at the origin, the
axis up +Z), built the same way for the renderer (`build`) and for the fitter (`triangles`), so what is fitted is what
is drawn. Their sizes are the archive's fitted shape (`<spec>-shape.json`).

The long blade (WEAPON04.CIF): a double-edged blade of diamond section, its ridge down the middle, narrowing a little
toward a long point and sweeping a little toward one edge. Each of its four faces is its own strip, flat across and
smooth along, so one face takes the light and the other falls dark, as Daggerfall's blades do. Only the blade shows: the
classic frames cut it off at the screen's foot, below the guard.

The fists (WEAPON10.CIF): the punches are a right fist in a leather glove with a flared cuff, on a forearm in a grey
sleeve, its root the elbow. The kicks are a right leg: a slouched leather boot with its cuff turned down, its foot bent
at the ankle, over laced leggings, its root the knee."""
import json
import math
import os

import numpy as np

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
}
FISTS = {
    'arm_r': 1.0,        # the sleeve's girth
    'fist': 1.0,         # the gloved fist's size, cuff and all
    'boot_r': 1.0,       # the boot's and the leggings' girth
    'foot': 1.0,         # the foot's length
    'ankle': 105.0,      # degrees between the shin and the foot
}
SHAPE = {}
ROWS = 64   # rings along the blade
WRIST, KNUCKLES = 0.27, 0.11    # elbow to wrist, and wrist to the fist's front (at fist 1)
HAND = 1.25                     # the fist's blobs, drawn at a bare hand's size, grown to a gloved fist's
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
    s = np.linspace(0.0, 1.0, ROWS + 1)
    start = 1.0 - S['tip']
    u = np.clip((s - start) / max(S['tip'], 1e-6), 0.0, 1.0)
    shoulder = 1.0 - (1.0 - S['narrow']) * np.minimum(s / max(start, 1e-6), 1.0)
    width = S['blade_w'] * shoulder * (1.0 - u ** max(S['tip_k'], 0.2))
    half_w, half_t = width / 2, width * S['blade_t'] / 2
    z = s * S['blade_len']
    sweep = S['curve'] * S['blade_len'] * s * s
    # the ring's four corners: an edge, the front ridge, the other edge, the back ridge
    zero = np.zeros_like(s)
    ring = [(half_w, zero), (zero, -half_t), (-half_w, zero), (zero, half_t)]
    verts, quads = [], []
    for k in range(4):
        (ax, ay), (bx, by) = ring[k], ring[(k + 1) % 4]
        base = sum(len(x) for x in verts)
        a = np.stack([sweep + ax, ay, z], axis=1)
        b = np.stack([sweep + bx, by, z], axis=1)
        strip = np.empty((2 * (ROWS + 1), 3))
        strip[0::2], strip[1::2] = a, b
        verts.append(strip)
        for i in range(ROWS):
            p = base + 2 * i
            quads.append((p, p + 2, p + 3, p + 1))
    return np.concatenate(verts), np.array(quads, dtype=np.int64), np.zeros(len(quads), dtype=np.int64)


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


_HAND = {}


def _fist_blobs():
    """The gloved right fist's blobs, in the forearm's space: the wrist at WRIST, the fist's front KNUCKLES on, the
    back of the hand toward +Y, the thumb toward +X (a right hand's, seen from its back). The fingers curl down the
    front, their tips tucked into the palm, and the thumb lies across them."""
    from body import blob, seg
    z0 = WRIST
    out = [blob((0, 0.0, z0 + 0.005), (0.028, 0.022, 0.03)), blob((0, 0.002, z0 + 0.045), (0.041, 0.025, 0.036))]
    for i in range(4):   # index (thumb side) to little finger
        x = 0.029 - 0.0195 * i
        out.append(blob((x, 0.014, z0 + 0.074), (0.011, 0.011, 0.011)))     # the knuckle
        out.append(seg((x, 0.012, z0 + 0.084), (x, -0.018, z0 + 0.078), 0.0105 - 0.0006 * i))   # the curled finger
        out.append(seg((x, -0.018, z0 + 0.078), (x * 0.9, -0.024, z0 + 0.055), 0.0095 - 0.0005 * i))
    out.append(seg((0.042, -0.006, z0 + 0.022), (0.03, -0.026, z0 + 0.06), 0.0125))   # the thumb's root
    out.append(seg((0.03, -0.026, z0 + 0.06), (0.006, -0.03, z0 + 0.07), 0.011))       # across the fingers
    return out


def _hand_base():
    """The fist's mesh, made once (a Blender metaball): (vertices, triangles)."""
    if 'fist' not in _HAND:
        import bpy
        from body import blob_mesh
        me = blob_mesh('fp_fist', _fist_blobs(), res=0.0025)
        me.calc_loop_triangles()
        v = np.array([x.co[:] for x in me.vertices], dtype=np.float64).reshape(-1, 3)
        wrist = np.array([0.0, 0.0, WRIST])
        v = wrist + (v - wrist) * HAND
        t = np.array([x.vertices[:] for x in me.loop_triangles], dtype=np.int64).reshape(-1, 3)
        bpy.data.meshes.remove(me)
        _HAND['fist'] = (v, t)
    return _HAND['fist']


def _fist(S):
    """The punch: sleeve, glove cuff and fist (their materials 0, 1)."""
    k, r = S['fist'], S['arm_r']
    wrist = np.array([0.0, 0.0, WRIST])
    z = np.linspace(0.0, WRIST - 0.02, 26)
    t = z / WRIST
    sleeve = lambda t: (0.05 - 0.01 * t) * r   # noqa: E731
    sv, st = _axis_loft(z, sleeve(t), sleeve(t) * 0.9, caps=(True, False), swell=_folds(0.06, 1.0, 3, 1))
    # the cuff flares toward the elbow, its lip turned down onto the sleeve so no opening shows
    cz = WRIST - np.array([0.075, 0.07, 0.058, 0.04, 0.02, 0.0, -0.012]) * k
    lip = sleeve(cz[0] / WRIST)
    cr = np.array([lip + 0.001, lip + 0.008, 0.056 * k, 0.05 * k, 0.044 * k, 0.04 * k, 0.034 * k])
    cv, ct = _axis_loft(cz, cr, cr * 0.9)
    hv, ht = _hand_base()
    hv = wrist + (hv - wrist) * k
    return _join([(sv, st, 0), (cv, ct, 1), (hv, ht, 1)])


def _boot(S):
    """The kick: leggings, the boot's turned-down cuff and shaft, the foot (materials 3, 2)."""
    r = S['boot_r']
    z = np.linspace(0.0, 0.13, 10)
    lv, lt = _axis_loft(z, 0.068 * r * np.ones(len(z)), 0.062 * r * np.ones(len(z)), caps=(True, False))
    cz = np.array([0.1, 0.115, 0.135, 0.155, 0.16])
    cr = np.array([0.07, 0.084, 0.088, 0.085, 0.072]) * r
    cv, ct = _axis_loft(cz, cr, cr * 0.92)
    z = np.linspace(0.15, SHIN, 22)
    t = (z - 0.15) / (SHIN - 0.15)
    bv, bt = _axis_loft(z, (0.074 - 0.02 * t) * r, (0.066 - 0.014 * t) * r, caps=(False, True),
                        swell=_folds(0.07, 1.6, 2, 2))
    # the foot, bent `ankle` degrees from the shin about the ankle, its instep toward the knee
    a = math.radians(S['ankle'])
    f = np.array([math.sin(a), 0.0, math.cos(a)])
    up = np.array([0.0, 0.0, -1.0]) - f * (-f[2])
    up /= np.linalg.norm(up)
    side = np.cross(f, up)
    s = np.array([-0.045, -0.02, 0.03, 0.09, 0.15, 0.2, 0.225, 0.24]) * S['foot']
    half_w = np.array([0.04, 0.046, 0.046, 0.046, 0.047, 0.04, 0.03, 0.014]) * r
    half_h = np.array([0.05, 0.055, 0.048, 0.04, 0.032, 0.026, 0.02, 0.01]) * r
    ankle = np.array([0.0, 0.0, SHIN - 0.02])
    centres = np.array([ankle + f * si - up * 0.012 for si in s])   # the sole a little below the ankle's line
    fv, ft = loft(centres, np.tile(side, (len(s), 1)), np.tile(up, (len(s), 1)), half_w, half_h, caps=(True, True))
    return _join([(lv, lt, 3), (cv, ct, 2), (bv, bt, 2), (fv, ft, 2)])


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
                  'girth': lambda S, part: S['blade_w'] * (0.6 + 0.4 * S['narrow'])},
    'fists': {'parts': {'fist': _fist, 'boot': _boot}, 'mats': ('sleeve', 'glove', 'boot', 'legging'), 'shape': FISTS,
              'length': lambda S, part: WRIST + KNUCKLES * S['fist'] if part == 'fist' else SHIN,
              'girth': lambda S, part: 0.085 * S['fist'] if part == 'fist' else 0.12 * S['boot_r']},
}


def girth(weapon, S=None, part=None):
    """About how wide a part draws across its root's end, metres: what a seed reads its depth from."""
    S = S or SHAPE
    return WEAPONS[weapon]['girth'](S, part or parts(weapon)[0])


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
        'blade': materials.speckle('blade', (0.55, 0.55, 0.55), (0.61, 0.61, 0.61), scale=120.0, at=0.45, rough=0.45,
                                   metal=0.3),
        'sleeve': materials.speckle('sleeve', (0.40, 0.40, 0.40), (0.46, 0.46, 0.46), scale=260.0, at=0.45, rough=0.9,
                                    metal=0.0),
        'glove': materials.plain('glove', (0.30, 0.21, 0.08), rough=0.45, spec=0.5),
        'boot': materials.speckle('boot', (0.22, 0.08, 0.03), (0.30, 0.12, 0.05), scale=50.0, at=0.45, rough=0.55,
                                  metal=0.0),
        'legging': _cloth(materials.chain('legging', (0.06, 0.045, 0.02), (0.36, 0.28, 0.14), around=6.0, rows=70.0,
                                          rough=0.7)),
    }


def _cloth(m):
    """A material made a cloth: no metal in it."""
    for n in m.node_tree.nodes:
        if n.type == 'BSDF_PRINCIPLED':
            n.inputs['Metallic'].default_value = 0.0
    return m
