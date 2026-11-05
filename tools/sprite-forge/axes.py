"""The battleaxe (WEAPON08.CIF), made from numbers: a wooden haft, a bulbous iron socket, a band of the haft's wood
showing between it and a collar, a long spike over that, a broad bearded bit on one side and a smaller notched bit on
the other, a spur rising from the back bit's top.

Each metal has an axe of its own (`LOOK`), in its makers' language as its sword is (metals.py): its sizes the fitted
axe's times its own, and its features set. Steel's is the fitted axe. The features are each nothing at their default
(`EXTRA`): teeth cut in an edge, horns sweeping a crescent's tips out, the back bit curled up into a fluke or down
into a hook, metal langets and bands on the haft, and glowing veins inside each bevel (a material of their own).

The axe lies in its own frame, in metres: its root at the origin where the hand holds the haft, the haft up +Z, the
bits along X (the broad one +X) and their faces toward -Y and +Y. Each face of a bit is its own strip, the flat and
its edge's bevel apart, so each takes the lamp's light as one face, as Daggerfall's faces do. The haft is wood, the
rest is the metal the dye recolours."""
import numpy as np

AXE = {
    'haft_len': 0.62,    # metres from the hand to the socket's foot
    'haft_r': 0.017,     # the haft's radius at the hand
    'sock_len': 0.15,    # the socket's height, from its lip on the haft to the band
    'sock_r': 0.026,     # the socket's radius at its widest
    'band_h': 0.012,     # the band of wood between the socket and the spike's collar
    'spike_len': 0.08,   # the spike over the socket
    'spike_r': 0.016,    # the spike's radius at its foot
    'bit_h': 0.1,        # a bit's height where it leaves the socket
    'bit_reach': 0.17,   # how far the broad bit reaches from the socket to its edge
    'edge_h': 0.3,       # the broad bit's edge, horn to horn
    'drop': 0.03,        # how far the broad edge's middle hangs below the socket's: its beard
    'arc': 0.25,         # how far the edge bows out at its middle, over the reach
    'neck': 1.8,         # how a bit flares from the socket to its edge: 1 straight, more a narrow neck
    'back_reach': 0.11,  # the back bit's reach
    'back_h': 0.16,      # its edge's height
    'back_neck': 1.0,    # how the back bit flares to its edge: 1 straight, as a squared blade's
    'back_drop': 0.0,    # how far its edge's middle hangs below the socket's (below 0, rises): where its point is
    'notch': 0.3,        # the notch in the back bit's top, over its edge's height
    'spur': 0.15,        # the spur rising from the back bit's top, over the bit's height by the socket
    'spur_at': 0.3,      # where along the back bit's reach it rises
    'bit_t': 0.012,      # a bit's half-thickness by the socket
    'bevel': 0.25,       # the share of a bit's reach its edge's bevel takes
    'prong': 0.0,        # the prong standing from the socket under the back bit, its length (m): 0 none
    'ridge': 0.0,        # how far each face falls from a ridge out to its top and foot, over its thickness: 0 flat
    'ridge_at': 0.5,     # where the ridge runs across the bit, from its foot (0) to its top (1)
    'cheek': 0.0,        # the share of a bit's reach its cheek takes by the socket: a facet of its own, 0 none
    'cheek_t': 1.0,      # the cheek's thickness at the socket, over the bit's
    'facets': 0.0,       # a bit's faces as flat facets, this many along each of its bands out from the socket: 0 smooth
    'facets_w': 3.0,     # and this many up each half of it, either side of the ridge
    'facet_jitter': 0.0,  # how far each facet's corners stray in thickness, over it: a hand-made model's irregular tilt
}
# the features past the fitted axe's, each nothing at its default
EXTRA = {
    'horns': 0.0,        # how far the broad bit's tips sweep out past its edge, over its reach
    'teeth': 0.0,        # teeth cut in an edge, each this deep over the bit's reach
    'teeth_n': 0.0,      # how many along the edge
    'teeth_side': 1.0,   # which bit's edge: 1 the broad one, -1 the back one, 0 both
    'back_curl': 0.0,    # how far the back bit curls up toward its edge (below 0, down), over its reach
    'langet': 0.0,       # metal strips down the haft's faces from the socket, their length (m)
    'bands': 0.0,        # metal bands round the haft under the socket, how many
    'veins': 0.0,        # glowing veins inside each bit's bevel, on both faces, this wide (m)
}

