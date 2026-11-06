"""Cloth that hangs free of the body - a skirt, a robe below the belt, a cloak - made again each frame from the body as
posed. At each station down the cloth it is laid round the outline of everything it hangs over there: the convex hull of
the posed body's points in that slice (and of whatever it is worn over, armour too), pushed out by its ease. So a
stepping knee pushes a robe forward, a trailing leg pushes a cloak back, and the cloth never cuts into what it covers.
Down the cloth the outline never narrows faster than cloth hangs, so a skirt drapes over a knee and down from it; its
folds only ever stand out from that line. The middle it is laid round is smoothed down it, never jumping from one
station to the next, and a cloak's is held below the shoulder blades, where it hangs straight. What it must clear is
each slice's hull widened over its neighbours and smoothed, so it spans the body's hollows and never bands across.

A skirt hangs round the legs from a height on the body; a cloak hangs behind the body from the shoulders, round the back
from one side to the other. Each hangs down the world when the body stands and along the body when it lies. Each is one
grid of rows and columns, two-faced: its cloth outside, its lining inside, its edges closed."""
import math

import numpy as np

from clothkit import ripple

TAU = 2 * math.pi


def _unit(v):
    v = np.asarray(v, float)
    return v / max(np.linalg.norm(v), 1e-12)


def _shift(a, s, axis, mode):
    """`a` moved `s` along `axis`: its ends wrapped round ('wrap') or repeated."""
    if mode == 'wrap':
        return np.roll(a, s, axis=axis)
    return np.take(a, np.clip(np.arange(a.shape[axis]) - s, 0, a.shape[axis] - 1), axis=axis)


def blur(a, passes, axis=0, mode='edge'):
    """`a` smoothed along `axis`, a quarter of each neighbour a pass: 'hold' keeps its first and last as they are,
    'wrap' smooths round a closed drape, 'edge' smooths its ends against themselves."""
    a = np.array(a, float)
    for _ in range(passes):
        b = 0.25 * _shift(a, 1, axis, mode) + 0.5 * a + 0.25 * _shift(a, -1, axis, mode)
        if mode == 'hold':
            ends = [0, a.shape[axis] - 1]
            np.put_along_axis(b, np.array(ends).reshape([-1 if i == axis else 1 for i in range(a.ndim)]),
                              np.take(a, ends, axis=axis), axis=axis)
        a = b
    return a


def clearance(hull, reach=3, across='edge'):
    """The least a drape lies out from its middle, rows by columns, to clear what it covers: `hull` widened `reach`
    rows and columns round and smoothed within that widening, so it spans a body's hollows and bumps as cloth does
    and never dips below any point it widened over. `across` is how its columns end ('wrap' round a closed drape)."""
    c = np.array(hull, float)
    for _ in range(reach):
        c = np.maximum.reduce([_shift(c, 1, 0, 'edge'), c, _shift(c, -1, 0, 'edge')])
        c = np.maximum.reduce([_shift(c, 1, 1, across), c, _shift(c, -1, 1, across)])
    return blur(blur(c, reach, 0), reach, 1, across)


def hull_reach(pts2, centre, th):
    """How far from `centre` along each direction `th` a point must lie to be outside the convex hull of 2D points
    `pts2`: where the ray leaves the hull, or 0 where it never meets it (a centre may lie outside the hull)."""
    from scipy.spatial import ConvexHull
    try:
        poly = pts2[ConvexHull(pts2).vertices]
    except Exception:   # a slice too thin to span an area
        return np.zeros(len(th))
    a, e = poly, np.roll(poly, -1, axis=0) - poly
    d = np.stack([np.cos(th), np.sin(th)], axis=1)
    rel = a - centre
    den = d[:, None, 0] * (-e[None, :, 1]) - d[:, None, 1] * (-e[None, :, 0])
    with np.errstate(divide='ignore', invalid='ignore'):
        t = (rel[None, :, 0] * (-e[None, :, 1]) - rel[None, :, 1] * (-e[None, :, 0])) / den
        s = (d[:, None, 0] * rel[None, :, 1] - d[:, None, 1] * rel[None, :, 0]) / den
    t = np.where((s >= -1e-6) & (s <= 1 + 1e-6) & np.isfinite(t), t, -np.inf)
    return np.maximum(t.max(axis=1), 0.0)


class Frame:
    """The way a drape hangs this frame: `down` the way it falls, `up` against it, and two axes across it (`x` the
    body's right to left, `y` its front to back), from the joints' world matrices."""

    def __init__(self, W):
        pelvis, chest = np.array(W['pelvis']), np.array(W['chest'])
        body_up = _unit(chest[:3, 3] - pelvis[:3, 3])
        world_up = np.array([0.0, 0.0, 1.0])
        stand = np.clip((body_up @ world_up - 0.35) / 0.4, 0.0, 1.0)   # upright: cloth falls down the world
        self.stand = float(stand)   # 1 standing, 0 lying: lying, cloth settles on the legs and the ground
        self.up = _unit(stand * world_up + (1 - stand) * body_up)
        back = chest[:3, :3] @ np.array([0.0, 1.0, 0.0])   # the chest's back, its rest +Y
        self.y = _unit(back - self.up * (back @ self.up))
        self.x = np.cross(self.y, self.up)

    def to2(self, p, origin):
        q = p - origin
        return np.stack([q @ self.x, q @ self.y], axis=1), q @ self.up


