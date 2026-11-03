"""The first-person forge's weapons, made from numbers: each a set of quads in its own space (the root at the origin, the
axis up +Z, the width along +X), built the same way for the renderer (`build`) and for the fitter (`arrays`), so what
is fitted is what is drawn. Their sizes are the archive's fitted shape (`<spec>-shape.json`).

The long blade (WEAPON04.CIF): a double-edged blade of diamond section, its ridge down the middle, narrowing a little
toward a long point and sweeping a little toward one edge. Each of its four faces is its own strip, flat across and
smooth along, so one face takes the light and the other falls dark, as Daggerfall's blades do. Only the blade shows: the
classic frames cut it off at the screen's foot, below the guard."""
import json
import os

import numpy as np

# a weapon's shape and the eye's lens, fitted (fpfit.py --shape)
DEFAULT = {
    'focal': 300.0,      # the eye's focal length, in the screen's pixels
    'aspect': 1.0,       # how much taller than wide a screen pixel draws a thing
    'blade_len': 1.0,    # metres from the guard to the point
    'blade_w': 0.06,     # the blade's width at the guard
    'blade_t': 0.32,     # its thickness, ridge to ridge, over its width
    'narrow': 0.8,       # its width where the point begins, over the width at the guard
    'tip': 0.3,          # the share of its length the point takes
    'tip_k': 1.5,        # the point's profile: 1 straight sides, more a fuller point
    'curve': 0.0,        # how far the point sweeps toward one edge, over the length
}
SHAPE = dict(DEFAULT)
ROWS = 64   # rings along the blade


def load_shape(path):
    SHAPE.clear()
    SHAPE.update(DEFAULT)
    if os.path.exists(path):
        SHAPE.update(json.load(open(path)))


def write_shape(path, shape):
    with open(path, 'w') as fh:
        fh.write(json.dumps({k: round(float(v), 4) for k, v in shape.items()}, indent=1) + '\n')


def length(weapon, S=None):
    """How far the weapon reaches from its root to its far end: the length a pose aims along."""
    S = S or SHAPE
    return S['blade_len']


def _blade(S):
    s = np.linspace(0.0, 1.0, ROWS + 1)
    start = 1.0 - S['tip']
    u = np.clip((s - start) / max(S['tip'], 1e-6), 0.0, 1.0)
    shoulder = 1.0 - (1.0 - S['narrow']) * np.minimum(s / max(start, 1e-6), 1.0)
    width = S['blade_w'] * shoulder * (1.0 - u ** max(S['tip_k'], 0.2))
    half_w, half_t = width / 2, width * S['blade_t'] / 2
    z = s * S['blade_len']
    sweep = S['curve'] * S['blade_len'] * s * s
    # the ring's four corners: an edge, the front ridge, the other edge, the back ridge
    zero = np.zeros_like(s)
    ring = [(half_w, zero), (zero, -half_t), (-half_w, zero), (zero, half_t)]
    verts, quads = [], []
    for k in range(4):
        (ax, ay), (bx, by) = ring[k], ring[(k + 1) % 4]
        base = sum(len(x) for x in verts)
        a = np.stack([sweep + ax, ay, z], axis=1)
        b = np.stack([sweep + bx, by, z], axis=1)
        strip = np.empty((2 * (ROWS + 1), 3))
        strip[0::2], strip[1::2] = a, b
        verts.append(strip)
        for i in range(ROWS):
            p = base + 2 * i
            quads.append((p, p + 2, p + 3, p + 1))
    return np.concatenate(verts), np.array(quads, dtype=np.int64), np.zeros(len(quads), dtype=np.int64)


WEAPONS = {'longblade': (_blade, ('blade',))}


def arrays(weapon, S=None):
    """The weapon's (vertices, quads, material index a quad) and its material names."""
    make, mats = WEAPONS[weapon]
    v, q, m = make(S or SHAPE)
    return v, q, m, mats


def triangles(weapon, classes, S=None):
    """The weapon's triangles for the fitter: (vertices, triangles, class a triangle). `classes` maps a material to the
    reference's class (5 the dyed metal, 1 the rest)."""
    v, q, m, mats = arrays(weapon, S)
    tris = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    cls = np.array([classes.get(n, 1) for n in mats], dtype=np.int8)[np.concatenate([m, m])]
    return v, tris, cls


def build(weapon, M, S=None):
    """The weapon as a Blender object wearing materials `M` (by name)."""
    import bpy
    v, q, m, mats = arrays(weapon, S)
    me = bpy.data.meshes.new(weapon)
    me.from_pydata(v.tolist(), [], q.tolist())
    for n in mats:
        me.materials.append(M[n])
    me.polygons.foreach_set('material_index', m.tolist())
    me.update()
    me.shade_smooth()
    attr = me.attributes.new('rest', 'FLOAT_VECTOR', 'POINT')   # the patterns read it: they ride the blade
    attr.data.foreach_set('vector', v.astype(np.float32).ravel())
    ob = bpy.data.objects.new(weapon, me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def reshape(ob, weapon, S=None):
    """Lay a new shape on a built weapon's mesh (the same quads, moved)."""
    v, _, _, _ = arrays(weapon, S)
    ob.data.vertices.foreach_set('co', v.ravel())
    ob.data.attributes['rest'].data.foreach_set('vector', v.astype(np.float32).ravel())
    ob.data.update()


def palette():
    """The weapons' materials. A metal is grey: in the game every grey is the metal the dye recolours."""
    import materials
    return {
        'blade': materials.speckle('blade', (0.55, 0.55, 0.55), (0.61, 0.61, 0.61), scale=120.0, at=0.45, rough=0.45,
                                   metal=0.3),
    }
