"""The mace (WEAPON05.CIF), made from numbers as Daggerfall's was modelled: a wooden haft, a metal collar round its
top, a round core over it, flat flanges standing out round the core, and a short spike on top.

Each flange is a flat plate, as an axe's bit is (axes.py `plate`): joined to the core over the head's height and cut
to a polygon of corners at set angles about its centre (axes.py ANGLES), each corner's distance a fitted number
(`f_r0`...). So the fit finds the spur at a flange's foot, the step up its edge and the wide corner at its top. The
flanges are alike and set evenly round the core, each its own facets' stray.

The mace lies in its own frame, in metres: its root at the origin where the hand holds the haft, the haft up +Z. The
haft is wood. The collar, the flanges and the spike are the metal the dye recolours; so is the core, cast rough."""
import numpy as np

import axes

# a flange's corners from its foot to its top, each its distance from the flange's centre along axes.ANGLES' rays
FLANGE = (0.072, 0.085, 0.052, 0.056, 0.06, 0.062, 0.066, 0.076, 0.095, 0.08, 0.072)
MACE = {
    'haft_len': 0.45,    # metres from the hand to the collar's top
    'haft_r': 0.016,     # the haft's radius at the hand
    'haft_taper': 0.0,   # how much wider the haft is at the collar, over its radius at the hand
    'collar_h': 0.012,   # the collar's height
    'collar_r': 1.35,    # its radius over the haft's at its top
    'head_len': 0.14,    # the core's length, from the collar to the flanges' top
    'core_r': 0.016,     # the core's radius at its foot
    'core_taper': 0.8,   # its radius at its top, over its foot's
    'spike_len': 0.035,  # the spike over the core
    'spike_r': 0.009,    # its radius at its foot
    'flanges': 6.0,      # how many flanges stand round the core
    **{f'f_r{k}': r for k, r in enumerate(FLANGE)},
    'f_c': 0.0,          # the flanges' centre over the head's middle height (m)
    'f_att': 0.12,       # the height a flange is joined to the core over (m), about its centre
    'f_scale': 1.0,      # a flange's reach past the core, over its corners': a record's own, or a metal's
    'f_tall': 1.0,       # its height, over its corners'
    'bit_t': 0.004,      # a flange's half-thickness out of its cheek
    'bevel': 0.25,       # the share of a flange's reach its edge's bevel takes
    'ridge': 0.0,        # how far each face falls from a ridge to its top and foot, over its thickness: 0 flat
    'ridge_at': 0.5,     # where the ridge runs across the flange, from its foot (0) to its top (1)
    'cheek': 0.0,        # the share of a flange's reach its cheek takes by the core: a facet of its own, 0 none
    'cheek_t': 1.0,      # the cheek's thickness at the core, over the flange's
    'facets': 1.0,       # a flange's faces as flat facets, this many along each band out from the core: 0 smooth
    'facet_jitter': 0.3,  # how far each facet's corners stray in thickness, over it
}
MATS = ('macehead', 'macehaft', 'macecore')
METAL, HAFT, CORE = range(3)
RING = axes.RING


def length(S):
    """The hand to the spike's point: the length a pose aims along."""
    return S['haft_len'] + S['head_len'] + S['spike_len']


def top_radius(S):
    """The haft's radius under the collar."""
    return S['haft_r'] * (1.0 + S.get('haft_taper', 0.0))


def outline(S):
    """A flange's polygon, its corners from its foot to its top (n, 2): each (out from the axis, up) from its centre.
    The fitted corners, their reach past the core and their height scaled by the record's or the metal's own."""
    R0 = S['core_r'] * 0.7
    r = np.array([S[f'f_r{k}'] for k in range(len(axes.ANGLES))], dtype=np.float64)
    r = R0 + (r - R0) * S.get('f_scale', 1.0)
    a = axes.ANGLES
    return np.stack([r * np.cos(a), r * np.sin(a) * S.get('f_tall', 1.0)], axis=1)


def _turned(v, angle):
    """Vertices turned `angle` radians about the mace's axis."""
    c, s = np.cos(angle), np.sin(angle)
    return np.stack([v[:, 0] * c - v[:, 1] * s, v[:, 0] * s + v[:, 1] * c, v[:, 2]], axis=1)


def _flanges(S):
    """Every flange: the same plate, set evenly round the core, each its own facets' stray."""
    n = max(int(round(S['flanges'])), 1)
    c = np.array([0.0, S['haft_len'] + 0.5 * S['head_len'] + S.get('f_c', 0.0)])
    P = outline(S)
    out = []
    for k in range(n):
        for v, t, m in axes.plate(S, 1, c, P, S['core_r'] * 0.7, S['f_att'], seed=2.1 + 0.9 * k):
            out.append((_turned(v, 2 * np.pi * k / n), t, METAL if m == 0 else len(MATS)))
    return out


def _turnings(S):
    """The turned pieces, each (vertices, triangles, material): the haft, the collar round its top, the core and the
    spike."""
    h0, hr = S['haft_len'], top_radius(S)
    z = np.linspace(0.0, h0 + 0.004, 24)
    haft = axes._lathe(z, S['haft_r'] * (1.0 + S.get('haft_taper', 0.0) * np.minimum(z / max(h0, 1e-6), 1.0)),
                       caps=(True, False))
    ch, cr = S['collar_h'], hr * S['collar_r']
    u = np.array([0.0, 0.12, 0.3, 0.5, 0.7, 0.88, 1.0])
    roll = np.array([0.0, 0.62, 0.9, 1.0, 0.9, 0.62, 0.0])   # its rims rounded over onto the haft
    collar = axes._lathe(h0 - ch + u * ch, hr * 0.98 + (cr - hr * 0.98) * roll)
    top = h0 + S['head_len']
    zc = np.linspace(h0 - 0.002, top, 12)
    core = axes._lathe(zc, S['core_r'] * (1.0 - (1.0 - S['core_taper']) * (zc - h0) / S['head_len']), caps=(True, True))
    ts = top - 0.002 + S['spike_len'] * np.array([0.0, 0.3, 0.6, 0.85, 1.0])
    spike = axes._lathe(ts, S['spike_r'] * np.array([1.0, 0.72, 0.42, 0.16, 0.0]), caps=(True, False))
    return [(*haft, HAFT), (*collar, METAL), (*core, CORE), (*spike, METAL)]


def mace(S):
    """The mace's (vertices, triangles, material a triangle), in MATS (and past them a vein's glow)."""
    vs, ts, ms, base = [], [], [], 0
    for v, t, m in _turnings(S) + _flanges(S):
        vs.append(v)
        ts.append(t + base)
        ms.append(np.full(len(t), m, dtype=np.int64))
        base += len(v)
    return np.concatenate(vs), np.concatenate(ts), np.concatenate(ms)