class Drape:
    """A drape's grid, its object and its materials. `rows` stations from its top to its hem, `cols` directions round
    it, `span` the directions it covers (radians round from the body's right through its back; a full turn closes it),
    `make(W, fighter)` its outer surface this frame (rows, cols, 3) and the way out at each point."""

    def __init__(self, name, mats, rows, cols, closed, thick=0.003, slots=(0, 5), border=(0, 0, 0)):
        """`border` (top rows, foot rows, edge columns) drawn in the hem's cloth (slot 1): a cloak's turned edges."""
        import bpy
        self.name, self.rows, self.cols, self.closed, self.thick = name, rows, cols, closed, thick
        top_b, foot_b, edge_b = border
        banded = lambda r, k: r < top_b or r >= rows - 1 - foot_b or (not closed and (k < edge_b or k >= cols - 1 - edge_b))   # noqa: E731
        n = rows * cols
        cw = cols if closed else cols - 1
        at = lambda r, k: r * cols + (k % cols)   # noqa: E731
        faces, mat = [], []
        for r in range(rows - 1):
            for k in range(cw):
                a, b, c, d = at(r, k), at(r, k + 1), at(r + 1, k + 1), at(r + 1, k)
                faces.append((a, d, c, b)); mat.append(1 if banded(r, k) else slots[0])   # the cloth, outside
                faces.append((a + n, b + n, c + n, d + n)); mat.append(slots[1])   # its lining
        for r in (0, rows - 1):
            for k in range(cw):
                a, b = at(r, k), at(r, k + 1)
                faces.append((a, b, b + n, a + n) if r == 0 else (a, a + n, b + n, b)); mat.append(slots[0])
        if not closed:
            for k in (0, cols - 1):
                for r in range(rows - 1):
                    a, b = at(r, k), at(r + 1, k)
                    faces.append((a, a + n, b + n, b) if k == 0 else (a, b, b + n, a + n)); mat.append(slots[0])
        self.faces = faces
        me = bpy.data.meshes.new(name)
        me.from_pydata(np.zeros((2 * n, 3)).tolist(), [], faces)
        for m in mats:
            me.materials.append(m)
        me.polygons.foreach_set('material_index', mat)
        me.polygons.foreach_set('use_smooth', [True] * len(faces))
        me.update()
        self.me = me
        self.ob = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(self.ob)
        rest = me.attributes.new('rest', 'FLOAT_VECTOR', 'POINT')   # the patterns read it: here, the grid's own
        uv = np.zeros((2 * n, 3), np.float32)
        rr, kk = np.divmod(np.arange(n), cols)
        uv[:n, 0], uv[:n, 2] = kk / cols * 1.2, -rr / rows * 1.0   # about metres round it and down it, as a shell's
        uv[n:] = uv[:n]
        rest.data.foreach_set('vector', uv.ravel())
        self.verts = np.zeros((2 * n, 3))

    def set(self, outer, out):
        """Lay the drape's outer surface `outer` (rows, cols, 3) and its lining `thick` in along `out`."""
        o = outer.reshape(-1, 3)
        inner = o - out.reshape(-1, 3) * self.thick
        self.verts = np.concatenate([o, inner])
        self.me.vertices.foreach_set('co', self.verts.ravel())
        self.me.update()

    def triangles(self):
        """The drape's triangles as they stand: (vertices, triangles, slot a triangle) for the fitter's raster."""
        t, s = [], []
        mats = list(self.me.polygons)
        for face, poly in zip(self.faces, mats):
            for j in range(1, len(face) - 1):
                t.append((face[0], face[j], face[j + 1]))
                s.append(poly.material_index)
        return self.verts, np.array(t), np.array(s)


ARM = (1, 2)   # anatomy.PIECES' arms
FEET_Z = 0.22   # at rest, the top of a shoe: only a skirt's stations below it hang clear of the feet
UPPER_ARM_Z = 1.2   # at rest, above the elbow
SHOULDER_CAP_Z = 1.40   # at rest, the shoulders' caps: a cloak lies over them
FALL_OFF = 1.4   # how steeply cloth falls past what holds it up: a cloak's top off a shoulder's edge (rise over run)
SHOULDERS = 0.18   # the share of a cloak's length down to below the shoulders' caps: the rows that lie on them


def arm_points(fighter, side, names=None, rigid=()):
    """The posed points of one arm alone (the vertices of its skins, those named or every one, that are mostly that
    arm's), and of the rigid parts named `rigid` that the forearm and the hand carry (a gauntlet)."""
    from body import coords
    k = 1 if side == 'L' else 2
    pts = []
    for ob in getattr(fighter, 'hands', {}).get(side, {}).values():   # the hand as it shows, a fist or open
        if not ob.hide_render:
            M = np.array(ob.matrix_world)
            pts.append(coords(ob.data) @ M[:3, :3].T + M[:3, 3])
    for ob, joint in fighter.parts:
        if rigid and joint in (f'farm_{side}', f'hand_{side}') and ob.name.startswith(tuple(rigid)) and not ob.hide_render:
            M = np.array(ob.matrix_world)
            pts.append(coords(ob.data) @ M[:3, :3].T + M[:3, 3])
    for sk in fighter.skins:
        if names is not None and sk.ob.name.split('.')[0] not in names:
            continue
        co = coords(sk.me)
        if sk.alpha is not None and len(sk.alpha) == len(co):
            pts.append(co[sk.alpha[:, k] > 0.5])
    return np.concatenate(pts) if pts else np.zeros((0, 3))


def posed_points(fighter, names=None, rigid=(), arms='none', feet=True, below=None):
    """The posed points the cloth hangs over: the body's skins (those named, or every one) and the rigid parts whose
    names start with `rigid`, all in the world as they stand. `arms`: 'none' leaves the arms out (a skirt hangs from
    the hips, the hands swing outside it), 'upper' keeps them above the elbow (a cloak lies over the shoulders and the
    upper arms), 'all' keeps them. `below`: only what lies below that height at rest (a skirt hangs over the hips and
    the legs, never over a torso leaning out over it)."""
    from body import coords
    pts = []
    for sk in fighter.skins:
        if names is not None and sk.ob.name.split('.')[0] not in names:
            continue
        co = coords(sk.me)
        if sk.alpha is not None and len(sk.alpha) == len(co):
            arm = sk.alpha[:, list(ARM)].sum(axis=1) > 0.5
            keep = np.ones(len(co), bool) if feet else ~(sk.alpha[:, [6, 7]].sum(axis=1) > 0.5)
            if arms != 'all':
                above = {'none': np.inf, 'caps': SHOULDER_CAP_Z, 'upper': UPPER_ARM_Z}[arms]
                keep &= ~arm | (sk.rest[:, 2] > above)
            if below is not None:
                keep &= sk.rest[:, 2] < below
            co = co[keep]
        pts.append(co)
    # the armour a drape hangs over: a skirt the body's own (never what the arms carry), a cloak the shoulders' too
    body = ('pelvis', 'spine', 'chest', 'thigh_L', 'thigh_R', 'shin_L', 'shin_R', 'foot_L', 'foot_R')
    carried = {'none': body, 'caps': body + ('clav_L', 'clav_R'),
               'upper': ('pelvis', 'spine', 'chest', 'thigh_L', 'thigh_R', 'shin_L', 'shin_R', 'foot_L', 'foot_R',
                         'clav_L', 'clav_R', 'uarm_L', 'uarm_R'),
               'all': None}[arms]
    if below is not None and carried is not None:   # under a skirt: the hips' armour and the legs', never the chest's
        carried = tuple(j for j in carried if j != 'chest')
    for ob, joint in fighter.parts:
        if carried is not None and joint not in carried:
            continue
        if rigid and ob.name.startswith(tuple(rigid)):   # drawn or not: an envelope's armour is never drawn
            M = np.array(ob.matrix_world)
            co = coords(ob.data)
            pts.append(co @ M[:3, :3].T + M[:3, 3])
    return np.concatenate(pts) if pts else np.zeros((0, 3))


