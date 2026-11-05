"""The bow of every metal, made from numbers: one bow for the first-person forge (fpbow.py), the sprite forge's bodies
(gear.py `build_metal_bow`) and the layered bodies' held bow pictures (bowpics.py) alike.

A limb lies along its own line from the riser to its tip: at each point its centre, its back (the way it faces, toward
the target), its half-width across and half-thickness back to belly. The steel bow is the first-person forge's fitted
bow, Daggerfall's. Each other metal is a bow of its own make where the first-person eye sees a limb, its first SEEN
metres past the riser (its tips never reach that screen), and the whole limb long in a held bow's picture: its section
and its stuff, wood or the metal, and its work - an iron splint and bands, a silver lattice, elven leaves, a Dwemer
mechanism, twin mithril staves, adamantium's facets and flanges, ebony's shards, orcish tusks and lashings, daedric
horns. Daggerfall tells its bows apart by colour alone; in first person the metal still takes its dye.

Platings lie on the face the eye meets; blades, shards, tusks and horns stand off the limb's outline. Forged and cut
work is flat-faced, so its edges catch the light; wood, wire and horn are smooth."""
import numpy as np

METALS = ('Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric')
SEEN = 0.3   # metres of each limb past the riser the first-person eye sees

# each metal's make, nothing at its default; every place is metres past the riser along SEEN (stretched along a longer
# span). A band is (where, how long); a strip runs (from, to); a leaf, horn or tusk is (where or from-to, how tall, how
# far it sweeps toward the tip, - toward the grip); a cog is (where, its radius, its teeth)
LOOK = {
    'Steel': {},
    # the war bow of the line: a thick stave, its belly splinted in iron by the riser, flat hammered bands riveted on
    'Iron': {'width': 1.2, 'thick': 1.15, 'splint': (0.0, 0.09),
             'bands': ((0.012, 0.016), (0.074, 0.016), (0.2, 0.014)), 'band_sides': 8, 'rivets': True},
    # chased in silver: two wires wound against each other in a lattice, beaded rings at its ends
    'Silver': {'width': 0.85, 'thick': 0.9, 'lattice': (0.034, 0.0013), 'beads': (0.035, 0.24)},
    # Altmer: slender, its belly faced in the metal, three leaves swept along its edge
    'Elven': {'width': 0.8, 'thick': 0.85, 'lamina': 0.62,
              'leaves': ((0.014, 0.092, 0.027), (0.108, 0.178, 0.022), (0.194, 0.256, 0.017)), 'sweep': 1.0},
    # Dwemer: a square limb of the metal, railed along both edges, plated and riveted, two cogs meshed by the riser
    'Dwarven': {'width': 1.3, 'thick': 1.1, 'sides': 4, 'metal': True, 'facet': True, 'rails': 0.0026, 'plates': 4,
                'cogs': ((0.044, 0.036, 16), (0.098, 0.023, 10))},
    # two round staves of the metal, one at the riser, parting and bound by fine collars
    'Mithril': {'width': 1.4, 'metal': True, 'twin': (0.55, 0.36), 'part': 0.035, 'collars': (0.08, 0.16, 0.24)},
    # a broad slab of the metal, six-faced, a ridge down its belly, bevelled flanges stepping down from the riser
    'Adamantium': {'width': 1.7, 'thick': 0.8, 'sides': 6, 'metal': True, 'facet': True, 'ridge': 0.0042,
                   'flanges': ((0.0, 0.03, 1.5), (0.11, 0.022, 1.36), (0.21, 0.018, 1.26))},
    # volcanic glass: a faceted limb twisting as it goes, a crest of glassy shards along its edge, no two alike
    'Ebony': {'width': 0.8, 'thick': 1.3, 'sides': 6, 'metal': True, 'facet': True, 'twist': 0.35,
              'shards': (0.012, 0.3, 12, 0.042)},
    # Orsimer: a heavy stave in rawhide lashings and iron bands, great tusks curving toward the tip
    'Orcish': {'width': 1.45, 'thick': 1.3, 'bands': ((0.022, 0.02), (0.165, 0.02)), 'band_sides': 7,
               'lashings': ((0.05, 0.04), (0.195, 0.034)), 'tusks': ((0.1, 0.064, 0.05), (0.245, 0.056, 0.044))},
    # Daedric: the metal, a serrated spine, a jagged flange at the riser, horns curving back toward the grip, a vein
    # glowing down its belly
    'Daedric': {'width': 1.1, 'metal': True, 'spine': (0.03, 0.3, 0.008, 0.013), 'jagged': (0.0, 0.022, 1.5),
                'horns': ((0.045, 0.046, -0.036), (0.125, 0.054, -0.042), (0.205, 0.056, -0.044),
                          (0.285, 0.05, -0.04)), 'vein': (0.0, 0.3)},
}


