"""The battleaxe (WEAPON08.CIF), made from numbers as Daggerfall's was modelled: a wooden haft, a bulbous iron socket
with a lip on the haft and a prong from its side, a band of the haft's wood showing between it and a collar, a tall
spike over that, and two bits, each a flat plate cut to a polygon. The broad bit is a crescent: its top climbs from the
socket to a tall horn, leaving a notch between them, and its edge sweeps down to a beard. The back bit is a beak.

A bit's outline is a polygon of corners at set angles about its centre by the socket (`ANGLES`), each corner's distance
from the centre a fitted number (`b_r0`..., `k_r0`...), so the fit finds its notches, horns and points. Its faces are a
fan from its join up the socket out to that polygon, cut in bands - a thick cheek by the socket, the flat, the edge's
bevel - and in one flat facet a polygon edge, each falling from a ridge to the bit's top and foot. So each takes the
lamp as one flat face, with a hard step to the next, as Daggerfall's low model did.

Each metal has an axe of its own (`LOOK`), in its makers' language as its sword is (metals.py): the fitted corners
scaled and reshaped, and its features set. Steel's is the fitted axe. The features are each nothing at their default
(`EXTRA`): horns lengthening the crescent's tips, teeth cut in an edge, the back bit squared into a poll or curled up
into a fluke or down into a hook, a spur and a notch on its top, metal langets and bands on the haft, and glowing veins
inside each bevel (a material of their own).

The axe lies in its own frame, in metres: its root at the origin where the hand holds the haft, the haft up +Z, the
bits along X (the broad one +X) and their faces toward -Y and +Y. The haft is wood, the rest is the metal the dye
recolours."""
import numpy as np

ANGLES = np.radians(np.linspace(-80.0, 80.0, 11))   # a bit's corners, foot to top, about its centre by the socket
# the fitted crescent and beak the parametric bits had, measured along each corner's ray: the corners' start
BROAD = (0.0393, 0.2085, 0.2047, 0.2150, 0.2232, 0.2431, 0.2398, 0.2286, 0.2310, 0.2330, 0.0393)
BACK = (0.0393, 0.1073, 0.1374, 0.1600, 0.1805, 0.2363, 0.1742, 0.1500, 0.1385, 0.1073, 0.0393)
AXE = {
    'haft_len': 0.62,    # metres from the hand to the socket's foot
    'haft_r': 0.017,     # the haft's radius at the hand
    'sock_len': 0.15,    # the socket's height, from its lip on the haft to the band
    'sock_r': 0.026,     # the socket's radius at its widest
    'band_h': 0.012,     # the band of wood between the socket and the spike's collar
    'spike_len': 0.08,   # the spike over the socket
    'spike_r': 0.016,    # the spike's radius at its foot
    **{f'b_r{k}': r for k, r in enumerate(BROAD)},   # the broad bit's corners' distances from its centre
    **{f'k_r{k}': r for k, r in enumerate(BACK)},    # the back bit's
    'b_c': 0.0,          # the broad bit's centre over the socket's middle height (m)
    'k_c': 0.0,          # the back bit's
    'b_att': 0.12,       # the height the broad bit is joined to the socket over (m), about its centre
    'k_att': 0.06,       # the back bit's
    'b_scale': 1.0,      # the broad bit's reach past the socket, over its corners': a record's own, or a metal's
    'b_tall': 1.0,       # its height, over its corners'
    'k_scale': 1.0,      # the back bit's reach past the socket
    'k_tall': 1.0,       # its height
    'bit_t': 0.012,      # a bit's half-thickness out of its cheek
    'bevel': 0.25,       # the share of a bit's reach its edge's bevel takes
    'prong': 0.0,        # the prong standing from the socket under the back bit, its length (m): 0 none
    'prong_up': 20.0,    # how far it turns up from level, degrees
    'prong_at': 0.35,    # its foot's height up the socket, over the socket's length
    'ridge': 0.0,        # how far each face falls from a ridge out to its top and foot, over its thickness: 0 flat
    'ridge_at': 0.5,     # where the ridge runs across the bit, from its foot (0) to its top (1)
    'cheek': 0.0,        # the share of a bit's reach its cheek takes by the socket: a facet of its own, 0 none
    'cheek_t': 1.0,      # the cheek's thickness at the socket, over the bit's
    'facets': 0.0,       # a bit's faces as flat facets, this many along each of its bands out from the socket: 0 smooth
    'facet_jitter': 0.0,  # how far each facet's corners stray in thickness, over it: a hand-made model's irregular tilt
}
# the features past the fitted axe's, each nothing (or one, a scale) at its default
EXTRA = {
    'b_mid': 1.0,        # the broad bit's middle corners' reach, over the fitted: its edge's bow
    'horns': 0.0,        # how far the broad bit's tip corners reach past the fitted, over their reach
    'b_flat': 0.0,       # the broad bit's corners drawn onto a straight edge, 0 to 1
    'k_square': 0.0,     # the back bit's corners drawn onto a squared end, a poll's, 0 to 1
    'teeth': 0.0,        # teeth cut in an edge, each this deep over the bit's reach
    'teeth_n': 0.0,      # how many along the edge
    'teeth_side': 1.0,   # which bit's edge: 1 the broad one, -1 the back one, 0 both
    'back_curl': 0.0,    # how far the back bit curls up toward its tip (below 0, down), degrees at the tip over 30
    'spur': 0.0,         # a spur standing from the back bit's top, its corner's reach over the fitted's, past one
    'notch': 0.0,        # a notch cut in the back bit's top, its corner's reach taken off, over the fitted's
    'langet': 0.0,       # metal strips down the haft's faces from the socket, their length (m)
    'bands': 0.0,        # metal bands round the haft under the socket, how many
    'veins': 0.0,        # glowing veins inside each bit's bevel, on both faces, this wide (m)
    'b_edge': 0.0,       # the broad bit drawn as a band from its back to its edge (each (out, up) from its centre, m,
    'b_back': 0.0,       # from the beard's tip to the horn's), where a fan from the socket cannot hook a beard back
    'beak': 0.0,         # the back bit a curved beak instead: its path out from the socket (out, up), tapering
    'beak_h': 0.03,      # to its point from this height across its root
    'sock_square': 0.0,  # the socket squared toward a block, 0 to 1
    'langet_w': 0.32,    # a langet's half-width over the haft's radius
    'rivets': 0.0,       # rivets down each langet, how many
    'wrap': 0.0,         # leather thongs wound crossing down the haft, from the hand up to this height (m)
    'wrap_turns': 6.0,   # how many times each winds round
}