def _folds(th, count, phase, depth, seed=0.0):
    """Folds round a drape: broad ridges and sharper valleys, never two alike, as a share of its radius (never below
    its line: they only stand out)."""
    w = 0.6 * np.sin(th * count + phase) + 0.3 * np.sin(th * (count * 0.53) + 1.7 + seed) + 0.25 * np.sin(th * 2.3 + seed * 3)
    return depth * (0.5 + 0.5 * np.tanh(1.6 * w))


class Skirt(Drape):
    """A skirt round the legs: from `top` (a height at rest on the hips or the waist) down to `hem` (a height at rest),
    laid round the hull of the legs and the hips (and whatever `over` names) at each station, eased by `ease` at its top
    and flaring by `flare` toward its hem, folded `folds` times round. `span` (radians each side of the front, or None
    all round) leaves it open: a tabard's panels, a split skirt."""

    def __init__(self, name, mats, top, hem, ease=0.012, flare=0.12, folds=12, fold_depth=0.18, rows=18, cols=72,
                 over=None, rigid=('armour_',), panels=None, thick=0.003, cinch=None, fall=0.95):
        """`cinch`: its ease at the top, drawn in by a belt or a cord, opening to `ease` a little below. `fall`: how
        far each row may draw in under the row above, below whatever pushed it out (a heavy cloth falls in sooner)."""
        self.top, self.hem, self.ease, self.flare, self.cinch, self.fall = top, hem, ease, flare, cinch, fall
        self.fold_n, self.fold_depth, self.over, self.rigid = folds, fold_depth, over, rigid
        self.panels = panels   # [(from, to)] radians round from the front, the parts of the round the cloth covers
        if panels:
            lo = min(a for a, _ in panels)
            hi = max(b for _, b in panels)
            self.th = np.linspace(lo, hi, cols)
        else:
            self.th = np.linspace(0, TAU, cols, endpoint=False)
        super().__init__(name, mats, rows, cols, panels is None, thick)

    def update(self, W, fighter):
        F = Frame(W)
        pelvis = np.array(W['pelvis'])[:3, 3]
        top = pelvis + F.up * (self.top - 0.97)   # the pelvis joint stands at 0.97 at rest
        # what lies under it: the hips and the legs below its own top, never a torso leaning out over it
        below = self.top + 0.04
        pts = posed_points(fighter, self.over, self.rigid, arms='none', feet=False, below=below)
        q2, h = F.to2(pts, top)
        # the feet only at an ankle-length hem: a hem clears the shoe, a heel lifted behind a robe does not tent it
        everything = posed_points(fighter, self.over, self.rigid, arms='none', below=below)
        f2, fh = F.to2(everything, top)
        rows, cols = self.rows, self.cols
        grid = np.zeros((rows, cols, 3))
        outv = np.zeros((rows, cols, 3))
        th = self.th + (-math.pi / 2 if self.panels else 0.0)   # panels measured from the front
        across = 'hold' if self.panels else 'wrap'
        T = np.arange(rows) / (rows - 1)
        D = (self.top - self.hem) * T
        ankle = (self.top - D) < FEET_Z
        SL = [(f2 if a else q2)[np.abs((fh if a else h) + d) < 0.02 + 0.01 * t] for t, d, a in zip(T, D, ankle)]
        # the middle it is laid round: each slice's, smoothed down it, so it wanders less than the legs under it and
        # never jumps from one station to the next
        C = np.zeros((rows, 2))
        for i, sl in enumerate(SL):
            C[i] = sl.mean(axis=0) if len(sl) else (C[i - 1] if i else np.zeros(2))
        C = blur(C, 6, 0)
        HULL = np.array([hull_reach(sl, c, th) if len(sl) >= 3 else np.zeros(cols) for sl, c in zip(SL, C)])
        ease = np.full(rows, self.ease)
        if self.cinch is not None:
            u = np.clip(T / 0.18, 0.0, 1.0)
            ease = self.cinch + (self.ease - self.cinch) * (u * u * (3 - 2 * u))
        HULL = HULL + ease[:, None] * (0.5 + 0.5 * F.stand)
        # lying, it settles: no flare, its folds shallow, its hem closing round the ankles
        R = HULL + self.flare * T[:, None] ** 1.4 * F.stand
        for i in range(1, rows):   # hangs down from the row above: never pulled in faster than cloth falls
            R[i] = np.maximum(R[i], R[i - 1] * (self.fall if F.stand > 0.5 else 0.9))
        # its waist hugs the waist: the top rows are neither widened nor smoothed toward the hips below them
        w = np.clip(T / 0.3, 0.0, 1.0)[:, None]
        w = w * w * (3 - 2 * w)
        clear = clearance(HULL, 2, across)
        clear = HULL + (clear - HULL) * w
        R = np.maximum(R, clear)
        R = np.maximum(R + (blur(R, 3, 0, 'hold') - R) * w, clear)
        R = np.maximum(blur(R, 3, 1, across), clear)
        CAP = self._arms(fighter, F, top, T, D, C, th, clear)
        R = np.minimum(R, CAP)
        for i in range(rows):
            t, d, c, r = T[i], D[i], C[i], R[i]
            # its folds: soft, broad and uneven, deepening toward the hem, never sharp enough to star it
            w = ripple(th + 0.25 * np.sin(th * 3 + t * 2), self.fold_n, self.top * 11 + self.hem * 5)
            fr = np.minimum(r * (1 + self.fold_depth * 0.85 * t ** 1.2 * w * (0.3 + 0.7 * F.stand)), CAP[i])
            p2 = c + np.stack([np.cos(th), np.sin(th)], axis=1) * fr[:, None]
            grid[i] = top + np.outer(p2[:, 0], F.x) + np.outer(p2[:, 1], F.y) - F.up * d
            if F.stand < 0.5:   # lying: the cloth under the legs lies on the ground, never through it
                grid[i, :, 2] = np.maximum(grid[i, :, 2], 0.004)
            outv[i] = np.outer(np.cos(th), F.x) + np.outer(np.sin(th), F.y)
        self.set(grid, outv)


    def _arms(self, fighter, F, top, T, D, C, th, clear, gap=0.007):
        """How far out the skirt may lie in each direction at each station: just inside an arm hanging beside it, so a
        hand lies against the skirt and never in it, wherever the arm lies outside the legs it covers (a hand on the
        thigh cannot be cleared); without bound elsewhere."""
        cap = np.full((len(T), len(th)), np.inf)
        arms = np.concatenate([arm_points(fighter, s, self.over) for s in 'LR'])
        if not len(arms):
            return cap
        q2, h = F.to2(arms, top)
        for i, (t, d) in enumerate(zip(T, D)):
            sl = q2[np.abs(h + d) < 0.02 + 0.01 * t] - C[i]
            if len(sl) < 3:
                continue
            rho, phi = np.hypot(sl[:, 0], sl[:, 1]), np.arctan2(sl[:, 1], sl[:, 0])
            near = np.abs((phi[None, :] - th[:, None] + math.pi) % TAU - math.pi) < 0.05 / np.maximum(rho, 0.05)[None, :] + 0.08
            inner = np.where(near, rho[None, :], np.inf).min(axis=1) - gap
            cap[i] = np.where(inner > clear[i] + 0.004, inner, np.inf)
        return cap


