"""Each metal's own dagger in first person (WEAPON02.CIF): its blade's outline and section, its guard and its pommel.

Steel's is Daggerfall's (fpdagger.py): its broad blade with slots through it, its brass guard of horns and green stones
and its skull. Each other metal departs from it as its long blade departs from the fitted one (blades.py `LOOK`), at a
dagger's size, with a hilt of the culture's own. The blade is rendered grey and the game dyes it by its metal, as it
dyes Daggerfall's; the guard, the pommel and the grip are polished in the metal's own colours (metals.py `LOOK`), which
no dye touches. A daedric blade's veins and its guard's seams glow.

`design(metal)` lays a metal's make on the dagger (fpdagger.py `DESIGN`) and its colours on the palette; `undesign`
takes it off. fplayers.py renders each metal's dagger alone, as the layer the game lays over the hand."""
import math

import numpy as np

import blades
import fpdagger
import fphand
from fpdagger import BLADE, FIT, ACCENT, GLOW, GRIP, GROOVE, _ball, _bezier, _curve, _half

# each metal's blade, past Daggerfall's fitted one: the outline and section blades.py draws, at a dagger's size. A
# width or a length is a share of the fitted one's; `curve` is metres, as blades.py's
BLADE_LOOK = {
    # common smith's work: broad and plain, a short shallow fuller, wide bevels, a plain point
    'Iron': {'w': 1.15, 'tip': 0.2, 'tip_k': 1.2, 'bevel': 0.42, 'fuller_w': 0.22, 'fuller_d': 0.3, 'fuller_len': 0.4},
    # slim and ornate: a deep fuller, an engraved line either side of it
    'Silver': {'w': 0.9, 'narrow': 0.8, 'tip': 0.3, 'tip_k': 1.7, 'fuller_w': 0.22, 'fuller_d': 0.6, 'fuller_len': 0.75,
               'fuller2_at': 0.52, 'fuller2_w': 0.035, 'fuller2_d': 0.3, 'fuller2_len': 0.7},
    # Altmer: a slender leaf, a fluted ridge
    'Elven': {'w': 0.85, 'narrow': 0.72, 'tip': 0.36, 'tip_k': 2.0, 'curve': 0.009, 'leaf': 0.34, 'leaf_at': 0.6,
              'ridge': 0.3, 'bevel': 0.45, 'fuller2_at': 0.32, 'fuller2_w': 0.09, 'fuller2_d': 0.45,
              'fuller2_len': 0.75},
    # Dwemer: broad and straight, a raised spine, square notches near the point, the back clipped
    'Dwarven': {'w': 1.2, 'narrow': 0.96, 'tip': 0.15, 'tip_k': 1.0, 'clip': 0.6, 'ridge': 0.45, 'bevel': 0.22,
                'fuller_w': 0.2, 'notches': 0.32, 'notches_n': 2, 'notches_from': 0.5, 'notches_to': 0.75,
                'notches_edge': 1.0, 'fuller2_at': 0.5, 'fuller2_w': 0.06, 'fuller2_d': -0.25, 'fuller2_len': 0.85},
    # a stiletto: long and needle-thin, a diamond's section, twin fine fullers
    'Mithril': {'w': 0.7, 'len': 1.05, 'narrow': 0.7, 'tip': 0.42, 'tip_k': 2.2, 'bevel': 0.6, 'ridge': 0.5,
                'fuller_w': 0.12, 'fuller2_at': 0.25, 'fuller2_w': 0.06, 'fuller2_d': 0.4, 'fuller2_len': 0.8},
    # dense and heavy: a wedge, its ridge stepped by a raised rib either side
    'Adamantium': {'w': 1.3, 'blade_t': 0.26, 'narrow': 0.5, 'tip': 0.22, 'tip_k': 1.0, 'bevel': 0.5, 'ridge': 0.5,
                   'fuller_w': 0.15, 'fuller2_at': 0.3, 'fuller2_w': 0.07, 'fuller2_d': -0.3, 'fuller2_len': 0.9},
    # volcanic glass: a little curved, sharply faceted, the back notched near the point
    'Ebony': {'curve': 0.018, 'narrow': 0.86, 'tip': 0.25, 'tip_k': 1.8, 'clip': 0.4, 'ridge': 0.35, 'bevel': 0.5,
              'fuller_w': 0.18, 'fuller_d': 0.35, 'fuller_len': 0.6, 'notches': 0.3, 'notches_n': 2,
              'notches_from': 0.55, 'notches_to': 0.72, 'notches_edge': -1.0},
    # Orsimer: heavy, flaring to a clipped point, hooked spikes on the back
    'Orcish': {'w': 1.15, 'blade_t': 0.38, 'narrow': 1.0, 'tip': 0.17, 'tip_k': 1.0, 'clip': 0.8, 'flare': 0.35,
               'bevel': 0.45, 'spikes': 0.45, 'spikes_n': 2, 'spikes_from': 0.25, 'spikes_to': 0.6, 'spikes_edge': -1.0,
               'fuller_w': 0.25, 'fuller_d': 0.3, 'fuller_len': 0.4},
    # a flame's waves on the front edge, barbs down the back, glowing veins inside both bevels
    'Daedric': {'w': 1.05, 'narrow': 0.76, 'tip': 0.3, 'tip_k': 1.3, 'ridge': 0.35, 'bevel': 0.4, 'wave': 0.16,
                'waves': 2.5, 'wave_edge': 1.0, 'spikes': 0.55, 'spikes_n': 3, 'spikes_from': 0.08, 'spikes_to': 0.6,
                'spikes_edge': -1.0, 'veins': 0.0012},
}
# a metal's guard and pommel, and the shares of the blade's width they span
HILT_LOOK = {
    'Iron': ('bar', 'wheel'), 'Silver': ('quillons', 'pear'), 'Elven': ('wings', 'drop'), 'Dwarven': ('block', 'nut'),
    'Mithril': ('rondel', 'rondel'), 'Adamantium': ('slab', 'block'), 'Ebony': ('swept', 'spike'),
    'Orcish': ('tusks', 'knob'), 'Daedric': ('claws', 'horns'),
}
METALS = tuple(BLADE_LOOK)
FLOOR = 0.22   # the least a hilt's reflection takes of each channel (materials.polish)


