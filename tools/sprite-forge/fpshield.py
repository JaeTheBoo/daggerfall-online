"""The first-person forge's shields (Shield Widget's TEXTURE.112360 to 112363: the Buckler, the Round, the Kite and the
Tower), each held in the left hand as fpheld.py holds the torch: the fist closed on a handle along the part's +Z through
its root, the back of the hand toward the shield and the curled fingers toward the eye.

An arm shield (the Round, the Kite, the Tower) lies along the forearm: its inside is a plane holding the handle and
the forearm, a little behind both on the back of the hand's side, its boards bowed away from the eye. A strap over the forearm near the elbow and the
handle's two mounts are riveted to it. A buckler is a metal dish held by a bar across the hollow of its boss. So the
arm and the shield are one rigid part: only its place before the eye moves, frame by frame, as the shield is raised
and lowered.

A shield's metal (its rim, its rivets and mounts, a buckler's dish) is grey: the game dyes it by the shield's
material. Its wear is a tier (`tier`, 0 to 2: Shield Widget's three condition tiers): a worn shield has lost a bite of
its edge, a battered one three, splintered, the rim gone where they are."""
import math

import numpy as np

import fparm
import fpheld

KINDS = ('buckler', 'round', 'kite', 'tower')
ARCHIVES = {'buckler': 112360, 'round': 112361, 'kite': 112362, 'tower': 112363}
TIER_RECORDS = (0, 10, 20)   # Shield Widget's condition tiers, ten records apart
OWN = ('planks', 'rim', 'strap', 'grip', 'rivet', 'dish')
CLASSES = {'planks': 1, 'rim': 5, 'strap': 1, 'grip': 1, 'rivet': 5, 'dish': 5}
SHEETS = ()
JOINTS = ()
AXIS = 0.25   # metres up the handle's axis a pose aims along

SHAPE = {
    'focal': 300.0, 'aspect': 1.0,
    'hand': 1.4, 'fist': 1.0, 'arm_r': 1.1, 'cuff': 1.8, 'thumb': 1.0,
    'handle_r': 0.016, 'tier': 0, 'strap_at': 0.5, 'handle_half': 0.07, 'strap_reach': 0.0, 'e_bend': 40.0, 'e_swing': 0.0,
    # each kind: its size (a radius, or a width and a height), how far its boards bow, where its middle lies from the
    # fist (along the forearm `cf`, along the handle `cz`), its turn in its own plane, and the forearm's lean at the wrist
    'buckler_r': 0.17, 'buckler_bulge': 0.025, 'buckler_boss_r': 0.08, 'buckler_boss_d': 0.075, 'buckler_lean': -20.0,
    'buckler_cf': 0.0, 'buckler_cz': 0.0, 'buckler_tilt': 0.0,
    'round_r': 0.23, 'round_bulge': 0.03, 'round_cf': 0.08, 'round_cz': -0.02, 'round_tilt': 45.0, 'round_lean': -20.0,
    'kite_w': 0.44, 'kite_h': 0.62, 'kite_bulge': 0.03, 'kite_cf': 0.1, 'kite_cz': -0.08, 'kite_tilt': 45.0,
    'kite_lean': -20.0,
    'tower_w': 0.55, 'tower_h': 0.9, 'tower_bulge': 0.05, 'tower_cf': 0.1, 'tower_cz': -0.15, 'tower_tilt': 45.0,
    'tower_lean': -20.0,
}
SHAPE_STEP = {**fpheld.SHAPE_STEP, 'strap_at': 0.04, 'handle_half': 0.008, 'strap_reach': 0.008, 'buckler_r': 0.01, 'buckler_boss_r': 0.005, 'round_r': 0.01, 'kite_w': 0.015,
              'kite_h': 0.02, 'tower_w': 0.015, 'tower_h': 0.02, **{f'{k}_cf': 0.01 for k in KINDS},
              **{f'{k}_cz': 0.01 for k in KINDS}, **{f'{k}_tilt': 4.0 for k in KINDS},
              **{f'{k}_lean': 4.0 for k in KINDS}, **{f'{k}_bulge': 0.005 for k in KINDS}}