class Cloak(Drape):
    """A cloak hung from the shoulders. Its top is a collar round the neck, open a hand's width at the throat where its
    clasp closes it, lying on the shoulders down to their caps and falling off past their edges, as Daggerfall's
    cloaks lie; an arm raised comes out from under it. Below them it is thrown back and falls behind the body to `hem`
    (a height at rest), between the shoulder blades, so the arms swing beside it, and rides over an arm swung back
    into it. At each station it lies round the hull of what it covers, `ease` off it and flaring by `flare` toward the
    hem. Its folds are its own: a few broad uneven folds falling from the shoulder blades and deepening. Its edges are
    turned (the hem's cloth)."""

    def __init__(self, name, mats, hem=0.42, ease=0.012, flare=0.015, folds=7, fold_depth=0.12, span=0.95, rows=46,
                 cols=80, over=None, rigid=('armour_',), thick=0.004, collar=math.pi - 0.3, seed=1.1):
        self.hem, self.ease, self.flare, self.fold_n, self.fold_depth = hem, ease, flare, folds, fold_depth
        self.span, self.collar, self.over, self.rigid, self.seed = span, collar, over, rigid, seed
        self.corners = None
        self.collar_ring = None   # its collar's row as it stands, and each point's way round the neck: the hood's seam
        super().__init__(name, mats, rows, cols, False, thick, border=(1, 1, 2))

    def update(self, W, fighter):
        F = Frame(W)
        neck = np.array(W['neck'])[:3, 3]
        pts = posed_points(fighter, self.over, self.rigid, arms='caps', feet=False)   # the back, the shoulders' caps
        if getattr(self, 'clear', None) is not None:   # and a full skirt's widest, which it hangs clear of
            self.clear.update(W, fighter)
            pts = np.concatenate([pts, self.clear.verts[:self.clear.rows * self.clear.cols]])
        q2, h = F.to2(pts, neck)
        top_h = 0.02   # the collar stands round the neck a little above its joint
        length = (1.5 - self.hem) + top_h
        rows, cols = self.rows, self.cols
        grid, outv = np.zeros((rows, cols, 3)), np.zeros((rows, cols, 3))
        k = np.linspace(-1, 1, cols)
        # how it moves: the stride's reach (the thighs' swing apart) billows it back, their difference sways it
        P = np.linalg.inv(np.array(W['pelvis']))
        swing = []
        for s in 'LR':
            hip, knee = (P @ np.array(W[f'thigh_{s}']))[:3, 3], (P @ np.array(W[f'shin_{s}']))[:3, 3]
            dd = knee - hip
            swing.append(math.atan2(-dd[1], -dd[2]))
        reach, sway = abs(swing[0] - swing[1]), swing[0] - swing[1]
        free_at = 0.3   # below here it hangs free: a curtain from the shoulder blades, clear of the legs
        # first each row's station and the slice of the body there, and the middle the cloth is laid round: the
        # slice's, smoothed down the cloth (a slice's middle jumps as it meets an arm or a plate's edge), and held below
        # the shoulder blades, where the cloth hangs straight down and no longer follows the body in to the legs
        T = np.arange(rows) / (rows - 1)
        D = -top_h + length * T ** 1.3
        SL = [q2[np.abs(h + d) < 0.016 + 0.016 * t] for t, d in zip(T, D)]
        C = np.zeros((rows, 2))
        for i, sl in enumerate(SL):
            C[i] = sl.mean(axis=0) if len(sl) else (C[i - 1] if i else np.zeros(2))
        C = C[0] + (C - C[0]) * 0.5   # it hangs from the shoulders: its middle follows the body only so far
        held = int(np.searchsorted(T, free_at))
        C[held:] = C[held]
        C[:held + 1] = blur(C[:held + 1], 12, 0, 'hold')
        # then each row's directions round from one front edge to the other, and how far out it must be to clear
        # its sweep each side, row by row: a narrow collar all round but the throat, then over the tops of the
        # shoulders (thrown back, its front edges along the collarbones), then behind the arms
        SPAN = np.zeros(rows)
        for i, t in enumerate(T):
            u = np.clip((t - 0.035) / 0.08, 0.0, 1.0)
            shoulder = 1.38
            span = self.collar + (shoulder - self.collar) * (u * u * (3 - 2 * u))
            # and from the shoulders it narrows slowly, an A-line down a third of its length, never a cape on a cloak
            u2 = np.clip((t - 0.1) / 0.34, 0.0, 1.0)
            SPAN[i] = span + (self.span - shoulder) * (u2 * u2 * (3 - 2 * u2))
        # below the shoulders each edge stops just short of its arm as it hangs, so the arms swing beside it and never
        # through it; an arm swung in behind the back it rides over instead
        sides = {}
        for s, sign in (('L', -1.0), ('R', 1.0)):
            pts_s = arm_points(fighter, s, self.over)
            q, hh = F.to2(pts_s, neck) if len(pts_s) else (np.zeros((0, 2)), np.zeros(0))
            lim = np.full(rows, np.inf)
            for i, (t, d) in enumerate(zip(T, D)):
                a = q[np.abs(hh + d) < 0.016 + 0.016 * t] - C[i]
                a = a[np.hypot(a[:, 0], a[:, 1]) < 0.4]
                if len(a):
                    off = sign * ((np.arctan2(a[:, 1], a[:, 0]) - math.pi / 2 + math.pi) % TAU - math.pi)
                    lim[i] = off[off > -0.2].min() - 0.07 if (off > -0.2).any() else np.inf
            below = np.clip((T - 0.2) / 0.1, 0.0, 1.0)   # the shoulders' caps it always covers
            edge = np.where(lim < 0.55, SPAN, np.minimum(SPAN, np.maximum(lim, 0.55)))   # an arm behind: ride
            edge = SPAN + (edge - SPAN) * below
            sides[s] = np.minimum(np.minimum(blur(edge, 3, 0), edge + 0.02), SPAN)
        arms = np.concatenate([arm_points(fighter, s, self.over) for s in 'LR'])
        aq, ah = F.to2(arms, neck) if len(arms) else (np.zeros((0, 2)), np.zeros(0))
        TH, HULL, ARM = [], [], []
        for i, (t, sl) in enumerate(zip(T, SL)):
            th = math.pi / 2 + k * np.where(k < 0, sides['L'][i], sides['R'][i])
            arm = aq[np.abs(ah + D[i]) < 0.016 + 0.016 * t] - C[i]
            # the arm in this slice, each point's reach and direction: read against the cloth once it is laid
            ARM.append((np.hypot(arm[:, 0], arm[:, 1]), np.arctan2(arm[:, 1], arm[:, 0])) if len(arm) else None)
            hull = hull_reach(sl, C[i], th) if len(sl) >= 3 else np.zeros(cols)
            TH.append(th), HULL.append(hull + self.ease * (0.5 + 0.5 * min(1.0, t * 4)))
        HULL = np.array(HULL)
        # then the cloth: never drawn in faster than it falls, a curtain below the shoulder blades, smooth down it and
        # across it, and everywhere clear of what it covers
        R = HULL.copy()
        curtain = None
        for i in range(1, rows):
            R[i] = np.maximum(R[i], R[i - 1] * 0.99)
            u = max(0.0, (T[i] - free_at) / (1 - free_at))
            if u > 0:
                if curtain is None:
                    curtain = R[i].copy()
                R[i] = np.maximum(R[i], curtain * (1 + 0.05 * u) + 0.006 * u)
        R = R + self.flare * np.array(T)[:, None] ** 1.3   # its flare toward the hem, laid on once
        clear = clearance(HULL)
        w = np.clip(T / 0.14, 0.0, 1.0)[:, None]   # the collar hugs the neck, not widened to the shoulders below it
        clear = HULL + (clear - HULL) * (w * w * (3 - 2 * w))
        R = np.maximum(R, clear)
        # smooth down it (a cloth falls in long lines, never in bands) and across it, and clear of all it covers
        R = np.maximum(blur(blur(R, 8, 0, 'hold'), 4, 1, 'hold'), clear)
        # never through an arm: an arm that meets it, it rides over, as a cloak lies over an arm swung back under it;
        # never tucked between the arm and the body, where the arm would show through a slit in it. The arm's inner
        # and outer reach along each direction, of the arm at the cloth alone (never a raised arm's length out to the
        # hand)
        lo, hi = np.full((rows, cols), np.inf), np.zeros((rows, cols))
        for i, got in enumerate(ARM):
            if got is None:
                continue
            rho, phi = got
            near = np.abs((phi[None, :] - TH[i][:, None] + math.pi) % TAU - math.pi) < 0.025
            near &= np.abs(rho[None, :] - R[i][:, None]) < 0.06
            lo[i] = np.where(near, rho[None, :], np.inf).min(axis=1)
            hi[i] = np.where(near, rho[None, :], 0.0).max(axis=1)
        gap = 0.01
        meets = (lo < R + gap) & (hi > R - gap) & (T >= SHOULDERS)[:, None]
        RIDE = clearance(np.where(meets, hi + gap, 0.0), 2)
        R = np.maximum(np.maximum(R, clear), RIDE)
        # over the shoulders and down to the shoulder blades it is no wider than the shoulders' joints: it hangs from
        # the neck and the tops of the shoulders, the caps outside it, never a yoke standing past them; an arm raised
        # from under it comes out from under it, never carrying the cloth along it like a board
        reach = max(np.hypot(*F.to2(np.array(W[f'uarm_{s}'])[None, :3, 3], neck)[0][0]) for s in 'LR') + 0.01
        plates = posed_points(fighter, (), self.rigid, arms='caps', feet=False)   # over armour, its shoulders' plates
        if len(plates):
            pq, ph = F.to2(plates, neck)
            pq = pq[ph > -0.2]
            if len(pq):   # it lies on them, as far out as they reach
                reach = max(reach, float(np.hypot(pq[:, 0], pq[:, 1]).max()) + self.ease)
        top = T < free_at
        R[top] = np.minimum(R[top], reach)
        CAP = np.where(lo > R + gap, lo - gap, 10.0)   # an arm just outside it: its folds stop short of the arm
        R[:, 0], R[:, -1] = R[:, 1], R[:, -2]
        # it lies on the shoulders: each point of its top rows rests on what is under it, never above it, and past a
        # shoulder's edge it falls away as cloth does, so it slopes from the neck over the caps and is never a flat
        # yoke standing out at the neck's height
        sup = (h > -0.32) & (h < 0.03)
        sq, sh = q2[sup], h[sup]
        lay = int(np.searchsorted(T, free_at))
        P2, DROP = np.zeros((rows, cols, 2)), np.zeros((rows, cols))
        for i in range(rows):
            t, d, c, th, r = T[i], D[i], C[i], TH[i], R[i]
            u = max(0.0, (t - free_at) / (1 - free_at))
            # a few broad folds falling from the shoulder blades, unchanged down the cloth but deepening, swaying a
            # little with the stride so no two frames fall alike; its collar smooth, where pleats would serrate its edge
            deep = self.fold_depth * t ** 1.25 * ripple(k * 3.2 + 0.25 * t + 0.3 * sway * u, self.fold_n / 2.0, self.seed)
            fr = np.minimum(r * (1 + deep), np.maximum(CAP[i], r))   # its folds never reach the arm
            p2 = c + np.stack([np.cos(th), np.sin(th)], axis=1) * fr[:, None]
            # straight down from where it leaves the back, slanting back with the stride: it falls, it does not bend
            P2[i] = p2 + np.array([0.03 * sway * u, (0.012 + 0.045 * reach) * u])
            DROP[i] = d + 0.008 * u ** 2 * (ripple(k * 2.1 + sway, 2.5, self.seed + 5) - 0.5)
            if i < lay and len(sq):
                dist = np.hypot(P2[i][:, None, 0] - sq[None, :, 0], P2[i][:, None, 1] - sq[None, :, 1])
                rest = (sh[None, :] - FALL_OFF * np.maximum(dist - 0.01, 0.0)).max(axis=1) + self.ease
                DROP[i] = np.maximum(DROP[i], -rest)
        # where it rests, smoothed across it and down it as cloth lies, never above what holds it up; then each row
        # below the one above it, wherever that one came to rest
        DROP[:lay] = np.maximum(blur(blur(DROP[:lay], 8, 1, 'hold'), 4, 0, 'hold'), DROP[:lay] - 0.004)
        for i in range(1, rows):
            DROP[i] = np.maximum(DROP[i], DROP[i - 1] + 0.004)
        for i in range(rows):
            th = TH[i]
            grid[i] = neck + np.outer(P2[i][:, 0], F.x) + np.outer(P2[i][:, 1], F.y) - np.outer(DROP[i], F.up)
            outv[i] = np.outer(np.cos(th), F.x) + np.outer(np.sin(th), F.y)
        self.corners = (grid[1, 0], grid[1, -1], F)
        self.collar_ring = (grid[2], math.pi / 2 + k * self.collar, F, neck)
        self.set(grid, outv)


