"""The flail (WEAPON06.CIF), made from numbers as Daggerfall's was modelled: a wooden handle, an iron ferrule capping it
with a rolled lip on the wood and an eye on its top, a chain of thick links hung from the eye, and a ball at the chain's
end, studded with conical spikes and pocked with deep oval sockets.

The flail lies in its own frame, in metres: its root at the origin where the hand holds the handle, the handle up +Z to
the ferrule's top, which is the far end a pose aims (fpstage.pose_matrix). The chain is not rigid, so the pose's joints
place it: it hangs `swing` degrees off the handle's line toward +X (the pose's roll turns that plane about the handle),
bends `curl` degrees more along its length in that plane, and `sway` degrees out of it toward +Y. Its first link stands
on the ferrule's top, turned no further than the rim lets it, and the chain turns over the rim past it. The links lie
along that curve, each rigid and hooked through the last, alternately face-on and edge-on to the plane. The ball
hangs from the last link, its axis along the chain's end.

The handle is wood; the ferrule, the eye, the chain and the ball are the metal the dye recolours."""
import math

import numpy as np

import fpstage

FLAIL = {
    'haft_len': 0.42,    # metres from the hand to the ferrule's foot
    'haft_r': 0.021,     # the handle's radius at the hand
    'haft_end': 0.95,    # its radius at the ferrule, over the hand's
    'fer_len': 0.045,     # the ferrule's height
    'fer_r': 0.025,      # its radius
    'eye_len': 0.009,    # the eye standing on the ferrule's top, the chain hung from it
    'eye_r': 0.3,        # its radius, over the ferrule's
    'links': 6.0,        # the chain's links
    'link_len': 0.046,    # a link's outer length
    'link_w': 0.028,     # its outer width
    'link_bar': 0.25,    # its bar's width over its own: Daggerfall's open links, a hole half their width
    'link_pitch': 0.46,  # how far one link's middle stands from the next's, over a link's length
    'link_sq': 4.5,      # how square its loop: 2 an oval, more an oblong with rounded corners
    'ball_r': 0.055,      # the ball's radius
    'spikes': 32.0,      # the ball's spikes, some cleared by its sockets and its chain
    'spike_len': 0.02,  # a spike's length past the ball
    'spike_r': 0.0085,    # its radius at its foot
    'sockets': 6.0,      # the deep oval sockets pocking the ball
    'sock_w': 0.27,      # a socket's half-length, radians round the ball
    'sock_h': 0.15,      # its half-width
    'sock_d': 0.9,       # its depth, over its half-width's arc
}

# the features past the fitted flail's, each nothing (or one, a scale) at its default: a metal's look sets them (LOOK)
EXTRA = {
    'ball_tall': 1.0,    # the head's length along the chain over its width: past one an egg
    'ball_facets': 0.0,  # the head cut in flat facets, this many round it: 0 round
    'ball_jag': 0.0,     # how far each facet's corner strays in and out, over the radius: a shard of glass
    'belt': 0.0,         # a raised belt round the head's middle, its half-height over the radius
    'spike_sides': 8.0,  # a spike's sides: 8 a cone, 4 a pyramid, 3 a shard
    'spike_sweep': 0.0,  # degrees a spike bends along its length, all one way round the head: a thorn's sweep
    'spike_vary': 0.0,   # how far a spike's length strays, over its own: crude work
    'spike_lean': 0.0,   # degrees a spike leans off square to the head, each its own way
    'horns': 0.0,        # great horns standing round the head's middle, how many
    'horn_len': 1.2,     # a horn's length over the radius
    'horn_sweep': 50.0,  # degrees a horn curls toward the head's far end over its length
    'glow': 0.0,         # the sockets' hollows glow from within (a material of their own)
    'fer_rings': 0.0,    # raised rings round the ferrule's body, how many
    'fer_spikes': 0.0,   # spikes standing out round the ferrule's shoulder, how many
    'haft_bands': 0.0,   # metal bands round the handle under the ferrule, how many
}

RING = 24                 # points round the handle and the ferrule
LINK_PATH, LINK_SEC = 32, 12   # a link's loop and its bar's section
BAR_SQ = 3.0              # how square a link's bar: 2 round
BALL_U, BALL_V = 64, 32   # the ball's points round and pole to pole
SPIKE_SIDES = 8
CHAIN_STEPS = 240         # the chain's curve integrated in this many steps


def length(S):
    """The hand to the ferrule's top: the length a pose aims along."""
    return S['haft_len'] + S['fer_len']


