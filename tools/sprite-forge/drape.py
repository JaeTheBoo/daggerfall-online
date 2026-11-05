"""Cloth that hangs free of the body - a skirt, a robe below the belt, a cloak - made again each frame from the body as
posed. At each station down the cloth it is laid round the outline of everything it hangs over there: the convex hull of
the posed body's points in that slice (and of whatever it is worn over, armour too), pushed out by its ease. So a
stepping knee pushes a robe forward, a trailing leg pushes a cloak back, and the cloth never cuts into what it covers.
Down the cloth the outline never narrows faster than cloth hangs, so a skirt drapes over a knee and down from it; its
folds only ever stand out from that line.

A skirt hangs round the legs from a height on the body; a cloak hangs behind the body from the shoulders, round the back
from one side to the other. Each hangs down the world when the body stands and along the body when it lies. Each is one
grid of rows and columns, two-faced: its cloth outside, its lining inside, its edges closed."""
import math

import numpy as np

TAU = 2 * math.pi


def _unit(v):
    v = np.asarray(v, float)
    return v / max(np.linalg.norm(v), 1e-12)


def hull_radius(pts2, centre, th):
    """The distance from `centre` to the convex hull of 2D points `pts2` along each direction `th`."""
    from scipy.spatial import ConvexHull
    if len(pts2) < 3:
        return np.full(len(th), 0.05)
    try:
        h = ConvexHull(pts2)
    except Exception:   # a slice too thin to span an area
        r = np.linalg.norm(pts2 - centre, axis=1).max()
        return np.full(len(th), r)
    poly = pts2[h.vertices]
    a, b = poly, np.roll(poly, -1, axis=0)
    d = np.stack([np.cos(th), np.sin(th)], axis=1)
    e = b - a
    rel = a - centre
    # centre + t d = a + s e: t and s from the 2x2 system for each direction and edge
    den = d[:, None, 0] * (-e[None, :, 1]) - d[:, None, 1] * (-e[None, :, 0])
    with np.errstate(divide='ignore', invalid='ignore'):
        t = (rel[None, :, 0] * (-e[None, :, 1]) - rel[None, :, 1] * (-e[None, :, 0])) / den
        s = (d[:, None, 0] * rel[None, :, 1] - d[:, None, 1] * rel[None, :, 0]) / den
    ok = (s >= -1e-6) & (s <= 1 + 1e-6) & (t > 0)
    t = np.where(ok, t, np.inf)
    r = t.min(axis=1)
    return np.where(np.isfinite(r), r, np.linalg.norm(pts2 - centre, axis=1).max())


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
FEET = (6, 7)   # and its bare feet
UPPER_ARM_Z = 1.2   # at rest, above the elbow


def arm_points(fighter, side, names=None, rigid=()):
    """The posed points of one arm alone (the vertices of its skins, those named or every one, that are mostly that
    arm's), and of the rigid parts named `rigid` that the forearm and the hand carry (a gauntlet)."""
    from body import coords
    k = 1 if side == 'L' else 2
    pts = []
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


