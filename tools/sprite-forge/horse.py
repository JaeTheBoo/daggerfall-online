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


def worlds(b, gait, time):
    """Each bone's world matrix in the bake's frame at `time` of `gait`."""
    t, q = locals_at(b, gait, time)
    out = []
    for i, bone in enumerate(b['bones']):
        L = np.eye(4)
        L[:3, :3] = _quat(*q[i])
        L[:3, 3] = t[i]
        p = bone['parent']
        out.append(L if p < 0 else out[p] @ L)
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


class Courser:
    """The horse as Blender meshes, its body and its cards, each in its own textured material. `pose` lays a gait's
    frame on them, turned as the view turns the body."""

    def __init__(self):
        import bpy
        b = bake()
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

    @staticmethod
    def _material(name, picture, alpha):
        import bpy
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        bsdf = nt.nodes['Principled BSDF']
        tex = nt.nodes.new('ShaderNodeTexImage')
        tex.image = bpy.data.images.load(picture, check_existing=True)
        tex.interpolation = 'Closest'   # each texel its own colour, as the 3D lane samples the coat at its size
        nt.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])
        if alpha:
            nt.links.new(tex.outputs['Alpha'], bsdf.inputs['Alpha'])
        bsdf.inputs['Roughness'].default_value = 0.7 if alpha else 0.55
        bsdf.inputs['Specular IOR Level'].default_value = 0.25 if alpha else 0.35
        return m

    def pose(self, gait, time, yaw=0.0):
        """Lay `gait` at `time` seconds on the meshes, in the forge's world at view turn `yaw`."""
        b = bake()
        S = skins(b, worlds(b, gait, time))
        R = turned(yaw)
        for ob, mesh, place in self.parts.values():
            p = posed(mesh, S) @ R.T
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


def _rgba(path):
    """A picture's texels as (h, w, 4) uint8, top row first, read by Blender as the render reads it."""
    import bpy
    img = bpy.data.images.load(path, check_existing=True)
    w, h = img.size
    px = np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)[::-1]
    return np.clip(np.round(px * 255), 0, 255).astype(np.uint8)