# each metal's flail, in its makers' language as its sword and its axe are: `mul` times the fitted flail's values, `set`
# its own. Steel's is the fitted flail
LOOK = {
    'Steel': {},
    # common smith's work: a heavy plain ball, stubby four-sided studs, thick links, iron bands on the handle
    'Iron': {'mul': {'ball_r': 1.08, 'spike_len': 0.85, 'spike_r': 1.5, 'link_w': 1.08},
             'set': {'sockets': 0.0, 'spikes': 22.0, 'spike_sides': 4.0, 'link_bar': 0.34, 'haft_bands': 2.0}},
    # slim and ornate: a smaller ball bristling with slender spikes, a beaded belt, a ringed ferrule, fine links
    'Silver': {'mul': {'ball_r': 0.9, 'spike_len': 1.35, 'spike_r': 0.7, 'fer_len': 1.3},
               'set': {'sockets': 0.0, 'spikes': 44.0, 'belt': 0.1, 'fer_rings': 3.0, 'link_bar': 0.2}},
    # Altmer: an egg of a head, long thorns swept round it in a spiral, oval links, a long tapered ferrule
    'Elven': {'mul': {'ball_r': 0.88, 'spike_len': 1.5, 'spike_r': 0.8, 'fer_len': 1.6, 'link_len': 1.1},
              'set': {'ball_tall': 1.35, 'sockets': 0.0, 'spikes': 28.0, 'spike_sweep': 40.0, 'link_sq': 2.2,
                      'link_bar': 0.2, 'fer_rings': 1.0}},
    # Dwemer: an octagonal head cut in facets and belted, square studs, squared links, a banded ferrule and handle
    'Dwarven': {'mul': {'spike_len': 0.75, 'spike_r': 1.4, 'fer_len': 1.4},
                'set': {'ball_facets': 8.0, 'ball_tall': 0.85, 'belt': 0.2, 'spike_sides': 4.0, 'spikes': 20.0,
                        'link_sq': 9.0, 'link_bar': 0.3, 'fer_rings': 2.0, 'haft_bands': 2.0}},
    # light and fine: a small head bristling with needles on a long fine chain, a slender handle
    'Mithril': {'mul': {'ball_r': 0.8, 'spike_len': 1.7, 'spike_r': 0.5, 'link_w': 0.85, 'link_len': 1.12,
                        'haft_r': 0.88, 'fer_r': 0.9},
                'set': {'ball_tall': 1.1, 'sockets': 0.0, 'spikes': 48.0, 'link_bar': 0.18}},
    # dense and heavy: a great ball of blunt studs, a thick belt, heavy links, a banded handle
    'Adamantium': {'mul': {'ball_r': 1.12, 'spike_len': 0.95, 'spike_r': 2.3, 'link_w': 1.15, 'fer_r': 1.1},
                   'set': {'spikes': 26.0, 'belt': 0.24, 'link_bar': 0.36, 'fer_rings': 2.0, 'haft_bands': 3.0}},
    # Dunmer volcanic glass: a jagged head cut in facets, three-sided shards of uneven length, angular links
    'Ebony': {'mul': {'spike_len': 1.45, 'spike_r': 1.2},
              'set': {'ball_facets': 7.0, 'ball_jag': 0.12, 'spike_sides': 3.0, 'spike_vary': 0.6, 'spikes': 26.0,
                      'link_sq': 9.0, 'link_bar': 0.28}},
    # Orsimer: brutal - a great crude ball of leaning spikes of uneven length, a spiked ferrule, a banded handle
    'Orcish': {'mul': {'ball_r': 1.1, 'spike_len': 1.3, 'spike_r': 1.25},
               'set': {'sockets': 4.0, 'spike_sides': 5.0, 'spike_vary': 0.5, 'spike_lean': 18.0, 'fer_spikes': 6.0,
                       'link_bar': 0.32, 'haft_bands': 2.0}},
    # Daedric: four great horns curling up the head, its spikes curved, its sockets glowing from within, a horned
    # ferrule
    'Daedric': {'mul': {'spike_len': 1.2},
                'set': {'horns': 4.0, 'horn_len': 1.3, 'spike_sweep': 25.0, 'glow': 1.0, 'fer_spikes': 5.0,
                        'haft_bands': 2.0}},
}
METALS = tuple(LOOK)


def shape(S, metal='Steel'):
    """`metal`'s flail over the fitted shape `S`: the features at nothing, then its values multiplied and its own set."""
    look = LOOK[metal]
    out = {**EXTRA, **S}
    for k, v in look.get('mul', {}).items():
        out[k] = out[k] * v
    out.update(look.get('set', {}))
    return out


def materials(metal='Steel'):
    """The flail's materials, in the order its triangles name them: the metal, the handle's wood, and a glow where its
    sockets glow."""
    return ('flailiron', 'flailwood', 'glow') if LOOK[metal].get('set', {}).get('glow') else ('flailiron', 'flailwood')


def bar(S):
    """A link's bar's radius: round, as thick as it is wide."""
    return S['link_bar'] * S['link_w'] / 2


def pitch(S):
    """How far one link's centre stands from the next's, the next hooked through its end."""
    return S['link_pitch'] * S['link_len']


def _lathe(z, r, caps=(False, False), n=RING):
    """A turned piece up +Z: rings at heights `z`, radius `r`. Answers (vertices, triangles), wound outward."""
    th = np.linspace(0.0, 2.0 * np.pi, n, endpoint=False)
    v = np.stack([np.outer(r, np.cos(th)), np.outer(r, np.sin(th)), np.repeat(np.asarray(z)[:, None], n, 1)], -1)
    v = v.reshape(-1, 3)
    t = []
    for i in range(len(z) - 1):
        for j in range(n):
            p, q = i * n + j, i * n + (j + 1) % n
            t += [(p, q, q + n), (p, q + n, p + n)]
    v = list(v)
    for end, (on, i) in enumerate(zip(caps, (0, len(z) - 1))):
        if on:
            mid = len(v)
            v.append([0.0, 0.0, z[i]])
            for j in range(n):
                p, q = i * n + j, i * n + (j + 1) % n
                t.append((mid, q, p) if end == 0 else (mid, p, q))
    return np.array(v, dtype=np.float64), np.array(t, dtype=np.int64)


def _handle(S):
    """The wooden handle, from the hand to inside the ferrule, narrowing a little toward it."""
    z = np.linspace(0.0, S['haft_len'] + 0.5 * S['fer_len'], 28)
    return _lathe(z, _haft_r(S, z), caps=(True, False))


def _haft_r(S, z):
    return S['haft_r'] * (1.0 + (S['haft_end'] - 1.0) * np.clip(z / S['haft_len'], 0.0, 1.0))


