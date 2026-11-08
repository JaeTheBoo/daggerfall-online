"""The forge's horse: the Courser the Morrowind lane rides, whole. Its meshes, skin weights, bones and gaits are read
from the game's own bake (src/assets/horse/courser.json, tools/bakeHorse.mjs) and its coat and its mane and tail
from the game's own pictures, so the horse the forge draws is the horse the 3D lane draws, stride for stride.

A gait's pose is worked out as the game works it (src/world/horseModel.js `gaitLocals`, `writeHorsePalette`): each
bone's local turn and place at a time, composed down the tree, and each vertex carried by its four bones' pose times
their inverse bind. The seat is the game's too (src/world/horseRig.js `HORSE_SEAT` on its `Spine` bone).

The bake's frame is +Y ahead and +Z up, its origin on the ground under the horse's middle. The forge's body faces
-Y, so the horse is turned half round, then turned with the view as the body is."""
import json
import math
import os

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.normpath(os.path.join(HERE, '..', '..', 'src', 'assets', 'horse'))
BAKE = os.path.join(ASSETS, 'courser.json')
PICTURES = {'body': os.path.join(ASSETS, 'body.png'), 'hair': os.path.join(ASSETS, 'hair.png')}
# the game's seat: a rider's hips over the back's lowest point, carried by the Spine bone (horseRig.js)
SEAT = (0.0, 0.1, 1.68)
SEAT_BONE = 'Spine'
# each part's material: its name is the class the layer's raster and the grade read it by
MATERIAL_OF = {'body': 'horse', 'hair': 'horsehair'}
# the mane's and the tail's cards cut to the picture's alpha, each piece under this long, so a pixel's depth is the
# hair's where the hair is drawn and the body's behind it where the card is clear
CARD_EDGE = 0.012
ALPHA_CUT = 0.5
# the strands laid on each card, as Daggerfall paints a mane: a strand every so many of the clump's texels across, its
# points every STRAND_STEP texels down, about a pixel round at the view it is drawn for
STRANDS = 160
STRAND_STEP = 3
# the strands gathered into locks, as hair falls: LOCK strands a lock, each drawn toward its lock's middle down its
# length, CLUMP of the way at the tip, so the mane's foot reads as locks and not as noise
LOCK, CLUMP = 8, 0.7
# the mane in motion (`Courser.pose` `flow`): a point's share of the motion is its way down the strand to this power,
# so the tips move most and the roots hold
FLOW_EASE = 1.5
# the mane settled toward the neck (`Courser.pose`): each card point drawn this share of the way to the hide nearest
# it, its root not at all and its tip the whole share, so the mane lies along the neck as a band (0 as the bake has it)
SETTLE = 0.0
# the card's own shading under the strands: darker, so the mane's mass is one dark body the strands glint over
CARD_SHADE = 0.55
# how the cards' picture is sampled: each texel its own ('Closest', as the 3D lane samples it), or blended ('Linear'),
# which a near view needs, or the picture's fine hair and its alpha's edge show as blocks
CARD_FILTER = 'Closest'
STRAND_RADIUS = 0.0015
# each strand's wave, as Daggerfall's mane strands curl: a wave across its card (texels of the clump, and the wave's
# length down it) and one off the card's face a quarter of a wave behind, so a strand turns through the light and its
# glint breaks into dashes along it
WAVE_ACROSS = 1.5
WAVE_LENGTH = 14.0
CURL = 0.004
STRAND_MATERIAL = 'horsestrand'
MASK_SAMPLES = 4   # the coat held out: only the mane's outline is read off it
# the hair shader's settings: a black mane's melanin, a little red in it, and strands glossy enough to glint
HAIR = {'Melanin': 0.92, 'Melanin Redness': 0.35, 'Roughness': 0.22, 'Radial Roughness': 0.35, 'Coat': 0.0,
        'IOR': 1.55, 'Random Color': 0.25, 'Random Roughness': 0.3}

_bake = []


def bake():
    """The game's bake, read once."""
    if not _bake:
        _bake.append(json.load(open(BAKE)))
    return _bake[0]


def _col(m):
    """A bake's column-major 4x4 as rows."""
    return np.array(m, dtype=np.float64).reshape(4, 4).T