def posed_points(fighter, names=None, rigid=(), arms='none'):
    """The posed points the cloth hangs over: the body's skins (those named, or every one) and the rigid parts whose
    names start with `rigid`, all in the world as they stand. `arms`: 'none' leaves the arms out (a skirt hangs from
    the hips, the hands swing outside it), 'upper' keeps them above the elbow (a cloak lies over the shoulders and the
    upper arms), 'all' keeps them."""
    from body import coords
    pts = []
    for sk in fighter.skins:
        if names is not None and sk.ob.name.split('.')[0] not in names:
            continue
        co = coords(sk.me)
        if sk.alpha is not None and len(sk.alpha) == len(co):
            arm = sk.alpha[:, list(ARM)].sum(axis=1) > 0.5
            keep = ~(sk.alpha[:, list(FEET)].sum(axis=1) > 0.5)   # a hem brushes the feet; they do not carry it
            if arms != 'all':
                keep &= ~arm if arms == 'none' else (~arm | (sk.rest[:, 2] > UPPER_ARM_Z))
            co = co[keep]
        pts.append(co)
    # the armour a drape hangs over: a skirt the body's own (never what the arms carry), a cloak the shoulders' too
    carried = {'none': ('pelvis', 'spine', 'chest', 'thigh_L', 'thigh_R', 'shin_L', 'shin_R', 'foot_L', 'foot_R'),
               'upper': ('pelvis', 'spine', 'chest', 'thigh_L', 'thigh_R', 'shin_L', 'shin_R', 'foot_L', 'foot_R',
                         'clav_L', 'clav_R', 'uarm_L', 'uarm_R'),
               'all': None}[arms]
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
                 over=None, rigid=('armour_',), panels=None, thick=0.003):
        self.top, self.hem, self.ease, self.flare = top, hem, ease, flare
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
        pts = posed_points(fighter, self.over, self.rigid, arms='none')
        q2, h = F.to2(pts, top)
        length = self.top - self.hem
        rows, cols = self.rows, self.cols
        grid = np.zeros((rows, cols, 3))
        outv = np.zeros((rows, cols, 3))
        th = self.th + (-math.pi / 2 if self.panels else 0.0)   # panels measured from the front
        prev_r, prev_c = None, None
        for i in range(rows):
            t = i / (rows - 1)
            d = length * t
            band = np.abs(h + d) < 0.02 + 0.01 * t
            sl = q2[band]
            c = sl.mean(axis=0) if len(sl) else (prev_c if prev_c is not None else np.zeros(2))
            if prev_c is not None:   # the cloth's centre wanders less than the legs under it
                c = prev_c + (c - prev_c) * 0.6
            r = hull_radius(sl, c, th) if len(sl) >= 3 else (prev_r if prev_r is not None else np.full(cols, 0.15))
            # lying, it settles: no flare, its folds shallow, its hem closing round the ankles
            r = r + self.ease * (0.5 + 0.5 * F.stand) + self.flare * t ** 1.4 * F.stand
            if prev_r is not None:   # hangs down from the row above: never pulled in faster than cloth falls
                r = np.maximum(r, prev_r * (0.97 if F.stand > 0.5 else 0.9))
            for _ in range(3):   # eased round between neighbours, so a stride does not stair its folds
                r = np.maximum(r, (r + np.roll(r, 1) + np.roll(r, -1)) / 3) if self.panels is None else r
            # its folds: soft, broad and uneven, deepening toward the hem, never sharp enough to star it
            w = (np.sin(th * self.fold_n + 0.8 * np.sin(th * 3 + t * 2)) * (0.75 + 0.25 * np.sin(th * 2.3 + 1.0))
                 + 0.3 * np.sin(th * (self.fold_n * 0.55) + 1.7))
            fr = r * (1 + self.fold_depth * 0.7 * t ** 1.2 * (0.5 + 0.5 * w / 1.3) * (0.3 + 0.7 * F.stand))
            p2 = c + np.stack([np.cos(th), np.sin(th)], axis=1) * fr[:, None]
            grid[i] = top + np.outer(p2[:, 0], F.x) + np.outer(p2[:, 1], F.y) - F.up * d
            if F.stand < 0.5:   # lying: the cloth under the legs lies on the ground, never through it
                grid[i, :, 2] = np.maximum(grid[i, :, 2], 0.004)
            o = np.outer(np.cos(th), F.x) + np.outer(np.sin(th), F.y)
            outv[i] = o
            prev_r, prev_c = r, c
        self.set(grid, outv)