# each metal's axe: `mul` times the fitted axe's values, `set` its own. Sizes are multiplied, so a record drawn in a
# shape of its own (the idle, the strike up) keeps its own proportions under a metal's look
LOOK = {
    'Steel': {},
    # common smith's work: a bearded crescent on a squared socket, a long beak behind curving down, long langets
    # riveted to a haft wound in crossed leather thongs
    'Iron': {'mul': {'bit_t': 1.6, 'spike_len': 0.3, 'spike_r': 0.7},
             'set': {'b_edge': ((0.075, -0.225), (0.130, -0.215), (0.180, -0.180), (0.210, -0.120), (0.225, -0.050),
                                (0.226, 0.020), (0.215, 0.080), (0.195, 0.130), (0.170, 0.170), (0.140, 0.200)),
                     'b_back': ((0.075, -0.225), (0.100, -0.180), (0.105, -0.130), (0.090, -0.085), (0.060, -0.050),
                                (0.020, -0.030), (0.020, 0.030), (0.055, 0.040), (0.085, 0.060), (0.110, 0.095),
                                (0.130, 0.145), (0.140, 0.200)),
                     'beak': ((0.02, 0.0), (0.09, -0.04), (0.16, -0.095), (0.22, -0.155), (0.27, -0.22)),
                     'beak_h': 0.056, 'b_c': 0.03, 'k_c': 0.045,
                     'sock_square': 1.0, 'band_h': 0.0, 'prong': 0.0, 'langet': 0.2, 'langet_w': 0.8,
                     'rivets': 2.0, 'wrap': 0.4}},
    # slim and ornate: a deep crescent, a long spike, a spur on the back bit, beaded bands and short langets
    'Silver': {'mul': {'b_tall': 1.08, 'b_mid': 1.06, 'bit_t': 0.8, 'spike_len': 1.4, 'k_scale': 0.9},
               'set': {'spur': 0.35, 'ridge': 0.5, 'bands': 3.0, 'langet': 0.1}},
    # Altmer: a crescent swept up, its horns long, the back bit a fluke curling up, a needle spike, long langets
    'Elven': {'mul': {'bit_t': 0.7, 'spike_len': 1.7, 'spike_r': 0.8},
              'set': {'b_c': 0.03, 'horns': 0.35, 'back_curl': 30.0, 'ridge': 0.6, 'langet': 0.18, 'prong': 0.0}},
    # Dwemer: squared and geometric - a straight-edged bit, a broad squared back, a notch, a thick socket, bands
    'Dwarven': {'mul': {'k_scale': 0.6, 'bit_t': 1.5, 'sock_r': 1.15, 'spike_len': 0.4},
                'set': {'b_flat': 1.0, 'k_square': 1.0, 'k_tall': 1.8, 'notch': 0.2, 'ridge': 0.0, 'bands': 3.0,
                        'langet': 0.2}},
    # light and fine: a narrow crescent, a long needle behind, a long spike, thin faceted bits
    'Mithril': {'mul': {'b_scale': 0.85, 'b_tall': 0.85, 'k_scale': 1.25, 'k_tall': 0.7, 'spike_len': 1.8,
                        'spike_r': 0.7, 'bit_t': 0.6},
                'set': {'ridge': 0.7, 'bands': 1.0}},
    # dense and heavy: a thick wedge, a broad squared back, a wide socket, four bands and langets
    'Adamantium': {'mul': {'bit_t': 2.2, 'b_scale': 0.9, 'b_tall': 1.1, 'b_mid': 0.85, 'k_scale': 0.7,
                           'sock_r': 1.25, 'spike_len': 0.6},
                   'set': {'k_square': 1.0, 'k_tall': 1.5, 'ridge': 0.8, 'bands': 4.0, 'langet': 0.15}},
    # Dunmer volcanic glass: both edges jagged, sharp-faceted, the back bit curled a little, a long spike
    'Ebony': {'mul': {'b_mid': 0.95, 'bit_t': 1.1, 'spike_len': 1.3},
              'set': {'teeth': 0.14, 'teeth_n': 4.0, 'teeth_side': 0.0, 'horns': 0.2, 'back_curl': 14.0,
                      'ridge': 0.9, 'langet': 0.1}},
    # Orsimer: brutal - a great horned crescent, crude notches in both edges, a back bit hooked down, a spur, bands
    'Orcish': {'mul': {'b_scale': 1.15, 'b_tall': 1.15, 'k_scale': 1.1, 'bit_t': 1.4, 'spike_len': 0.7},
               'set': {'horns': 0.35, 'teeth': 0.12, 'teeth_n': 3.0, 'teeth_side': 0.0, 'back_curl': -30.0,
                       'spur': 0.4, 'bands': 2.0}},
    # Daedric: horns on both bits, the back one a curling horn, barbs on the edge, glowing veins
    'Daedric': {'mul': {'b_mid': 1.1, 'b_tall': 1.2, 'k_scale': 1.3, 'spike_len': 1.5},
                'set': {'horns': 0.6, 'back_curl': 35.0, 'spur': 0.5, 'teeth': 0.06, 'teeth_n': 5.0,
                        'veins': 0.004, 'ridge': 0.6, 'bands': 2.0, 'langet': 0.12}},
}
METALS = tuple(LOOK)