def _quat(x, y, z, w):
    n = math.sqrt(x * x + y * y + z * z + w * w) or 1.0
    x, y, z, w = x / n, y / n, z / n, w / n
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def locals_at(b, gait, time):
    """Gait `gait`'s bones at `time` seconds: each bone's local place (n, 3) and turn (n, 4: x, y, z, w), between the
    bake's two frames either side, as horseModel.js `gaitLocals` gives them."""
    g = b['gaits'][gait]
    nb = len(b['bones'])
    span = (time / g['duration']) % 1.0
    at = span * (g['frames'] - 1)
    f0 = min(g['frames'] - 1, int(math.floor(at)))
    f1 = min(g['frames'] - 1, f0 + 1)
    k = at - f0
    t = np.array(g['rest'], dtype=np.float64).reshape(nb, 3)
    q = np.array(g['q'], dtype=np.float64).reshape(g['frames'], nb, 4)
    a, c = q[f0], q[f1]
    sign = np.where((a * c).sum(axis=1, keepdims=True) < 0, -1.0, 1.0)
    rot = a + (sign * c - a) * k
    moves = g['moves']
    if moves:
        tm = np.array(g['t'], dtype=np.float64).reshape(g['frames'], len(moves), 3)
        t[moves] = tm[f0] + (tm[f1] - tm[f0]) * k
    return t, rot


def _mean_turn(b, gait, i):
    """Bone `i`'s turn averaged over `gait`'s frames (x, y, z, w), each frame's sign matched to the first's."""
    g = b['gaits'][gait]
    qs = np.array(g['q'], dtype=np.float64).reshape(g['frames'], len(b['bones']), 4)[:, i, :].copy()
    qs[(qs @ qs[0]) < 0] *= -1
    m = qs.mean(axis=0)
    return m / np.linalg.norm(m)


def _axis_turn(axis, degrees):
    a = math.radians(degrees)
    x, y, z = np.asarray(axis, dtype=np.float64) / np.linalg.norm(axis)
    c, s_, t = math.cos(a), math.sin(a), 1 - math.cos(a)
    return np.array([[t * x * x + c, t * x * y - s_ * z, t * x * z + s_ * y],
                     [t * x * y + s_ * z, t * y * y + c, t * y * z - s_ * x],
                     [t * x * z - s_ * y, t * y * z + s_ * x, t * z * z + c]])


OWN_AXES = {'x': np.array([1.0, 0.0, 0.0]), 'y': np.array([0.0, 1.0, 0.0]), 'z': np.array([0.0, 0.0, 1.0])}


def worlds(b, gait, time, extra=None, calm=None):
    """Each bone's world matrix in the bake's frame at `time` of `gait`. `calm` ({bone: share}) holds a bone's turn that
    share of the way from the gait's average to its own, so its swing is that much smaller; `extra` ({bone: [(axis,
    degrees), ...]}) turns a bone further about axes of the bake's frame, at its own joint, after the gait's turn; an
    axis named 'x', 'y' or 'z' is the bone's own (an ear's 'y' runs up it, from its root to its tip)."""
    t, q = locals_at(b, gait, time)
    names = [bone['name'] for bone in b['bones']]
    for name, share in (calm or {}).items():
        i = names.index(name)
        m = _mean_turn(b, gait, i)
        own = q[i] if q[i] @ m >= 0 else -q[i]
        v = m + share * (own - m)
        q[i] = v / np.linalg.norm(v)
    out = []
    for i, bone in enumerate(b['bones']):
        L = np.eye(4)
        L[:3, :3] = _quat(*q[i])
        L[:3, 3] = t[i]
        p = bone['parent']
        W = L if p < 0 else out[p] @ L
        for axis, degrees in (extra or {}).get(bone['name'], ()):
            local = OWN_AXES[axis] if isinstance(axis, str) else W[:3, :3].T @ np.asarray(axis, dtype=np.float64)
            L[:3, :3] = L[:3, :3] @ _axis_turn(local, degrees)
            W = L if p < 0 else out[p] @ L
        out.append(W)
    return out


def skins(b, W):
    """Each bone's skin matrix: its pose times its inverse bind."""
    return np.stack([W[i] @ _col(bone['inverseBind']) for i, bone in enumerate(b['bones'])])


def posed(mesh, S):
    """A bake mesh's vertices carried by their four bones (`S`, `skins`), in the bake's frame."""
    p = np.array(mesh['positions'], dtype=np.float64).reshape(-1, 3)
    j = np.array(mesh['joints'], dtype=np.int64).reshape(-1, 4)
    w = np.array(mesh['weights'], dtype=np.float64).reshape(-1, 4)
    h = np.hstack([p, np.ones((len(p), 1))])
    out = np.zeros_like(p)
    for k in range(4):
        out += w[:, k:k + 1] * np.einsum('nij,nj->ni', S[j[:, k]], h)[:, :3]
    return out


