"""The staff of every metal, made from numbers: one staff for the first-person forge (fpmodel.py) and the sprite forge's
bodies alike.

A staff is Daggerfall's pole, tapering a little from the hands to its head, and each metal's own make on it: its pole's
stuff and section, the work wound or set on it below the head (built as bows.py builds a limb's, from the head down),
and a head of its own. Steel's is Daggerfall's: the plain pole and its flat cap. Iron's is shod and banded and ends in a
blunt peen; silver's is wound in wire under an orb; elven leaves cup its head; a Dwemer staff is a squared bar of the
metal under a cog; mithril's two rods twist up to a fork holding an orb; adamantium's facets end in a point; ebony's
glass crowns itself in shards; orcish wood is lashed and tusked; daedric metal is horned and veined.

Its pieces are (vertices, triangles, stuff), the stuff 'wood', 'metal' (grey, for the dye), 'cord' or 'vein' (a light
of its own). Forged and cut work is flat-faced; wood, wire and horn are smooth."""
import numpy as np

import bows

METALS = bows.METALS
SIDES = 28   # a round pole's sides: round at the root's breadth on the first-person screen

# each metal's work down the pole, in bows.py's terms, every place metres below the head
LOOK = {
    'Steel': {},
    'Iron': {'bands': ((0.12, 0.014), (0.21, 0.014)), 'band_sides': 8, 'rivets': True},
    'Silver': {'lattice': (0.034, 0.0012), 'beads': (0.04, 0.27)},
    'Elven': {'bands': ((0.2, 0.01),), 'band_sides': 16},
    'Dwarven': {'sides': 4, 'metal': True, 'facet': True, 'rails': 0.0024, 'cogs': ((0.13, 0.03, 14),)},
    'Mithril': {'width': 1.4, 'metal': True, 'twin': (0.55, 0.36), 'part': 0.06, 'collars': (0.11, 0.22)},
    'Adamantium': {'sides': 6, 'metal': True, 'facet': True,
                   'flanges': ((0.05, 0.024, 1.45), (0.15, 0.02, 1.3), (0.25, 0.016, 1.2))},
    'Ebony': {'sides': 6, 'metal': True, 'facet': True, 'twist': 0.35, 'shards': (0.06, 0.28, 7, 0.026)},
    'Orcish': {'width': 1.15, 'thick': 1.15, 'bands': ((0.03, 0.02),), 'band_sides': 7,
               'lashings': ((0.07, 0.04), (0.19, 0.034))},
    'Daedric': {'metal': True, 'spine': (0.04, 0.3, 0.006, 0.012), 'jagged': (0.02, 0.02, 1.5),
                'horns': ((0.09, 0.04, 0.03), (0.17, 0.042, 0.032)), 'vein': (0.03, 0.3)},
}


def _cap(top, rt, S):
    """Daggerfall's cap: a step out from the pole, its sides up, its rim rounded onto a flat top."""
    rc, L = rt * S['cap_r'], S['cap_len']
    lip = min(0.004, L * 0.2)
    zs = [top - 0.002, top, top + L - lip, top + L - lip * 0.35, top + L]
    rs = [rt, rc, rc, rc - lip * 0.35, rc - lip]
    return [(*_ring_tube(zs, rs, SIDES, cap=True), 'metal')]


def _ring_tube(zs, rs, n, cap=False, facet=False, turn=0.0):
    """A tube up the axis: rings at heights `zs`, radii `rs`, `n` sides (turned `turn` radians), a flat top if `cap`."""
    zs, rs = np.asarray(zs, float), np.asarray(rs, float)
    th = turn + np.linspace(0.0, 2 * np.pi, n, endpoint=False)
    v = np.concatenate([np.stack([r * np.cos(th), r * np.sin(th), np.full(n, z)], axis=1) for z, r in zip(zs, rs)])
    q = []
    for i in range(len(zs) - 1):
        for j in range(n):
            a, b = i * n + j, i * n + (j + 1) % n
            q += [(a, b, b + n), (a, b + n, a + n)]
    if cap:
        mid = len(v)
        v = np.vstack([v, [0.0, 0.0, zs[-1]]])
        top = (len(zs) - 1) * n
        q += [(top + j, top + (j + 1) % n, mid) for j in range(n)]
    q = bows.outward(v, q, np.array([0.0, 0.0, (zs[0] + zs[-1]) / 2]))
    return bows.facets(v, q) if facet else (v, q)


def _peen(top, rt):
    """Iron's head: a blunt eight-sided peen of the metal, shouldered out from the pole."""
    zs = [top - 0.004, top + 0.004, top + 0.042, top + 0.052]
    return [(*_ring_tube(zs, [rt * 1.12, rt * 1.4, rt * 1.4, rt * 1.05], 8, cap=True, facet=True, turn=np.pi / 8),
             'metal')]