class Cloak(Drape):
    """A cloak hung from the shoulders: its top over the shoulders and round the back of the neck, its sheet falling
    behind the body to `hem` (a height at rest), laid round the hull of the back, the upper arms and the legs at each
    station, `ease` off them and flaring by `flare` toward the hem, pleated `folds` times. It covers `span` radians
    each side of the back."""

    def __init__(self, name, mats, hem=0.42, ease=0.012, flare=0.035, folds=7, fold_depth=0.12, span=1.3, rows=30,
                 cols=72, over=None, rigid=('armour_',), thick=0.004, narrow=0.3):
        self.hem, self.ease, self.flare, self.fold_n, self.fold_depth = hem, ease, flare, folds, fold_depth
        self.span, self.over, self.rigid, self.narrow = span, over, rigid, narrow
        self.th = math.pi / 2 + np.linspace(-span, span, cols)   # from the body's right round its back to its left
        self.corners = None
        super().__init__(name, mats, rows, cols, False, thick, border=(1, 1, 2))

    def update(self, W, fighter):
        F = Frame(W)
        neck = np.array(W['neck'])[:3, 3]
        pts = posed_points(fighter, self.over, self.rigid, arms='none')   # it lies on the back and the shoulders' tops
        q2, h = F.to2(pts, neck)
        top_h = 0.015   # the cloak's top rounds the neck, a little above its joint, and slopes to the shoulders
        length = (1.5 - self.hem) + top_h
        rows, cols = self.rows, self.cols
        grid, outv = np.zeros((rows, cols, 3)), np.zeros((rows, cols, 3))
        prev_r, top_r = None, None
        c0 = None
        for i in range(rows):
            t = i / (rows - 1)
            d = -top_h + length * t ** 1.45
            band = np.abs(h + d) < 0.02 + 0.015 * t
            sl = q2[band]
            c = sl.mean(axis=0) if len(sl) else (c0 if c0 is not None else np.zeros(2))
            if c0 is None:
                c0 = c
            c = c0 + (c - c0) * 0.5   # the cloak hangs from the shoulders: its middle follows the body only so far
            # over the shoulders it wraps toward the front; below them it hangs behind the arms, between the shoulder
            # blades, so an arm swings beside it
            span = self.span * (1 - self.narrow * min(1.0, t * 3.0))
            th = math.pi / 2 + np.linspace(-span, span, cols)
            r = hull_radius(sl, c, th) if len(sl) >= 3 else (prev_r if prev_r is not None else np.full(cols, 0.2))
            r = r + self.ease * (0.4 + 0.6 * min(1.0, t * 4)) + self.flare * t ** 1.3
            if prev_r is not None:
                r = np.maximum(r, prev_r * 0.99)
            if top_r is None:
                top_r = r.copy()
            r = np.minimum(r, np.maximum(top_r, 0.1) + 0.05 + 0.12 * t)   # a stride pushes it back only so far
            r = (r + np.roll(r, 1) + np.roll(r, -1)) / 3
            r[0], r[-1] = r[1], r[-2]
            # its folds: close pleats gathered at the neck, opening into deep folds down the back, never two alike
            pleat = 0.014 * max(0.0, 1 - t * 6) * (0.5 + 0.5 * np.sin(th * 26))
            k = np.linspace(-1, 1, cols)
            # a few broad folds falling from the shoulder blades, uneven, deepening and wandering as they fall
            wave = (np.sin(k * self.fold_n * 1.6 + 0.9 * t) * (0.7 + 0.3 * np.sin(k * 2.3 + 1.0))
                    + 0.35 * np.sin(k * self.fold_n * 0.7 + 2.0 + 1.4 * t))
            deep = self.fold_depth * t ** 1.3 * (0.5 + 0.5 * wave / 1.35)
            fr = r * (1 + pleat + deep)
            p2 = c + np.stack([np.cos(th), np.sin(th)], axis=1) * fr[:, None]
            grid[i] = neck + np.outer(p2[:, 0], F.x) + np.outer(p2[:, 1], F.y) - F.up * d
            outv[i] = np.outer(np.cos(th), F.x) + np.outer(np.sin(th), F.y)
            prev_r = r
        self.corners = (grid[1, 0], grid[1, -1], F)
        self.set(grid, outv)