# a wood bow's own stave, seen whole in third person, where its metal's work is smaller than a pixel and its wood must
# say its metal (sRGB): iron's black bog oak, silver's silvered ash, elven gold, orcish smoked; steel's is the yew
WOODS = {'Iron': (58, 38, 26), 'Silver': (150, 140, 128), 'Elven': (176, 136, 64), 'Orcish': (82, 58, 36)}


def look(metal):
    return LOOK[metal or 'Steel']


# -- shapes

def outward(v, q, inside):
    """Triangles `q` turned so each faces away from its own point `inside` (one for all, or one a triangle)."""
    q = np.asarray(q)
    n = np.cross(v[q[:, 1]] - v[q[:, 0]], v[q[:, 2]] - v[q[:, 0]])
    away = np.einsum('ij,ij->i', n, v[q].mean(axis=1) - inside) >= 0
    return np.where(away[:, None], q, q[:, ::-1])


def facets(v, q):
    """A mesh's every triangle its own corners, so smooth shading draws it flat: forged and cut work."""
    return v[q].reshape(-1, 3), np.arange(len(q) * 3).reshape(-1, 3)


def tube(cs, us, ws, ra, rb, n=8, radius=None):
    """A closed tube of rings: ring i about `cs[i]`, `ra[i]` along `us[i]` and `rb[i]` along `ws[i]` (times
    `radius(k)` at its k-th point round, a cog's teeth), capped at both ends, every face turned away from its ring's
    centre."""
    cs, us, ws = (np.asarray(a, float) for a in (cs, us, ws))
    ra, rb = np.broadcast_to(ra, len(cs)), np.broadcast_to(rb, len(cs))
    th = np.linspace(0.0, 2 * np.pi, n, endpoint=False)
    k = radius(np.arange(n)) if radius else np.ones(n)
    v = np.concatenate([c + np.outer(a * k * np.cos(th), u) + np.outer(b * k * np.sin(th), w)
                        for c, u, w, a, b in zip(cs, us, ws, ra, rb)] + [cs[[0, -1]]])
    q, inside = [], []
    for i in range(len(cs) - 1):
        for j in range(n):
            p0, p1 = i * n + j, i * n + (j + 1) % n
            q += [(p0, p1, p1 + n), (p0, p1 + n, p0 + n)]
            inside += [(cs[i] + cs[i + 1]) / 2] * 2
    first, last = len(cs) * n, len(cs) * n + 1
    for j in range(n):
        q += [(first, j, (j + 1) % n), (last, (len(cs) - 1) * n + j, (len(cs) - 1) * n + (j + 1) % n)]
        inside += [cs[0] + (cs[1] - cs[0]) * 0.01, cs[-1] + (cs[-2] - cs[-1]) * 0.01]
    return v, outward(v, q, np.array(inside))


def _frames(path):
    """A path's own across and back at each point, turning with it."""
    d = np.gradient(path, axis=0)
    d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-12
    ref = np.where(np.abs(d[:, [2]]) < 0.9, [[0.0, 0.0, 1.0]], [[1.0, 0.0, 0.0]])
    u = np.cross(d, ref)
    u /= np.linalg.norm(u, axis=1, keepdims=True) + 1e-12
    return u, np.cross(d, u)


def wire(path, r, n=5):
    """A round wire along `path`."""
    u, w = _frames(path)
    return tube(path, u, w, r, r, n=n)


def ball(at, r, n=6):
    """A small ball: a bead, a rivet's head."""
    lat = np.linspace(-np.pi / 2, np.pi / 2, n // 2 + 2)[1:-1]
    cs = [at + np.array([0.0, 0.0, r * np.sin(t)]) for t in lat]
    rr = [r * np.cos(t) for t in lat]
    return tube(cs, [[1.0, 0.0, 0.0]] * len(cs), [[0.0, 1.0, 0.0]] * len(cs), rr, rr, n=n)


def pyramid(foot, along, across, up, half, wide, tall, lean):
    """A four-sided pyramid: its foot `half` along and `wide` across, its point `tall` up and leaning `lean` along."""
    v = np.array([foot - along * half - across * wide, foot + along * half - across * wide,
                  foot + along * half + across * wide, foot - along * half + across * wide,
                  foot + up * tall + along * lean])
    q = outward(v, [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4], [0, 2, 1], [0, 3, 2]], foot + up * tall * 0.25)
    return facets(v, q)