def blade_shape(S, metal):
    """The fitted dagger's shape with `metal`'s blade over it: Daggerfall's slots and its carried-over point gone."""
    L = dict(BLADE_LOOK[metal])
    out = {**blades.EXTRA, **S, 'drop': 0.0, 'leaf': 0.0, 'fuller2_at': 0.0, 'fuller2_w': 0.0, 'fuller2_d': 0.0,
           'fuller_w': 0.0, 'fuller_d': 0.0}
    out['blade_w'] = S['blade_w'] * L.pop('w', 1.0)
    out['blade_len'] = S['blade_len'] * L.pop('len', 1.0)
    out.update(L)
    return out


def _blade(S, metal):
    """`metal`'s blade on the dagger's grip: its fullers' walls and floors in the darker metal, its veins glowing."""
    B = blade_shape(S, metal)
    rows = 96
    v, t, m0 = blades.long_blade(B, 'Steel', rows=rows)
    m = np.where(m0 == 1, GLOW, BLADE)
    # each quarter of the section, edge to middle: bevel, flat, (a groove either side: wall, floor, wall, flat,) the
    # middle fuller's wall and its floor
    twin = bool(B['fuller2_at'])
    strips = 8 if twin else 4
    quads = 4 * strips * rows
    q = np.arange(quads)
    run, strip = q % rows, (q // rows) % strips
    dark = np.zeros(quads, dtype=bool)
    if twin and B['fuller2_d'] > 0:   # a groove either side: sunk, so dark; a raised rib takes the light as the blade
        dark |= np.isin(strip, (2, 3, 4)) & (run < rows * B['fuller2_len'] * 0.92)
    if B['fuller_d'] > 0:
        dark |= np.isin(strip, (6, 7) if twin else (2, 3)) & (run < rows * B['fuller_len'] * 0.92)
    for half in (0, quads):
        idx = q[dark] + half
        m[idx] = np.where(m[idx] == GLOW, GLOW, GROOVE)
    return v + np.array([0.0, 0.0, _half(S) + S['guard_h'] * 0.6]), t, m


# -- the simple solids a hilt is made of


def _box(c, h, mat, rot=0.0):
    """A box about `c`, half-sizes `h` (x, y, z), turned `rot` degrees about Y (in the blade's plane)."""
    s = np.array([[x, y, z] for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)], dtype=float) * np.asarray(h)
    a = math.radians(rot)
    R = np.array([[math.cos(a), 0, math.sin(a)], [0, 1, 0], [-math.sin(a), 0, math.cos(a)]])
    v = s @ R.T + np.asarray(c)
    f = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    t = np.array([tri for a_, b, c_, d in f for tri in ((a_, b, c_), (a_, c_, d))], dtype=np.int64)
    return v, t, mat