def _ferrule(S):
    """The ferrule: a rolled lip on the wood, a straight body, a rounded shoulder to its top, and the eye on that; a
    metal's rings round its body and spikes round its shoulder, and its bands round the handle under it."""
    z0, L, R = S['haft_len'], S['fer_len'], S['fer_r']
    u = np.array([0.0, 0.03, 0.08, 0.14, 0.2, 0.26, 0.8, 0.9, 0.96, 1.0])
    f = np.array([0.86, 1.04, 1.1, 1.08, 1.01, 1.0, 1.0, 0.96, 0.86, 0.66])
    out = [_lathe(z0 + u * L, R * f, caps=(True, True))]
    top = z0 + L
    er = S['eye_r'] * R
    ez = top + np.array([-0.002, 0.0, 0.25, 0.75, 1.0]) * S['eye_len']
    out.append(_lathe(ez, er * np.array([1.0, 1.0, 0.95, 0.95, 0.75]), caps=(False, True), n=16))
    rings = int(round(S.get('fer_rings', 0.0)))
    for k in range(rings):   # a bead: a rounded rib standing proud of the body
        zc = z0 + L * (0.3 + 0.45 * (k + 0.5) / rings)
        out.append(_lathe(zc + np.array([-1.0, -0.6, 0.0, 0.6, 1.0]) * 0.08 * L,
                          R * np.array([0.99, 1.07, 1.1, 1.07, 0.99])))
    spikes = int(round(S.get('fer_spikes', 0.0)))
    for k in range(spikes):   # out and up from the shoulder
        a = 2.0 * math.pi * (k + 0.5) / spikes
        foot = np.array([0.85 * R * math.cos(a), 0.85 * R * math.sin(a), z0 + 0.86 * L])
        out.append(_cone(foot, np.array([0.8 * math.cos(a), 0.8 * math.sin(a), 0.6]), 0.9 * R, 0.22 * R, 6))
    for k in range(int(round(S.get('haft_bands', 0.0)))):
        zc = z0 - 0.03 - 0.07 * k
        r = float(_haft_r(S, np.array([zc]))[0])
        out.append(_lathe(zc + np.array([-0.008, -0.006, 0.006, 0.008]), r * np.array([0.98, 1.16, 1.16, 0.98])))
    return out


def _cone(base, d, length_, r, sides, sweep=0.0, toward=None, rings=1):
    """A spike from `base` along `d`, `length_` long and `r` round at its foot, with `sides` sides, bending `sweep`
    degrees toward `toward` over its length (in `rings` steps): (vertices, triangles), its foot open (it stands in the
    surface it grows from)."""
    u, w = _frame(d)
    toward = u if toward is None else toward - (toward @ d) * d
    toward = toward / max(np.linalg.norm(toward), 1e-12)
    ring = np.linspace(0.0, 2.0 * np.pi, sides, endpoint=False)
    vs, centre, axis = [], base.astype(np.float64), d.astype(np.float64)
    step = length_ / rings
    for i in range(rings + 1):
        rr = r * (1.0 - i / rings)
        if i == rings:
            vs.append(centre[None, :])
            break
        a, b = _frame(axis)
        vs.append(centre + rr * (np.outer(np.cos(ring), a) + np.outer(np.sin(ring), b)))
        bend = math.radians(sweep) * (2 * i + 1) / (rings * rings)
        axis = axis * math.cos(bend) + toward * math.sin(bend)
        axis /= np.linalg.norm(axis)
        toward = toward - (toward @ axis) * axis
        toward /= max(np.linalg.norm(toward), 1e-12)
        centre = centre + axis * step
    v = np.vstack(vs)
    t = []
    for i in range(rings - 1):
        for k in range(sides):
            p, q = i * sides + k, i * sides + (k + 1) % sides
            t += [(p, q, q + sides), (p, q + sides, p + sides)]
    apex = len(v) - 1
    last = (rings - 1) * sides
    t += [(last + k, last + (k + 1) % sides, apex) for k in range(sides)]
    return v, np.array(t, dtype=np.int64)


def _link(S):
    """One link in its own frame: its loop in the XZ plane round its centre, its length along Z, its bar a ring
    swept round the loop. A superellipse loop: `link_sq` 2 an oval, more an oblong with rounded corners."""
    t = bar(S)
    a = S['link_len'] / 2 - t   # the bar's middle line: half its length
    b = S['link_w'] / 2 - t     # and half its width
    k = 2.0 / max(S.get('link_sq', 2.0), 1.0)
    s = np.linspace(0.0, 2.0 * np.pi, LINK_PATH, endpoint=False)
    c, n = np.cos(s), np.sin(s)
    P = np.stack([b * np.sign(c) * np.abs(c) ** k, np.zeros_like(s), a * np.sign(n) * np.abs(n) ** k], axis=1)
    T = np.roll(P, -1, axis=0) - np.roll(P, 1, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1, keepdims=True), 1e-12)
    out = np.cross(T, [0.0, 1.0, 0.0])   # in the loop's plane, away from its middle
    out *= np.sign((out * P).sum(axis=1, keepdims=True) + 1e-12)
    ph = np.linspace(0.0, 2.0 * np.pi, LINK_SEC, endpoint=False) + np.pi / LINK_SEC
    kb = 2.0 / BAR_SQ   # the bar's section a rounded square: its faces flat, as Daggerfall's links' are
    cs, sn = np.sign(np.cos(ph)) * np.abs(np.cos(ph)) ** kb, np.sign(np.sin(ph)) * np.abs(np.sin(ph)) ** kb
    v = (P[:, None, :] + t * (cs[None, :, None] * out[:, None, :]
                                         + sn[None, :, None] * np.array([0.0, 1.0, 0.0])))
    v = v.reshape(-1, 3)
    t = []
    for i in range(LINK_PATH):
        for j in range(LINK_SEC):
            p = i * LINK_SEC + j
            q = i * LINK_SEC + (j + 1) % LINK_SEC
            p2 = ((i + 1) % LINK_PATH) * LINK_SEC + j
            q2 = ((i + 1) % LINK_PATH) * LINK_SEC + (j + 1) % LINK_SEC
            t += [(p, p2, q2), (p, q2, q)]
    return v, np.array(t, dtype=np.int64)


def _fibonacci(n, offset=0.0):
    """`n` directions spread evenly over the sphere."""
    k = np.arange(n) + 0.5
    z = 1.0 - 2.0 * k / n
    r = np.sqrt(np.maximum(1.0 - z * z, 0.0))
    th = np.pi * (1.0 + 5.0 ** 0.5) * k + offset
    return np.stack([r * np.cos(th), r * np.sin(th), z], axis=1)


def _frame(d):
    """Two directions square to `d` and to each other."""
    a = np.array([0.0, 0.0, 1.0]) if abs(d[2]) < 0.9 else np.array([1.0, 0.0, 0.0])
    u = np.cross(d, a)
    u /= np.linalg.norm(u)
    return u, np.cross(d, u)