def turned(yaw):
    """The bake's frame into the forge's: half round so the horse faces -Y as the body does, then `yaw` degrees about
    +Z as the view turns the body (rig.py `Pose`)."""
    a = math.radians(yaw + 180.0)
    c, s = math.cos(a), math.sin(a)
    return np.array([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]])


def seat(gait, time, yaw=0.0):
    """Where a rider's hips sit at `time` of `gait`, in the forge's world: the game's seat on the Spine bone as the
    stride carries it."""
    b = bake()
    i = next(k for k, bone in enumerate(b['bones']) if bone['name'] == SEAT_BONE)
    local = _col(b['bones'][i]['inverseBind']) @ np.array([*SEAT, 1.0])
    return turned(yaw) @ (worlds(b, gait, time)[i] @ local)[:3]


def _weld(mesh):
    """The mesh's corners welded by place alone, so the shading runs smooth across a seam of its picture, and each
    corner's UV kept: (places, triangles as place indices, each corner's UV, each place's first bake vertex)."""
    p = np.array(mesh['positions'], dtype=np.float64).reshape(-1, 3)
    uv = np.array(mesh['uvs'], dtype=np.float64).reshape(-1, 2)
    tri = np.array(mesh['indices'], dtype=np.int64).reshape(-1, 3)
    _, first, inverse = np.unique(np.round(p, 5), axis=0, return_index=True, return_inverse=True)
    return first, inverse.reshape(-1)[tri], uv[tri]


def _alpha(img, uv):
    """The picture's alpha (0..1) at each UV, nearest texel; v runs up from the picture's foot."""
    h, w = img.shape[:2]
    x = np.clip((uv[..., 0] % 1.0) * w, 0, w - 1).astype(int)
    y = np.clip((1.0 - uv[..., 1] % 1.0) * h, 0, h - 1).astype(int)
    return img[y, x, 3] / 255.0


def cut_cards(mesh, img):
    """The hair's cards split until no edge is longer than CARD_EDGE at rest, and each piece kept where any of its
    corners, its edges' middles or its centre lands on hair: (bake vertex weights a corner, as (n, 3) barycentric rows
    over its card triangle's corners; the card triangle; each corner's UV)."""
    p = np.array(mesh['positions'], dtype=np.float64).reshape(-1, 3)
    uv = np.array(mesh['uvs'], dtype=np.float64).reshape(-1, 2)
    tri = np.array(mesh['indices'], dtype=np.int64).reshape(-1, 3)
    bars, owners = [], []
    for t, (a, b, c) in enumerate(tri):
        longest = max(np.linalg.norm(p[b] - p[a]), np.linalg.norm(p[c] - p[b]), np.linalg.norm(p[a] - p[c]))
        n = max(1, int(math.ceil(longest / CARD_EDGE)))
        i, j = (g.ravel() for g in np.meshgrid(np.arange(n), np.arange(n), indexing='ij'))
        up = i + j < n
        down = i + j < n - 1
        steps = np.concatenate([
            np.stack([np.stack([i, j], 1), np.stack([i + 1, j], 1), np.stack([i, j + 1], 1)], 1)[up],
            np.stack([np.stack([i + 1, j], 1), np.stack([i + 1, j + 1], 1), np.stack([i, j + 1], 1)], 1)[down]])
        u, v = steps[..., 0] / n, steps[..., 1] / n
        corners = np.stack([1 - u - v, u, v], axis=-1)   # (pieces, 3 corners, 3 weights)
        probe = np.concatenate([corners, (corners + np.roll(corners, 1, axis=1)) / 2,
                                corners.mean(axis=1, keepdims=True)], axis=1)
        keep = (_alpha(img, probe @ uv[[a, b, c]]) >= ALPHA_CUT).any(axis=1)
        bars.append(corners[keep])
        owners.append(np.full(int(keep.sum()), t, dtype=np.int64))
    return np.concatenate(bars), np.concatenate(owners), tri


