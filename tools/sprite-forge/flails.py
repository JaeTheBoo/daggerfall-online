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
    'link_t': 0.0058,    # its bar's radius
    'link_sq': 3.0,      # how square its loop: 2 an oval, more a rounded oblong
    'ball_r': 0.055,      # the ball's radius
    'spikes': 32.0,      # the ball's spikes, some cleared by its sockets and its chain
    'spike_len': 0.02,  # a spike's length past the ball
    'spike_r': 0.0085,    # its radius at its foot
    'sockets': 6.0,      # the deep oval sockets pocking the ball
    'sock_w': 0.27,      # a socket's half-length, radians round the ball
    'sock_h': 0.15,      # its half-width
    'sock_d': 0.9,       # its depth, over its half-width's arc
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


def pitch(S):
    """How far one link's centre stands from the next's: a link's inner length, the next hooked through its end."""
    return max(S['link_len'] - 4.0 * S['link_t'], 0.2 * S['link_len'])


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
    r = S['haft_r'] * (1.0 + (S['haft_end'] - 1.0) * np.clip(z / S['haft_len'], 0.0, 1.0))
    return _lathe(z, r, caps=(True, False))


def _ferrule(S):
    """The ferrule: a rolled lip on the wood, a straight body, a rounded shoulder to its top, and the eye on that."""
    z0, L, R = S['haft_len'], S['fer_len'], S['fer_r']
    u = np.array([0.0, 0.03, 0.08, 0.14, 0.2, 0.26, 0.8, 0.9, 0.96, 1.0])
    f = np.array([0.86, 1.04, 1.1, 1.08, 1.01, 1.0, 1.0, 0.96, 0.86, 0.66])
    body = _lathe(z0 + u * L, R * f, caps=(True, True))
    top = z0 + L
    er = S['eye_r'] * R
    ez = top + np.array([-0.002, 0.0, 0.25, 0.75, 1.0]) * S['eye_len']
    eye = _lathe(ez, er * np.array([1.0, 1.0, 0.95, 0.95, 0.75]), caps=(False, True), n=16)
    return [body, eye]


