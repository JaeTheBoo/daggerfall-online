"""Each metal's own dagger in first person (WEAPON02.CIF): its blade's outline and section, its guard and its pommel.

Each is laid on Daggerfall's fitted dagger (fpdagger.py), whose shape holds the hand. Each blade departs from the
fitted one as its long blade does (blades.py `LOOK`), at a dagger's size, with a hilt of the culture's own; a metal
drawn after a reference of its own has a hilt of its own (`HILTS`: steel's crescent guard and corded grip, iron's waved
guard, banded wooden grip and capped pommel). The blade is rendered grey and the game dyes it by its metal (steel's
not at all); the guard, the pommel and the grip are polished in the metal's own colours (metals.py `LOOK`, `HILT_TONE`),
which no dye touches. A daedric blade's veins and its guard's seams glow.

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
    # the owner's reference: long and straight, tapering evenly to its point, a broad fuller down its middle, and a
    # narrow neck above the guard whose edges step out in a hook each side (`ricasso`: its share of the length, its
    # width's share). Longer than the fitted blade by what its tall guard hides
    'Steel': {'len': 1.06, 'narrow': 0.5, 'tip': 0.22, 'tip_k': 1.2, 'bevel': 0.3, 'fuller_w': 0.16, 'fuller_d': 0.5,
              'fuller_len': 0.78, 'ricasso': (0.13, 0.62)},
    # the owner's reference: broad, its edges near parallel to a long spear point, a narrow fuller three quarters of
    # its length
    'Iron': {'w': 1.25, 'blade_t': 0.22, 'narrow': 0.9, 'tip': 0.3, 'tip_k': 1.6, 'bevel': 0.34, 'fuller_w': 0.14,
             'fuller_d': 0.6, 'fuller_len': 0.76},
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
# a metal's guard and pommel, and the shares of the blade's width they span; a metal drawn after a reference of its
# own has a hilt of its own (`HILTS`)
HILT_LOOK = {
    'Silver': ('quillons', 'pear'), 'Elven': ('wings', 'drop'), 'Dwarven': ('block', 'nut'),
    'Mithril': ('rondel', 'rondel'), 'Adamantium': ('slab', 'block'), 'Ebony': ('swept', 'spike'),
    'Orcish': ('tusks', 'knob'), 'Daedric': ('claws', 'horns'),
}
METALS = tuple(m for m in BLADE_LOOK if m != 'Steel')   # the metals past steel, whose frames are the shared ones
FLOOR = 0.22   # the least a hilt's reflection takes of each channel (materials.polish)


def blade_shape(S, metal):
    """The fitted dagger's shape with `metal`'s blade over it: Daggerfall's slots and its carried-over point gone."""
    L = dict(BLADE_LOOK[metal])
    out = {**blades.EXTRA, **S, 'drop': 0.0, 'leaf': 0.0, 'fuller2_at': 0.0, 'fuller2_w': 0.0, 'fuller2_d': 0.0,
           'fuller_w': 0.0, 'fuller_d': 0.0}
    out['blade_w'] = S['blade_w'] * L.pop('w', 1.0)
    out['blade_len'] = S['blade_len'] * L.pop('len', 1.0)
    L.pop('ricasso', None)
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
    neck = BLADE_LOOK[metal].get('ricasso')
    if neck:   # the neck's rings narrowed, so each edge steps out where it ends
        v = v.copy()
        v[v[:, 2] < neck[0] * B['blade_len'], 0] *= neck[1]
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


def _spline(pts, n=40):
    """A smooth path through `pts` (Catmull-Rom), about `n` points along it, ending on the last."""
    P = np.asarray(pts, float)
    P = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    each = max(2, n // (len(P) - 3))
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for t in np.linspace(0.0, 1.0, each, endpoint=False):
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    return np.array(out + [P[-2]])


def _ring(z, r, half, mat, power=2.0):
    """A ring round the grip's axis at `z`, `r` its radius and `half` its half-height."""
    s = np.array([z - half, z + half])
    v, t = fphand._tube(np.zeros(3), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], s, np.full(2, r), np.full(2, r), power=power,
                        n=16)
    return v, t, mat