def clump_paths(mesh, img, n=STRANDS, step=STRAND_STEP, seed=7):
    """The strands every card draws, in its UV: `n` paths from the clump's root edge down through its picture, fanned
    across its opaque width as the clump fans, each ending where its column's hair ends. A path's points are UVs, each
    with its curl off the card's face (-1..1, `CURL`)."""
    uv = np.array(mesh['uvs'], dtype=np.float64).reshape(-1, 2)
    (u0, v0), (u1, v1) = uv.min(axis=0), uv.max(axis=0)
    h, w = img.shape[:2]
    x0, x1 = int(round(u0 * w)), int(round(u1 * w))
    y0, y1 = int(round((1 - v1) * h)), int(round((1 - v0) * h))
    hair = img[y0:y1, x0:x1, 3] >= 128
    rows = [np.nonzero(r)[0] for r in hair]
    top = next(r for r, cols in enumerate(rows) if len(cols))   # the root edge: the clump's first row of hair
    rng = np.random.default_rng(seed)
    locks = max(1, n // LOCK)
    middles = [(i + rng.uniform(0.3, 0.7)) / locks for i in range(locks)]
    bottom = len(rows)
    paths = []
    for k in range(n):
        f = (k + rng.uniform(0.15, 0.85)) / n
        lock = middles[min(locks - 1, int(f * locks))]
        phase = rng.uniform(0, 2 * math.pi)
        pts = []
        for r in range(top, len(rows), step):
            if not len(rows[r]):
                break
            down = (r - top) / max(1, bottom - top)
            x = rows[r][0] + (f + (lock - f) * CLUMP * down ** 1.2) * (rows[r][-1] - rows[r][0])
            if not hair[r, int(round(x))]:
                break   # this column's hair ends: the strand's tip
            turn = 2 * math.pi * (r - top) / WAVE_LENGTH + phase
            x = min(max(x + WAVE_ACROSS * math.sin(turn), rows[r][0]), rows[r][-1])
            pts.append((u0 + (x + 0.5) / w, v1 - (r + 0.5) / h, math.cos(turn)))
        if len(pts) >= 3:
            paths.append(np.array(pts))
    return paths


def _in_triangle(q, a, b, c):
    """The barycentric weights of UV point `q` in triangle (a, b, c), or None outside it."""
    m = np.array([[b[0] - a[0], c[0] - a[0]], [b[1] - a[1], c[1] - a[1]]])
    if abs(np.linalg.det(m)) < 1e-12:
        return None
    s, t = np.linalg.solve(m, q - a)
    if s < -1e-6 or t < -1e-6 or s + t > 1 + 1e-6:
        return None
    return np.array([1 - s - t, s, t])


def card_strands(mesh, paths):
    """Every card's strands, each point held on its card's triangle: (corners (points, 3), weights (points, 3), each
    strand's point count, each point's offset off its card's face in metres: its side and its curl). A card is a run of
    triangles sharing vertices; a strand stops where it leaves its card."""
    tri = np.array(mesh['indices'], dtype=np.int64).reshape(-1, 3)
    uv = np.array(mesh['uvs'], dtype=np.float64).reshape(-1, 2)
    root = list(range(len(uv)))

    def find(x):
        while root[x] != x:
            root[x] = root[root[x]]
            x = root[x]
        return x
    for a, b, c in tri:
        root[find(a)], root[find(c)] = find(b), find(b)
    cards = {}
    for t, (a, _, _) in enumerate(tri):
        cards.setdefault(find(a), []).append(t)
    corners, weights, sizes, offsets = [], [], [], []
    for n_card, own in enumerate(cards.values()):
        for k, path in enumerate(paths):
            held = []
            for q in path:
                hit = next(((tri[t], wt) for t in own
                            if (wt := _in_triangle(q[:2], *uv[tri[t]])) is not None), None)
                if hit is None:
                    break
                held.append((*hit, q[2]))
            if len(held) < 3:
                continue
            side = 1.0 if (k + n_card) % 2 else -1.0
            corners += [c for c, _, _ in held]
            weights += [wt for _, wt, _ in held]
            offsets += [side * (STRAND_RADIUS + CURL * (1 + curl) / 2) for _, _, curl in held]
            sizes.append(len(held))
    return np.array(corners), np.array(weights), np.array(sizes), np.array(offsets)


def ear_ramp(b):
    """Each body vertex's share of its ear's own turn: its weight on the ear's bone, times its way up the ear from the
    root (0) to the tip (1) along the bone's own long axis, so the root stays sewn to the head."""
    body = next(m for m in b['meshes'] if m['part'] == 'body')
    p = np.array(body['positions'], dtype=np.float64).reshape(-1, 3)
    j = np.array(body['joints'], dtype=np.int64).reshape(-1, 4)
    w = np.array(body['weights'], dtype=np.float64).reshape(-1, 4)
    names = [bone['name'] for bone in b['bones']]
    W = worlds(b, 'idle', 0.0)
    out = np.zeros(len(p))
    for ear in ('Ear.L', 'Ear.R'):
        i = names.index(ear)
        on = (w * (j == i)).sum(axis=1)
        h = (p - W[i][:3, 3]) @ W[i][:3, 1]   # the way up the ear's own axis
        mine = on > 0
        h0, h1 = h[mine].min(), h[mine].max()
        up = np.clip((h - h0) / max(h1 - h0, 1e-9), 0.0, 1.0)
        out += on * up * up * (3 - 2 * up)   # smoothly from the root
    return np.clip(out, 0.0, 1.0)


def hair_down(cards):
    """Each card vertex's way down its card's hair, 0 at the root edge to 1 at the tip: its picture's rows run from the
    root down (`clump_paths`), each card a picture's patch of its own."""
    tri = np.array(cards['indices'], dtype=np.int64).reshape(-1, 3)
    v = np.array(cards['uvs'], dtype=np.float64).reshape(-1, 2)[:, 1]
    root = list(range(len(v)))

    def find(x):
        while root[x] != x:
            root[x] = root[root[x]]
            x = root[x]
        return x
    for a, b_, c in tri:
        root[find(a)], root[find(c)] = find(b_), find(b_)
    card = np.array([find(i) for i in range(len(v))])
    out = np.zeros(len(v))
    for c in np.unique(card):
        mine = card == c
        top, foot = v[mine].max(), v[mine].min()
        out[mine] = (top - v[mine]) / max(top - foot, 1e-9)
    return out


def flowed(p, down, cards, gait, time, extra, calm, flow):
    """The mane in motion: each point moved by its share (`down` ** FLOW_EASE) of where it stood `flow['lag']` seconds
    before (so the tips trail the neck's stride), laid back by the pace's air (`flow['wind']` metres back, a third of
    it up) and fluttering a little across (`flow['flutter']` metres, each card on its own beat)."""
    b = bake()
    share = (down ** FLOW_EASE)[:, None]
    before = posed(cards, skins(b, worlds(b, gait, time - flow.get('lag', 0.0), extra, calm)))
    out = p + share * (before - p)
    wind = flow.get('wind', 0.0)
    out += share * np.array([0.0, -wind, wind / 3])
    flutter = flow.get('flutter', 0.0)
    if flutter:
        beat = 2 * math.pi * time / max(b['gaits'][gait]['duration'], 1e-6)
        out[:, 0] += share[:, 0] * flutter * np.sin(beat * 2 + down * 3.0)
    return out


class Courser:
    """The horse as Blender meshes, its body and its cards, each in its own textured material, and the strands of its
    mane and tail laid on the cards (`strand_radius` metres round: about a pixel at the view it is drawn for). `pose`
    lays a gait's frame on them, turned as the view turns the body."""

    def __init__(self, strand_radius=STRAND_RADIUS, tack_height=None, reins=True, harness=False):
        """`tack_height`: the horse wears its tack (tack.py), the stirrups and reins hung for a rider of that height
        (1 the measured biped); None, bare. `reins` off leaves the reins to the hands that hold them (fpreins.py).
        `harness` puts the Small Cart's driving harness on as well (tack.py `all_pieces`)."""
        import bpy
        b = bake()
        self.strand_radius = strand_radius
        self.parts = {}
        for mesh in b['meshes']:
            part = mesh['part']
            mat = self._material(MATERIAL_OF[part], PICTURES[mesh['texture']], mesh['alpha'])
            if mesh['alpha']:
                img = _rgba(PICTURES[mesh['texture']])
                bars, owners, tri = cut_cards(mesh, img)
                uv = np.array(mesh['uvs'], dtype=np.float64).reshape(-1, 2)
                corner_uv = np.einsum('pkc,pcd->pkd', bars, uv[tri[owners]])
                faces = np.arange(len(bars) * 3).reshape(-1, 3)
                place = ('cards', bars, tri[owners])
                count = len(bars) * 3
            else:
                first, faces, corner_uv = _weld(mesh)
                place = ('welded', first)
                count = len(first)
            me = bpy.data.meshes.new(f'horse_{part}')
            me.from_pydata([(0.0, 0.0, 0.0)] * count, [], faces.tolist())
            layer = me.uv_layers.new(name='UVMap')
            layer.data.foreach_set('uv', corner_uv.reshape(-1).astype(np.float32))
            me.materials.append(mat)
            for poly in me.polygons:
                poly.use_smooth = not mesh['alpha']
            ob = bpy.data.objects.new(f'horse_{part}', me)
            bpy.context.scene.collection.objects.link(ob)
            self.parts[part] = (ob, mesh, place)
        self.objects = [ob for ob, _, _ in self.parts.values()]
        cards = next(m for m in b['meshes'] if m['alpha'])
        self.strands = card_strands(cards, clump_paths(cards, _rgba(PICTURES[cards['texture']]), n=STRANDS))
        if not len(self.strands[2]):
            raise ValueError('the mane\'s cards hold no strand')
        self.strand_ob = self._strand_object(self.strands[2], strand_radius)
        self.objects.append(self.strand_ob)
        self.ear_ramp = ear_ramp(b)
        self.hair_down = hair_down(cards)
        body = next(m for m in b['meshes'] if m['part'] == 'body')
        bp = np.array(body['positions'], dtype=np.float64).reshape(-1, 3)
        cp = np.array(cards['positions'], dtype=np.float64).reshape(-1, 3)
        self.hair_near = np.argmin(((cp[:, None, :] - bp[None, :, :]) ** 2).sum(axis=2), axis=1)   # hide by each
        self.tack = []
        if tack_height is not None:
            import tack
            for pc in tack.all_pieces(tack_height, reins, harness):
                me = bpy.data.meshes.new(f'tack_{pc['name']}')
                me.from_pydata(pc['positions'].tolist(), [], pc['triangles'].tolist())
                me.materials.append(_tack_material(pc['material']))
                smooth = pc['material'] in ('cloth', 'seat')
                for poly in me.polygons:
                    poly.use_smooth = smooth
                ob = bpy.data.objects.new(f'tack_{pc['name']}', me)
                bpy.context.scene.collection.objects.link(ob)
                self.tack.append((ob, pc))
            self.objects += [ob for ob, _ in self.tack]

    @staticmethod
    def _material(name, picture, alpha):
        import bpy
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        bsdf = nt.nodes['Principled BSDF']
        tex = nt.nodes.new('ShaderNodeTexImage')
        tex.image = bpy.data.images.load(picture, check_existing=True)
        tex.interpolation = CARD_FILTER if alpha else 'Closest'   # the coat each texel its own, as the 3D lane samples it
        if alpha:   # the cards under the strands, darkened (`CARD_SHADE`)
            shade = nt.nodes.new('ShaderNodeVectorMath')
            shade.operation = 'SCALE'
            shade.inputs['Scale'].default_value = CARD_SHADE
            nt.links.new(tex.outputs['Color'], shade.inputs[0])
            nt.links.new(shade.outputs[0], bsdf.inputs['Base Color'])
            nt.links.new(tex.outputs['Alpha'], bsdf.inputs['Alpha'])
        else:
            nt.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])
        # a groomed coat shines where the light falls across it, as Daggerfall paints its horse's forehead and cheek
        bsdf.inputs['Roughness'].default_value = 0.7 if alpha else 0.4
        bsdf.inputs['Specular IOR Level'].default_value = 0.25 if alpha else 0.5
        return m

    @staticmethod
    def _strand_object(sizes, radius):
        """The strands as hair curves in the hair shader: black, a glint along each strand where the light catches
        it, a few strands browner or greyer than the rest."""
        import bpy
        c = bpy.data.hair_curves.new('horse_strands')
        c.add_curves(sizes.tolist())
        r = c.attributes.get('radius') or c.attributes.new('radius', 'FLOAT', 'POINT')
        taper = np.concatenate([np.linspace(1.0, 0.35, n) for n in sizes])   # each strand thinning to its tip
        r.data.foreach_set('value', (taper * radius).astype(np.float32))
        m = bpy.data.materials.new(STRAND_MATERIAL)
        m.use_nodes = True
        nt = m.node_tree
        out = nt.nodes['Material Output']
        nt.nodes.remove(nt.nodes['Principled BSDF'])
        hair = nt.nodes.new('ShaderNodeBsdfHairPrincipled')
        hair.parametrization = 'MELANIN'
        for name, value in HAIR.items():
            hair.inputs[name].default_value = value
        nt.links.new(hair.outputs[0], out.inputs['Surface'])
        c.materials.append(m)
        ob = bpy.data.objects.new('horse_strands', c)
        bpy.context.scene.collection.objects.link(ob)
        return ob

    def pose(self, gait, time, yaw=0.0, extra=None, calm=None, flow=None):
        """Lay `gait` at `time` seconds on the meshes, in the forge's world at view turn `yaw`, its bones turned further
        by `extra` and calmed by `calm` (`worlds`). An ear's own turn fades from nothing at its root to the whole at its
        tip (`ear_ramp`), so the hide round its root stays on the head. `flow` sets the mane moving (`flowed`)."""
        b = bake()
        S = skins(b, worlds(b, gait, time, extra, calm))
        R = turned(yaw)
        cards = next(m for m in b['meshes'] if m['alpha'])
        # the forelock's cards hang partly on the ears' bones: an ear flicked alone leaves the hair where it lies
        still = {bone: turns for bone, turns in (extra or {}).items() if not bone.startswith('Ear')}
        S_hair = skins(b, worlds(b, gait, time, still, calm)) if extra else S
        p_hair = posed(cards, S_hair)
        if SETTLE:
            hide = posed(next(m for m in b['meshes'] if m['part'] == 'body'), S_hair)[self.hair_near]
            p_hair = p_hair + (SETTLE * self.hair_down)[:, None] * (hide - p_hair)
        if flow:
            p_hair = flowed(p_hair, self.hair_down, cards, gait, time, still, calm, flow)
        p = p_hair @ R.T
        corners, weights, _, offsets = self.strands
        at = np.einsum('pk,pkd->pd', weights, p[corners])
        normal = np.cross(p[corners[:, 1]] - p[corners[:, 0]], p[corners[:, 2]] - p[corners[:, 0]])
        normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-9)
        at += normal * offsets[:, None]   # a strand on either face of its card, curling off it
        self.strand_ob.data.position_data.foreach_set('vector', at.astype(np.float32).ravel())
        self.strand_ob.data.update_tag()
        for ob, pc in self.tack:   # each piece on the bones under it, as the hide is
            co = posed(pc, S) @ R.T
            ob.data.vertices.foreach_set('co', co.astype(np.float32).ravel())
            ob.data.update()
        body = None
        if 'body' in self.parts:
            body = posed(self.parts['body'][1], S)
            if any(bone.startswith('Ear') for bone in (extra or {})):
                rest = posed(self.parts['body'][1], S_hair)   # the ears as the gait holds them
                body = rest + self.ear_ramp[:, None] * (body - rest)
        for name, (ob, mesh, place) in self.parts.items():
            p = (body if name == 'body' else p_hair) @ R.T
            if place[0] == 'welded':
                co = p[place[1]]
            else:
                _, bars, corners = place
                co = np.einsum('pk,pkd->pd', bars.reshape(-1, 3), p[np.repeat(corners, 3, axis=0)]) \
                    .reshape(-1, 3)
            ob.data.vertices.foreach_set('co', co.astype(np.float32).ravel())
            ob.data.update()

    def show(self, on):
        for ob in self.objects:
            ob.hide_render = not on

    def mane_where(self, shot, render, samples=MASK_SAMPLES):
        """Each texel's part of `shot` (rendered as the horse stands): 2 where the mane shows with the coat and the
        tack held out, 3 where the tack shows with the coat and the mane held out, 1 where the coat shows, 0
        elsewhere. `render` renders the scene; the parts are held out for it, in `samples`."""
        mane = self._showing(render, samples, held=['body', *TACK])
        tack_on = self._showing(render, samples, held=['body', 'hair', 'strands']) if self.tack else mane & False
        on = shot[..., 3] > 0
        return np.where(on & tack_on, 3, np.where(on & mane, 2, np.where(on, 1, 0)))

    def _datas(self, names):
        """The mesh and curve data of the parts `names` (body, hair, strands, and TACK for every piece of it)."""
        out = [self.parts[n][0].data for n in names if n in self.parts]
        if 'strands' in names:
            out.append(self.strand_ob.data)
        if TACK[0] in names:
            out += [ob.data for ob, _ in self.tack]
        return out

    def _showing(self, render, samples, held):
        """Where anything shows with the parts `held` held out: a mask."""
        import bpy
        datas = self._datas(held)
        own = [d.materials[0] for d in datas]
        sc = bpy.context.scene
        was = sc.cycles.samples
        for d in datas:
            d.materials[0] = _holdout()
        sc.cycles.samples = samples
        try:
            return render()[..., 3] > 0
        finally:
            for d, m in zip(datas, own):
                d.materials[0] = m
            sc.cycles.samples = was


    def coat_texels(self, coat, render):
        """Which coat texel each pixel of a frame shows: (h, w, 2) uint8 (its column and its row in the coat's picture,
        top row first), every texel of `coat` (the frame's coat pixels, `mane_where`) filled from the nearest one the
        pass found. `render` renders the scene; for it the coat glows its own texel's address, the mane is held out
        and the colour is left raw, so the numbers come through as they are."""
        import bpy
        from scipy import ndimage
        sc = bpy.context.scene
        body = self.parts['body'][0].data
        others = self._datas(['hair', 'strands', *TACK])
        own = [body.materials[0]] + [d.materials[0] for d in others]
        was = (sc.cycles.samples, sc.view_settings.view_transform)
        body.materials[0] = _texel_address(PICTURES['body'])
        for d in others:
            d.materials[0] = _holdout()
        sc.cycles.samples, sc.view_settings.view_transform = 1, 'Raw'
        try:
            shot = render()
        finally:
            for d, m in zip([body, *others], own):
                d.materials[0] = m
            sc.cycles.samples, sc.view_settings.view_transform = was
        found = shot[..., 3] > 0
        if not found.any():
            return np.zeros(shot.shape[:2] + (2,), np.uint8)
        _, (iy, ix) = ndimage.distance_transform_edt(~found, return_indices=True)
        address = shot[iy, ix, :2]   # every pixel takes the nearest found texel's address
        return np.where(coat[..., None], address, 0).astype(np.uint8)