class Hood(Drape):
    """A hood over the head, open at the face: roomy and round over the skull, its tail falling soft down the back of
    the neck, folds running from the crown, uneven and deeper on one side, its rim turned back round the face. Worn
    alone (a robe's) its cowl falls over the shoulders; on a cloak (`cloak`) its foot is sewn to the cloak's collar
    all round, so hood and cloak are one cloth. `skull` is the shaped skull's rest points."""

    def __init__(self, name, mats, skull, ease=0.026, tail=0.035, opening=0.82, rows=24, cols=56, thick=0.004,
                 cloak=None, neck=None, seed=2.3):
        from rig import rest
        self.head = np.array(rest('head'))
        c = skull.mean(axis=0)
        self.c = np.array([c[0], c[1] + 0.012, c[2] + 0.004])
        q = skull - self.c
        self.radii = np.array([np.abs(q[:, 0]).max() + ease * 1.15, np.abs(q[:, 1]).max() + ease,
                               np.abs(q[:, 2]).max() * 0.94 + ease * 0.8])
        self.tail, self.opening, self.cloak, self.seed = tail, opening, cloak, seed
        # on a garment (a robe's top), its foot is sewn to that garment's neckline: its highest edge
        self.neck, self.neck_loop = neck, None
        if neck is not None:
            loops = [lp for lp in getattr(neck, 'loops', []) if len(lp) > 8]
            self.neck_loop = max(loops, key=lambda lp: neck.rest[lp, 2].mean()) if loops else None
        self.needs = [neck.ob.name] if neck is not None else []   # the skins it is posed with
        # round the head from one side of the face round the back to the other: the face is -Y
        self.th = -math.pi / 2 + np.linspace(opening, TAU - opening, cols)
        super().__init__(name, mats, rows, cols, False, thick, border=(0, 0, 2))

    def _head_rows(self, H, rows):
        th = self.th
        lats = np.linspace(1.42, -0.62, rows)
        back = np.clip(np.sin(th), 0, 1)                 # 1 at the back of the head
        edge = np.clip(1 - np.abs(np.linspace(-1, 1, len(th))), 0, 1)   # 0 at the rim, 1 behind
        g, o = [], []
        for lat in lats:
            s = (1.42 - lat) / 2.04                         # 0 at the crown, 1 at the jaw
            p = np.stack([np.cos(lat) * np.cos(th), np.cos(lat) * np.sin(th), np.full(len(th), math.sin(lat))], axis=1)
            roomy = 1 + 0.07 * np.clip(-lat / 0.6, 0, 1) + 0.05 * back * np.clip((0.4 - lat) / 1.0, 0, 1)
            p = p * self.radii * roomy[:, None]
            fall = back ** 3 * np.clip((lat - 0.2) / 1.0, 0, 1)   # its tail, gathered behind and falling soft
            p[:, 1] += self.tail * fall
            p[:, 2] -= self.tail * 0.6 * fall * np.clip((1.2 - lat) / 0.6, 0, 1)
            out = p / np.maximum(np.linalg.norm(p, axis=1, keepdims=True), 1e-9)
            fold = 0.011 * s ** 1.2 * edge * ripple(th + 0.3 * s, 6.0, self.seed) * (0.6 + 0.4 * np.cos(th - 1.1))
            lip = np.zeros(len(th))
            lip[:2], lip[-2:] = 0.006, 0.006   # the rim turned back round the face
            p = p + out * (fold + lip)[:, None]
            g.append((self.c + p - self.head) @ H[:3, :3].T + H[:3, 3])
            o.append(out @ H[:3, :3].T)
        return np.array(g), np.array(o)

    def update(self, W, fighter):
        H = np.array(W['head'])
        neck = np.array(W['neck'])[:3, 3]
        rows, cols = self.rows, self.cols
        F = Frame(W)
        foot = 6
        head, hout = self._head_rows(H, rows - foot)
        grid, outv = np.zeros((rows, cols, 3)), np.zeros((rows, cols, 3))
        grid[:rows - foot], outv[:rows - foot] = head, hout
        last = head[-1]
        ring = last - neck
        flat = ring - F.up * (ring @ F.up)[:, None]
        way = flat / np.maximum(np.linalg.norm(flat, axis=1, keepdims=True), 1e-9)
        collar = None
        if self.cloak is not None and self.cloak.collar_ring is not None:   # sewn to the cloak's collar
            collar = self.cloak.collar_ring[0]
        elif self.neck_loop is not None:   # sewn to the garment's neckline, as it stands
            from body import coords
            collar = coords(self.neck.me)[self.neck_loop]
        if collar is not None:
            # each column meets the collar where it lies round the neck
            q = collar - neck
            ang_c = np.arctan2(q @ F.y, q @ F.x)
            ang_h = np.arctan2(flat @ F.y, flat @ F.x)
            order = np.argsort(ang_c)
            seam = np.stack([np.interp(ang_h, ang_c[order], collar[order, k], period=TAU) for k in range(3)], axis=1)
            seam = seam + way * 0.004 - F.up * 0.004   # its foot laid over the collar's top, outside it
            for j in range(foot):
                s = (j + 1) / foot
                e = s * s * (3 - 2 * s)
                grid[rows - foot + j] = last + (seam - last) * e + way * 0.01 * math.sin(s * math.pi)
                outv[rows - foot + j] = way
        else:
            # alone, its cowl spreads over the shoulders round the neck, hanging down the world in uneven folds
            for j in range(foot):
                s = (j + 1) / foot
                folds = 0.012 * s * ripple(self.th + 0.5 * s, 9.0, self.seed + 1)
                grid[rows - foot + j] = last + flat * (0.42 * s) + way * folds[:, None] - F.up * (0.05 * s)
                outv[rows - foot + j] = way
        self.set(grid, outv)