# each metal's axe: `mul` times the fitted axe's sizes, `set` its own values. Sizes are multiplied, so a record drawn
# in a shape of its own (the idle, the strike up) keeps its own proportions under a metal's look
LOOK = {
    'Steel': {},
    # common smith's work: heavy and plain, a broad bit, a stubby squared poll behind, two iron bands
    'Iron': {'mul': {'bit_reach': 1.1, 'edge_h': 0.82, 'back_reach': 0.5, 'back_h': 3.2, 'spike_len': 0.45,
                     'bit_t': 1.6},
             'set': {'arc': 0.8, 'back_neck': 1.0, 'ridge': 0.0, 'prong': 0.0, 'bands': 2.0}},
    # slim and ornate: a deep crescent, a long spike, a spur on the back bit, beaded bands and short langets
    'Silver': {'mul': {'edge_h': 1.08, 'bit_t': 0.8, 'spike_len': 1.4, 'back_reach': 0.9},
               'set': {'spur': 0.3, 'spur_at': 0.45, 'ridge': 0.5, 'bands': 3.0, 'langet': 0.1}},
    # Altmer: a crescent swept up, its horns long, the back bit a fluke curling up, a needle spike, long langets
    'Elven': {'mul': {'arc': 1.1, 'bit_t': 0.7, 'spike_len': 1.7, 'spike_r': 0.8},
              'set': {'drop': -0.035, 'horns': 0.35, 'back_curl': 0.9, 'ridge': 0.6, 'langet': 0.18, 'prong': 0.0}},
    # Dwemer: squared and geometric - a straight-edged bit, a broad squared back, a notch, a thick socket, bands
    'Dwarven': {'mul': {'back_reach': 0.6, 'back_h': 6.0, 'bit_t': 1.5, 'sock_r': 1.15, 'spike_len': 0.4},
                'set': {'arc': 0.0, 'neck': 1.0, 'back_neck': 1.0, 'notch': 0.15, 'ridge': 0.0, 'bands': 3.0,
                        'langet': 0.2}},
    # light and fine: a narrow crescent, a long needle behind, a long spike, thin faceted bits
    'Mithril': {'mul': {'bit_reach': 0.85, 'edge_h': 0.85, 'arc': 0.9, 'back_reach': 1.25, 'spike_len': 1.8,
                        'spike_r': 0.7, 'bit_t': 0.6},
                'set': {'ridge': 0.7, 'bands': 1.0}},
    # dense and heavy: a thick wedge, a broad squared back, a wide socket, four bands and langets
    'Adamantium': {'mul': {'bit_t': 2.2, 'bit_reach': 0.9, 'edge_h': 1.1, 'arc': 0.6, 'back_reach': 0.7,
                           'back_h': 4.0, 'sock_r': 1.25, 'spike_len': 0.6},
                   'set': {'neck': 1.4, 'back_neck': 1.0, 'ridge': 0.8, 'bands': 4.0, 'langet': 0.15}},
    # Dunmer volcanic glass: both edges jagged, sharp-faceted, the back bit curled a little, a long spike
    'Ebony': {'mul': {'arc': 0.9, 'bit_t': 1.1, 'spike_len': 1.3},
              'set': {'teeth': 0.24, 'teeth_n': 5.0, 'teeth_side': 0.0, 'horns': 0.25, 'back_curl': 0.4, 'ridge': 0.9,
                      'langet': 0.1}},
    # Orsimer: brutal - a great horned crescent, crude notches in both edges, a back bit hooked down, a spur, bands
    'Orcish': {'mul': {'arc': 1.2, 'edge_h': 1.15, 'bit_reach': 1.15, 'back_reach': 1.1, 'bit_t': 1.4,
                       'spike_len': 0.7},
               'set': {'horns': 0.5, 'teeth': 0.16, 'teeth_n': 3.0, 'teeth_side': 0.0, 'back_curl': -0.9, 'spur': 0.4,
                       'spur_at': 0.35, 'bands': 2.0}},
    # Daedric: horns on both bits, the back one a curling horn, barbs on the edge, glowing veins
    'Daedric': {'mul': {'arc': 1.3, 'edge_h': 1.2, 'back_reach': 1.3, 'spike_len': 1.5},
                'set': {'horns': 0.6, 'back_curl': 1.0, 'spur': 0.5, 'spur_at': 0.5, 'teeth': 0.06, 'teeth_n': 5.0,
                        'veins': 0.004, 'ridge': 0.6, 'bands': 2.0, 'langet': 0.12}},
}
METALS = tuple(LOOK)