def _prism(c, r, half, mat, n=6, axis=2, twist=0.0):
    """An `n`-sided prism about `c`, `r` to its corners, `half` its half-length along `axis`, capped."""
    th = np.linspace(0.0, 2 * np.pi, n, endpoint=False) + math.radians(twist)
    ring = np.stack([np.cos(th) * r, np.sin(th) * r], axis=1)
    pts = []
    for s in (-half, half):
        for p in ring:
            q = [p[0], p[1]]
            q.insert(axis, s)
            pts.append(q)
    v = np.array(pts) + np.asarray(c)
    tris = []
    for i in range(n):
        j = (i + 1) % n
        tris += [(i, j, n + j), (i, n + j, n + i)]
    v = np.vstack([v, [np.asarray(c) + np.insert([0.0, 0.0], axis, -half)],
                   [np.asarray(c) + np.insert([0.0, 0.0], axis, half)]])
    lo, hi = 2 * n, 2 * n + 1
    tris += [(lo, (i + 1) % n, i) for i in range(n)] + [(hi, n + i, n + (i + 1) % n) for i in range(n)]
    return v, np.array(tris, dtype=np.int64), mat


def _horn(a, b, c, r0, r1, mat, broad=1.0, thin=1.0, n=8):
    """A horn along the curve a-b-c (in the blade's plane), `r0` thick at its root and `r1` at its end."""
    pts = _bezier(np.asarray(a, float), np.asarray(b, float), np.asarray(c, float), n=10)
    r = r0 + (r1 - r0) * np.linspace(0.0, 1.0, len(pts)) ** 0.85
    v, t = _curve(pts, r, broad=broad, thin=thin, n=n)
    return v, t, mat


def _mirror(pieces):
    """Pieces and their mirror across the blade (X to -X), its faces turned to face out."""
    out = []
    for v, t, m in pieces:
        out += [(v, t, m), (v * np.array([-1.0, 1.0, 1.0]), t[:, ::-1].copy(), m)]
    return out


# -- the guards: each about the guard's middle line, its span shares of the blade's width


