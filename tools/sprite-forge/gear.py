"""The forge's gear: the weapons and the rigid pieces of armour, each built in one place for whatever figure wears it.

A weapon is built in its own frame, in metres: its grip (the bow's riser) at the origin, its business end up +Z. Any
view that holds it places that frame in the hand. A rigid piece of armour is built where it sits on the body at rest
and hung on the joint that carries it (`hang`), so it moves with that joint. The layers that follow the body's surface
(a cuirass, mail, a bodice) are the body's own shells and stay with the outfits (model.py)."""
import json
import math
import os

from mathutils import Matrix, Vector

import blades
import fpmodel
from body import rest_attr
from rig import rest
from shapes import ellipsoid, loft, plate, sheet, tube_path


def hang(parts, ob, joint):
    ob.data.transform(Matrix.Translation(-rest(joint)))
    rest_attr(ob.data)
    parts.append((ob, joint))


def mirror(fn):
    for s, x in (('L', 1.0), ('R', -1.0)):
        fn(s, x)


# armour

def pointed_helm(parts, metal, guards=None):
    """The classic fighter's helm: its dome drawn in toward the crown, with a nasal and cheek guards (of `guards`, if
    given, else of the dome's metal)."""
    guards = guards or metal
    hang(parts, ellipsoid('helm', (0, -0.04, 1.645), (0.108, 0.13, 0.188), metal, z_cut=1.66,
                           subsurf=2, tilt_x=-14, squash=lambda v: Vector((v.x * (1 - 0.32 * max(v.z, 0) ** 2),
                                                                          v.y * (1 - 0.32 * max(v.z, 0) ** 2), v.z))),
          'head')
    hang(parts, plate('nasal', [(-0.013, 1.71), (0.013, 1.71), (0.009, 1.625), (-0.009, 1.625)], 0.01,
                       guards, 'XZ', (0, -0.165, 0)), 'head')
    mirror(lambda s, x: hang(parts, plate(f'cheek_{s}', [(-0.108, 1.668), (-0.04, 1.668), (-0.045, 1.608),
                                                          (-0.078, 1.59), (-0.1, 1.615)], 0.008,
                                            guards, 'YZ', (0.094 * x, 0, 0)), 'head'))


LOIN = ((1.135, 0.085, 0.128), (0.99, 0.075, 0.122), (0.84, 0.07, 0.126), (0.69, 0.064, 0.134))   # (height, half, depth)
# the woman archer's: from under her top, the front panel to below the knee, the back one broad over her hips
LOIN_F = {'front': ((0.97, 0.08, 0.118), (0.84, 0.074, 0.12), (0.69, 0.068, 0.126), (0.55, 0.062, 0.132)),
          'back': ((0.97, 0.12, 0.13), (0.91, 0.13, 0.15), (0.85, 0.12, 0.15), (0.79, 0.09, 0.14))}


def loincloth(parts, mat, rows_at=LOIN):
    """Front and back panels wrapping the hips: each row an arc, its edges drawn in toward the body. `rows_at` is one
    list of rows for both panels, or one a panel."""
    for side, y in (('front', -1.0), ('back', 1.0)):
        rows = []
        for z, half, depth in (rows_at[side] if isinstance(rows_at, dict) else rows_at):
            d = depth if y < 0 else depth + 0.04
            rows.append([(u * half, (d + 0.004 - 0.04 * u * u) * y, z) for u in (-1.0, -0.5, 0.0, 0.5, 1.0)])
        hang(parts, sheet(f'loin_{side}', rows, mat, thickness=0.006), 'pelvis')


def boots(parts, mat):
    def limb(s, x):
        # the boot: its turned-down cuff, a shaft to the ankle, the foot
        hang(parts, loft(f'cuff_{s}', (0.106 * x, 0.0, 0.47), (0.107 * x, 0.002, 0.40), [
            (0.0, 0.098, 0.1), (0.4, 0.104, 0.106), (1.0, 0.088, 0.09)], mat, subsurf=1), f'shin_{s}')
        hang(parts, loft(f'boot_{s}', (0.107 * x, 0.002, 0.42), (0.11 * x, 0.012, 0.06), [
            (0.0, 0.08, 0.084), (0.3, 0.076, 0.082), (0.7, 0.064, 0.068), (1.0, 0.06, 0.064)], mat), f'shin_{s}')
        hang(parts, loft(f'foot_{s}', (0.11 * x, 0.06, 0.055), (0.115 * x, -0.20, 0.036), [
            (0.0, 0.056, 0.054), (0.3, 0.064, 0.058), (0.8, 0.058, 0.04), (1.0, 0.038, 0.026)], mat), f'foot_{s}')
    mirror(limb)