def shape(S, metal='Steel'):
    """`metal`'s axe over the fitted shape `S`: the features at nothing, then its values multiplied and its own set."""
    look = LOOK[metal]
    out = {**EXTRA, **S}
    for k, v in look.get('mul', {}).items():
        out[k] = out[k] * v
    out.update(look.get('set', {}))
    return out


def materials(metal='Steel'):
    """The axe's materials, in the order its triangles name them: the head's metal, the haft's wood, its glow where
    it has veins, and its leather where its haft is wound."""
    own = LOOK[metal].get('set', {})
    return ('axehead', 'haft') + (('glow',) if own.get('veins') else ()) + (('haft_wrap',) if own.get('wrap') else ())


S_ROWS, W_SEG = 24, 4   # a smooth bit's grid: rows out from its centre, and columns along each polygon edge
RING = 28               # points round the haft and the socket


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


def centre(S, side):
    """A bit's centre in the XZ plane: on the haft's axis, at the socket's middle height and the bit's own offset."""
    return np.array([0.0, S['haft_len'] + 0.55 * S['sock_len'] + S.get('b_c' if side > 0 else 'k_c', 0.0)])


def outline(S, side):
    """A bit's polygon, its corners from its foot to its top (n, 2): each (out from the haft, up) from its centre, in
    its plane. The fitted corners, then the metal's look: its reach and height scaled, its middle bowed, its horns
    lengthened, its edge flattened or its end squared, its spur and notch, its curl, its teeth."""
    p = 'b' if side > 0 else 'k'
    R0 = S['sock_r'] * 0.7
    r = np.array([S[f'{p}_r{k}'] for k in range(len(ANGLES))], dtype=np.float64)
    a = ANGLES
    past = lambda r, k: R0 + (r - R0) * k   # noqa: E731
    r = past(r, S.get(f'{p}_scale', 1.0))
    if side > 0:
        r = np.where(np.abs(a) < np.radians(50), past(r, S.get('b_mid', 1.0)), r)
        tips = (np.abs(a) > np.radians(40)) & (np.abs(a) < np.radians(75))
        r = np.where(tips, past(r, 1.0 + S.get('horns', 0.0)), r)
    x, z = r * np.cos(a), r * np.sin(a) * S.get(f'{p}_tall', 1.0)
    inner = np.abs(a) < np.radians(70)
    flat = S.get('b_flat' if side > 0 else 'k_square', 0.0)
    if flat:   # the corners drawn out (or in) onto a straight end through the farthest
        x = np.where(inner, x + flat * (x[inner].max() - x), x)
    if side < 0:
        top = np.argmin(np.abs(a - np.radians(48)))
        x[top] = R0 + (x[top] - R0) * (1.0 + S.get('spur', 0.0) - S.get('notch', 0.0))
        curl = np.radians(S.get('back_curl', 0.0)) * np.clip((x - R0) / max(x.max() - R0, 1e-6), 0, 1) ** 2
        x, z = x * np.cos(curl) - z * np.sin(curl), x * np.sin(curl) + z * np.cos(curl)
    pts = np.stack([x, z], axis=1)
    if S.get('teeth') and S.get('teeth_n') and S.get('teeth_side', 1.0) in (0.0, float(side)):
        pts = _toothed(pts, S['teeth'] * (x.max() - R0), int(round(S['teeth_n'])))
    return pts