def _guard(S, kind):
    bw, h, d = S['blade_w'], S['guard_h'], S['guard_d']
    z = _half(S) + h / 2
    if kind == 'bar':   # a plain square bar, its ends cut square
        return [_box((0, 0, z), (1.25 * bw, d * 0.42, h * 0.55), FIT)]
    if kind == 'quillons':   # slim quillons curving toward the point, a gilt ball at each end
        out = [_box((0, 0, z), (0.6 * bw, d * 0.4, h * 0.6), FIT)]
        out += _mirror([_horn((0.4 * bw, 0, z), (1.3 * bw, 0, z), (1.65 * bw, 0, z + 0.55 * bw), 0.0038, 0.003, FIT),
                        (*_ball((1.68 * bw, 0, z + 0.6 * bw), (0.0055,) * 3, n=6), ACCENT)])
        return out
    if kind == 'wings':   # two gold wings swept up toward the point, thin as leaves, a stone between them
        out = [(*_ball((0, 0, z), (0.55 * bw, d * 0.42, h * 0.75), n=8), FIT)]
        out += _mirror([_horn((0.3 * bw, 0, z), (1.35 * bw, 0, z + 0.05 * bw), (1.5 * bw, 0, z + 1.1 * bw),
                              0.0065, 0.0005, FIT, broad=1.3, thin=0.4)])
        out += [(*_ball((0, f * d * 0.42, z), (0.004, 0.002, 0.005), n=6), ACCENT) for f in (1, -1)]
        return out
    if kind == 'block':   # a stepped block, a round boss on each face, as the Dwemer square their work
        out = [_box((0, 0, z - h * 0.2), (1.5 * bw, d * 0.5, h * 0.42), FIT),
               _box((0, 0, z + h * 0.4), (0.95 * bw, d * 0.42, h * 0.3), FIT)]
        out += [_prism((0, f * d * 0.5, z - h * 0.2), 0.0055, 0.0015, ACCENT, n=10, axis=1) for f in (1, -1)]
        return out
    if kind == 'rondel':   # a round disc across the blade, its rim picked out in blue
        return [_prism((0, 0, z), 0.95 * bw, h * 0.22, FIT, n=20),
                _prism((0, 0, z), 1.05 * bw, h * 0.12, ACCENT, n=20)]
    if kind == 'slab':   # a heavy flat slab, its ends rounded
        out = [_box((0, 0, z), (1.55 * bw, d * 0.45, h * 0.6), FIT)]
        out += _mirror([_prism((1.55 * bw, 0, z), h * 0.6, d * 0.45, FIT, n=10, axis=1)])
        return out
    if kind == 'swept':   # faceted blades swept back toward the hand, sharp as broken glass
        out = [(*_ball((0, 0, z), (0.6 * bw, d * 0.45, h * 0.8), n=3), FIT)]
        out += _mirror([_horn((0.35 * bw, 0, z), (1.1 * bw, 0, z - 0.15 * bw), (1.7 * bw, 0, z - 0.75 * bw),
                              0.006, 0.0004, FIT, broad=1.4, thin=0.45, n=4)])
        return out
    if kind == 'tusks':   # two thick tusks curling out and up, a heavy block between them
        out = [_box((0, 0, z), (0.7 * bw, d * 0.5, h * 0.75), FIT)]
        out += _mirror([_horn((0.45 * bw, 0, z), (1.55 * bw, 0, z - 0.1 * bw), (1.35 * bw, 0, z + 0.95 * bw),
                              0.0068, 0.0008, ACCENT)])
        return out
    if kind == 'claws':   # demon's horns hooked forward and out, a seam glowing down each, a spike up the blade
        out = [(*_ball((0, 0, z), (0.65 * bw, d * 0.45, h * 0.8), n=4), FIT)]
        out += _mirror([_horn((0.35 * bw, 0, z), (1.8 * bw, 0, z + 0.15 * bw), (1.25 * bw, 0, z + 1.45 * bw),
                              0.0075, 0.0006, FIT, broad=1.25, thin=0.5)])
        for f in (1, -1):   # the seams, standing a hair off each face
            out += _mirror([_horn((0.45 * bw, f * d * 0.24, z + 0.02 * bw), (1.65 * bw, f * d * 0.24, z + 0.2 * bw),
                                  (1.25 * bw, f * d * 0.22, z + 1.2 * bw), 0.0011, 0.0004, GLOW, n=6)])
        out += [_horn((0, 0, z + h * 0.4), (0, 0, z + 0.4 * bw), (0, 0, z + 0.9 * bw), 0.0045, 0.0004, FIT,
                      broad=0.6, thin=1.0, n=4)]
        return out
    raise ValueError(kind)


# -- the pommels: each below the grip's end


def _pommel(S, kind):
    z0 = -_half(S) - 0.004
    if kind == 'wheel':   # a flat wheel, its faces to the blade's
        return [_prism((0, 0, z0 - 0.015), 0.015, 0.006, FIT, n=16, axis=1),
                (*_ball((0, 0, z0 - 0.031), (0.004,) * 3, n=6), FIT)]
    if kind == 'pear':   # a pear, a gilt bead at its end
        return [(*_ball((0, 0, z0 - 0.013), (0.0105, 0.0105, 0.0145), n=10), FIT),
                (*_ball((0, 0, z0 - 0.029), (0.0045,) * 3, n=6), ACCENT)]
    if kind == 'drop':   # a long gold drop
        return [(*_ball((0, 0, z0 - 0.016), (0.008, 0.008, 0.017), n=10), FIT),
                (*_ball((0, 0, z0 - 0.003), (0.0065, 0.0065, 0.004), n=8), ACCENT)]
    if kind == 'nut':   # a six-sided nut, a smaller one on it
        return [_prism((0, 0, z0 - 0.007), 0.0135, 0.0065, FIT, n=6),
                _prism((0, 0, z0 - 0.017), 0.009, 0.0035, ACCENT, n=6, twist=30.0)]
    if kind == 'rondel':   # a disc across the grip's end, rimmed in blue
        return [_prism((0, 0, z0 - 0.003), 0.016, 0.0028, FIT, n=18),
                _prism((0, 0, z0 - 0.003), 0.0175, 0.0014, ACCENT, n=18)]
    if kind == 'block':   # a heavy faceted block
        return [(*_ball((0, 0, z0 - 0.012), (0.0125, 0.0125, 0.0125), n=2), FIT)]
    if kind == 'spike':   # a faceted spike pointing back
        return [_horn((0, 0, z0), (0, 0, z0 - 0.015), (0, 0, z0 - 0.034), 0.009, 0.0004, FIT, n=4)]
    if kind == 'knob':   # a ball, four short spikes out of it
        out = [(*_ball((0, 0, z0 - 0.012), (0.0115,) * 3, n=8), FIT)]
        for a in range(4):
            u = np.array([math.cos(a * math.pi / 2), math.sin(a * math.pi / 2), -0.3])
            c = np.array([0, 0, z0 - 0.012])
            out.append((*fpdagger._cone(c + u * 0.009, c + u * 0.02, 0.0035), ACCENT))
        return out
    if kind == 'horns':   # a horned knob, an eye glowing on each face
        c = np.array([0.0, 0.0, z0 - 0.011])
        out = [(*_ball(c, (0.0105,) * 3, n=6), FIT)]
        out += _mirror([_horn(c + (0.006, 0, -0.002), c + (0.02, 0, -0.004), c + (0.022, 0, 0.012), 0.0042, 0.0004,
                              FIT)])
        out += [(*_ball(c + (0, f * 0.0098, 0.001), (0.0032, 0.0012, 0.0024), n=6), GLOW) for f in (1, -1)]
        return out
    raise ValueError(kind)