def pauldrons(M, parts):
    mirror(lambda s, x: hang(parts, ellipsoid(f'pauldron_{s}', (0.19 * x, 0.0, 1.46), (0.14, 0.135, 0.105),
                                                M['silver'], z_cut=1.45, subsurf=2, tilt_y=28 * x, tilt_x=8),
                               f'clav_{s}'))


# weapons

def build_weapon(M, kind):
    """The weapon a spec names ('axe', 'sword'), in its own frame: grip at the origin, the business end up +Z."""
    return WEAPONS[kind](M)


GUARD_TOP = 0.045   # grip to the cross guard's top, where the blade's root sits
# the long blade is blades.py's, from the shape the first-person forge fitted it to (fpmodel.py `longblade`), so one
# blade is seen from either view
BLADE_SHAPE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'WEAPON04-shape.json')


def blade_shape():
    S = fpmodel.defaults('longblade')
    if os.path.exists(BLADE_SHAPE):
        S.update(json.load(open(BLADE_SHAPE)))
    return S


# each metal's hilt: its guard and pommel (the builders below), its grip's girth, the guard's top where the blade sits
HILT = {
    'Steel': ('bar', 'wheel', 0.016, 0.045),
    'Iron': ('stub', 'disc', 0.017, 0.045),
    'Silver': ('balls', 'ball', 0.0155, 0.042),
    'Elven': ('crescent', 'drop', 0.014, 0.045),
    'Dwarven': ('block', 'hex', 0.019, 0.05),
    'Mithril': ('swept', 'ball', 0.0145, 0.045),
    'Adamantium': ('square', 'cube', 0.018, 0.05),
    'Ebony': ('spikes', 'diamond', 0.016, 0.045),
    'Orcish': ('crude', 'spike', 0.018, 0.047),
    'Daedric': ('horns', 'spike', 0.016, 0.045),
}
# each metal but steel's colour (sRGB), how metallic and how rough it is, and its grip's colour; steel wears the
# palette's own `steel`, `blade` and `haft`
METAL_LOOK = {
    'Iron': ((112, 112, 122), 0.5, 0.55, (72, 46, 26)),
    'Silver': ((214, 214, 230), 0.55, 0.25, (40, 32, 62)),
    'Elven': ((212, 212, 226), 0.5, 0.25, (204, 192, 150)),
    'Dwarven': ((196, 164, 52), 0.6, 0.35, (62, 36, 20)),
    'Mithril': ((70, 110, 165), 0.55, 0.3, (30, 40, 70)),
    'Adamantium': ((78, 78, 84), 0.55, 0.35, (40, 40, 42)),
    'Ebony': ((60, 60, 64), 0.4, 0.15, (20, 20, 22)),
    'Orcish': ((84, 112, 52), 0.45, 0.5, (70, 50, 30)),
    'Daedric': ((170, 60, 24), 0.5, 0.3, (26, 10, 10)),
}


def sword_tip(metal='Steel'):
    """Grip to the point of `metal`'s sword: the guard, then its blade's length."""
    return HILT[metal][3] + blades.shape(blade_shape(), metal)['blade_len']


SWORD_TIP = sword_tip()   # the steel sword's reach


def _linear(c):
    return tuple(((v / 255) / 12.92 if v / 255 <= 0.04045 else ((v / 255 + 0.055) / 1.055) ** 2.4) for v in c)


def metal_materials(M, metal='Steel'):
    """The blade's, the guard's and the grip's materials for `metal`. Each is named for the palette's own (`steel.Iron`
    is a steel, `blade.Iron` a blade) so the fitter reads it in the class of the material it stands for."""
    if metal == 'Steel':
        return M['steel'], M['blade'], M['haft']
    import materials
    rgb, metallic, rough, grip = METAL_LOOK[metal]
    blade = materials.plain(f'steel.{metal}', _linear(rgb), metal=metallic, rough=rough, spec=0.6)
    guard = materials.plain(f'blade.{metal}', _linear(tuple(v * 0.7 for v in rgb)), metal=min(metallic + 0.3, 1.0),
                            rough=rough)
    return blade, guard, materials.plain(f'haft.{metal}', _linear(grip), rough=0.6)