def _orb(top, rt):
    """Silver's head: a flared collar and an orb on it, a bead ring round the collar's lip."""
    collar = _ring_tube([top - 0.003, top + 0.012, top + 0.02], [rt * 1.05, rt * 1.5, rt * 1.2], SIDES)
    r = rt * 1.75
    out = [(*collar, 'metal'), (*bows.ball(np.array([0.0, 0.0, top + 0.02 + r * 0.9]), r, n=16), 'metal')]
    for t in np.linspace(0.0, 2 * np.pi, 11)[:-1]:
        out.append((*bows.ball(np.array([rt * 1.5 * np.cos(t), rt * 1.5 * np.sin(t), top + 0.012]), 0.0022), 'metal'))
    return out


def _leaf(base, up, out, length, width, thick, curl):
    """A leaf of the metal from `base`: rising along `up`, leaning out along `out` then back in by `curl`, broad near
    its stem and pointed, a flat diamond section."""
    t = np.linspace(0.0, 1.0, 14)
    path = base + np.outer(length * t, up) + np.outer(length * (0.55 * t - curl * t * t), out)
    h = width * (t ** 0.5) * (1 - t) ** 1.2 / 0.39 + 0.001
    across = np.cross(up, out)
    return bows.facets(*bows.tube(path, np.tile(across, (len(t), 1)), np.tile(out, (len(t), 1)), h, thick, n=4))


def _tulip(top, rt):
    """Elven's head: a collar and three leaves of the metal cupping the pole's end, their points curling in."""
    out = [(*_ring_tube([top - 0.02, top - 0.005, top], [rt * 1.08, rt * 1.2, rt * 1.0], SIDES), 'metal'),
           (*bows.ball(np.array([0.0, 0.0, top + 0.004]), rt * 0.9, n=12), 'metal')]
    for t in (0.0, 2 * np.pi / 3, 4 * np.pi / 3):
        o = np.array([np.cos(t), np.sin(t), 0.0])
        out.append((*_leaf(np.array([0.0, 0.0, top - 0.012]) + o * rt, np.array([0.0, 0.0, 1.0]), o, 0.11,
                           0.024, 0.0016, 0.42), 'metal'))
    return out


def _cogcap(top, rt):
    """Dwemer's head: a squared block, a toothed wheel round it, and a domed boss on top."""
    block = _ring_tube([top - 0.006, top + 0.04], [rt * 1.45, rt * 1.45], 4, facet=True, turn=np.pi / 4)
    tooth = lambda k: np.where(k % 4 < 2, 1.0, 1.25)   # noqa: E731
    th = np.linspace(0.0, 2 * np.pi, 48, endpoint=False)
    rad = rt * 2.6 * tooth(np.arange(48))
    wheel_v = np.concatenate([np.stack([rad * np.cos(th), rad * np.sin(th), np.full(48, z)], axis=1)
                              for z in (top + 0.012, top + 0.02)])
    q = [(j, (j + 1) % 48, 48 + (j + 1) % 48) for j in range(48)] + [(j, 48 + (j + 1) % 48, 48 + j) for j in range(48)]
    mid0, mid1 = len(wheel_v), len(wheel_v) + 1
    wheel_v = np.vstack([wheel_v, [0, 0, top + 0.012], [0, 0, top + 0.02]])
    q += [(mid0, (j + 1) % 48, j) for j in range(48)] + [(mid1, 48 + j, 48 + (j + 1) % 48) for j in range(48)]
    wheel = bows.facets(wheel_v, bows.outward(wheel_v, q, np.array([0, 0, top + 0.016])))
    boss = bows.ball(np.array([0.0, 0.0, top + 0.04]), rt * 1.1, n=10)
    return [(*block, 'metal'), (*wheel, 'metal'), (*bows.facets(*boss), 'metal')]


def _fork(top, rt):
    """Mithril's head: the rods parting into two prongs that rise, bow out and close their points over an orb held
    between them."""
    out = []
    for side in (1.0, -1.0):
        t = np.linspace(0.0, 1.0, 16)
        path = np.stack([side * rt * (0.6 + 2.6 * np.sin(np.pi * t) ** 0.8 - 0.4 * t), 0 * t, top + 0.1 * t], axis=1)
        u, w = bows._frames(path)
        r = rt * 0.5 * (1.0 - 0.7 * t)
        out.append((*bows.tube(path, u, w, r, r, n=8), 'metal'))
    out.append((*bows.ball(np.array([0.0, 0.0, top + 0.05]), rt * 1.05, n=16), 'metal'))
    return out


def _point(top, rt):
    """Adamantium's head: a six-faced point standing from a bevelled collar."""
    zs = [top - 0.004, top + 0.006, top + 0.016, top + 0.085]
    return [(*_ring_tube(zs, [rt * 1.1, rt * 1.55, rt * 1.4, 0.0008], 6, facet=True), 'metal')]