def _hilt(S, metal):
    """`metal`'s grip, guard and pommel: the grip wrapped in its own grip's colour, a collar where it meets the pommel."""
    z0, r = _half(S), S['grip_r']
    s = np.linspace(-z0 - 0.004, z0 + 0.004, 12)
    gv, gt = fphand._tube(np.zeros(3), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], s, np.full_like(s, r), np.full_like(s, r),
                          power=2.0, n=14)
    collar = fphand._tube(np.zeros(3), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0],
                          np.array([-z0 - 0.007, -z0 - 0.004, -z0 + 0.002]), np.array([r * 1.25, r * 1.4, r * 1.25]),
                          np.array([r * 1.25, r * 1.4, r * 1.25]), power=2.0, n=14)
    guard, pommel = HILT_LOOK[metal]
    return [(gv, gt, GRIP), (collar[0], collar[1], FIT)] + _guard(S, guard) + _pommel(S, pommel)


def palette(metal):
    """`metal`'s fittings, accent, glow and grip, by the third-person weapons' colours (metals.py `LOOK`): polished."""
    import materials
    import metals
    L = metals.LOOK[metal]
    lin = metals._linear
    rough = min(L['rough'], 0.4)
    # a hilt's pieces are small: half metallic, so the lamp shows their colour too, and a dark metal's reflection lifted
    # enough to hold its edges against the glove
    out = {'dagger_fit': materials.polished('dagger_fit', lin(L['fit']), rough=rough, metal=0.6, floor=FLOOR),
           'dagger_accent': materials.polished('dagger_accent', lin(L.get('accent', L['metal'])), rough=rough * 0.8,
                                               metal=0.6, floor=FLOOR),
           'dagger_grip': materials.plain('dagger_grip', lin(L['grip']), rough=0.7, spec=0.3)}
    if 'glow' in L:
        m = materials.plain('dagger_glow', lin(L['glow']), rough=0.5)
        b = m.node_tree.nodes['Principled BSDF']
        b.inputs['Emission Color'].default_value = (*lin(L['glow']), 1)
        b.inputs['Emission Strength'].default_value = 6.0
        out['dagger_glow'] = m
    return out


def design(metal):
    """Lay `metal`'s dagger on the forge (Steel's is Daggerfall's, and nothing changes): its blade and hilt, and its
    colours over the palette. Gives back what to restore."""
    import fpmodel
    saved = dict(fpdagger.DESIGN), fpmodel.palette
    if metal != 'Steel':
        fpdagger.DESIGN.update(blade=lambda S: _blade(S, metal), hilt=lambda S: _hilt(S, metal))
        base = fpmodel.palette
        fpmodel.palette = lambda: {**base(), **palette(metal)}
    return saved


def undesign(saved):
    import fpmodel
    fpdagger.DESIGN.clear()
    fpdagger.DESIGN.update(saved[0])
    fpmodel.palette = saved[1]