def _link(S):
    """One link in its own frame: its loop in the XZ plane round its centre, its length along Z, its bar a ring
    swept round the loop. A superellipse loop: `link_sq` 2 an oval, more an oblong with rounded corners."""
    a = S['link_len'] / 2 - S['link_t']   # the bar's middle line: half its length
    b = S['link_w'] / 2 - S['link_t']     # and half its width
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
    v = (P[:, None, :] + S['link_t'] * (cs[None, :, None] * out[:, None, :]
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
    """The ball in its own frame, its centre at the origin and the chain's end along -Z: a sphere pocked with deep oval
    sockets, its spikes standing between them. Answers (vertices, triangles)."""
    R = S['ball_r']
    th = np.linspace(0.0, 2.0 * np.pi, BALL_U, endpoint=False)
    ph = np.linspace(0.0, np.pi, BALL_V + 1)[1:-1]
    d = np.stack([np.outer(np.sin(ph), np.cos(th)), np.outer(np.sin(ph), np.sin(th)),
                  np.repeat(np.cos(ph)[:, None], BALL_U, 1)], -1).reshape(-1, 3)
    d = np.vstack([d, [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]]])
    r = np.full(len(d), R)
    ns = int(round(S.get('sockets', 0.0)))
    if ns:
        for c in _fibonacci(ns, offset=1.3):
            if c[2] < -0.75:   # never where the chain hangs from it
                continue
            u, w = _frame(c)
            # the socket's elliptic distance: its long side along u
            x, y = np.arctan2(d @ u, d @ c), np.arctan2(d @ w, d @ c)
            e = np.sqrt((x / S['sock_w']) ** 2 + (y / S['sock_h']) ** 2)
            front = (d @ c) > 0
            bowl = np.where(front & (e < 1.0), np.sqrt(np.maximum(1.0 - e * e, 0.0)), 0.0)
            r = np.minimum(r, R * (1.0 - S['sock_d'] * S['sock_h'] * bowl))
    v = d * r[:, None]
    t = []
    for i in range(BALL_V - 2):
        for j in range(BALL_U):
            p, q = i * BALL_U + j, i * BALL_U + (j + 1) % BALL_U
            t += [(p, q + BALL_U, q), (p, p + BALL_U, q + BALL_U)]
    top, bot = len(d) - 2, len(d) - 1
    last = (BALL_V - 2) * BALL_U
    for j in range(BALL_U):
        t.append((top, j, (j + 1) % BALL_U))
        t.append((bot, last + (j + 1) % BALL_U, last + j))
    pieces = [(v, np.array(t, dtype=np.int64))]
    nk = int(round(S.get('spikes', 0.0)))
    if nk:
        sockets = _fibonacci(ns, offset=1.3) if ns else np.zeros((0, 3))
        for c in _fibonacci(nk):
            if c[2] < -0.8:   # nor a spike where the chain hangs
                continue
            if len(sockets) and (sockets @ c).max() > math.cos(1.6 * S['sock_w']):
                continue   # no spike in a socket nor on its rim
            u, w = _frame(c)
            ring = np.linspace(0.0, 2.0 * np.pi, SPIKE_SIDES, endpoint=False)
            base = (R * 0.94) * c + S['spike_r'] * (np.outer(np.cos(ring), u) + np.outer(np.sin(ring), w))
            tip = (R + S['spike_len']) * c
            sv = np.vstack([base, tip])
            st = np.array([(k, (k + 1) % SPIKE_SIDES, SPIKE_SIDES) for k in range(SPIKE_SIDES)], dtype=np.int64)
            pieces.append((sv, st))
    vs, ts, n0 = [], [], 0
    for pv, pt in pieces:
        vs.append(pv)
        ts.append(pt + n0)
        n0 += len(pv)
    return np.concatenate(vs), np.concatenate(ts)


EYE_TURN = 75.0   # degrees the first link may turn off the handle's line: the ferrule's top holds it up


def chain_curve(S, swing=0.0, curl=0.0, sway=0.0):
    """The chain's middle line from the eye's top: (points, directions) at CHAIN_STEPS + 1 even steps of its length,
    which runs through every link and on to the ball's centre. The first link leaves the eye `swing` degrees off +Z
    toward +X, but no further than EYE_TURN: a link hooked on the eye cannot hang down through the ferrule, so it
    stands on it and the chain turns over the rim past it. Past the first link the chain runs at `swing`, turns `curl`
    degrees more in that plane over its length, and `sway` degrees out of it toward +Y."""
    n = int(round(S['links']))
    a, p = S['link_len'] / 2 - S['link_t'], pitch(S)
    L = a + (n - 1) * p + a + S['ball_r']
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
    P += [0.0, 0.0, S['haft_len'] + S['fer_len'] + S['eye_len'] - S['link_t']]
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
    a, p = S['link_len'] / 2 - S['link_t'], pitch(S)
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
    key = tuple(sorted((k, round(float(v), 7)) for k, v in S.items() if k in FLAIL))
    if key not in _PARTS:
        if len(_PARTS) > 64:
            _PARTS.clear()
        hv, ht = _handle(S)
        fixed = [(hv, ht, 1)] + [(v, t, 0) for v, t in _ferrule(S)]
        _PARTS[key] = (fixed, _link(S), _ball(S))
    return _PARTS[key]


def flail(S, swing=0.0, curl=0.0, sway=0.0):
    """The flail's (vertices, triangles, material a triangle) with its chain at `swing`, `curl` and `sway`: material 0
    the metal, 1 the handle's wood. The vertices keep one order whatever the joints, so a pose moves them in place."""
    fixed, (lv, lt), (bv, bt) = _pieces(S)
    pieces = list(fixed)
    places = _place(S, swing, curl, sway)
    for Rm, c in places[:-1]:
        pieces.append((lv @ Rm.T + c, lt, 0))
    Rm, c = places[-1]
    pieces.append((bv @ Rm.T + c, bt, 0))
    vs, ts, ms, base = [], [], [], 0
    for v, t, m in pieces:
        vs.append(v)
        ts.append(t + base)
        ms.append(np.full(len(t), m, dtype=np.int64))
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


# the chain's joints: (name, the fit's step, its bounds, the prior's unit, its rest), as fpmodel.joints reads them
JOINTS = (('swing', 10.0, (-20.0, 185.0), 40.0, 0.0),
          ('curl', 10.0, (-150.0, 150.0), 45.0, 0.0),
          ('sway', 8.0, (-90.0, 90.0), 35.0, 0.0))

# what the shape fit adjusts (fpfit.py --shape), its steps and its bounds; the handle's length is the depths' to set
# a socket's depth is its shadow's, and a spike's length its own: the spikes stand where they will, not where
# Daggerfall's do, so the outline would only shorten them
FIT_KEYS = ('focal', 'haft_r', 'haft_end', 'fer_len', 'fer_r', 'link_len', 'link_w', 'link_t', 'ball_r', 'spike_r',
            'sock_w', 'sock_h')
FIT_STEP = {'haft_end': 0.04, 'fer_len': 0.006, 'fer_r': 0.002, 'eye_len': 0.003, 'eye_r': 0.05, 'link_len': 0.005,
            'link_w': 0.003, 'link_t': 0.0008, 'link_sq': 0.3, 'ball_r': 0.004, 'spike_len': 0.003, 'spike_r': 0.001,
            'sock_w': 0.03, 'sock_h': 0.02, 'sock_d': 0.05}
FIT_BOUNDS = {'haft_end': (0.6, 1.3), 'fer_len': (0.02, 0.15), 'fer_r': (0.012, 0.05), 'eye_len': (0.004, 0.04),
              'eye_r': (0.2, 0.8), 'link_len': (0.025, 0.12), 'link_w': (0.015, 0.07), 'link_t': (0.002, 0.014),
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
    centre = node('ShaderNodeVectorMath')   # how far from the ball's centre, at rest (the chain hangs straight up)
    centre.operation = 'DISTANCE'
    L.new(at.outputs['Vector'], centre.inputs[0])
    centre.inputs[1].default_value = (0.0, 0.0, float(chain_curve(S)[0][-1][2]))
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
    L.new(ball, hollow.inputs['Factor'])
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