# the iron dagger's hilt, after the owner's reference. Its guard: a rounded block at the blade's root, and from it on
# each side a flat bar that waves twice and swells to an arrowhead's point (`IRON_ARM`: the path in the iron blade's
# widths from the guard's middle line, its half-height along it). Its grip: wood, longer than the fist so it shows
# below the little finger (`tail`), an iron collar under the guard with a rivet through it, a band, then two pairs
# (`bands`, shares of the grip from the guard); its pommel an iron cap flaring to a rim, a tongue up each face
IRON_ARM = ((0.0, -0.04), (0.4, -0.02), (0.62, 0.04), (0.84, 0.06), (1.04, 0.0), (1.24, -0.04), (1.42, 0.0),
            (1.58, 0.03), (1.72, 0.02))
IRON_ARM_R = ((0.0, 0.0075), (0.3, 0.0068), (0.55, 0.0058), (0.76, 0.005), (0.85, 0.0062), (0.93, 0.0036),
              (1.0, 0.0004))
IRON_GRIP = {'tail': 0.03, 'bands': (0.22, 0.58, 0.64, 0.8, 0.86), 'rivet': 0.013}


def _iron_hilt(S):
    bw = S['blade_w'] * BLADE_LOOK['Iron']['w']
    h, d, r = S['guard_h'], S['guard_d'], S['grip_r']
    z0, tail = _half(S), IRON_GRIP['tail']
    zg = z0 + h / 2
    path = _spline([(x * bw, 0.0, zg + y * bw) for x, y in IRON_ARM], n=48)
    u = np.linspace(0.0, 1.0, len(path))
    girth = np.interp(u, *zip(*IRON_ARM_R))
    arm = _curve(path, girth, broad=1.0, thin=0.7, n=10)
    out = [(*_ball((0, 0, zg), (0.62 * bw, d * 0.42, h * 0.55), n=8), FIT)] + _mirror([(*arm, FIT)])
    # the grip: wood, filling toward the pommel, from the guard to past the fist
    end = -z0 - tail
    s = np.linspace(end, z0 + 0.004, 14)
    girths = r * (1.0 + 0.14 * (z0 - s) / (z0 - end))
    gv, gt = fphand._tube(np.zeros(3), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], s, girths, girths, power=2.0, n=14)
    out += [(gv, gt, GRIP), _ring(z0 - 0.002, r * 1.16, 0.0045, FIT)]
    out += [(*_ball((0, f * r * 1.15, z0 - IRON_GRIP['rivet']), (0.0024, 0.0012, 0.0024), n=6), ACCENT)
            for f in (1, -1)]
    length = z0 - end
    for share in IRON_GRIP['bands']:
        out.append(_ring(z0 - share * length, r * (1.03 + 0.14 * share), 0.0011, FIT))
    # the cap: flaring from the grip to a rim, a low dome on its end, a pointed tongue up each face
    cap = np.array([end + 0.012, end + 0.004, end, end - 0.003])
    flare = r * np.array([1.19, 1.25, 1.33, 1.39])
    cv, ct = fphand._tube(np.zeros(3), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], cap, flare, flare, power=2.0, n=16)
    out += [(cv, ct, FIT), (*_ball((0, 0, end - 0.003), (r * 1.15, r * 1.15, 0.0035), n=8), FIT)]
    out += [(*fpdagger._cone((0, f * r * 1.3, end + 0.001), (0, f * r * 1.12, end + 0.021), 0.007, 0.0006,
                             thin=0.3), FIT) for f in (1, -1)]
    return out


