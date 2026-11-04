"""The long blade of every metal, made from numbers: one blade for the first-person forge and the class sprites alike.

A blade lies in its own frame, in metres: its root at the origin where the guard meets it, its point up +Z, its edges
along X and its faces toward -Y and +Y. Each face is its own strip, flat across and smooth along, so each takes the
light as one face: the edge bevels, the flats, the fuller's walls and its floor, on both sides.

The steel blade is the first-person forge's long blade at the shape it was fitted to there (`specs/WEAPON04-shape.json`).
Each other metal departs from it (`LOOK`): its outline (a leaf's swell, a flamberge's waves, teeth, a clipped or
flared point), its section (a raised ridge, the bevels' share, a fuller) and its size. Daggerfall tells its metals
apart by colour alone; here each has a shape of its own, and the colour is still the metal's dye."""
import numpy as np

ROWS = 128   # rings along the blade: fine enough for a tooth or a wave to keep its shape

METALS = ('Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric')

# the outline's and the section's features past the fitted blade's, each nothing at its default
EXTRA = {
    'leaf': 0.0,        # how far the edges swell, over the half-width, at `leaf_at` along the blade: a leaf blade
    'leaf_at': 0.6,
    'wave': 0.0,        # a flamberge: the edges' waves, over the half-width, `waves` of them before the point
    'waves': 0.0,
    'teeth': 0.0,       # teeth `teeth_n` of them between `teeth_from` and `teeth_to`, each this deep over the half-width
    'teeth_n': 0.0,
    'teeth_from': 0.1,
    'teeth_to': 0.5,
    'teeth_edge': 1.0,  # the edge they cut: 1 the front (+X), -1 the back, 0 both
    'flare': 0.0,       # the back edge's widening toward the point, over the half-width: a cleaver's or falchion's
    'clip': 0.0,        # the share of the point the back edge cuts straight across: a clipped point
    'ridge': 0.0,       # the middle raised over the flats, over the half-thickness: a diamond's ridge
}

# each metal's departures from the fitted blade (values replace the fitted ones)
LOOK = {
    'Steel': {},
    'Iron': {'blade_len': 0.95, 'blade_w': 0.066, 'blade_t': 0.36, 'narrow': 0.9, 'tip': 0.2, 'tip_k': 1.2,
             'bevel': 0.42},
    'Silver': {'blade_w': 0.055, 'narrow': 0.76, 'tip': 0.33, 'tip_k': 1.7, 'fuller_w': 0.22, 'fuller_d': 0.55,
               'fuller_len': 0.78},
    'Elven': {'blade_len': 1.02, 'blade_w': 0.05, 'narrow': 0.72, 'tip': 0.36, 'tip_k': 2.0, 'curve': 0.03,
              'bevel': 0.45, 'leaf': 0.34, 'leaf_at': 0.6, 'fuller_w': 0.16, 'fuller_d': 0.4, 'fuller_len': 0.5},
    'Dwarven': {'blade_len': 0.92, 'blade_w': 0.068, 'narrow': 0.96, 'tip': 0.15, 'tip_k': 1.0, 'clip': 0.6,
                'ridge': 0.35, 'bevel': 0.22},
    'Mithril': {'blade_len': 1.06, 'blade_w': 0.046, 'narrow': 0.7, 'tip': 0.42, 'tip_k': 2.2, 'bevel': 0.6,
                'ridge': 0.5},
    'Adamantium': {'blade_w': 0.078, 'blade_t': 0.26, 'narrow': 0.5, 'tip': 0.22, 'tip_k': 1.0, 'bevel': 0.5,
                   'ridge': 0.5},
    'Ebony': {'blade_w': 0.058, 'curve': 0.06, 'narrow': 0.86, 'tip': 0.25, 'tip_k': 1.8, 'clip': 0.4,
              'ridge': 0.25, 'bevel': 0.35, 'fuller_w': 0.2, 'fuller_d': 0.35, 'fuller_len': 0.6},
    'Orcish': {'blade_len': 0.94, 'blade_t': 0.38, 'narrow': 1.0, 'tip': 0.17, 'tip_k': 1.0, 'clip': 0.8,
               'flare': 0.35, 'bevel': 0.45, 'teeth': 0.28, 'teeth_n': 6, 'teeth_from': 0.12, 'teeth_to': 0.6,
               'teeth_edge': 1.0},
    'Daedric': {'blade_w': 0.062, 'narrow': 0.76, 'tip': 0.3, 'tip_k': 1.3, 'ridge': 0.3, 'bevel': 0.4,
                'wave': 0.13, 'waves': 4.5, 'teeth': 0.4, 'teeth_n': 2, 'teeth_from': 0.02, 'teeth_to': 0.14,
                'teeth_edge': 0.0},
}


def shape(S, metal='Steel'):
    """The blade's whole shape for `metal`: the fitted shape `S`, the extras at nothing, the metal's look over both."""
    return {**EXTRA, **S, **LOOK[metal]}