class Clasp(Drape):
    """A cloak's clasp at the throat: a gilt boss at each of its front corners and a cord between them across the
    chest, drawn each frame from where the cloak hangs (`cloak`)."""

    def __init__(self, name, mats, cloak, rows=10, cols=6):
        self.cloak = cloak
        super().__init__(name, [mats[3]] + list(mats[1:]), rows, cols, True, 0.002, slots=(0, 0))

    def update(self, W, fighter):
        a, b, F = self.cloak.corners
        rows, cols = self.rows, self.cols
        grid, outv = np.zeros((rows, cols, 3)), np.zeros((rows, cols, 3))
        fwd = -F.y
        for i in range(rows):
            t = i / (rows - 1)
            c = (a + (b - a) * t + fwd * (0.006 + 0.008 * math.sin(t * math.pi))
                 - F.up * 0.012 * math.sin(t * math.pi))   # a short cord across the throat, sagging a little
            rad = 0.003 + 0.009 * max(0.0, 1 - min(t, 1 - t) * 8)                      # a boss at each end
            u, w = F.up, fwd
            ring = np.array([c + rad * (math.cos(q) * u + math.sin(q) * w) for q in np.linspace(0, TAU, cols, endpoint=False)])
            grid[i] = ring
            outv[i] = (ring - c) / max(rad, 1e-9)
        self.set(grid, outv)