# the steel dagger's hilt, after the owner's reference. Its guard: a tall crescent, its horns turned up toward the
# point and rounded (`STEEL_GUARD`: half its span, its foot's rise at the horns and its top's, in the steel blade's
# root widths), each face an engraved field in a darker steel with a knot raised either side. Its grip: wrapped in
# dark cord, a little waisted, past the fist (`tail`); its pommel a plain steel cap flaring to its end
STEEL_GUARD = {'span': 0.95, 'tall': 0.6, 'foot': 0.6, 'top': 0.45, 'deep': 0.8}
# a knot's path, (across, up) in its field's shares: a loop and a turn either side of the middle
STEEL_KNOT = ((0.86, 0.3), (0.7, 0.82), (0.52, 0.3), (0.38, 0.78), (0.24, 0.52), (0.36, 0.2))
STEEL_GRIP = {'tail': 0.022, 'cord': 0.006}


def _crescent(half, rise, foot, top, deep, z0, mat, n=24, cap=6):
    """A crescent slab across the blade, face to face `deep`: its foot's middle at `z0`, `rise` tall there; toward
    each horn (at `half` either side) its foot climbs `foot` and its top `top`, so the horns turn up toward the point.
    Each horn's end is rounded, half a circle as tall as the horn."""
    u = np.sin(np.linspace(-np.pi / 2, np.pi / 2, n))
    x = half * u
    lo = z0 + foot * u * u
    hi = z0 + rise + top * u * u
    rho, mid = (rise + top - foot) / 2, z0 + (foot + rise + top) / 2
    phi = np.linspace(0.0, np.pi / 2, cap + 1)[1:]
    ends = half + rho * np.sin(phi)
    x = np.concatenate([-ends[::-1], x, ends])
    lo = np.concatenate([mid - rho * np.cos(phi[::-1]), lo, mid - rho * np.cos(phi)])
    hi = np.concatenate([mid + rho * np.cos(phi[::-1]), hi, mid + rho * np.cos(phi)])
    n = len(x)
    v = []
    for y in (-deep / 2, deep / 2):
        v += [(xi, y, a) for xi, a in zip(x, hi)] + [(xi, y, a) for xi, a in zip(x, lo)]
    v = np.array(v)
    T, B = (lambda i, f: f * 2 * n + i), (lambda i, f: f * 2 * n + n + i)
    tris = []
    for i in range(n - 1):
        j = i + 1
        tris += [(T(i, 0), B(i, 0), B(j, 0)), (T(i, 0), B(j, 0), T(j, 0))]   # the front face
        tris += [(T(i, 1), B(j, 1), B(i, 1)), (T(i, 1), T(j, 1), B(j, 1))]   # the back
        tris += [(T(i, 0), T(j, 0), T(j, 1)), (T(i, 0), T(j, 1), T(i, 1))]   # the top
        tris += [(B(i, 0), B(j, 1), B(j, 0)), (B(i, 0), B(i, 1), B(j, 1))]   # the foot
    for i, f in ((0, 1), (n - 1, -1)):   # the horns' ends
        q = (T(i, 0), B(i, 0), B(i, 1), T(i, 1))
        tris += [(q[0], q[2], q[1]), (q[0], q[3], q[2])] if f > 0 else [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
    return v, np.array(tris, dtype=np.int64), mat


def _steel_hilt(S):
    bw = S['blade_w'] * BLADE_LOOK['Steel'].get('w', 1.0)
    r, z0, G = S['grip_r'], _half(S), STEEL_GUARD
    half, rise, foot, top = G['span'] * bw, G['tall'] * bw, G['foot'] * bw, G['top'] * bw
    deep, zg = S['guard_d'] * G['deep'], z0 - 0.002
    out = [_crescent(half, rise, foot, top, deep, zg, FIT)]
    # each face's engraved field, a hair proud of it, and a knot raised on it either side of the middle
    m = 0.15 * bw
    for f in (1, -1):
        field = _crescent(half - 2 * m, rise - 2 * m, foot, top, 0.0008, zg + m, ACCENT, cap=4)
        out.append((field[0] + np.array([0.0, f * deep / 2, 0.0]), field[1], field[2]))
        for side in (1, -1):
            pts = [(side * a * (half - 2 * m), f * (deep / 2 + 0.0006),
                    zg + m + foot * a * a + b * (rise - 2 * m + (top - foot) * a * a)) for a, b in STEEL_KNOT]
            path = _spline(pts, n=24)
            out.append((*_curve(path, np.full(len(path), 0.0014), thin=0.5, n=6, point=False), FIT))
    # the grip: cord over a waisted core, from inside the guard to past the fist
    end = -z0 - STEEL_GRIP['tail']
    s = np.linspace(end, zg + 0.004, 14)
    w = (s - end) / (zg + 0.004 - end)
    girths = r * (1.02 - 0.08 * np.sin(np.pi * w))
    gv, gt = fphand._tube(np.zeros(3), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], s, girths, girths, power=2.0, n=14)
    out.append((gv, gt, GRIP))
    for zc in np.arange(end + 0.004, zg, STEEL_GRIP['cord']):   # the cord's turns
        k = (zc - end) / (zg + 0.004 - end)
        out.append(_ring(zc, r * (1.06 - 0.08 * np.sin(np.pi * k)), 0.0013, GRIP))
    # the pommel: a steel cap flaring to its end, its end a low dome
    cap = np.array([end - 0.015, end - 0.012, end, end + 0.005])
    flare = r * np.array([1.18, 1.2, 1.08, 1.02])
    cv, ct = fphand._tube(np.zeros(3), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], cap, flare, flare, power=2.0, n=16)
    out += [(cv, ct, FIT), (*_ball((0, 0, end - 0.015), (r * 1.1, r * 1.1, 0.003), n=8), FIT)]
    return out