def _crown(top, rt):
    """Ebony's head: a ring of glassy shards round the pole's end, leaning out, and a tall one at its heart."""
    rng = np.random.default_rng(11)
    out = [(*_ring_tube([top - 0.006, top + 0.006], [rt * 1.15, rt * 1.3], 6, cap=True, facet=True), 'metal')]
    up = np.array([0.0, 0.0, 1.0])
    for k in range(7):
        t = 2 * np.pi * (k + rng.uniform(-0.15, 0.15)) / 7
        o = np.array([np.cos(t), np.sin(t), 0.0])
        rise = up + o * rng.uniform(0.35, 0.7)
        rise /= np.linalg.norm(rise)
        along = np.cross(rise, np.cross(o, rise))
        along /= np.linalg.norm(along)
        h = rng.uniform(0.025, 0.05)
        out.append((*bows.pyramid(np.array([0.0, 0.0, top + 0.004]) + o * rt, along, np.cross(rise, along), rise,
                                  rng.uniform(0.004, 0.007), rng.uniform(0.003, 0.005), h, h * 0.2), 'metal'))
    out.append((*bows.pyramid(np.array([0.0, 0.0, top + 0.006]), np.array([1.0, 0.0, 0.0]),
                              np.array([0.0, 1.0, 0.0]), up, rt * 0.8, rt * 0.6, 0.075, 0.004), 'metal'))
    return out


def _tusks(top, rt):
    """Orcish's head: an iron band, and two great tusks rising from it, curving out and up."""
    out = [(*_ring_tube([top - 0.018, top + 0.004], [rt * 1.25, rt * 1.25], 7, cap=True, facet=True), 'metal')]
    for side in (1.0, -1.0):
        t = np.linspace(0.0, 1.0, 12)
        path = np.stack([side * (rt * 1.1 + 0.05 * np.sin(np.pi * 0.5 * t) - 0.015 * t ** 3), 0 * t,
                         top - 0.012 + 0.095 * t], axis=1)
        u, w = bows._frames(path)
        r = rt * 1.05 * (1.0 - t) ** 0.85 + 0.0005
        out.append((*bows.tube(path, u, w, r, r, n=8), 'metal'))
    return out


def _horned(top, rt):
    """Daedric's head: a spike from a jagged collar, and two horns sweeping out and up beside it."""
    spike = _ring_tube([top - 0.004, top + 0.01, top + 0.075], [rt * 1.3, rt * 1.1, 0.0008], 6, facet=True)
    out = [(*spike, 'metal')]
    for side in (1.0, -1.0):
        t = np.linspace(0.0, 1.0, 14)
        path = np.stack([side * (rt * 0.9 + 0.045 * np.sin(np.pi * 0.5 * t)), 0 * t,
                         top - 0.01 + 0.06 * t - 0.012 * t * t], axis=1)
        path[:, 0] -= side * 0.012 * t ** 3   # the points hooking back in
        u, w = bows._frames(path)
        r = rt * 0.9 * (1.0 - t) ** 0.85 + 0.0005
        out.append((*bows.tube(path, u, w, r, r, n=8), 'metal'))
    return out


def knob(top, rt):
    """The head of Daggerfall's mage's staff (TEXTURE.486): a dark collar, a pale ball of the metal on it and a dark
    spike on the ball. The collar and spike are 'cord', the ball 'metal'."""
    collar = _ring_tube([top - 0.012, top + 0.002, top + 0.01], [rt * 1.1, rt * 1.7, rt * 1.35], SIDES)
    r = rt * 3.4
    mid = top + 0.006 + r * 0.95
    spike = _ring_tube([mid + r * 0.7, mid + r * 1.05, mid + r + 0.028], [rt * 1.2, rt * 0.9, 0.0008], 8, facet=True)
    return [(*collar, 'cord'), (*bows.ball(np.array([0.0, 0.0, mid]), r, n=18), 'metal'), (*spike, 'cord')]


def shoe(r0, length):
    """A ferrule on the pole's foot: a short capped ring of the metal, a little proud of the wood."""
    return [(*_ring_tube([-0.002, length], [r0 * 1.18, r0 * 1.18], 10, cap=True), 'metal')]


HEADS = {'Iron': _peen, 'Silver': _orb, 'Elven': _tulip, 'Dwarven': _cogcap, 'Mithril': _fork, 'Adamantium': _point,
         'Ebony': _crown, 'Orcish': _tusks, 'Daedric': _horned}


def staff(S, metal, head=None):
    """`metal`'s staff in the pole's own space: its root at the origin, up +Z to its head, sized by shape `S`
    (fpmodel.py STAFF: its length, root radius, taper and cap). `head` makes the head in place of the metal's.
    [(vertices, triangles, stuff)]."""
    L, r0 = S['staff_len'], S['staff_r']
    lk = dict(LOOK[metal or 'Steel'])
    lk.setdefault('sides', SIDES)
    s = np.linspace(0.0, L, 65)                  # from the head down: the work's places are below the head
    r = r0 * (S['taper'] + (1.0 - S['taper']) * s / L)
    c = np.stack([np.zeros_like(s), np.zeros_like(s), L - s], axis=1)
    back = np.tile([0.0, 1.0, 0.0], (len(s), 1))
    pieces = bows.limb(lk, c, back, r, r, (1.0, 0.0, 0.0), seen='side', span=bows.SEEN)
    rt = r0 * S['taper'] * lk.get('width', 1.0)
    head = head or HEADS.get(metal)
    pieces += head(L, rt) if head else _cap(L, rt, S)
    return pieces