def _edge(S, s, side):
    """One edge's half-width along the blade at shares `s` of its length: `side` 1 the front edge, -1 the back."""
    start = 1.0 - S['tip']
    u = np.clip((s - start) / max(S['tip'], 1e-6), 0.0, 1.0)
    shoulder = 1.0 - (1.0 - S['narrow']) * np.minimum(s / max(start, 1e-6), 1.0)
    k = max(S['tip_k'], 0.2)
    point = 1.0 - u ** k
    clip = S['clip'] if side < 0 else 0.0
    if clip:   # the back edge cut straight from where the clip begins to the point
        u0 = 1.0 - clip
        point = np.where(u > u0, np.minimum(point, (1.0 - u0 ** k) * (1.0 - u) / clip), point)
    hw = S['blade_w'] * shoulder * point / 2
    body = np.clip(s / max(start, 1e-6), 0.0, 1.0)
    if S['leaf']:
        hw = hw * (1 + S['leaf'] * np.exp(-((s - S['leaf_at']) / 0.2) ** 2))
    if S['wave'] and S['waves']:
        hw = hw * (1 + S['wave'] * np.sin(np.pi * body) * np.sin(2 * np.pi * S['waves'] * body))
    if S['flare'] and side < 0:
        hw = hw * (1 + S['flare'] * body ** 1.5)
    if S['teeth'] and S['teeth_n'] and S['teeth_edge'] in (0.0, float(side)):
        a, b = S['teeth_from'], S['teeth_to']
        t = np.clip((s - a) / max(b - a, 1e-6), 0.0, 1.0) * S['teeth_n']
        inside = (s > a) & (s < b)
        hw = hw * (1 - np.where(inside, S['teeth'] * (t - np.floor(t)), 0.0))
    return hw


def long_blade(S, metal='Steel', rows=ROWS):
    """A blade's (vertices, triangles, material index a triangle), all one material, from its fitted shape `S`."""
    S = shape(S, metal)
    s = np.linspace(0.0, 1.0, rows + 1)
    halves = {1: _edge(S, s, 1), -1: _edge(S, s, -1)}
    mean = (halves[1] + halves[-1]) / 2
    ht = mean * S['blade_t']
    z = s * S['blade_len']
    sweep = S['curve'] * S['blade_len'] * s * s
    # the fuller runs from the guard, its groove shallowing to nothing over its last fifth
    end = max(S['fuller_len'], 1e-3)
    fade = np.clip((end - s) / (0.2 * end), 0.0, 1.0)
    gd = ht * S['fuller_d'] * fade * fade * (3 - 2 * fade)
    top = ht * (1 + S['ridge'])   # the section's middle, a ridge above the flats when `ridge` raises it

    def quarter(hw):   # from the edge in toward the middle, on the front (-Y)
        fw = hw * S['fuller_w']
        flat = ht + (top - ht) * (1 - S['fuller_w'])
        return [(hw, 0 * ht), (hw * (1 - S['bevel']), ht), (fw, flat), (fw * S['fuller_floor'], top - gd),
                (0 * hw, top - gd)]
    verts, quads = [], []
    for sx, sy in ((1, -1), (-1, -1), (-1, 1), (1, 1)):
        q = quarter(halves[sx])
        for (ax, ay), (bx, by) in zip(q, q[1:]):
            base = sum(len(x) for x in verts)
            a = np.stack([sweep + sx * ax, sy * ay, z], axis=1)
            b = np.stack([sweep + sx * bx, sy * by, z], axis=1)
            strip = np.empty((2 * (rows + 1), 3))
            strip[0::2], strip[1::2] = a, b
            verts.append(strip)
            flip = (sx * sy) > 0   # every strip's faces wound the same way round the section
            for i in range(rows):
                p = base + 2 * i
                quads.append((p, p + 1, p + 3, p + 2) if flip else (p, p + 2, p + 3, p + 1))
    # the root's end closed, so a blade cut off at the screen's foot never shows its inside
    ring = []
    for sx, sy in ((1, -1), (-1, -1), (-1, 1), (1, 1)):
        q = quarter(halves[sx])
        for x, y in (q if sx * sy < 0 else q[::-1]):
            ring.append([sweep[0] + sx * x[0], sy * y[0], 0.0])
    ring = np.array(ring)
    base = sum(len(x) for x in verts)
    verts.append(np.vstack([ring, [[sweep[0], 0.0, 0.0]]]))
    mid = base + len(ring)
    qd = np.array(quads, dtype=np.int64)
    tris = np.concatenate([qd[:, [0, 1, 2]], qd[:, [0, 2, 3]],
                           [(mid, base + k, base + (k + 1) % len(ring)) for k in range(len(ring))]])
    return np.concatenate(verts), tris, np.zeros(len(tris), dtype=np.int64)