def _toothed(pts, depth, n):
    """A polygon's edge between its second corner and its last but one cut in `n` teeth `depth` deep: the edge resampled
    in 2n steps, every other point drawn in toward the centre."""
    edge = pts[1:-1]
    seg = np.linalg.norm(np.diff(edge, axis=0), axis=1)
    at = np.concatenate([[0.0], np.cumsum(seg)])
    s = np.linspace(0.0, at[-1], 2 * n + 1)
    fine = np.stack([np.interp(s, at, edge[:, 0]), np.interp(s, at, edge[:, 1])], axis=1)
    k = np.linalg.norm(fine, axis=1, keepdims=True)
    fine[1::2] *= np.maximum(k[1::2] - depth, 0.2 * k[1::2]) / np.maximum(k[1::2], 1e-9)
    return np.concatenate([pts[:1], fine, pts[-1:]])


def _bit(S, side):
    """One bit: `side` 1 the broad one (+X), -1 the back one. Answers its pieces, each (vertices, triangles, material):
    0 its metal, 2 its veins' glow."""
    R0 = S['sock_r'] * 0.7
    if side > 0 and S.get('b_edge'):   # a band from its back to its edge, sized as a record sizes the bit
        k, t = S.get('b_scale', 1.0), S.get('b_tall', 1.0)
        sized = lambda P: np.stack([R0 + (P[:, 0] - R0) * k, P[:, 1] * t], axis=1)   # noqa: E731
        edge, back = (sized(_resample(np.asarray(S[n], dtype=np.float64), 15)) for n in ('b_edge', 'b_back'))
        return plate(S, side, centre(S, side), edge, R0, 0.0, back=back)
    if side < 0 and S.get('beak'):
        return [(*_beak(S), 0)]
    return plate(S, side, centre(S, side), outline(S, side), R0, S.get('b_att' if side > 0 else 'k_att', 0.0))