def _guard(kind, top, mat):
    """The cross guard: the blade's root sits on its top (`top`) at the middle."""
    if kind == 'bar':
        return [plate('sword_guard', [(-0.1, 0.02), (0.1, 0.02), (0.1, top), (-0.1, top)], 0.022, mat, 'XZ')]
    if kind == 'stub':
        return [plate('sword_guard', [(-0.085, 0.017), (0.085, 0.017), (0.085, top), (-0.085, top)], 0.034, mat, 'XZ')]
    if kind == 'balls':
        obs = [plate('sword_guard', [(-0.088, 0.026), (0.088, 0.026), (0.088, top), (-0.088, top)], 0.018, mat, 'XZ')]
        return obs + [ellipsoid(f'sword_guard_{s}', (0.097 * x, 0, (0.026 + top) / 2), (0.014, 0.014, 0.014), mat)
                      for s, x in (('L', 1), ('R', -1))]
    if kind == 'crescent':   # its arms sweep up beside the blade
        out = [(0.0, 0.022), (0.06, 0.028), (0.1, 0.05), (0.112, 0.078), (0.1, 0.08), (0.088, 0.06), (0.05, top)]
        pts = [(x, z) for x, z in out] + [(-x, z) for x, z in reversed(out)]
        return [plate('sword_guard', pts, 0.016, mat, 'XZ')]
    if kind == 'block':
        return [plate('sword_guard', [(-0.075, 0.012), (0.075, 0.012), (0.075, top), (-0.075, top)], 0.04, mat, 'XZ')]
    if kind == 'swept':
        out = [(0.0, 0.026), (0.04, 0.026), (0.1, 0.068), (0.085, 0.072), (0.03, top)]
        pts = [(x, z) for x, z in out] + [(-x, z) for x, z in reversed(out)]
        return [plate('sword_guard', pts, 0.014, mat, 'XZ')]
    if kind == 'square':
        return [plate('sword_guard', [(-0.11, 0.015), (0.11, 0.015), (0.11, top), (-0.11, top)], 0.04, mat, 'XZ')]
    if kind == 'spikes':   # two spikes up beside the blade, a point down onto the grip
        out = [(0.0, 0.016), (0.03, 0.03), (0.075, 0.022), (0.13, 0.085), (0.07, top)]
        pts = [(x, z) for x, z in out] + [(-x, z) for x, z in reversed(out)]
        return [plate('sword_guard', pts, 0.02, mat, 'XZ')]
    if kind == 'crude':   # a thick bar, its ends hammered down
        out = [(0.0, 0.024), (0.07, 0.024), (0.085, 0.0), (0.1, 0.0), (0.092, top)]
        pts = [(x, z) for x, z in out] + [(-x, z) for x, z in reversed(out)]
        return [plate('sword_guard', pts, 0.03, mat, 'XZ')]
    if kind == 'horns':   # a short plate, and a horn each side curling up beside the blade
        obs = [plate('sword_guard', [(-0.042, 0.02), (0.042, 0.02), (0.042, top), (-0.042, top)], 0.026, mat, 'XZ')]
        for s, x in (('L', 1), ('R', -1)):
            obs.append(tube_path(f'sword_guard_{s}', [(0.035 * x, 0, 0.033), (0.08 * x, 0, 0.04), (0.112 * x, 0, 0.07),
                                                      (0.118 * x, 0, 0.105), (0.106 * x, 0, 0.135)],
                                 lambda t: 0.012 * (1 - t) + 0.003, mat, n=8))
        return obs
    raise KeyError(kind)


def _pommel(kind, mat):
    """The pommel, under the grip's foot (-0.175)."""
    if kind == 'wheel':
        return [loft('sword_pommel', (0, 0, -0.205), (0, 0, -0.165), [(0, 0.022, 0.022), (0.5, 0.03, 0.03),
                                                                    (1, 0.022, 0.022)], mat, subsurf=1)]
    if kind == 'disc':   # a wheel turned edge-on to the grip
        return [loft('sword_pommel', (0, -0.018, -0.196), (0, 0.018, -0.196), [(0, 0.03, 0.03), (0.5, 0.033, 0.033),
                                                                             (1, 0.03, 0.03)], mat, subsurf=1)]
    if kind == 'ball':
        return [ellipsoid('sword_pommel', (0, 0, -0.192), (0.021, 0.021, 0.021), mat)]
    if kind == 'drop':
        return [ellipsoid('sword_pommel', (0, 0, -0.202), (0.016, 0.016, 0.03), mat)]
    if kind == 'hex':
        return [plate('sword_pommel', [(0.028 * math.cos(a), -0.197 + 0.028 * math.sin(a))
                                       for a in (math.pi / 6 + k * math.pi / 3 for k in range(6))], 0.04, mat, 'XZ')]
    if kind == 'cube':
        return [plate('sword_pommel', [(-0.025, -0.22), (0.025, -0.22), (0.025, -0.172), (-0.025, -0.172)], 0.04, mat,
                      'XZ')]
    if kind == 'diamond':
        return [plate('sword_pommel', [(0, -0.168), (0.026, -0.195), (0, -0.238), (-0.026, -0.195)], 0.034, mat, 'XZ')]
    if kind == 'spike':
        return [ellipsoid('sword_pommel', (0, 0, -0.186), (0.019, 0.019, 0.016), mat),
                plate('sword_spike', [(-0.011, -0.19), (0.011, -0.19), (0, -0.25)], 0.016, mat, 'XZ')]
    raise KeyError(kind)