BOUNDS = {**fpheld.BOUNDS, 'strap_at': (0.15, 0.8), 'handle_half': (0.05, 0.16), 'strap_reach': (0.0, 0.08), 'buckler_r': (0.12, 0.3), 'buckler_boss_r': (0.05, 0.11), 'round_r': (0.2, 0.45),
          'kite_w': (0.35, 0.75), 'kite_h': (0.5, 1.0), 'tower_w': (0.45, 0.85), 'tower_h': (0.75, 1.4),
          **{f'{k}_cf': (-0.1, 0.3) for k in KINDS}, **{f'{k}_cz': (-0.4, 0.2) for k in KINDS},
          **{f'{k}_tilt': (-90.0, 90.0) for k in KINDS}, **{f'{k}_lean': (-35.0, 20.0) for k in KINDS},
          **{f'{k}_bulge': (0.0, 0.08) for k in KINDS}}

THICK = 0.012    # the boards' thickness
BOLT = 0.011     # a bolt head's radius: broad, as the mod's are
RIM_R = 0.009    # the rim's round edge
RINGS, ROUND = 14, 120   # rings out from the middle, and points round the edge


def held_radius(S):
    return S['handle_r']


def mats(armour=None):
    return fpheld.mats(armour, OWN)


# -- the outline, in the shield's own plane: x across, y up, its middle the origin


def _polygon(kind, S):
    """The shield's outline as a dense loop of points, counter-clockwise."""
    t = np.linspace(0.0, 2 * np.pi, ROUND, endpoint=False)
    if kind in ('buckler', 'round'):
        r = S[f'{kind}_r']
        return np.stack([r * np.cos(t), r * np.sin(t)], axis=1)
    w, h = S[f'{kind}_w'] / 2, S[f'{kind}_h'] / 2
    pts = []
    if kind == 'kite':   # a heater: a flat top, straight sides a third of the way down, then curving to a point
        knee = h * 0.35
        for y in np.linspace(h, -h, 60):   # the right side, down
            u = np.clip((knee - y) / (knee + h), 0.0, 1.0)
            pts.append((w * math.cos(math.pi / 2 * u ** 1.25) if y < knee else w, y))
        for y in np.linspace(-h, h, 60)[1:-1]:   # the left, up
            u = np.clip((knee - y) / (knee + h), 0.0, 1.0)
            pts.append((-(w * math.cos(math.pi / 2 * u ** 1.25) if y < knee else w), y))
    else:   # a tower: straight sides, a flat foot, its top an arch
        arch = h * 0.16
        for y in np.linspace(h - arch, -h, 40):
            pts.append((w, y))
        for x in np.linspace(w, -w, 30)[1:-1]:
            pts.append((x, -h))
        for y in np.linspace(-h, h - arch, 40):
            pts.append((-w, y))
        for x in np.linspace(-w, w, 40)[1:-1]:
            pts.append((x, h - arch + arch * (1.0 - (x / w) ** 2) ** 0.5))
    pts = np.asarray(pts[::-1] if kind == 'kite' else pts, float)
    return _resample(pts)


def _resample(pts):
    """A loop's points as ROUND rays from its middle (the origin) meet it: (x, y) at each ray's angle."""
    out = []
    for a in np.linspace(0.0, 2 * np.pi, ROUND, endpoint=False):
        d = np.array([math.cos(a), math.sin(a)])
        best = None
        for p, q in zip(pts, np.roll(pts, -1, axis=0)):
            e = q - p
            den = d[0] * -e[1] - d[1] * -e[0]
            if abs(den) < 1e-12:
                continue
            s = (p[0] * -e[1] - p[1] * -e[0]) / den
            u = (d[0] * p[1] - d[1] * p[0]) / den
            if s > 0 and -1e-9 <= u <= 1 + 1e-9 and (best is None or s < best):
                best = s
        out.append(d * (best if best is not None else 0.0))
    return np.asarray(out)


# each tier's bites out of the edge: (the ray's angle, its half-width in radians, its depth over the shield's reach)
BITES = {0: (), 1: ((math.radians(52), 0.2, 0.2),),
         2: ((math.radians(52), 0.22, 0.22), (math.radians(108), 0.26, 0.28), (math.radians(150), 0.12, 0.12))}