def _resample(P, n):
    """A polyline's `n` points evenly along its length."""
    at = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    s = np.linspace(0.0, at[-1], n)
    return np.stack([np.interp(s, at, P[:, 0]), np.interp(s, at, P[:, 1])], axis=1)


def _beak(S):
    """The back bit as a beak: a flat four-sided spike along `beak` (each (out, up) from the back bit's centre, out
    toward -X), `beak_h` high across its root and the bit's thickness through it, tapering to its point. Each face its
    own vertices, so it shades flat."""
    c = centre(S, -1)
    k, t = S.get('k_scale', 1.0), S.get('k_tall', 1.0)
    R0 = S['sock_r'] * 0.7
    P = _resample(np.asarray(S['beak'], dtype=np.float64), 12)
    P = np.stack([-(R0 + (P[:, 0] - R0) * k), c[1] + P[:, 1] * t], axis=1)
    tan = np.gradient(P, axis=0)
    tan /= np.linalg.norm(tan, axis=1, keepdims=True)
    nrm = np.stack([-tan[:, 1], tan[:, 0]], axis=1)
    f = (1.0 - np.linspace(0.0, 1.0, len(P))) ** 0.9
    h, th = 0.5 * S['beak_h'] * f, S['bit_t'] * 2.0 * f
    ring = [np.stack([P[:, 0] + nrm[:, 0] * h * a, th * y, P[:, 1] + nrm[:, 1] * h * a], axis=1)
            for a, y in ((1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0))]   # its top and foot, its faces' middles
    vs, ts, base = [], [], 0
    for a, b in zip(ring, ring[1:] + ring[:1]):
        v, tri = _strip(a, b)
        vs.append(v)
        ts.append(tri + base)
        base += len(v)
    return np.concatenate(vs), np.concatenate(ts)