class Hood(Drape):
    """A hood over the head, open at the face: roomy and round over the skull, its tail falling soft down the back of
    the neck, folds running from the crown to the shoulders, its rim turned back round the face (its lining showing
    there), its cowl falling in folds over the shoulders. It rides the head and settles on the shoulders below it.
    `skull` is the shaped skull's rest points."""

    def __init__(self, name, mats, skull, ease=0.026, tail=0.035, opening=0.82, rows=22, cols=48, thick=0.004):
        from rig import rest
        self.head = np.array(rest('head'))
        c = skull.mean(axis=0)
        self.c = np.array([c[0], c[1] + 0.012, c[2] + 0.004])
        q = skull - self.c
        self.radii = np.array([np.abs(q[:, 0]).max() + ease * 1.15, np.abs(q[:, 1]).max() + ease,
                               np.abs(q[:, 2]).max() * 0.94 + ease * 0.8])
        self.tail, self.opening = tail, opening
        # round the head from one side of the face round the back to the other: the face is -Y
        self.th = -math.pi / 2 + np.linspace(opening, TAU - opening, cols)
        super().__init__(name, mats, rows, cols, False, thick, border=(0, 0, 2))

    def update(self, W, fighter):
        H = np.array(W['head'])
        neck = np.array(W['neck'])[:3, 3]
        rows, cols = self.rows, self.cols
        grid, outv = np.zeros((rows, cols, 3)), np.zeros((rows, cols, 3))
        F = Frame(W)
        cowl = 6
        lats = np.linspace(1.42, -0.82, rows - cowl)
        th = self.th
        back = np.clip(np.sin(th), 0, 1)                 # 1 at the back of the head
        edge = np.clip(1 - np.abs(np.linspace(-1, 1, len(th))) * 1.0, 0, 1)   # 0 at the rim, 1 behind
        for i, lat in enumerate(lats):
            s = (1.42 - lat) / 2.24                        # 0 at the crown, 1 at its foot
            p = np.stack([np.cos(lat) * np.cos(th), np.cos(lat) * np.sin(th), np.full(len(th), math.sin(lat))], axis=1)
            roomy = 1 + 0.08 * np.clip(-lat / 0.8, 0, 1) + 0.05 * back * np.clip((0.4 - lat) / 1.2, 0, 1)
            p = p * self.radii * roomy[:, None]
            # its tail: the crown's cloth gathered behind and falling soft down the back of the neck
            fall = back ** 3 * np.clip((lat - 0.2) / 1.0, 0, 1)
            p[:, 1] += self.tail * fall
            p[:, 2] -= self.tail * 0.6 * fall * np.clip((1.2 - lat) / 0.6, 0, 1)
            # folds running from the crown down to the shoulders, deeper as they fall, none at the rim
            o = p / np.maximum(np.linalg.norm(p, axis=1, keepdims=True), 1e-9)
            fold = 0.009 * s ** 1.3 * edge * (0.5 + 0.5 * np.sin(th * 7 + 1.3 * np.sin(th * 3)))
            p = p + o * fold[:, None]
            # its rim turned back round the face: the first columns stand proud of the rest
            rim = np.clip(1 - np.abs(np.linspace(-1, 1, len(th))) * 0.0, 0, 1)
            lip = np.zeros(len(th))
            lip[:2], lip[-2:] = 0.006, 0.006
            p = p + o * (lip * rim)[:, None]
            local = self.c + p - self.head
            grid[i] = local @ H[:3, :3].T + H[:3, 3]
            outv[i] = o @ H[:3, :3].T
        # its cowl: spread over the shoulders round the neck, hanging down the world in folds
        last = grid[rows - cowl - 1]
        for j in range(cowl):
            s = (j + 1) / cowl
            ring = last - neck
            flat = ring - F.up * (ring @ F.up)[:, None]
            out = flat / np.maximum(np.linalg.norm(flat, axis=1, keepdims=True), 1e-9)
            folds = 0.012 * s * (0.5 + 0.5 * np.sin(th * 9 + 0.7))
            grid[rows - cowl + j] = last + flat * (0.42 * s) + out * folds[:, None] - F.up * (0.05 * s)
            outv[rows - cowl + j] = out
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
            c = (a + (b - a) * t + fwd * (0.012 + 0.1 * math.sin(t * math.pi))
                 - F.up * 0.035 * math.sin(t * math.pi))   # a cord round the front of the throat, sagging
            rad = 0.004 + 0.012 * max(0.0, 1 - min(t, 1 - t) * 10)                     # bosses at its ends
            u, w = F.up, fwd
            ring = np.array([c + rad * (math.cos(q) * u + math.sin(q) * w) for q in np.linspace(0, TAU, cols, endpoint=False)])
            grid[i] = ring
            outv[i] = (ring - c) / max(rad, 1e-9)
        self.set(grid, outv)