class Fur(Drape):
    """A fur mantle over a cloak's shoulders, as Daggerfall's formal cloak wears one: thick, soft fur round the neck
    and down over the shoulders' caps, lying on the cloak's top and swelling and thinning in a few lumps. Tufts finer
    than a pixel only speckle, as the armour's fur shows (armourkit.py `fleece`)."""

    def __init__(self, name, mats, cloak, rows=7, cols=150):
        self.cloak = cloak
        rng = np.random.default_rng(5)
        self.lumps, self.phase = int(rng.integers(4, 7)), rng.uniform(0.0, TAU)
        super().__init__(name, [mats[7]] + list(mats[1:]), rows, cols, False, 0.004, slots=(0, 0))

    def update(self, W, fighter):
        g = self.cloak.verts[:self.cloak.rows * self.cloak.cols].reshape(self.cloak.rows, self.cloak.cols, 3)
        F = Frame(W)
        neck = np.array(W['neck'])[:3, 3]
        rows, cols = self.rows, self.cols
        k = np.linspace(0, self.cloak.cols - 1, cols).astype(int)
        grid, outv = np.zeros((rows, cols, 3)), np.zeros((rows, cols, 3))
        swell = 1.0 + 0.2 * np.sin(self.lumps * np.linspace(0.0, TAU, cols) + self.phase)
        for i in range(rows):
            t = i / (rows - 1)
            base = g[min(int(t * 8), self.cloak.rows - 1), k]
            o = base - neck
            o = o - F.up * (o @ F.up)[:, None]
            o /= np.maximum(np.linalg.norm(o, axis=1, keepdims=True), 1e-9)
            puff = 0.042 * math.sin(t * math.pi) ** 0.7 * swell
            grid[i] = base + o * puff[:, None] + F.up * 0.012 * (1 - t)
            outv[i] = o
        self.set(grid, outv)