def plate(S, side, c, P, R0, att, seed=None, back=None):
    """A flat plate cut to polygon `P` (its corners from its foot to its top, each (out, up) from centre `c`), joined
    to the axis at `R0` out over height `att`, its faces toward -Y and +Y: an axe's bit, a mace's flange. `S` gives its
    thickness, bevel, ridge, cheek and facets. `seed` sets its facets' stray (by default the side's). With `back` (a
    corner for each of `P`'s) it is a band from that back to `P`, its back a thick rim of its own. Answers its pieces,
    each (vertices, triangles, material): 0 its metal, 2 its veins' glow."""
    n = len(P)
    bev = 1.0 - S['bevel']
    ra = float(np.clip(S.get('ridge_at', 0.5), 0.1, 0.9))
    nf = int(round(S.get('facets', 0.0)))
    ch = S.get('cheek', 0.0)
    seed = side * 2.1 if seed is None else seed

    def jitter(u, w):
        """A corner's stray in thickness, -1 to 1: the same wherever a corner is shared, so the facets stay whole."""
        return np.sin(13.7 * u + 41.3 * w + seed) * np.cos(7.9 * u * w + 23.0 * w + 1.7)

    def at(u, w, face):
        """The face's points at shares `u` out from its join to the polygon and `w` round it from its foot to its top
        (arrays that broadcast). The join is a line up the socket, inside it, `att` high about the centre: so the bit
        holds to the socket over its height, and a corner by the socket above a horn far out leaves a notch."""
        u, w = np.broadcast_arrays(np.asarray(u, dtype=np.float64), np.asarray(w, dtype=np.float64))
        wj = np.clip(w, 0.0, 1.0) * (n - 1)
        j = np.clip(np.floor(wj).astype(int), 0, n - 2)
        t = wj - j
        edge = P[j] * (1 - t)[..., None] + P[j + 1] * t[..., None]
        if back is None:
            root = np.stack([np.full(w.shape, R0), (np.clip(w, 0.0, 1.0) - 0.5) * att], axis=-1)
        else:
            root = back[j] * (1 - t)[..., None] + back[j + 1] * t[..., None]
        x = side * (root[..., 0] + u * (edge[..., 0] - root[..., 0]))
        z = c[1] + root[..., 1] + u * (edge[..., 1] - root[..., 1])
        th = S['bit_t'] * (1.0 - 0.45 * np.minimum(u, bev))
        if ch:   # the cheek: thicker by the socket, falling at its own steeper angle to the flat
            th = th * (1.0 + (S.get('cheek_t', 1.0) - 1.0) * np.clip(1.0 - u / ch, 0.0, 1.0))
        th = np.where(u > bev, S['bit_t'] * (1.0 - 0.45 * bev) * (1.0 - u) / max(1.0 - bev, 1e-6), th)
        off = np.where(w < ra, (ra - w) / ra, (w - ra) / (1.0 - ra))   # 0 on the ridge, 1 at the top and foot
        th = th * (1.0 - S.get('ridge', 0.0) * off)
        if S.get('facet_jitter'):   # inside the bit: its edges stay where the outline has them
            inner = (np.clip(np.minimum(u / 0.05, (1.0 - u) / 0.05), 0.0, 1.0)
                     * np.clip(np.minimum(w, 1.0 - w) / 0.05, 0.0, 1.0))
            th = th * (1.0 + S['facet_jitter'] * jitter(u, w + 0.37 * (face > 0)) * inner)
        th = np.maximum(th, 0.0004)
        return np.stack([x, face * th, z], axis=-1)

    bands = ((0.0, ch), (ch, bev), (bev, 1.0)) if ch else ((0.0, bev), (bev, 1.0))
    cols = np.linspace(0.0, 1.0, (n - 1) * (1 if nf else W_SEG) + 1)   # a facet a polygon edge
    pieces = []
    for face in (-1.0, 1.0):   # each band of each face, split at the ridge
        for u0, u1 in bands:
            u = np.linspace(u0, u1, (nf or S_ROWS) + 1)[:, None]
            for lo, hi in ((0.0, ra), (ra, 1.0)):
                w = np.concatenate([[lo], cols[(cols > lo) & (cols < hi)], [hi]])[None, :]
                v, t = (_flat if nf else _grid)(at(u, w, face))
                if (face * side) > 0:
                    t = t[:, ::-1]
                pieces.append((v, t, 0))
        if S.get('veins'):   # a ribbon a hair off the face, along the bevel's inner line, thinning to its ends
            half = 0.5 * S['veins'] / max(float(np.linalg.norm(P, axis=1).max()), 1e-6)
            sv = max(bev - 0.06, 2 * half)
            q = np.linspace(0.0, 1.0, 4 * n + 1)[None, :]
            thin = np.sin(np.pi * q) ** 0.5
            V = at(sv + half * np.array([-1.0, 1.0])[:, None] * thin, 0.15 + 0.7 * q, face)
            V[..., 1] += face * (0.0006 + 0.6 * S.get('facet_jitter', 0.0) * S['bit_t'])   # clear of the facets
            v, t = _grid(V)
            if (face * side) > 0:
                t = t[:, ::-1]
            pieces.append((v, t, 2))
    # the rims along the bit's foot and top rays, by the socket, each its own strip joining the two faces
    ur = np.unique(np.concatenate([np.linspace(a, b, (nf or S_ROWS) + 1) for a, b in bands]))[:, None]
    if back is not None:   # a band's back its own rim, its foot and top closing to points
        F, B = at(0.0, cols[None, :], -1.0)[0], at(0.0, cols[None, :], 1.0)[0]
        v, t = _strip(F, B)
        pieces.append((v, t if side > 0 else t[:, ::-1], 0))
        return pieces
    for col in (0.0, 1.0):
        F, B = at(ur, col, -1.0)[:, 0], at(ur, col, 1.0)[:, 0]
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