def bitten(kind, S):
    """The outline with its tier's bites out of it, splintered: (points, whether the rim still runs at each)."""
    pts = _polygon(kind, S)
    ang = np.arctan2(pts[:, 1], pts[:, 0]) % (2 * np.pi)
    r = np.linalg.norm(pts, axis=1)
    reach = r.max()
    keep = np.ones(len(pts))
    rim = np.ones(len(pts), bool)
    for k, (at, half, depth) in enumerate(BITES[int(round(S.get('tier', 0)))]):
        off = (ang - at + np.pi) % (2 * np.pi) - np.pi
        inside = np.abs(off) < half
        u = np.clip(1.0 - (off / half) ** 2, 0.0, 1.0)
        # a splintered bite: its floor ragged, its walls torn along the grain
        jag = 0.25 * np.sin(off * 61.0 + k * 1.7) + 0.15 * np.sin(off * 137.0 + k)
        cut = depth * reach * (u ** 0.6) * (1.0 + jag)
        keep = np.minimum(keep, np.where(inside, 1.0 - cut / np.maximum(r, 1e-6), 1.0))
        rim &= np.abs(off) > half * 1.08
    return pts * np.clip(keep, 0.3, 1.0)[:, None], rim


# -- the shield in its own space: x across, y up, z toward the eye; its middle at the origin


def _boards(kind, S, pts):
    """The shield's body: its inside bowed away from the eye, its outside a board's thickness behind, its edge between
    them. (vertices, triangles, whether a face is the inside)."""
    bulge = S[f'{kind}_bulge']
    reach = np.linalg.norm(pts, axis=1).max()
    s = np.linspace(0.0, 1.0, RINGS) ** 0.8
    s[0] = 0.01   # the first ring a hair round the middle: no ring of one point, whose faces would have no normal
    rings = [pts * k for k in s]
    rho = np.array([np.linalg.norm(r, axis=1) for r in rings])
    z = -bulge * (1.0 - (rho / reach) ** 2)
    if kind == 'buckler':   # the boss: a deep cup in the middle, the bar across its mouth
        br, bd = S['buckler_boss_r'], S['buckler_boss_d']
        z = z - bd * np.sqrt(np.clip(1.0 - (rho / br) ** 2, 0.0, 1.0)) + 0.008 * np.exp(-((rho - br) / 0.008) ** 2)
    n = len(pts)
    v, tris, inner = [], [], []
    for side, dz in ((0, 0.0), (1, -THICK)):
        base = len(v)
        for i, ring in enumerate(rings):
            for j in range(n):
                v.append((ring[j, 0], ring[j, 1], z[i, j] + dz))
        for i in range(RINGS - 1):
            for j in range(n):
                a, b = base + i * n + j, base + i * n + (j + 1) % n
                c, d = a + n, b + n
                tris += [(a, b, d), (a, d, c)] if side == 0 else [(a, d, b), (a, c, d)]
                inner += [side == 0] * 2
    for side, dz in ((0, 0.0), (1, -THICK)):   # each side's middle closed by a fan round its own point
        mid = len(v)
        v.append((0.0, 0.0, float(z[0].mean()) + dz))
        first = side * RINGS * n
        for j in range(n):
            a, b = first + j, first + (j + 1) % n
            tris.append((mid, a, b) if side == 0 else (mid, b, a))
            inner.append(side == 0)
    out0, out1 = (RINGS - 1) * n, RINGS * n + (RINGS - 1) * n   # the edge: the last rings of both sides
    for j in range(n):
        a, b = out0 + j, out0 + (j + 1) % n
        c, d = out1 + j, out1 + (j + 1) % n
        tris += [(a, c, d), (a, d, b)]
        inner += [False] * 2
    return np.asarray(v, float), np.asarray(tris, np.int64), np.asarray(inner, bool), z[-1]