def _ball(S):
    """The head in its own frame, its centre at the origin and the chain's end along -Z: a ball pocked with deep oval
    sockets, its spikes standing between them; or, as a metal's look has it, an egg, a faceted head (jagged, a shard of
    glass), a belt round its middle, horns, spikes of its own make. Answers (vertices, triangles, material a triangle):
    0 the metal, 2 a socket's glow."""
    R = S['ball_r']
    nf = int(round(S.get('ball_facets', 0.0)))
    nu, nv = (nf, max(nf // 2 + 1, 3)) if nf else (BALL_U, BALL_V)
    th = np.linspace(0.0, 2.0 * np.pi, nu, endpoint=False)
    ph = np.linspace(0.0, np.pi, nv + 1)[1:-1]
    d = np.stack([np.outer(np.sin(ph), np.cos(th)), np.outer(np.sin(ph), np.sin(th)),
                  np.repeat(np.cos(ph)[:, None], nu, 1)], -1).reshape(-1, 3)
    d = np.vstack([d, [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]]])
    r = np.full(len(d), R)
    if S.get('ball_jag'):   # each corner its own stray, the same wherever it is shared
        r *= 1.0 + S['ball_jag'] * np.random.default_rng(17).uniform(-1.0, 1.0, len(d))
    deep = np.zeros(len(d))   # how far into a socket's hollow
    ns = int(round(S.get('sockets', 0.0))) if not nf else 0
    for c in _sockets(ns):
        u, w = _frame(c)
        x, y = np.arctan2(d @ u, d @ c), np.arctan2(d @ w, d @ c)   # the socket's elliptic distance, long along u
        e = np.sqrt((x / S['sock_w']) ** 2 + (y / S['sock_h']) ** 2)
        bowl = np.where(((d @ c) > 0) & (e < 1.0), np.sqrt(np.maximum(1.0 - e * e, 0.0)), 0.0)
        r = np.minimum(r, R * (1.0 - S['sock_d'] * S['sock_h'] * bowl))
        deep = np.maximum(deep, bowl)
    if S.get('belt'):   # a raised belt: the round lifted over a band about the middle, its edges rounded
        h = S['belt']
        lift = np.clip(1.0 - (np.abs(d[:, 2]) / h) ** 6, 0.0, 1.0) * (np.abs(d[:, 2]) < h)
        r = np.maximum(r, R * (1.0 + 0.1 * lift))
    v = d * r[:, None]
    t = []
    for i in range(nv - 2):
        for j in range(nu):
            p, q = i * nu + j, i * nu + (j + 1) % nu
            t += [(p, q + nu, q), (p, p + nu, q + nu)]
    top, bot = len(d) - 2, len(d) - 1
    last = (nv - 2) * nu
    for j in range(nu):
        t.append((top, j, (j + 1) % nu))
        t.append((bot, last + (j + 1) % nu, last + j))
    t = np.array(t, dtype=np.int64)
    # a glowing socket's hollow is a material of its own
    mat = (deep[t].max(axis=1) > 0.2).astype(np.int64) * 2 if S.get('glow') else np.zeros(len(t), dtype=np.int64)
    if nf:   # each facet flat: its own corners, so it takes the lamp as one face
        v, t = v[t].reshape(-1, 3), np.arange(3 * len(t)).reshape(-1, 3)
    pieces = [(v, t, mat)]
    horns = _horns(S)
    sockets = _sockets(ns)
    rng = np.random.default_rng(23)
    sides = int(round(S.get('spike_sides', SPIKE_SIDES)))
    for c in _fibonacci(int(round(S.get('spikes', 0.0)))):
        vary, lean = rng.uniform(-1.0, 1.0), rng.uniform(0.0, 2.0 * math.pi)
        if c[2] < -0.8:   # nor a spike where the chain hangs
            continue
        if len(sockets) and (sockets @ c).max() > math.cos(1.6 * S['sock_w']):
            continue   # no spike in a socket nor on its rim
        if len(horns) and (horns @ c).max() > math.cos(0.55):
            continue   # nor at a horn's foot
        u, w = _frame(c)
        a = math.radians(S.get('spike_lean', 0.0))
        dd = c * math.cos(a) + (u * math.cos(lean) + w * math.sin(lean)) * math.sin(a)
        swirl = np.cross([0.0, 0.0, 1.0], c)
        sv, st = _cone(R * 0.94 * c, dd, (0.06 * R + S['spike_len']) * (1.0 + S.get('spike_vary', 0.0) * vary),
                       S['spike_r'], sides, S.get('spike_sweep', 0.0), swirl if np.linalg.norm(swirl) > 1e-6 else u,
                       rings=3 if S.get('spike_sweep') else 1)
        pieces.append((sv, st, np.zeros(len(st), dtype=np.int64)))
    for c in horns:   # a horn curls toward the head's far end
        hv, ht = _cone(R * 0.9 * c, c, S.get('horn_len', 1.2) * R, 0.34 * R, 10, S.get('horn_sweep', 50.0),
                       np.array([0.0, 0.0, 1.0]), rings=6)
        pieces.append((hv, ht, np.zeros(len(ht), dtype=np.int64)))
    vs, ts, ms, n0 = [], [], [], 0
    for pv, pt, pm in pieces:
        vs.append(pv)
        ts.append(pt + n0)
        ms.append(pm)
        n0 += len(pv)
    v = np.concatenate(vs)
    v[:, 2] *= S.get('ball_tall', 1.0)
    return v, np.concatenate(ts), np.concatenate(ms)


def _sockets(n):
    """The sockets' middles: spread over the head, none where the chain hangs from it."""
    return np.array([c for c in _fibonacci(n, offset=1.3) if c[2] >= -0.75]).reshape(-1, 3) if n else np.zeros((0, 3))


def _horns(S):
    """The horns' feet: round the head's middle, a little toward its far end, evenly apart."""
    n = int(round(S.get('horns', 0.0)))
    a = 2.0 * np.pi * (np.arange(n) + 0.25) / max(n, 1)
    return np.stack([np.cos(a) * 0.94, np.sin(a) * 0.94, np.full(n, 0.34)], axis=1) if n else np.zeros((0, 3))


EYE_TURN = 75.0   # degrees the first link may turn off the handle's line: the ferrule's top holds it up


def chain_curve(S, swing=0.0, curl=0.0, sway=0.0):
    """The chain's middle line from the eye's top: (points, directions) at CHAIN_STEPS + 1 even steps of its length,
    which runs through every link and on to the ball's centre. The first link leaves the eye `swing` degrees off +Z
    toward +X, but no further than EYE_TURN: a link hooked on the eye cannot hang down through the ferrule, so it
    stands on it and the chain turns over the rim past it. Past the first link the chain runs at `swing`, turns `curl`
    degrees more in that plane over its length, and `sway` degrees out of it toward +Y."""
    n = int(round(S['links']))
    a, p = S['link_len'] / 2 - bar(S), pitch(S)
    L = a + (n - 1) * p + a + S['ball_r'] * S.get('ball_tall', 1.0)
    s = np.linspace(0.0, L, CHAIN_STEPS + 1)
    s1 = min(a + p / 2, L)   # the first link's far end
    u = np.clip((s - s1) / max(L - s1, 1e-9), 0.0, 1.0)
    first = s < s1
    lead = math.radians(float(np.clip(swing, -EYE_TURN, EYE_TURN)))
    th = np.where(first, lead, math.radians(swing) + math.radians(curl) * u)
    ph = np.where(first, 0.0, math.radians(sway) * u)
    d = np.stack([np.sin(th) * np.cos(ph), np.sin(ph), np.cos(th) * np.cos(ph)], axis=1)
    mid = 0.5 * (d[1:] + d[:-1])
    P = np.vstack([np.zeros(3), np.cumsum(mid * (L / CHAIN_STEPS), axis=0)])
    P += [0.0, 0.0, S['haft_len'] + S['fer_len'] + S['eye_len'] - bar(S)]
    return P, d, L


def _at(P, L, s):
    """The curve's point at length `s` along it."""
    x = np.clip(s / L, 0.0, 1.0) * (len(P) - 1)
    i = min(int(x), len(P) - 2)
    t = x - i
    return P[i] * (1 - t) + P[i + 1] * t


def _place(S, swing=0.0, curl=0.0, sway=0.0):
    """Each link's and the ball's place on the chain's curve: a list of (3 x 3 rotation, centre)."""
    P, d, L = chain_curve(S, swing, curl, sway)
    n = int(round(S['links']))
    a, p = S['link_len'] / 2 - bar(S), pitch(S)
    out = []
    side = np.array([0.0, 1.0, 0.0])   # the curve's plane's normal: an even link lies across it, an odd one in it
    for k in range(n):
        lo, hi = _at(P, L, a + k * p - p / 2), _at(P, L, a + k * p + p / 2)
        ax = hi - lo
        ax /= max(np.linalg.norm(ax), 1e-12)
        w = side - (side @ ax) * ax
        w /= max(np.linalg.norm(w), 1e-12)
        if k % 2:
            w = np.cross(ax, w)
        # the link's frame: its width along X, its face's normal along Y, its length along Z
        out.append((np.stack([w, np.cross(ax, w), ax], axis=1), 0.5 * (lo + hi)))
    end = P[-1]
    ax = d[-1]
    w = side - (side @ ax) * ax
    w /= max(np.linalg.norm(w), 1e-12)
    out.append((np.stack([w, np.cross(ax, w), ax], axis=1), end))
    return out


_PARTS = {}   # the flail's pieces at rest for a shape: (handle and ferrule's vertices, each link's, the ball's)


def _pieces(S):
    key = tuple(sorted((k, round(float(v), 7)) for k, v in S.items() if k in FLAIL or k in EXTRA))
    if key not in _PARTS:
        if len(_PARTS) > 64:
            _PARTS.clear()
        hv, ht = _handle(S)
        fixed = [(hv, ht, 1)] + [(v, t, 0) for v, t in _ferrule(S)]
        _PARTS[key] = (fixed, _link(S), _ball(S))
    return _PARTS[key]


def flail(S, swing=0.0, curl=0.0, sway=0.0):
    """The flail's (vertices, triangles, material a triangle) with its chain at `swing`, `curl` and `sway`: material 0
    the metal, 1 the handle's wood, 2 a socket's glow. The vertices keep one order whatever the joints, so a pose moves
    them in place."""
    fixed, (lv, lt), (bv, bt, bm) = _pieces(S)
    pieces = [(v, t, np.full(len(t), m, dtype=np.int64)) for v, t, m in fixed]
    places = _place(S, swing, curl, sway)
    for Rm, c in places[:-1]:
        pieces.append((lv @ Rm.T + c, lt, np.zeros(len(lt), dtype=np.int64)))
    Rm, c = places[-1]
    pieces.append((bv @ Rm.T + c, bt, bm))
    vs, ts, ms, base = [], [], [], 0
    for v, t, m in pieces:
        vs.append(v)
        ts.append(t + base)
        ms.append(m)
        base += len(v)
    return np.concatenate(vs), np.concatenate(ts), np.concatenate(ms)


def posed(S, v, pose):
    """The flail's vertices with its chain where `pose`'s joints put it (`v`, its rest vertices, keep their order)."""
    out = flail(S, pose.get('swing', 0.0), pose.get('curl', 0.0), pose.get('sway', 0.0))[0]
    assert len(out) == len(v), 'a pose moves the flail\'s vertices, never adds any'
    return out


WOOD_SEEN = 300   # texels of wood in one piece that say the handle shows


def _axis(xs, ys):
    """A piece's middle and its long axis (unit), on the screen."""
    pts = np.stack([xs + 0.5, ys + 0.5], axis=1)
    mean = pts.mean(axis=0)
    _, _, vt = np.linalg.svd(pts - mean, full_matrices=False)
    return pts, mean, vt[0]


TILTS = (5.0, 20.0, 40.0)   # degrees a seed's handle leans from square to the eye toward it, from the ferrule to the hand


def _root_for(tip, tip_depth, toward, S):
    """Handle poses with the ferrule's top at screen point `tip`, `tip_depth` deep, the handle running back from it
    toward screen direction `toward` and leaning toward the eye by each of TILTS: the hand where the handle's length
    puts it. The ferrule is then the far end, as a pose has it (fpstage.pose_matrix)."""
    T = fpstage.unproject(tip[0], tip[1], tip_depth, S)
    r = T / np.linalg.norm(T)
    ahead = fpstage.unproject(tip[0] + toward[0], tip[1] + toward[1], tip_depth, S) - T
    ahead -= (ahead @ r) * r
    ahead /= max(np.linalg.norm(ahead), 1e-12)
    out = []
    for tilt in TILTS:
        a = math.radians(tilt)
        B = T + length(S) * (math.cos(a) * ahead - math.sin(a) * r)
        if B[1] < 0.1:   # no hand nearer the eye than that
            continue
        u, v, _ = fpstage.project(B[None, :], S)
        out.append({'base': [float(u[0]), float(v[0])], 'depth': float(B[1]), 'tip': [float(tip[0]), float(tip[1])],
                    'roll': 0.0})
    return out


def seeds(fr, S):
    """First places for the handle in a frame, read off the reference's classes: where its wood shows, along the wood,
    the ferrule past the wood's end nearer the metal; where it does not, the ferrule just past the canvas's edge that
    the chain runs into, the handle running on from there toward the hand. The chain's joints are left for the fit to
    search (fpfit.py `grid_seeds`)."""
    from scipy import ndimage as ndi
    x, y, cw, ch = fr.rect
    out = []
    lab, n = ndi.label(fr.ref == 1, structure=np.ones((3, 3)))
    sizes = ndi.sum(np.ones_like(lab), lab, range(1, n + 1)) if n else []
    if n and max(sizes) >= WOOD_SEEN:
        ys, xs = np.nonzero(lab == int(np.argmax(sizes)) + 1)
        pts, mean, axis = _axis(xs, ys)
        my, mx = np.nonzero(fr.ref == 5)
        metal = np.stack([mx + 0.5, my + 0.5], axis=1)
        t = (pts - mean) @ axis
        if np.ptp(t) < 1.8 * np.ptp((pts - mean) @ np.array([-axis[1], axis[0]])) and len(metal):
            # a stub of wood at the canvas's edge, wider than long: the handle runs from the ferrule's metal through it
            by = metal[np.linalg.norm(metal - mean, axis=1) < 40]
            if len(by):
                axis = mean - by.mean(axis=0)
                axis /= max(np.linalg.norm(axis), 1e-9)
                t = (pts - mean) @ axis
        across = (pts - mean) @ np.array([-axis[1], axis[0]])
        ends = [mean + axis * t.min(), mean + axis * t.max()]
        near = [((np.linalg.norm(metal - e, axis=1) < 12).sum() if len(metal) else 0) for e in ends]
        k = int(np.argmax(near))
        out_dir = axis if k == 1 else -axis   # from the hand toward the ferrule
        band = (t > t.max() - 0.25 * np.ptp(t)) if k == 1 else (t < t.min() + 0.25 * np.ptp(t))
        width = max(float(np.ptp(across[band])), 3.0)
        depth = S['focal'] * 2.0 * S['haft_r'] * S['haft_end'] / width
        tip = ends[k] + out_dir * width * S['fer_len'] / (2.0 * S['fer_r'])
        return _root_for(tip, depth, -out_dir, S)
    on = fr.ref > 0
    lab, n = ndi.label(on, structure=np.ones((3, 3)))
    if not n:
        return out
    big = lab == int(np.argmax(ndi.sum(np.ones_like(lab), lab, range(1, n + 1)))) + 1
    for edge, sel in (('B', (slice(y + ch - 1, y + ch), slice(x, x + cw))), ('R', (slice(y, y + ch), slice(x + cw - 1, x + cw))),
                      ('L', (slice(y, y + ch), slice(x, x + 1)))):
        ey, ex = np.nonzero(big[sel])
        if len(ex) < 3:
            continue
        E = np.array([ex.mean() + sel[1].start + 0.5, ey.mean() + sel[0].start + 0.5])
        ys, xs = np.nonzero(big)
        pts = np.stack([xs + 0.5, ys + 0.5], axis=1)
        close = pts[np.linalg.norm(pts - E, axis=1) < 30]
        _, mean, axis = _axis(close[:, 0] - 0.5, close[:, 1] - 0.5)
        if axis @ (E - mean) < 0:
            axis = -axis   # outward, past the edge
        width = max(float(len(ex)), 3.0)
        depth = S['focal'] * S['link_w'] * 1.4 / width
        for toward in (axis, (np.array([fpstage.W + 30.0, fpstage.H + 40.0]) - E)):
            toward = toward / max(np.linalg.norm(toward), 1e-9)
            for k in (0.7, 1.0, 1.4):
                out += _root_for(E + toward * 6.0, depth * k, toward, S)
        break
    return out


def sway_joints(S, pose, frames, angle):
    """The idle's swing: for each of `frames` frames, the chain's joints that put the ball's centre where the idle's is
    turned about the eye, from `angle` degrees to its left to `angle` to its right, held as near the idle's own hang as
    they can be. The turn is about the eye's own line of sight through the flail's eye, so the ball keeps its depth (its
    size, and where it passes behind the handle) as a pendulum swung across the view does. Each frame starts from its
    neighbour's, out from the middle, so the swing is one motion. Answers a dict of joints a frame."""
    from scipy.optimize import minimize
    M, _ = fpstage.pose_matrix(pose, S, length(S))
    cam = lambda p: M[:3, :3] @ p + M[:3, 3]   # noqa: E731
    eye = cam(np.array([0.0, 0.0, S['haft_len'] + S['fer_len'] + S['eye_len']]))
    names = ('swing', 'curl', 'sway')
    rest = np.array([float(pose.get(j[0], j[4])) for j in JOINTS])
    ball = lambda j: cam(_place(S, *j)[-1][1])   # noqa: E731
    hang = ball(rest) - eye
    unit = np.array([j[3] for j in JOINTS])
    out = [None] * frames
    mid = (frames - 1) / 2
    for side in (1, -1):
        x = rest.copy()
        for k in (range(int(np.ceil(mid)), frames) if side > 0 else range(int(np.floor(mid)), -1, -1)):
            a = math.radians(angle * (k - mid) / max(mid, 1e-9))
            # about the line of sight (camera +Y): a positive turn carries a hanging ball to the eye's right (+X)
            want = eye + np.array([hang[0] * math.cos(a) - hang[2] * math.sin(a), hang[1],
                                   hang[0] * math.sin(a) + hang[2] * math.cos(a)])
            cost = lambda j: float(1e4 * ((ball(j) - want) ** 2).sum() + 0.5 * (((j - rest) / unit) ** 2).sum())  # noqa: E731
            x = minimize(cost, x, method='Nelder-Mead', options={'xatol': 0.05, 'fatol': 1e-4, 'maxiter': 800}).x
            out[k] = dict(zip(names, (float(v) for v in x)))
    return out


# the chain's joints: (name, the fit's step, its bounds, the prior's unit, its rest), as fpmodel.joints reads them
JOINTS = (('swing', 10.0, (-20.0, 185.0), 40.0, 0.0),
          ('curl', 10.0, (-150.0, 150.0), 45.0, 0.0),
          ('sway', 8.0, (-90.0, 90.0), 35.0, 0.0))

# what the shape fit adjusts (fpfit.py --shape), its steps and its bounds; the handle's length is the depths' to set
# a socket's depth is its shadow's, a spike's length and a link's bar their own: the spikes and links stand where they
# will, not where Daggerfall's do, so the outline would only shorten the spikes and close the links
FIT_KEYS = ('focal', 'haft_r', 'haft_end', 'fer_len', 'fer_r', 'link_len', 'link_w', 'link_pitch', 'ball_r', 'spike_r',
            'sock_w', 'sock_h')
FIT_STEP = {'haft_end': 0.04, 'fer_len': 0.006, 'fer_r': 0.002, 'eye_len': 0.003, 'eye_r': 0.05, 'link_len': 0.005,
            'link_w': 0.003, 'link_pitch': 0.03, 'link_sq': 0.3, 'ball_r': 0.004, 'spike_len': 0.003, 'spike_r': 0.001,
            'sock_w': 0.03, 'sock_h': 0.02, 'sock_d': 0.05}
FIT_BOUNDS = {'haft_end': (0.6, 1.3), 'fer_len': (0.02, 0.15), 'fer_r': (0.012, 0.05), 'eye_len': (0.004, 0.04),
              'eye_r': (0.2, 0.8), 'link_len': (0.025, 0.12), 'link_w': (0.015, 0.07), 'link_pitch': (0.3, 0.7),
              'link_sq': (2.0, 6.0), 'ball_r': (0.02, 0.12), 'spike_len': (0.005, 0.06), 'spike_r': (0.003, 0.02),
              'sock_w': (0.08, 0.5), 'sock_h': (0.05, 0.35), 'sock_d': (0.0, 1.5)}


def wood(name, dark=(0.13, 0.045, 0.012), light=(0.66, 0.33, 0.08)):
    """The handle's wood, flat-sawn as Daggerfall's is: growth rings a few millimetres apart about a line beside the
    handle and leaning off it, so the handle's round cuts them in long streaks closing in arches, bent by noise; dark
    late wood between bright, flecked with pores."""
    import bpy
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    L = nt.links
    b = nt.nodes['Principled BSDF']
    b.inputs['Roughness'].default_value = 0.6
    b.inputs['Specular IOR Level'].default_value = 0.25
    b.inputs['Metallic'].default_value = 0.0
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type = 'GEOMETRY'
    at.attribute_name = 'rest'
    mp = nt.nodes.new('ShaderNodeMapping')   # the log's heart beside the handle, leaning off it
    mp.inputs['Location'].default_value = (0.045, 0.01, 0.0)
    mp.inputs['Rotation'].default_value = (math.radians(2.5), math.radians(8.0), 0.0)
    L.new(at.outputs['Vector'], mp.inputs['Vector'])
    wave = nt.nodes.new('ShaderNodeTexWave')
    wave.wave_type = 'RINGS'
    wave.rings_direction = 'Z'
    wave.wave_profile = 'SAW'
    wave.inputs['Scale'].default_value = 40.0     # a ring each 8 mm or so
    wave.inputs['Distortion'].default_value = 4.0
    wave.inputs['Detail'].default_value = 2.0
    wave.inputs['Detail Scale'].default_value = 1.2
    wave.inputs['Detail Roughness'].default_value = 0.5
    L.new(mp.outputs['Vector'], wave.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.08, (*dark, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.4, (*light, 1)
    L.new(wave.outputs['Fac'], ramp.inputs['Fac'])
    fleck = nt.nodes.new('ShaderNodeTexNoise')   # dark flecks of the grain's pores
    fleck.inputs['Scale'].default_value = 450.0
    fleck.inputs['Detail'].default_value = 1.0
    L.new(at.outputs['Vector'], fleck.inputs['Vector'])
    pores = nt.nodes.new('ShaderNodeMapRange')
    pores.inputs['From Min'].default_value, pores.inputs['From Max'].default_value = 0.62, 0.7
    pores.inputs['To Min'].default_value, pores.inputs['To Max'].default_value = 1.0, 0.5
    L.new(fleck.outputs['Fac'], pores.inputs['Value'])
    shade = nt.nodes.new('ShaderNodeMix')
    shade.data_type = 'RGBA'
    shade.blend_type = 'MULTIPLY'
    shade.inputs['Factor'].default_value = 1.0
    L.new(ramp.outputs['Color'], shade.inputs['A'])
    L.new(pores.outputs['Result'], shade.inputs['B'])
    L.new(shade.outputs['Result'], b.inputs['Base Color'])
    return m


def iron(name, S):
    """The flail's cast iron, coarser than the axe's worked iron: a granular grain of light and dark a pixel or two
    across, the same grain raised in its bump so it catches the lamp, and a sheen. Each piece is told by where it lies
    at rest (`S`'s): the ferrule is wound in fine bands round its body, as Daggerfall's is; the chain's drawn links are
    smooth; the ball's grain is finer, its sockets' hollows dark under a lit rim; and a spike casts no shadow on the
    ball, as none does in Daggerfall's frames. Grey all through: the grade lays it on the metal band."""
    import bpy
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    L = nt.links
    b = nt.nodes['Principled BSDF']
    b.inputs['Metallic'].default_value = 0.0
    b.inputs['Roughness'].default_value = 0.32
    b.inputs['Specular IOR Level'].default_value = 0.45
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type = 'GEOMETRY'
    at.attribute_name = 'rest'

    def node(kind, **inputs):
        n = nt.nodes.new(kind)
        for k, v in inputs.items():
            n.inputs[k].default_value = v
        return n

    def op(kind, a, c=None):
        n = nt.nodes.new('ShaderNodeMath')
        n.operation = kind
        for k, v in enumerate((a, c)):
            if v is None:
                continue
            if isinstance(v, float):
                n.inputs[k].default_value = v
            else:
                L.new(v, n.inputs[k])
        return n.outputs[0]

    def between(x, lo, hi):
        return op('MULTIPLY', op('GREATER_THAN', x, lo), op('LESS_THAN', x, hi))
    xyz = nt.nodes.new('ShaderNodeSeparateXYZ')
    L.new(at.outputs['Vector'], xyz.inputs[0])
    # how far from the head's centre at rest (the chain hangs straight up), an egg's length taken out
    off = node('ShaderNodeVectorMath')
    off.operation = 'SUBTRACT'
    L.new(at.outputs['Vector'], off.inputs[0])
    off.inputs[1].default_value = (0.0, 0.0, float(chain_curve(S)[0][-1][2]))
    egg = node('ShaderNodeVectorMath')
    egg.operation = 'MULTIPLY'
    L.new(off.outputs['Vector'], egg.inputs[0])
    egg.inputs[1].default_value = (1.0, 1.0, 1.0 / S.get('ball_tall', 1.0))
    centre = node('ShaderNodeVectorMath')
    centre.operation = 'LENGTH'
    L.new(egg.outputs['Vector'], centre.inputs[0])
    R = S['ball_r']
    ferrule = between(xyz.outputs['Z'], S['haft_len'] - 0.002, S['haft_len'] + S['fer_len'] * 0.97)
    chain = between(xyz.outputs['Z'], S['haft_len'] + S['fer_len'] + S['eye_len'], chain_curve(S)[0][-1][2] - R * 0.9)
    ball = op('LESS_THAN', centre.outputs['Value'], R * 1.001)
    # how much grain: the cast ferrule all of it, the ball half, the chain a quarter
    rough = op('SUBTRACT', 1.0, op('ADD', op('MULTIPLY', chain, 0.75), op('MULTIPLY', ball, 0.5)))
    grain = node('ShaderNodeTexNoise', Scale=900.0, Detail=2.0, Roughness=0.55)
    L.new(at.outputs['Vector'], grain.inputs['Vector'])
    bands = node('ShaderNodeTexWave', Scale=2 * math.pi / 20.0 / 0.0016, Distortion=6.0, Detail=3.0)
    bands.wave_type = 'BANDS'
    bands.bands_direction = 'Z'
    L.new(at.outputs['Vector'], bands.inputs['Vector'])
    wound = op('MULTIPLY', ferrule, op('SUBTRACT', bands.outputs['Fac'], 0.5))
    tone = op('ADD', 0.5, op('MULTIPLY', rough, op('ADD', op('SUBTRACT', grain.outputs['Fac'], 0.5),
                                                      op('MULTIPLY', wound, 0.22))))
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.3, (0.47, 0.47, 0.47, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.7, (0.63, 0.63, 0.63, 1)
    L.new(tone, ramp.inputs['Fac'])
    bump = node('ShaderNodeBump', Strength=0.16, Distance=0.0006)
    L.new(tone, bump.inputs['Height'])
    L.new(bump.outputs['Normal'], b.inputs['Normal'])
    # a socket's hollow: the ball's surface sunk below its round falls dark toward the hollow's floor
    sunk = node('ShaderNodeMapRange')
    sunk.inputs['From Min'].default_value = R * 0.985
    sunk.inputs['From Max'].default_value = R * (1.0 - 0.5 * S['sock_d'] * S['sock_h'])
    sunk.inputs['To Min'].default_value, sunk.inputs['To Max'].default_value = 1.0, 0.25
    L.new(centre.outputs['Value'], sunk.inputs['Value'])
    hollow = nt.nodes.new('ShaderNodeMix')
    hollow.data_type = 'RGBA'
    hollow.blend_type = 'MULTIPLY'
    # only a head with sockets: a faceted head's flat faces lie under its round too, and are no hollow
    hollows = int(round(S.get('sockets', 0.0))) and not S.get('ball_facets')
    L.new(ball, hollow.inputs['Factor'])
    hollow.inputs['Factor'].default_value = 1.0
    if not hollows:
        nt.links.remove(hollow.inputs['Factor'].links[0])
        hollow.inputs['Factor'].default_value = 0.0
    L.new(ramp.outputs['Color'], hollow.inputs['A'])
    tint = nt.nodes.new('ShaderNodeCombineColor')
    for k in range(3):
        L.new(sunk.outputs['Result'], tint.inputs[k])
    L.new(tint.outputs['Color'], hollow.inputs['B'])
    L.new(hollow.outputs['Result'], b.inputs['Base Color'])
    # past the ball's round at rest is a spike: clear to a shadow's ray
    spike = op('GREATER_THAN', centre.outputs['Value'], R * 1.01)
    path = nt.nodes.new('ShaderNodeLightPath')
    clear = nt.nodes.new('ShaderNodeMixShader')
    L.new(op('MULTIPLY', spike, path.outputs['Is Shadow Ray']), clear.inputs['Fac'])
    L.new(b.outputs['BSDF'], clear.inputs[1])
    L.new(nt.nodes.new('ShaderNodeBsdfTransparent').outputs[0], clear.inputs[2])
    out = next(n for n in nt.nodes if n.type == 'OUTPUT_MATERIAL')
    L.new(clear.outputs[0], out.inputs['Surface'])
    return m