def _lathe(z, r, caps=(False, False), square=0.0):
    """A turned piece up +Z: rings at heights `z`, radius `r`; `square` draws each ring toward a square."""
    th = np.linspace(0, 2 * np.pi, RING, endpoint=False)
    k = 1.0 + square * ((np.abs(np.cos(th)) ** 4 + np.abs(np.sin(th)) ** 4) ** -0.25 - 1.0)
    P = np.stack([np.outer(r, np.cos(th) * k), np.outer(r, np.sin(th) * k), np.repeat(z[:, None], RING, 1)], -1)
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
    sq = S.get('sock_square', 0.0)   # a squared socket a straight block, its ends chamfered
    f = (1.0 - sq) * f + sq * np.array([0.55, 0.85, 0.95, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.95, 0.8])
    body = _lathe(h0 + u * L, hr + (R - hr) * f, caps=(True, True), square=sq)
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
    """The prong under the back bit: a horn out of the socket's side (-X) at `prong_at` up it, turned `prong_up` up."""
    n = max(S.get('prong', 0.0), 1e-4)
    z = np.array([0.0, 0.3, 0.7, 1.0]) * n
    v, t = _lathe(z, np.array([1.0, 0.8, 0.45, 0.0]) * 0.22 * S['sock_r'], caps=(True, False))
    at = S['haft_len'] + S.get('prong_at', 0.35) * S['sock_len']
    up = np.radians(S.get('prong_up', 20.0))
    out_ = S['sock_r'] * 0.8 + v[:, 2] * np.cos(up)   # turned to point out along -X, and up
    out = np.stack([-out_ + v[:, 0] * np.sin(up), v[:, 1], at + v[:, 2] * np.sin(up) + v[:, 0] * np.cos(up)], axis=1)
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
        w = S.get('langet_w', 0.32) * hr
        for y in (-1.0, 1.0):
            a, b = sorted((y * hr * 0.9, y * hr * 1.22))
            out.append((*_box((-w, a, h0 - S['langet']), (w, b, h0 + 0.01)), 0))
            n = int(round(S.get('rivets', 0.0)))
            for z in h0 - S['langet'] * (np.arange(n) + 0.6) / (n + 0.2):   # each a dome on the langet's face
                v, t = _lathe(np.array([0.0, 0.0008, 0.0014, 0.0017]), 0.55 * w * np.array([1.0, 0.85, 0.5, 0.0]),
                              caps=(False, False))
                v = np.stack([v[:, 0], y * (hr * 1.22 + v[:, 2]), z + v[:, 1]], axis=1)
                out.append((v, t if y < 0 else t[:, ::-1], 0))
    if S.get('wrap'):   # two thongs wound opposite ways from the hand up, crossing in diamonds, a hair off the haft
        z = np.linspace(0.0, S['wrap'], 240)
        r = S['haft_r'] * (1.0 + 0.12 * z / max(h0, 1e-6)) + 0.0011
        for hand in (1.0, -1.0):
            a = hand * 2 * np.pi * S.get('wrap_turns', 6.0) * z / S['wrap']
            half = 0.5 * 0.012
            rows = [np.stack([r * np.cos(a), r * np.sin(a), z + dz], axis=1) for dz in (-half, half)]
            v, t = _strip(*rows)
            out.append((v, t if hand > 0 else t[:, ::-1], 3))
    for i in range(int(round(S.get('bands', 0.0)))):
        z = h0 - 0.035 - 0.075 * i
        r = S['haft_r'] * (1.0 + 0.12 * z / max(h0, 1e-6))
        out.append((*_lathe(z + np.array([-0.008, -0.006, 0.006, 0.008]), r * np.array([0.98, 1.22, 1.22, 0.98])), 0))
    return out


def battleaxe(S):
    """The axe's (vertices, triangles, material a triangle), its materials in `materials`' order: the head's metal,
    the haft's wood, a vein's glow, a thong's leather."""
    pieces = [(*_haft(S), 1), *_socket(S), (*_prong(S), 0), *_fittings(S)]
    for side in (1, -1):
        pieces += _bit(S, side)
    order = [0, 1] + ([2] if S.get('veins') else []) + ([3] if S.get('wrap') else [])   # as `materials` names them
    vs, ts, ms, base = [], [], [], 0
    for v, t, m in pieces:
        vs.append(v)
        ts.append(t + base)
        ms.append(np.full(len(t), order.index(m), dtype=np.int64))
        base += len(v)
    return np.concatenate(vs), np.concatenate(ts), np.concatenate(ms)


def wood(name, dark, light, scale=(110.0, 110.0, 5.0), detail=2.0, distortion=0.8, edges=(0.3, 0.7)):
    """A haft's wood: its grain long streaks up the haft (`scale` the noise's, a metre), dark between bright, faintly
    mottled; `edges` the grain's shares where dark turns to bright."""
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
    mp.inputs['Scale'].default_value = scale   # the grain runs up the haft
    L.new(at.outputs['Vector'], mp.inputs['Vector'])
    grain = nt.nodes.new('ShaderNodeTexNoise')
    grain.inputs['Scale'].default_value = 1.0
    grain.inputs['Detail'].default_value = detail
    grain.inputs['Distortion'].default_value = distortion
    L.new(mp.outputs['Vector'], grain.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = edges[0], (*dark, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = edges[1], (*light, 1)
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