# -- a limb

class _Limb:
    """A limb's line and its faces at each place past the riser: the face the eye meets (`seen`: 'belly', the
    first-person eye's, behind the string; 'side', a held bow's picture, the bow's plane), the way across that face, and
    the limb's outline beside it, where what stands off it shows."""

    def __init__(self, c, w, a, b, x, seen):
        self.c, self.w, self.a, self.b, self.x = c, w, a, b, x
        self.s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))])
        self.belly = seen == 'belly'

    def at(self, z):
        """At `z` metres: (centre, way along, face, its half-size, across, its half-size, outline's way)."""
        s = self.s
        i = np.interp(z, s, np.arange(len(s)))
        j = min(int(i), len(s) - 2)
        f = i - j
        d = self.c[j + 1] - self.c[j]
        lerp = lambda arr: arr[j] * (1 - f) + arr[j + 1] * f   # noqa: E731
        p, w, a, b = lerp(self.c), lerp(self.w), lerp(self.a), lerp(self.b)
        d = d / np.linalg.norm(d)
        if self.belly:
            return p, d, -w, b, self.x, a, -self.x
        return p, d, -self.x, a, w, b, w

    def ring(self, z0, long, grow, n=12, bevel=0.0, radius=None):
        """A band round the limb from `z0`, `long` along, `grow` times its girth; bevelled, its ends narrower."""
        zs = [z0, z0 + long * bevel, z0 + long * (1 - bevel), z0 + long] if bevel else [z0, z0 + long / 2, z0 + long]
        g = [grow * (0.9 if bevel and k in (0, 3) else 1.0) for k in range(len(zs))]
        rows = [self.at(z) for z in zs]
        a = [r[5] if self.belly else r[3] for r in rows]
        b = [r[3] if self.belly else r[5] for r in rows]
        w = [-r[2] if self.belly else r[4] for r in rows]
        return tube([r[0] for r in rows], [self.x] * len(rows), w, [aa * gg + 0.0015 for aa, gg in zip(a, g)],
                    [bb * gg + 0.0015 for bb, gg in zip(b, g)], n=n, radius=radius)

    def facing(self, z0, z1, off, lift, share, thin, n=8, k=16):
        """A strip lying on the face the eye meets, `off` of its half-span across, `share` of it wide."""
        rows = [self.at(z) for z in np.linspace(z0, z1, k)]
        return tube([r[0] + r[4] * off * r[5] + r[2] * (r[3] + lift + thin) for r in rows], [r[4] for r in rows],
                    [r[2] for r in rows], [r[5] * share for r in rows], thin, n=n)

    def round(self, zs, turns, lift, phase=0.0):
        """A path wound round the limb, `turns` round over `zs`, `lift` off its surface."""
        out = []
        for z, t in zip(zs, phase + 2 * np.pi * turns * (zs - zs[0]) / max(zs[-1] - zs[0], 1e-9)):
            p, d, f, hf, g, hg, e = self.at(z)
            out.append(p + g * np.cos(t) * (hg + lift) + f * np.sin(t) * (hf + lift))
        return np.array(out)

    def blade(self, zs, h, thick, sweep=0.0):
        """A thin blade off the outline, `h` tall at each of `zs`, its edge swept `sweep` of its height toward the tip:
        a diamond section from inside the limb to its edge, its midrib a crease toward the eye."""
        rows = [self.at(z) for z in zs]
        root = [r[0] + r[6] * r[5] * 0.4 for r in rows]
        top = [r[0] + r[6] * (r[5] + hh) + r[1] * sweep * hh for r, hh in zip(rows, h)]
        cs = [(p + q) / 2 for p, q in zip(root, top)]
        us = [(q - p) / max(np.linalg.norm(q - p), 1e-9) for p, q in zip(root, top)]
        ra = [np.linalg.norm(q - p) / 2 for p, q in zip(root, top)]
        return facets(*tube(cs, us, [r[2] for r in rows], ra, thick, n=4))

    def horn(self, z, tall, hook, girth, bend=1.6):
        """A horn or a tusk off the outline: thick at its root, curving `hook` along as it rises to its point."""
        p, d, f, hf, g, hg, e = self.at(z)
        t = np.linspace(0.0, 1.0, 12)
        path = p + np.outer(hg * 0.55 + tall * t, e) + np.outer(hook * t ** bend, d)
        u, w = _frames(path)
        r = girth * (1.0 - t) ** 0.85 + 0.0005
        return tube(path, u, w, r, r, n=8)

    def cog(self, z, rad, teeth):
        """A toothed wheel lying on the face the eye meets, its hub and axle standing from it."""
        p, d, f, hf, g, hg, e = self.at(z)
        base = p + f * hf
        tooth = lambda k: np.where(k % 4 < 2, 1.0, 1.22)   # noqa: E731
        wheel = facets(*tube([base + f * 0.0005, base + f * 0.0055], [d, d], [g, g], rad, rad, n=teeth * 4,
                             radius=tooth))
        hub = facets(*tube([base + f * 0.005, base + f * 0.009], [d, d], [g, g], rad * 0.42, rad * 0.42, n=8))
        axle = ball(base + f * 0.009, rad * 0.16)
        return [wheel, hub, axle]