HILTS = {'Steel': _steel_hilt, 'Iron': _iron_hilt}


def _hilt(S, metal):
    """`metal`'s grip, guard and pommel: the grip wrapped in its own grip's colour, a collar where it meets the pommel."""
    if metal in HILTS:
        return HILTS[metal](S)
    z0, r = _half(S), S['grip_r']
    s = np.linspace(-z0 - 0.004, z0 + 0.004, 12)
    gv, gt = fphand._tube(np.zeros(3), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], s, np.full_like(s, r), np.full_like(s, r),
                          power=2.0, n=14)
    collar = fphand._tube(np.zeros(3), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0],
                          np.array([-z0 - 0.007, -z0 - 0.004, -z0 + 0.002]), np.array([r * 1.25, r * 1.4, r * 1.25]),
                          np.array([r * 1.25, r * 1.4, r * 1.25]), power=2.0, n=14)
    guard, pommel = HILT_LOOK[metal]
    return [(gv, gt, GRIP), (collar[0], collar[1], FIT)] + _guard(S, guard) + _pommel(S, pommel)


# a hilt's own colours past its metal's (metals.py `LOOK`): steel's guard and cap a bright steel, its engraving dark
HILT_TONE = {'Steel': {'fit': (184, 184, 190), 'accent': (84, 84, 90)}}


def palette(metal):
    """`metal`'s fittings, accent, glow and grip, by the third-person weapons' colours (metals.py `LOOK`): polished."""
    import materials
    import metals
    L = {**metals.LOOK[metal], **HILT_TONE.get(metal, {})}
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
    """Lay `metal`'s dagger on the forge (a metal with no make of its own keeps Daggerfall's): its blade and hilt, and
    its colours over the palette. Gives back what to restore."""
    import fpmodel
    saved = dict(fpdagger.DESIGN), fpmodel.palette
    if metal in BLADE_LOOK:
        fpdagger.DESIGN.update(blade=lambda S: _blade(S, metal), hilt=lambda S: _hilt(S, metal))
        base = fpmodel.palette
        fpmodel.palette = lambda: {**base(), **palette(metal)}
    return saved


def undesign(saved):
    import fpmodel
    fpdagger.DESIGN.clear()
    fpdagger.DESIGN.update(saved[0])
    fpmodel.palette = saved[1]