class Bell(Drape):
    """A sleeve belling from the elbow (a robe's, a kimono's): rings round the forearm from `start` (a height at rest
    on the upper arm) for `length` down it, widening toward the cuff and sagging down the world under their weight,
    their folds deepening; the forearm and the hand always inside."""

    def __init__(self, name, mats, side, start=1.24, length=0.32, ease=0.018, flare=0.07, rows=12, cols=36):
        self.side, self.start, self.length, self.ease, self.flare = side, start, length, ease, flare
        super().__init__(name, mats, rows, cols, True, 0.003, border=(0, 1, 0))

    def update(self, W, fighter):
        from rig import rest
        s = self.side
        U, Fa, Hd = (np.array(W[j]) for j in (f'uarm_{s}', f'farm_{s}', f'hand_{s}'))
        joints = [U[:3, 3], Fa[:3, 3], Hd[:3, 3]]
        rest_z = [rest(f'uarm_{s}')[2], rest(f'farm_{s}')[2], rest(f'hand_{s}')[2]]
        F = Frame(W)
        rows, cols = self.rows, self.cols
        grid, outv = np.zeros((rows, cols, 3)), np.zeros((rows, cols, 3))
        th = np.linspace(0, TAU, cols, endpoint=False)
        pts = arm_points(fighter, s, getattr(self, 'over', None), getattr(self, 'rigid', ()))
        for i in range(rows):
            t = i / (rows - 1)
            z = self.start - self.length * t
            # the point on the arm's line at this height at rest, and its way along the arm
            if z >= rest_z[1]:
                u = (rest_z[0] - z) / (rest_z[0] - rest_z[1])
                c, way = joints[0] + (joints[1] - joints[0]) * u, joints[1] - joints[0]
            else:
                u = min((rest_z[1] - z) / (rest_z[1] - rest_z[2]), 1.0)
                c, way = joints[1] + (joints[2] - joints[1]) * u, joints[2] - joints[1]
            way = _unit(way)
            a = _unit(np.cross(way, F.up) if abs(way @ F.up) < 0.95 else np.cross(way, F.x))
            b = np.cross(way, a)
            near = pts[np.abs((pts - c) @ way) < 0.02]
            q = near - c
            arm_r = np.linalg.norm(q - np.outer(q @ way, way), axis=1)
            # the arm's own girth here: a bent forearm lying beside the upper arm is no part of it
            own = arm_r < 0.095   # a sleeve over a clothed arm stands out to here
            ease = 0.002 + (self.ease - 0.002) * min(1.0, t / 0.3)   # sewn to the sleeve at its top, then belling
            base = min(np.percentile(arm_r[own], 96) if own.sum() > 8 else 0.045, 0.06) + ease
            if own.sum() > 8:   # and clear of the arm's outline, and of the sleeve under it, every way round
                base = np.maximum(base, hull_reach(np.stack([q[own] @ a, q[own] @ b], axis=1), np.zeros(2), th) + 0.008)
            r = base + self.flare * t ** 1.2 * (0.35 + 0.65 * F.stand)   # lying, it settles on the arm
            fold = 1 + 0.14 * t * ripple(th + 0.4 * t, 7.0, 3.3 + (self.side == 'L'))
            ring = c + (np.outer(np.cos(th), a) + np.outer(np.sin(th), b)) * (r * fold)[:, None]
            # it sags: the cloth below the arm falls away from it toward the ground
            down = np.array([0.0, 0.0, 1.0])   # it sags toward the ground, whichever way the body lies
            low = np.clip(-(np.cos(th)[:, None] * a + np.sin(th)[:, None] * b) @ down, 0, 1)
            ring = ring - np.outer(low * 0.06 * t ** 1.5, down)
            ring[:, 2] = np.maximum(ring[:, 2], 0.004)
            grid[i] = ring
            outv[i] = np.outer(np.cos(th), a) + np.outer(np.sin(th), b)
        self.set(grid, outv)


class Tails(Drape):
    """A cord's knot at the waist and its two ends hanging from it (a robe's rope belt), each end down the world from
    the knot to `length`, swinging a little with the hips, a tassel at each foot. Laid from the pelvis as it stands:
    `at` the knot's place at rest (the belt's front), `side` how far apart the ends hang."""

    def __init__(self, name, mats, at=(0.03, -0.13, 1.1), length=0.32, radius=0.006, side=0.03, rows=14, cols=8):
        from rig import rest
        self.at, self.length, self.radius, self.side = np.array(at), length, radius, side
        self.pelvis = np.array(rest('pelvis'))
        self.rows1 = rows
        super().__init__(name, mats, rows * 2 + 2, cols, True, 0.002, slots=(6, 6))

    def update(self, W, fighter):
        P = np.array(W['pelvis'])
        F = Frame(W)
        knot = (self.at - self.pelvis) @ P[:3, :3].T + P[:3, 3]
        fwd = _unit(-F.y)
        th = np.linspace(0, TAU, self.cols, endpoint=False)
        rows = []
        for k, s in enumerate((-1, 1)):
            for i in range(self.rows1):
                t = i / (self.rows1 - 1)
                c = (knot + F.x * s * self.side * (0.3 + 0.7 * t) + fwd * 0.01 * math.sin(t * 2.5)
                     - np.array([0.0, 0.0, 1.0]) * self.length * (0.8 + 0.2 * k) * t)
                c[2] = max(c[2], 0.004)
                rad = self.radius * (1.6 if i == 0 else 1.0) * (1.8 if t > 0.92 else 1.0)   # the knot; the tassel
                a, b = F.x, fwd
                rows.append(c + np.outer(np.cos(th), a) * rad + np.outer(np.sin(th), b) * rad)
            if k == 0:
                rows.append(rows[-1])   # the two ends' seam: collapsed between them
                rows.append(rows[0])
        grid = np.array(rows[:self.rows])
        outv = grid - grid.mean(axis=1, keepdims=True)
        outv /= np.maximum(np.linalg.norm(outv, axis=2, keepdims=True), 1e-9)
        self.set(grid, outv)


class Cord(Drape):
    """A cord round a drape (a robe's rope belt round its skirt's top): a thick twisted tube along that drape's row
    `row`, a little outside it."""

    def __init__(self, name, mats, under, row=1, radius=0.007, cols=8):
        self.under, self.row, self.radius = under, row, radius
        super().__init__(name, mats, under.cols, cols, True, 0.002, slots=(6, 6))

    def update(self, W, fighter):
        g = self.under.verts[:self.under.rows * self.under.cols].reshape(self.under.rows, self.under.cols, 3)
        line = g[self.row]
        c = line.mean(axis=0)
        out = line - c
        out[:, 2] = 0
        out /= np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-9)
        th = np.linspace(0, TAU, self.cols, endpoint=False)
        twist = np.arange(len(line)) * 1.3   # its strands twisted round it
        grid = np.array([p + o * self.radius * 1.2
                         + self.radius * (np.outer(np.cos(th + tw), o) + np.outer(np.sin(th + tw), [0, 0, 1.0]))
                         * (1 + 0.15 * np.cos(3 * (th + tw)))[:, None]
                         for p, o, tw in zip(line, out, twist)])
        outv = grid - grid.mean(axis=1, keepdims=True)
        outv /= np.maximum(np.linalg.norm(outv, axis=2, keepdims=True), 1e-9)
        self.set(grid, outv)