def _texel_address(picture):
    """A material that glows, at each point of the coat, the address of the coat texel there: its column in red and
    its row (top row first) in green, each 0..255 over a 256-texel picture, never filtered."""
    import bpy
    m = bpy.data.materials.get('texel_address')
    if m is not None:
        return m
    img = bpy.data.images.load(picture, check_existing=True)
    w, h = img.size
    if (w, h) != (256, 256):
        raise ValueError(f'the coat is {w} x {h}: a texel address takes a byte a side, 256 at most')
    cols, rows = np.meshgrid(np.arange(w), np.arange(h)[::-1])   # Blender's rows run from the foot up
    px = np.stack([cols / 255.0, rows / 255.0, np.zeros_like(cols, dtype=float), np.ones_like(cols, dtype=float)],
                  axis=-1)
    address = bpy.data.images.new('texel_address', w, h, float_buffer=True)
    address.colorspace_settings.name = 'Non-Color'
    address.pixels.foreach_set(px.astype(np.float32).ravel())
    m = bpy.data.materials.new('texel_address')
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.remove(nt.nodes['Principled BSDF'])
    tex = nt.nodes.new('ShaderNodeTexImage')
    tex.image = address
    tex.interpolation = 'Closest'
    glow = nt.nodes.new('ShaderNodeEmission')
    nt.links.new(tex.outputs['Color'], glow.inputs['Color'])
    nt.links.new(glow.outputs[0], nt.nodes['Material Output'].inputs['Surface'])
    return m