def limb(lk, c, w, a, b, x, seen='belly', span=SEEN):
    """A limb in look `lk`: along its line `c` (its back `w`, its half-width `a` and half-thickness `b` at each point,
    `x` its across), the limb and its work, which runs `span` metres past the riser (SEEN's places stretched along it):
    [(vertices, triangles, stuff)], the stuff 'wood', 'metal', 'cord' or 'vein'. `seen` is the face the eye meets
    (_Limb)."""
    c, w, x = np.asarray(c, float), np.asarray(w, float), np.asarray(x, float)
    a, b = a * lk.get('width', 1.0), b * lk.get('thick', 1.0)
    L = _Limb(c, w, a, b, x, seen)
    k = span / SEEN
    stuff = 'metal' if lk.get('metal') else 'wood'
    flat = (lambda m: facets(*m)) if lk.get('facet') else (lambda m: m)   # noqa: E731
    out = []
    if 'twin' in lk:   # two staves across the face the eye meets, one at the riser, parting by `part`
        off, share = lk['twin']
        rows = [L.at(z) for z in L.s]
        part = np.clip(L.s / (lk['part'] * k), 0.0, 1.0)
        for side in (-1.0, 1.0):
            out.append((*tube([r[0] + r[4] * side * off * pp * r[5] for r, pp in zip(rows, part)], [r[4] for r in rows],
                              [r[2] for r in rows], [r[5] * (share + (1 - share) * (1 - pp) * 0.5) for r, pp in
                                                     zip(rows, part)], [r[3] for r in rows], n=8), stuff))
        for z in lk.get('collars', ()):
            p, d, f, hf, g, hg, e = L.at(z * k)
            out.append((*tube([p - d * 0.003, p + d * 0.003], [g, g], [f, f], hg * (off + share) + 0.002, hf + 0.0015,
                              n=14), 'metal'))
    else:   # its section turned `twist` times round along SEEN, the same along every span
        th = (2 * np.pi * lk.get('twist', 0.0) * L.s / SEEN)[:, None]
        us, ws = np.cos(th) * x + np.sin(th) * w, np.cos(th) * w - np.sin(th) * x
        out.append((*flat(tube(c, us, ws, a, b, n=lk.get('sides', 10))), stuff))
    if 'splint' in lk:   # an iron plate down the belly, riveted along
        z0, z1 = lk['splint']
        out.append((*facets(*L.facing(z0 * k, z1 * k, 0.0, 0.0, 0.8, 0.0018, n=4, k=6)), 'metal'))
    for z0, long in lk.get('bands', ()):
        out.append((*facets(*L.ring(z0 * k, long, 1.15, n=lk.get('band_sides', 8))), 'metal'))
        if lk.get('rivets'):
            p, d, f, hf, g, hg, e = L.at(z0 * k + long / 2)
            for side in (-0.55, 0.55):
                out.append((*ball(p + g * side * hg + f * (hf * 1.15 + 0.0015), 0.0026), 'metal'))
    if 'lattice' in lk:   # two wires wound against each other
        pitch, r = lk['lattice']
        zs = np.linspace(0.006, span, int(500 * k))
        turns = (span - 0.006) / pitch
        for way in (1.0, -1.0):
            out.append((*wire(L.round(zs, way * turns, r * 0.6), r), 'metal'))
    for z in lk.get('beads', ()):   # a ring of beads between two fine bands
        z = z * k
        out.append((*L.ring(z - 0.006, 0.002, 1.08, n=12), 'metal'))
        out.append((*L.ring(z + 0.004, 0.002, 1.08, n=12), 'metal'))
        for t in np.linspace(0.0, 2 * np.pi, 13)[:-1]:
            p, d, f, hf, g, hg, e = L.at(z)
            out.append((*ball(p + g * np.cos(t) * (hg + 0.0012) + f * np.sin(t) * (hf + 0.0012), 0.0024), 'metal'))
    if lk.get('lamina'):
        out.append((*L.facing(0.0, span, 0.0, 0.0, lk['lamina'], 0.0009), 'metal'))
    for z0, z1, tall in lk.get('leaves', ()):   # each a willow's leaf: broad near its stem, tapering to a point
        zs = np.linspace(z0 * k, z1 * k, 32)
        u = (zs - zs[0]) / (zs[-1] - zs[0])
        h = u ** 0.55 * (1 - u) ** 1.35
        out.append((*L.blade(zs, tall * h / h.max() + 0.0012, 0.0013, lk['sweep']), 'metal'))
    if lk.get('rails'):   # square bars down both edges
        for side in (-1.0, 1.0):
            rows = [L.at(z) for z in np.linspace(0.004, span, 12)]
            cs = [r[0] + r[4] * side * (r[5] + lk['rails'] * 0.6) + r[2] * r[3] * 0.4 for r in rows]
            out.append((*facets(*tube(cs, [r[4] for r in rows], [r[2] for r in rows], lk['rails'], lk['rails'],
                                      n=4)), 'metal'))
    n = lk.get('plates', 0)
    for i in range(n):   # plates with a gap between, riveted at both ends, past the cogs
        z0 = 0.11 * k + i * (span - 0.11 * k) / n
        z1 = z0 + 0.84 * (span - 0.11 * k) / n
        out.append((*facets(*L.facing(z0, z1, 0.0, 0.0, 0.86, 0.0016, n=4, k=4)), 'metal'))
        for z in (z0 + 0.006, z1 - 0.006):
            p, d, f, hf, g, hg, e = L.at(z)
            for side in (-0.55, 0.55):
                out.append((*ball(p + g * side * hg + f * (hf + 0.0032), 0.0019), 'metal'))
    for z, rad, teeth in lk.get('cogs', ()):
        out += [(*m, 'metal') for m in L.cog(z * k, rad, teeth)]
    if lk.get('ridge'):   # a ridge standing down the belly
        out.append((*facets(*L.facing(0.0, span, 0.0, 0.0, 0.16, lk['ridge'], n=4, k=8)), 'metal'))
    for z0, long, grow in lk.get('flanges', ()):
        out.append((*facets(*L.ring(z0 * k, long, grow, n=6, bevel=0.3)), 'metal'))
    if 'shards' in lk:   # glassy shards of every size, leaning toward the tip, none alike
        z0, z1, count, tall = lk['shards']
        rng = np.random.default_rng(7)
        many = int(round(count * k))
        for i in range(many):
            p, d, f, hf, g, hg, e = L.at((z0 + (z1 - z0) * (i + 0.5 + rng.uniform(-0.3, 0.3)) / many) * k)
            h = tall * rng.uniform(0.3, 1.0) ** 1.5
            up = e + f * rng.uniform(-0.35, 0.35)   # fanned a little toward the eye and away
            up /= np.linalg.norm(up)
            out.append((*pyramid(p + e * min(hg, hf) * 0.6, d, np.cross(up, d), up, rng.uniform(0.004, 0.011),
                                 hf * rng.uniform(0.35, 0.6), h, h * rng.uniform(0.1, 0.7)), 'metal'))
    if 'spine' in lk:   # a saw's fine teeth down the outline
        z0, z1, tall, step = lk['spine']
        zs = np.linspace(z0 * k, z1 * k, int((z1 - z0) * k / step) * 8 + 1)
        out.append((*L.blade(zs, 0.002 + tall * ((zs - zs[0]) / step % 1.0), 0.0018), 'metal'))
    if 'jagged' in lk:   # a flange of points round the limb
        z0, long, grow = lk['jagged']
        out.append((*facets(*L.ring(z0 * k, long, grow, n=12, radius=lambda j: np.where(j % 2, 1.0, 1.3))), 'metal'))
    for z0, long in lk.get('lashings', ()):   # rawhide cord wound tight
        zs = np.linspace(z0 * k, z0 * k + long, 160)
        out.append((*wire(L.round(zs, long / 0.0042, 0.0014), 0.0019, n=5), 'cord'))
    for z, tall, hook in lk.get('tusks', ()):
        out.append((*L.horn(z * k, tall, hook, L.at(z * k)[3] * 0.95, bend=1.9), 'metal'))
    for z, tall, hook in lk.get('horns', ()):
        out.append((*L.horn(z * k, tall, hook, L.at(z * k)[3] * 1.3, bend=2.0), 'metal'))
    if lk.get('vein'):
        z0, z1 = lk['vein']
        out.append((*L.facing(z0 * k + 0.004, z1 * k, 0.0, 0.0, 0.16, 0.0007, n=6), 'vein'))
    return out