def shape(S, metal='Steel'):
    """`metal`'s axe over the fitted shape `S`: the features at nothing, then its sizes multiplied and its own set."""
    look = LOOK[metal]
    out = {**EXTRA, **S}
    for k, v in look.get('mul', {}).items():
        out[k] = out[k] * v
    out.update(look.get('set', {}))
    return out


def materials(metal='Steel'):
    """The axe's materials, in the order its triangles name them: the head's metal, the haft's wood, and its glow where
    it has veins."""
    return ('axehead', 'haft', 'glow') if LOOK[metal].get('set', {}).get('veins') else ('axehead', 'haft')


S_ROWS, W_ROWS = 24, 32   # a bit's grid: out from the socket, and along its edge
RING = 28                 # points round the haft and the socket


def length(S):
    """The hand to the spike's point: the length a pose aims along."""
    return S['haft_len'] + S['sock_len'] + S.get('band_h', 0.0) + S['spike_len']


def _grid(P):
    """A grid of points (rows, cols, 3) as quads' triangles: (vertices, triangles)."""
    r, c = P.shape[:2]
    idx = np.arange(r * c).reshape(r, c)
    a, b, d, e = idx[:-1, :-1], idx[1:, :-1], idx[1:, 1:], idx[:-1, 1:]
    t = np.concatenate([np.stack([a, b, d], -1).reshape(-1, 3), np.stack([a, d, e], -1).reshape(-1, 3)])
    return P.reshape(-1, 3), t


def _strip(A, B):
    """A strip between two rows of points, its own vertices."""
    return _grid(np.stack([A, B], axis=1))