def _rim(pts, z, rim):
    """The rim: a round iron edge along the outline, in runs where the edge is whole."""
    from fpmodel import loft
    pieces = []
    n = len(pts)
    start = next((j for j in range(n) if not rim[j]), None)
    order = list(range(n)) if start is None else [(start + 1 + k) % n for k in range(n)]
    run = []
    for j in order + ([order[0]] if start is None else []):
        if rim[j]:
            run.append(j)
            continue
        if len(run) > 2:
            pieces.append(run)
        run = []
    if len(run) > 2:
        pieces.append(run)
    out = []
    for run in pieces:
        c = np.array([(pts[j, 0], pts[j, 1], z[j] - THICK / 2) for j in run])
        d = np.gradient(c, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-12
        w = np.tile([0.0, 0.0, 1.0], (len(c), 1))
        u = np.cross(d, w)
        u /= np.linalg.norm(u, axis=1, keepdims=True) + 1e-12
        out.append(loft(c, u, w, np.full(len(c), RIM_R), np.full(len(c), RIM_R * 1.1), n=8, caps=(True, True)))
    return out


def _dome(at, r, h, n=10):
    """A rivet's head: a low dome at `at` on a face looking +z."""
    from fpmodel import loft
    t = np.linspace(0.0, 1.0, 5)
    c = np.array([at + np.array([0.0, 0.0, h * k]) for k in t])
    rad = r * np.sqrt(np.clip(1.0 - t ** 2, 0.0, 1.0)) + 1e-5
    return loft(c, np.tile([1.0, 0.0, 0.0], (5, 1)), np.tile([0.0, 1.0, 0.0], (5, 1)), rad, rad, n=n, caps=(True, True))


def _box(a, b, half_w, half_t, up):
    """A flat bar from `a` to `b`, `half_w` across (along `up` x its way) and `half_t` thick (along `up`)."""
    from fpmodel import loft
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = (b - a) / max(np.linalg.norm(b - a), 1e-9)
    up = np.asarray(up, float) - d * (np.asarray(up, float) @ d)
    up /= max(np.linalg.norm(up), 1e-9)
    across = np.cross(d, up)
    c = np.stack([a + (b - a) * k for k in np.linspace(0.0, 1.0, 4)])
    return loft(c, np.tile(across, (4, 1)), np.tile(up, (4, 1)), np.full(4, half_w), np.full(4, half_t), n=4,
                caps=(True, True))


# -- the shield and the arm together


def frame_of(kind, S):
    """Where the shield lies in the part's space, at the kind's lean: (origin, x, y, z rows), z its inside's normal
    toward the back of the hand, and the arm's elbow and wrist."""
    p = {'l_turn': 0.0, 'l_lean': S[f'{kind}_lean']}
    r = S['handle_r']
    back = fpheld.back_of_hand(S, p, r)
    zax = np.array([0.0, 0.0, 1.0])
    # the back of the hand and the forearm lie against the shield; the curled fingers face the eye
    n = -(back - zax * (back @ zax))
    n /= np.linalg.norm(n)
    elbow, wrist = fpheld.arm_marks(S, p, r, OWN)
    f = elbow - wrist
    f = f - n * (f @ n)
    ef = np.cross(n, zax)
    ef = ef if ef @ f > 0 else -ef
    av = fpheld.arm(S, p, r, OWN)[0]
    # the inside a little behind the handle and every point of the arm: the forearm lies on it, the fist off it
    level = min(-(r + 0.022), float((av @ n).min()) - 0.004)
    if kind == 'buckler':
        level = -(r + 0.004)   # the bar across the boss's mouth: the fingers close into its hollow
    tilt = math.radians(S.get(f'{kind}_tilt', 0.0))
    up = zax * math.cos(tilt) + np.cross(n, zax) * math.sin(tilt)
    x = np.cross(up, n)
    cf, cz = S.get(f'{kind}_cf', 0.0), S.get(f'{kind}_cz', 0.0)
    origin = n * level + ef * cf + zax * cz
    return origin, np.stack([x, up, n]), elbow, wrist, p


def scene(S, kind):
    """The shield `kind` in the left fist: (vertices, triangles, material a triangle among `mats`)."""
    P, R, D, G, V, DISH = range(len(OWN))
    base = len(fparm.mats())
    origin, axes, elbow, wrist, p = frame_of(kind, S)
    pts, rim = bitten(kind, S)
    bv, bt, inner, zedge = _boards(kind, S, pts)
    to = lambda v: origin + np.asarray(v) @ axes   # noqa: E731
    body = DISH if kind == 'buckler' else P
    pieces = [(to(bv), bt[inner], base + body), (to(bv), bt[~inner], base + (DISH if kind == 'buckler' else P))]
    for v, t in _rim(pts, zedge, rim):
        pieces.append((to(v), t, base + R))
    n = axes[2]
    zax = np.array([0.0, 0.0, 1.0])
    level = float(origin @ n)
    on_face = lambda q: q - n * (q @ n - level)   # noqa: E731  a point dropped onto the inside's plane
    # the handle: a leather-wrapped bar along +Z through the fist, held off the face by a mount at each end
    hl = S.get('handle_half', 0.07) if kind != 'buckler' else S['buckler_boss_r'] * 0.95
    from fpmodel import _axis_loft
    z = np.linspace(-hl, hl, 10)
    hv, ht = _axis_loft(z, np.full(10, S['handle_r']), np.full(10, S['handle_r']), n=14, caps=(True, True))
    pieces.append((hv, ht, base + G))
    for end in (-hl, hl):
        top = np.array([0.0, 0.0, end])
        foot = on_face(top) - n * 0.002
        pieces.append((*_box(top, foot, 0.011, 0.004, zax), base + V))
        v, t = _dome(np.zeros(3), BOLT, BOLT * 0.75)   # a broad bolt head through the mount's foot
        pieces.append((foot + n * 0.002 + v @ np.stack([np.cross(zax, n), zax, n]), t, base + V))
    if kind != 'buckler':   # the strap over the forearm near the elbow, riveted to the face either side
        at = elbow + (wrist - elbow) * S.get('strap_at', STRAP_AT)
        way = (wrist - elbow) / np.linalg.norm(wrist - elbow)
        out = n - way * (n @ way)
        out /= np.linalg.norm(out)
        side = np.cross(way, out)
        rad = 0.052 * S['arm_r'] + 0.006
        phi = np.linspace(-math.pi * 0.62, math.pi * 0.62, 18)
        arc = [at + rad * (math.cos(a) * out + math.sin(a) * side) for a in phi]
        reach = S.get('strap_reach', 0.0)   # riveted this far past the arm's side, the strap lying on the face there
        ends = [on_face(arc[0]) - side * reach, on_face(arc[-1]) + side * reach]
        path = np.array([ends[0], on_face(arc[0]), *arc, on_face(arc[-1]), ends[1]])
        from fpmodel import loft
        d = np.gradient(path, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-12
        width = np.tile(way, (len(path), 1))
        nrm = np.cross(d, width)
        nrm /= np.linalg.norm(nrm, axis=1, keepdims=True) + 1e-12
        sv, st = loft(path, width, nrm, np.full(len(path), 0.02), np.full(len(path), 0.0025), n=6, caps=(True, True))
        pieces.append((sv, st, base + S_STRAP))
        for e in ends:
            v, t = _dome(np.zeros(3), BOLT, BOLT * 0.75)
            pieces.append((e + n * 0.004 + v @ np.stack([np.cross(way, n), way, n]), t, base + V))
    av, aq, am = fpheld.arm(S, p, S['handle_r'], OWN)
    pieces.append((av, aq, am))
    return fpheld._join(pieces)


S_STRAP = OWN.index('strap')
STRAP_AT = 0.5   # the strap's place up the forearm from the elbow, a share of its length


def marks(S, kind=None):
    """Where the shield's fittings stand in the part's space: the handle's two mount feet (the +Z end's first), and
    for an arm shield the strap's two rivets. The fit pulls them onto the mod's bolts (fpheldfit.py `handle`, `strap`)."""
    kind = kind or _KIND[0]
    origin, axes, elbow, wrist, p = frame_of(kind, S)
    n = axes[2]
    level = float(origin @ n)
    on_face = lambda q: q - n * (q @ n - level)   # noqa: E731
    hl = S.get('handle_half', 0.07) if kind != 'buckler' else S['buckler_boss_r'] * 0.95
    out = {'handle': [on_face(np.array([0.0, 0.0, hl])), on_face(np.array([0.0, 0.0, -hl]))]}
    if kind != 'buckler':
        at = elbow + (wrist - elbow) * S.get('strap_at', STRAP_AT)
        way = (wrist - elbow) / np.linalg.norm(wrist - elbow)
        out_ = n - way * (n @ way)
        out_ /= np.linalg.norm(out_)
        side = np.cross(way, out_)
        rad = 0.052 * S['arm_r'] + 0.006
        ends = [at + rad * (math.cos(a) * out_ + math.sin(a) * side) for a in (-math.pi * 0.62, math.pi * 0.62)]
        reach = S.get('strap_reach', 0.0)
        out['strap'] = [on_face(ends[0]) - side * reach, on_face(ends[1]) + side * reach]
    return out


def part_for(kind):
    return lambda S: scene(S, kind)


def arm_marks(S, pose, radius, own=OWN):
    """The arm's elbow and wrist (the part is rigid: its pose moves it whole)."""
    kind = _KIND[0]
    p = {'l_turn': 0.0, 'l_lean': S[f'{kind}_lean']}
    return fpheld.arm_marks(S, p, radius, own)


def shoulder_mark(S, pose, radius, own=OWN):
    kind = _KIND[0]
    return fpheld.shoulder_mark(S, {'l_turn': 0.0, 'l_lean': S[f'{kind}_lean']}, radius, own)


def back_of_hand(S, pose, radius):
    kind = _KIND[0]
    return fpheld.back_of_hand(S, {'l_turn': 0.0, 'l_lean': S[f'{kind}_lean']}, radius)


_KIND = ['round']   # the kind a fit is working on (fpheldfit.py reads the arm's marks through it)


def use_kind(kind):
    _KIND[0] = kind


# -- the layers (fpheldforge.py)

GLOW_POWER = 0.0


def variants(rec):
    """A shield's own layers: one a condition tier."""
    return tuple(range(len(TIER_RECORDS)))


def set_variant(S, variant):
    S['tier'] = variant


def object_name(rec, variant):
    return 'Shield'


def record_name(rec, r, variant):
    return TIER_RECORDS[variant or 0]


def over(eye, scr, pose, part, frame):
    return scr


def palette():
    """The shields' materials: boards of oiled wood, iron (grey: dyed by the shield's material in the game), a
    leather strap and grip."""
    import axes
    import fpmodel
    return {
        'planks': planks(),
        'rim': axes.iron('rim', dark=(0.4, 0.4, 0.4), light=(0.5, 0.5, 0.5), dents=70.0),
        'rivet': axes.iron('rivet', dark=(0.5, 0.5, 0.5), light=(0.6, 0.6, 0.6)),
        'dish': axes.iron('dish', dark=(0.38, 0.38, 0.38), light=(0.42, 0.42, 0.42), dents=18.0, dent=0.025, grain=60.0),
        'strap': fpmodel._leather('strap', (0.05, 0.025, 0.01), (0.12, 0.06, 0.025), scale=50.0, rough=0.6, crease=0.4,
                                  period=0.02, width=0.1, bump=0.3, ridge_lift=0.05, patches=0.05, rings=0.0),
        'grip': fpmodel._leather('grip', (0.04, 0.022, 0.01), (0.1, 0.055, 0.022), scale=60.0, rough=0.6, crease=0.5,
                                 period=0.012, width=0.1, bump=0.3, ridge_lift=0.05, patches=0.05, rings=0.0),
    }


def planks():
    """A shield's boards from the inside: long boards up the shield, each its own shade, a dark seam between them,
    the grain streaked along each."""
    import bpy
    m = bpy.data.materials.new('planks')
    m.use_nodes = True
    nt = m.node_tree
    L = nt.links
    b = nt.nodes['Principled BSDF']
    b.inputs['Roughness'].default_value = 0.9
    b.inputs['Specular IOR Level'].default_value = 0.1
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type = 'GEOMETRY'
    at.attribute_name = 'board'
    sep = nt.nodes.new('ShaderNodeSeparateXYZ')
    L.new(at.outputs['Vector'], sep.inputs['Vector'])
    # the boards: across the shield, a board every 9 cm, each a shade of its own; the seam dark
    scale = nt.nodes.new('ShaderNodeMath')
    scale.operation = 'MULTIPLY'
    scale.inputs[1].default_value = 1.0 / 0.09
    L.new(sep.outputs['X'], scale.inputs[0])
    which = nt.nodes.new('ShaderNodeMath')
    which.operation = 'FLOOR'
    L.new(scale.outputs[0], which.inputs[0])
    frac = nt.nodes.new('ShaderNodeMath')
    frac.operation = 'FRACT'
    L.new(scale.outputs[0], frac.inputs[0])
    shade = nt.nodes.new('ShaderNodeTexWhiteNoise')
    shade.noise_dimensions = '1D'
    L.new(which.outputs[0], shade.inputs['W'])
    grain_map = nt.nodes.new('ShaderNodeCombineXYZ')
    gx = nt.nodes.new('ShaderNodeMath')
    gx.operation = 'MULTIPLY'
    gx.inputs[1].default_value = 140.0
    L.new(sep.outputs['X'], gx.inputs[0])
    gy = nt.nodes.new('ShaderNodeMath')
    gy.operation = 'MULTIPLY'
    gy.inputs[1].default_value = 6.0
    L.new(sep.outputs['Y'], gy.inputs[0])
    L.new(gx.outputs[0], grain_map.inputs['X'])
    L.new(gy.outputs[0], grain_map.inputs['Y'])
    L.new(which.outputs[0], grain_map.inputs['Z'])
    grain = nt.nodes.new('ShaderNodeTexNoise')
    grain.inputs['Scale'].default_value = 1.0
    grain.inputs['Detail'].default_value = 3.0
    grain.inputs['Distortion'].default_value = 0.6
    L.new(grain_map.outputs['Vector'], grain.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.32, (0.13, 0.055, 0.025, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.68, (0.36, 0.17, 0.07, 1)
    mix_in = nt.nodes.new('ShaderNodeMath')
    mix_in.operation = 'MULTIPLY_ADD'
    L.new(grain.outputs['Fac'], mix_in.inputs[0])
    mix_in.inputs[1].default_value = 0.75
    sh = nt.nodes.new('ShaderNodeMath')
    sh.operation = 'MULTIPLY'
    sh.inputs[1].default_value = 0.25
    L.new(shade.outputs['Value'], sh.inputs[0])
    L.new(sh.outputs[0], mix_in.inputs[2])
    L.new(mix_in.outputs[0], ramp.inputs['Fac'])
    # the seam: dark within 6 mm of a board's edge
    seam = nt.nodes.new('ShaderNodeMapRange')
    L.new(frac.outputs[0], seam.inputs['Value'])
    seam.inputs['From Min'].default_value = 0.0
    seam.inputs['From Max'].default_value = 0.07
    seam.inputs['To Min'].default_value = 0.25
    seam.inputs['To Max'].default_value = 1.0
    dark = nt.nodes.new('ShaderNodeMixRGB')
    dark.blend_type = 'MULTIPLY'
    dark.inputs['Fac'].default_value = 1.0
    L.new(ramp.outputs['Color'], dark.inputs['Color1'])
    L.new(seam.outputs['Result'], dark.inputs['Color2'])
    L.new(dark.outputs['Color'], b.inputs['Base Color'])
    return m


def decorate(eye, part, S):
    """Each vertex's place in the shield's own plane (x across, y up), as the boards' grain reads it (`planks`): the
    part is rigid, so its rest is where it is drawn."""
    origin, axes, *_ = frame_of(part, S)
    local = (eye.rest[part] - origin) @ axes.T
    me = eye.obs[part].data
    attr = me.attributes.get('board') or me.attributes.new('board', 'FLOAT_VECTOR', 'POINT')
    attr.data.foreach_set('vector', local.astype(np.float32).ravel())
    me.update()


def shield_up(S):
    """The shield's own up in the part's space, for the kind a fit works on."""
    return frame_of(_KIND[0], S)[1][1]