class Fur(Drape):
    """A fur collar over a cloak's shoulders: a thick roll of fur round the neck, its pelt in tufts, ragged at its
    edges and never two alike."""

    def __init__(self, name, mats, cloak, rows=7, cols=150):
        self.cloak = cloak
        rng = np.random.default_rng(5)
        self.rag = rng.uniform(0.55, 1.25, (rows, cols))
        self.lean = rng.normal(0.0, 0.006, (rows, cols, 3))
        super().__init__(name, [mats[7]] + list(mats[1:]), rows, cols, False, 0.004, slots=(0, 0))

    def update(self, W, fighter):
        g = self.cloak.verts[:self.cloak.rows * self.cloak.cols].reshape(self.cloak.rows, self.cloak.cols, 3)
        F = Frame(W)
        neck = np.array(W['neck'])[:3, 3]
        rows, cols = self.rows, self.cols
        k = np.linspace(0, self.cloak.cols - 1, cols).astype(int)
        grid, outv = np.zeros((rows, cols, 3)), np.zeros((rows, cols, 3))
        tuft = 0.5 + 0.5 * np.abs(np.sin(np.arange(cols) * 1.7))   # tufts and the hollows between them
        for i in range(rows):
            t = i / (rows - 1)
            base = g[min(int(t * 6), self.cloak.rows - 1), k]
            o = base - neck
            o = o - F.up * (o @ F.up)[:, None]
            o /= np.maximum(np.linalg.norm(o, axis=1, keepdims=True), 1e-9)
            puff = 0.034 * math.sin(t * math.pi) ** 0.7 * tuft * self.rag[i]
            grid[i] = base + o * puff[:, None] + F.up * 0.012 * (1 - t) + self.lean[i] * math.sin(t * math.pi)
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
            own = arm_r[arm_r < 0.065]
            base = min(np.percentile(own, 96) if len(own) > 8 else 0.045, 0.06) + self.ease
            r = base + self.flare * t ** 1.2 * (0.35 + 0.65 * F.stand)   # lying, it settles on the arm
            fold = 1 + 0.12 * t * (0.5 + 0.5 * np.sin(th * 7 + 1.1))
            ring = c + (np.outer(np.cos(th), a) + np.outer(np.sin(th), b)) * (r * fold)[:, None]
            # it sags: the cloth below the arm falls away from it toward the ground
            down = np.array([0.0, 0.0, 1.0])   # it sags toward the ground, whichever way the body lies
            low = np.clip(-(np.cos(th)[:, None] * a + np.sin(th)[:, None] * b) @ down, 0, 1)
            ring = ring - np.outer(low * 0.06 * t ** 1.5, down)
            ring[:, 2] = np.maximum(ring[:, 2], 0.004)
            grid[i] = ring
            outv[i] = np.outer(np.cos(th), a) + np.outer(np.sin(th), b)
        self.set(grid, outv)