def _bit(S, side):
    """One bit: `side` 1 the broad one (+X), -1 the back one. Answers its pieces, each (vertices, triangles, material):
    0 its metal, 2 its veins' glow."""
    zc = S['haft_len'] + 0.55 * S['sock_len']
    broad = side > 0
    reach = S['bit_reach'] if broad else S['back_reach']
    edge_h = S['edge_h'] if broad else S['back_h']
    drop = S['drop'] if broad else S.get('back_drop', 0.0)
    arc = S['arc'] if broad else 0.08
    start = S['sock_r'] * 0.7    # the bit's root sits inside the socket
    bev = 1.0 - S['bevel']

    def rows(s):
        s = np.asarray(s)
        k = s ** max(S['neck'] if broad else S.get('back_neck', S['neck']), 0.2)
        half = 0.5 * S['bit_h'] + (0.5 * edge_h - 0.5 * S['bit_h']) * k
        mid = zc - drop * k
        lo, hi = mid - half, mid + half
        if not broad:
            # the spur rises from the top, and the notch dips it in a step between the socket and the edge
            spur = np.maximum(0.0, 1.0 - np.abs(s - S.get('spur_at', 0.3)) / 0.12) * S.get('spur', 0.0) * S['bit_h']
            dip = np.exp(-((s - 0.5) / 0.14) ** 2) * S['notch'] * edge_h
            hi = hi + spur - dip
        return lo, hi

    ra = float(np.clip(S.get('ridge_at', 0.5), 0.1, 0.9))

    nf = int(round(S.get('facets', 0.0)))
    toothed = S.get('teeth') and S.get('teeth_n') and S.get('teeth_side', 1.0) in (0.0, float(side))
    nw = max(int(round(S.get('facets_w', 3.0))), int(2 * S.get('teeth_n', 0.0)) if toothed else 0)

    def surface(s0, s1, face, w0=0.0, w1=1.0):
        s = np.linspace(s0, s1, (nf or S_ROWS) + 1)[:, None]
        half = (w0, w1) != (0.0, 1.0)
        w = np.linspace(w0, w1, (nw if nf else W_ROWS // 2) + 1 if half else (2 * nw if nf else W_ROWS) + 1)[None, :]
        return at(s, w, face)

    def jitter(s, w):
        """A corner's stray in thickness, -1 to 1: the same wherever a corner is shared, so the facets stay whole."""
        return np.sin(13.7 * s + 41.3 * w + side * 2.1) * np.cos(7.9 * s * w + 23.0 * w + 1.7)

    def at(s, w, face):
        """The face's points at shares `s` out from the socket and `w` up the bit (arrays that broadcast)."""
        s, w = np.broadcast_arrays(s, w)
        lo, hi = rows(s)
        z = lo + (hi - lo) * w
        x = start + reach * s + reach * arc * s ** 2 * np.sin(np.pi * w)
        if broad:   # the horns: the crescent's tips swept out past its edge
            x = x + reach * S.get('horns', 0.0) * s ** 3 * np.abs(2 * w - 1) ** 3
        if S.get('teeth') and S.get('teeth_n') and S.get('teeth_side', 1.0) in (0.0, float(side)):
            saw = 1.0 - np.abs(2 * ((w * S['teeth_n']) % 1.0) - 1.0)   # 1 at each tooth's point, 0 between
            x = x - reach * S['teeth'] * (1.0 - saw) * s ** 6
        x = side * x
        if not broad:   # the back bit curled up into a fluke, or down into a hook
            z = z + S.get('back_curl', 0.0) * reach * s ** 2
        t = S['bit_t'] * (1.0 - 0.45 * np.minimum(s, bev))            # thinning out toward the bevel
        ch = S.get('cheek', 0.0)
        if ch:   # the cheek: thicker by the socket, falling at its own steeper angle to the flat
            t = t * (1.0 + (S.get('cheek_t', 1.0) - 1.0) * np.clip(1.0 - s / ch, 0.0, 1.0))
        t = np.where(s > bev, S['bit_t'] * (1.0 - 0.45 * bev) * (1.0 - s) / max(1.0 - bev, 1e-6), t)
        off = np.where(w < ra, (ra - w) / ra, (w - ra) / (1.0 - ra))   # 0 on the ridge, 1 at the top and foot
        t = t * (1.0 - S.get('ridge', 0.0) * off)
        if S.get('facet_jitter'):   # inside the bit: its rims and its edge stay where the outline has them
            inner = (np.clip(np.minimum(s / 0.05, (1.0 - s) / 0.05), 0.0, 1.0)
                     * np.clip(np.minimum(w, 1.0 - w) / 0.05, 0.0, 1.0))
            t = t * (1.0 + S['facet_jitter'] * jitter(s, w + 0.37 * (face > 0)) * inner)
        t = np.maximum(t, 0.0004)
        return np.stack([x + 0.0 * w, face * t, z], axis=-1)
    pieces = []
    for face in (-1.0, 1.0):   # each face's flat and bevel, each split at the ridge: four planes a face
        ch = S.get('cheek', 0.0)
        for s0, s1 in (((0.0, ch), (ch, bev), (bev, 1.0)) if ch else ((0.0, bev), (bev, 1.0))):
            for w0, w1 in ((0.0, ra), (ra, 1.0)):
                v, t = (_flat if nf else _grid)(surface(s0, s1, face, w0, w1))
                if (face * side) > 0:
                    t = t[:, ::-1]
                pieces.append((v, t, 0))
        if S.get('veins'):   # a ribbon a hair off the face, along the bevel's inner line, thinning to its ends
            half = 0.5 * S['veins'] / max(reach, 1e-6)
            sv = max(bev - 0.06, 2 * half)
            u = np.linspace(0.0, 1.0, W_ROWS + 1)[None, :]
            thin = np.sin(np.pi * u) ** 0.5
            P = at(sv + half * np.array([-1.0, 1.0])[:, None] * thin, 0.15 + 0.7 * u, face)
            P[..., 1] += face * (0.0006 + 0.6 * S.get('facet_jitter', 0.0) * S['bit_t'])   # clear of the facets
            v, t = _grid(P)
            if (face * side) > 0:
                t = t[:, ::-1]
            pieces.append((v, t, 2))
    # the rims along the bit's top and foot, each its own strip, joining the two faces at the faces' own corners
    if nf:
        bands = ((0.0, ch), (ch, bev), (bev, 1.0)) if ch else ((0.0, bev), (bev, 1.0))
        sr = np.unique(np.concatenate([np.linspace(a, b, nf + 1) for a, b in bands]))[:, None]
    else:
        sr = np.linspace(0.0, 1.0, S_ROWS + 1)[:, None]
    for col in (0.0, 1.0):
        F, B = at(sr, col, -1.0)[:, 0], at(sr, col, 1.0)[:, 0]
        v, t = _strip(F, B)
        if (col == 0.0) == (side > 0):
            t = t[:, ::-1]
        pieces.append((v, t, 0))
    return pieces


def _flat(P):
    """A grid of points (rows, cols, 3) as flat facets: each quad its own four corners, so it shades as one plane."""
    a, b, c, d = P[:-1, :-1], P[1:, :-1], P[1:, 1:], P[:-1, 1:]
    v = np.stack([a, b, c, d], axis=2).reshape(-1, 3)
    k = 4 * np.arange(len(v) // 4)[:, None]
    t = np.concatenate([k + [0, 1, 2], k + [0, 2, 3]])
    return v, t


def _lathe(z, r, caps=(False, False)):
    """A turned piece up +Z: rings at heights `z`, radius `r`."""
    th = np.linspace(0, 2 * np.pi, RING, endpoint=False)
    P = np.stack([np.outer(r, np.cos(th)), np.outer(r, np.sin(th)), np.repeat(z[:, None], RING, 1)], -1)
    P = np.concatenate([P, P[:, :1]], axis=1)
    v, t = _grid(P)
    t = t[:, ::-1]
    v, t = list(v), list(t)
    n = RING + 1
    for end, (on, i) in enumerate(zip(caps, (0, len(z) - 1))):
        if on:
            mid = len(v)
            v.append([0.0, 0.0, z[i]])
            for j in range(RING):
                p, q = i * n + j, i * n + j + 1
                t.append((mid, p, q) if end == 0 else (mid, q, p))
    return np.array(v, dtype=np.float64), np.array(t, dtype=np.int64)


def _haft(S):
    z = np.linspace(0.0, S['haft_len'] + 0.02, 30)
    r = S['haft_r'] * (1.0 + 0.12 * z / max(S['haft_len'], 1e-6))
    return _lathe(z, r, caps=(True, False))


def _socket(S):
    """The head's turned pieces, each (vertices, triangles, material): the socket, a bulb from a lip on the haft, wide
    over most of its height and narrowing to its top; the band of wood over it; the collar and the spike to its
    point."""
    h0, L, R, hr = S['haft_len'], S['sock_len'], S['sock_r'], S['haft_r'] * 1.12
    u = np.array([0.0, 0.03, 0.06, 0.1, 0.2, 0.4, 0.6, 0.75, 0.86, 0.94, 1.0])
    f = np.array([0.15, 0.25, 0.12, 0.45, 0.85, 1.0, 1.0, 0.92, 0.72, 0.55, 0.45])   # the haft's girth 0, its widest 1
    body = _lathe(h0 + u * L, hr + (R - hr) * f, caps=(True, True))
    top = h0 + L
    bh = S.get('band_h', 0.012)
    band = _lathe(np.array([top - 0.002, top + bh + 0.002]), np.full(2, 0.72 * R))
    sz = top + bh + np.array([0.0, 0.002, 0.008, 0.012, 0.016]) * (R / 0.03)
    sr = R * np.array([0.8, 0.86, 0.86, 0.74, 0.62])
    tz = sz[-1] + (S['spike_len'] - (sz[-1] - top - bh)) * np.array([0.25, 0.5, 0.75, 0.92, 1.0])
    tr = np.minimum(S['spike_r'], sr[-1]) * np.array([0.85, 0.62, 0.36, 0.13, 0.0])
    spike = _lathe(np.concatenate([sz, tz]), np.concatenate([sr, tr]), caps=(True, False))
    return [(*body, 0), (*band, 1), (*spike, 0)]


def _prong(S):
    """The prong under the back bit: a short cone out of the socket's side (-X), below the bit's root."""
    n = max(S.get('prong', 0.0), 1e-4)
    z = np.array([0.0, 0.3, 0.7, 1.0]) * n
    v, t = _lathe(z, np.array([1.0, 0.8, 0.45, 0.0]) * 0.22 * S['sock_r'], caps=(True, False))
    at = S['haft_len'] + 0.55 * S['sock_len'] - 0.5 * S['bit_h'] - 0.25 * S['sock_r']
    out = np.stack([-(S['sock_r'] * 0.8 + v[:, 2]), v[:, 1], at + v[:, 0]], axis=1)   # turned to point out along -X
    return out, t[:, ::-1]


def _box(lo, hi):
    """A box from corner `lo` to `hi`, each face its own four vertices, so it shades flat."""
    (x0, y0, z0), (x1, y1, z1) = lo, hi
    faces = [[(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)], [(x1, y1, z0), (x0, y1, z0), (x0, y1, z1),
             (x1, y1, z1)], [(x0, y1, z0), (x0, y0, z0), (x0, y0, z1), (x0, y1, z1)], [(x1, y0, z0), (x1, y1, z0),
             (x1, y1, z1), (x1, y0, z1)], [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]]
    v = np.array([p for f in faces for p in f], dtype=np.float64)
    t = np.array([(4 * k + a, 4 * k + b, 4 * k + c) for k in range(len(faces)) for a, b, c in ((0, 1, 2), (0, 2, 3))])
    return v, t


def _fittings(S):
    """The haft's metal: langets down its faces (+-Y) from the socket, and bands round it under the socket."""
    out = []
    h0, hr = S['haft_len'], S['haft_r'] * 1.12
    if S.get('langet'):
        w = 0.32 * hr
        for y in (-1.0, 1.0):
            a, b = sorted((y * hr * 0.9, y * hr * 1.22))
            out.append((*_box((-w, a, h0 - S['langet']), (w, b, h0 + 0.01)), 0))
    for i in range(int(round(S.get('bands', 0.0)))):
        z = h0 - 0.035 - 0.075 * i
        r = S['haft_r'] * (1.0 + 0.12 * z / max(h0, 1e-6))
        out.append((*_lathe(z + np.array([-0.008, -0.006, 0.006, 0.008]), r * np.array([0.98, 1.22, 1.22, 0.98])), 0))
    return out


def battleaxe(S):
    """The axe's (vertices, triangles, material a triangle): materials 0 the head's metal, 1 the haft's wood, 2 a
    vein's glow."""
    pieces = [(*_haft(S), 1), *_socket(S), (*_prong(S), 0), *_fittings(S)]
    for side in (1, -1):
        pieces += _bit(S, side)
    vs, ts, ms, base = [], [], [], 0
    for v, t, m in pieces:
        vs.append(v)
        ts.append(t + base)
        ms.append(np.full(len(t), m, dtype=np.int64))
        base += len(v)
    return np.concatenate(vs), np.concatenate(ts), np.concatenate(ms)


def wood(name, dark, light):
    """A haft's wood: its grain long streaks up the haft, dark between bright, faintly mottled."""
    import bpy
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    L = nt.links
    b = nt.nodes['Principled BSDF']
    b.inputs['Roughness'].default_value = 1.0
    b.inputs['Specular IOR Level'].default_value = 0.0
    b.inputs['Metallic'].default_value = 0.0
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type = 'GEOMETRY'
    at.attribute_name = 'rest'
    mp = nt.nodes.new('ShaderNodeMapping')
    mp.inputs['Scale'].default_value = (110.0, 110.0, 5.0)   # the grain runs up the haft
    L.new(at.outputs['Vector'], mp.inputs['Vector'])
    grain = nt.nodes.new('ShaderNodeTexNoise')
    grain.inputs['Scale'].default_value = 1.0
    grain.inputs['Detail'].default_value = 2.0
    grain.inputs['Distortion'].default_value = 0.8
    L.new(mp.outputs['Vector'], grain.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.3, (*dark, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.7, (*light, 1)
    L.new(grain.outputs['Fac'], ramp.inputs['Fac'])
    L.new(ramp.outputs['Color'], b.inputs['Base Color'])
    return m


def iron(name, dark=(0.55, 0.55, 0.55), light=(0.59, 0.59, 0.59), grain=150.0, dents=60.0, dent=0.07, spec=0.4,
         rough=0.22):
    """Worked iron, as Daggerfall's is: a grain of light and dark a few pixels across, hammer dents that catch
    the light (a bump of cells `dents` to the metre), and a sheen, so a facet turned to the lamp flares white and one
    turned away falls dark. Grey all through: the grade lays it on the metal band."""
    import bpy
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    L = nt.links
    b = nt.nodes['Principled BSDF']
    b.inputs['Metallic'].default_value = 0.0
    b.inputs['Roughness'].default_value = rough
    b.inputs['Specular IOR Level'].default_value = spec
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type = 'GEOMETRY'
    at.attribute_name = 'rest'
    fine = nt.nodes.new('ShaderNodeTexNoise')
    fine.inputs['Scale'].default_value = grain
    fine.inputs['Detail'].default_value = 2.0
    L.new(at.outputs['Vector'], fine.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.38, (*dark, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.62, (*light, 1)
    L.new(fine.outputs['Fac'], ramp.inputs['Fac'])
    L.new(ramp.outputs['Color'], b.inputs['Base Color'])
    cells = nt.nodes.new('ShaderNodeTexVoronoi')
    cells.feature = 'F1'
    cells.inputs['Scale'].default_value = dents
    L.new(at.outputs['Vector'], cells.inputs['Vector'])
    bump = nt.nodes.new('ShaderNodeBump')
    bump.inputs['Strength'].default_value = dent
    bump.inputs['Distance'].default_value = 0.001
    L.new(cells.outputs['Distance'], bump.inputs['Height'])
    L.new(bump.outputs['Normal'], b.inputs['Normal'])
    return m