def build_sword(M, metal='Steel'):
    """The long sword of `metal` in its own frame: the right fist's grip at the origin under the guard, the blade up
    +Z and flat in the XZ plane, the hilt long enough below for the left fist."""
    import bpy
    guard_kind, pommel_kind, grip_r, top = HILT[metal]
    steel, metal_mat, grip = metal_materials(M, metal)
    # the grip a loft from the pommel to the guard, run on into both: smoothing rounds a loft's ends to points, and
    # inside them the points never show
    swell = grip_r * 1.094
    obs = [loft('sword_hilt', (0, 0, -0.175), (0, 0, 0.025), [(-0.06, grip_r, grip_r), (0.0, grip_r, grip_r),
                                                            (0.5, swell, swell), (1.0, grip_r, grip_r),
                                                            (1.03, grip_r, grip_r)], grip, subsurf=1)]
    obs += _pommel(pommel_kind, metal_mat)
    obs += _guard(guard_kind, top, metal_mat)
    # steel at the first-person forge's own rows, so its blade is that forge's to the vertex
    v, faces, _ = blades.long_blade(blade_shape(), metal, rows=fpmodel.ROWS if metal == 'Steel' else blades.ROWS)
    me = bpy.data.meshes.new('sword_blade')
    me.from_pydata((v + (0.0, 0.0, top)).tolist(), [], faces.tolist())
    me.materials.append(steel)
    me.update()
    me.shade_smooth()
    rest_attr(me)
    ob = bpy.data.objects.new('sword_blade', me)
    bpy.context.scene.collection.objects.link(ob)
    obs.append(ob)
    return obs


def build_axe(M):
    """The war axe in its own frame: grip at the origin, haft up +Z, blades in the XZ plane."""
    obs = [tube_path('axe_haft', [(0, 0, -0.12), (0, 0, 0.4), (0, 0, 0.80)], 0.019, M['haft'])]
    obs.append(loft('axe_socket', (0, 0, 0.48), (0, 0, 0.77), [(0, 0.03, 0.03), (1, 0.03, 0.03)],
                    M['blade'], subsurf=0))
    for x in (1.0, -1.0):
        pts = [(0.025, 0.51), (0.07, 0.54), (0.135, 0.475), (0.195, 0.495), (0.215, 0.62), (0.195, 0.745),
               (0.135, 0.765), (0.07, 0.70), (0.025, 0.73)]
        obs.append(plate('axe_blade', [(a * x, b) for a, b in pts], 0.02, M['blade'], 'XZ'))
        obs.append(plate('axe_edge', [(a * x, b) for a, b in
                                      ((0.19, 0.492), (0.222, 0.62), (0.19, 0.748), (0.205, 0.62))],
                         0.022, M['edge'], 'XZ'))
    obs.append(plate('axe_spike', [(-0.022, 0.77), (0.022, 0.77), (0.0, 0.92)], 0.02, M['blade'], 'XZ'))
    return obs


BOW_HALF = 0.66   # the length of each limb, grip to tip
BOW_ARC = 0.336   # radians each braced limb's tip turns from straight: the tips 0.11 m behind the grip


def build_bow(M):
    """The long bow in its own frame: the left-hand grip at the origin, limbs along +-Z, its back toward -Y. It is
    made straight; shape.py bends it, braced and as far as it is drawn, and lays on its fitted size."""
    pts = [(0, 0, i * BOW_HALF / 12) for i in range(-12, 13)]
    return [tube_path('bow', pts, lambda t: 0.011 + 0.007 * (1 - abs(2 * t - 1)), M['wood'], n=6)]


def bow_tips(draw=0.0):
    import shape
    return tuple(Vector(shape.bow_point((0, 0, z), draw=draw)) for z in (BOW_HALF, -BOW_HALF))


def string_mesh(M, a, nock, b):
    return tube_path('bowstring', [a, nock, b], 0.003, M['string'], n=4, subsurf=0)


def arrow_mesh(M, nock, tip):
    return tube_path('arrow', [nock, tip], 0.005, M['wood'], n=4, subsurf=0)


WEAPONS = {'axe': build_axe, 'sword': build_sword}   # each weapon a spec may name