TACK = ('tack',)   # the name `_datas` reads as every piece of the tack


def _tack_material(name):
    """A tack material, its colour the swatch's (tack.py SWATCHES): leather, its seat darker, iron, cloth, brass."""
    import bpy
    import metals
    m = bpy.data.materials.get(f'tack{name}')
    if m is not None:
        return m
    import tack
    rgb = metals._linear(tack.SWATCHES[name])
    m = bpy.data.materials.new(f'tack{name}')
    m.use_nodes = True
    b = m.node_tree.nodes['Principled BSDF']
    b.inputs['Base Color'].default_value = (*rgb, 1)
    metal = name in ('iron', 'trim')
    b.inputs['Metallic'].default_value = 0.9 if metal else 0.0
    b.inputs['Roughness'].default_value = 0.35 if metal else 0.85 if name == 'cloth' else 0.5
    b.inputs['Specular IOR Level'].default_value = 0.5 if metal else 0.35
    return m


def _holdout():
    """A material that hides what wears it and what lies behind it: the coat, held out to find the mane."""
    import bpy
    m = bpy.data.materials.get('held_out')
    if m is None:
        m = bpy.data.materials.new('held_out')
        m.use_nodes = True
        nt = m.node_tree
        nt.nodes.remove(nt.nodes['Principled BSDF'])
        nt.links.new(nt.nodes.new('ShaderNodeHoldout').outputs[0], nt.nodes['Material Output'].inputs['Surface'])
    return m


def fit_grade(parts, ref, names):
    """A grade (forge.py `grade_frame`'s 'rgb'): each part's channels at the reference's shares in ungraded frames,
    against the reference's hide and mane. `parts`: [(shot, each texel's part)], `names` the coat's and the mane's."""
    at = ref['at']
    grade = {}
    for k, (name, theirs) in enumerate(zip(names, (ref['hide'], ref['mane'])), 1):
        mine = np.concatenate([shot[ids == k][:, :3] for shot, ids in parts])
        rows = []
        for c in range(3):
            src = np.percentile(mine[:, c], at) + np.arange(len(at)) * 1e-3   # strictly rising, as interpolation needs
            rows.append([src.round(3).tolist(), list(theirs[c])])
        grade[name] = {'rgb': rows}
    return grade


def _rgba(path):
    """A picture's texels as (h, w, 4) uint8, top row first, read by Blender as the render reads it."""
    import bpy
    img = bpy.data.images.load(path, check_existing=True)
    w, h = img.size
    px = np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)[::-1]
    return np.clip(np.round(px * 255), 0, 255).astype(np.uint8)
