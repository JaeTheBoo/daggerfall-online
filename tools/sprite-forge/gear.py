"""The forge's gear: the weapons and the rigid pieces of armour, each built in one place for whatever figure wears it.

A weapon is built in its own frame, in metres: its grip (the bow's riser) at the origin, its business end up +Z. Any
view that holds it places that frame in the hand. A rigid piece of armour is built where it sits on the body at rest
and hung on the joint that carries it (`hang`), so it moves with that joint. The layers that follow the body's surface
(a cuirass, mail, a bodice) are the body's own shells and stay with the outfits (model.py)."""
import json
import os

import numpy as np
from mathutils import Matrix, Vector

import blades
import fpmodel
import materials
import metals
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


# the long blade is blades.py's, from the shape the first-person forge fitted it to (fpmodel.py `longblade`), so one
# blade is seen from either view
BLADE_SHAPE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'WEAPON04-shape.json')


def blade_shape():
    S = fpmodel.defaults('longblade')
    if os.path.exists(BLADE_SHAPE):
        S.update(json.load(open(BLADE_SHAPE)))
    return S


def sword_tip(metal='Steel'):
    """Grip to the point of `metal`'s sword: its guard's top, then its blade's length."""
    return metals.TOPS[metal] + blades.shape(blade_shape(), metal)['blade_len']


SWORD_TIP = sword_tip()   # the steel sword's reach


def build_sword(M, metal='Steel'):
    """The long sword of `metal` in its own frame: the right fist's grip at the origin under the guard, the blade up
    +Z and flat in the XZ plane, the hilt long enough below for the left fist. Its hilt is the metal's own
    (metals.py); steel's blade wears the palette's `steel`, every other metal's its own metal and, for daedric, its
    glow."""
    import bpy
    P = metals.palette(metal)
    obs = metals.hilt(metal, P)
    top = metals.TOPS[metal]
    # steel at the first-person forge's own rows, so its blade is that forge's to the vertex
    v, faces, mats = blades.long_blade(blade_shape(), metal, rows=fpmodel.ROWS if metal == 'Steel' else blades.ROWS)
    me = bpy.data.meshes.new('sword_blade')
    me.from_pydata((v + (0.0, 0.0, top)).tolist(), [], faces.tolist())
    me.materials.append(M['steel'] if metal == 'Steel' else P['metal'])
    if 'glow' in P:
        me.materials.append(P['glow'])
    me.polygons.foreach_set('material_index', mats.tolist())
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


# each bow type: its limb a share of the long bow's, its braced turn a share of the long bow's fitted turn, and the
# radians its last share turns back toward the target (the first-person forge's types, fpbow.py BOW_TYPES): the long
# bow an even arc, the short bow shorter, bent harder and recurved
BOW_KINDS = {'long': (1.0, 1.0, 0.0), 'short': (0.75, 1.64, 0.9)}
BOW_GRIP = 0.045   # metres of the stave either side of the grip that are the wrapped riser, not a limb
# a bow's metal (`bowmetal`) onto the steel band from its foot to its top, share for share as the armour's metal is
# rendered (armour.py METAL_GRADE's): a limb is too thin to lose its shaded half to the blacks under the band, as plate
# does, so its shade stays the metal's own colour
BOW_METAL_GRADE = {'lum': [[37.0, 73.3, 103.3, 159.3, 188.0, 212.3, 255.0], [44.0, 52.0, 64.0, 100.0, 130.0, 160.0, 220.0]]}


def build_metal_bow(M, metal, kind):
    """`metal`'s own bow of type `kind` (bows.py, the first-person forge's designs) in the long bow's frame, made
    straight as `build_bow` is: a wrapped riser and two limbs and their work, seen in the bow's plane. Its metal is
    grey, which the game lays the bow's metal ramp on; its wood is its metal's own (bows.py `WOODS`), else the yew."""
    import bpy
    import armour
    import bows
    share = BOW_KINDS[kind][0]
    half = BOW_HALF * share
    A = armour.palette(metal, M)
    plate, rough, _ = armour.FINISH[metal]
    grey = materials.plain(f'bowmetal.{metal}', (plate, plate, plate), metal=0.15, rough=rough, spec=0.6)
    wood = (materials.plain(f'wood.{metal}', metals._linear(bows.WOODS[metal]), rough=0.5) if metal in bows.WOODS
            else M['wood'])
    stuffs = {'wood': wood, 'metal': grey, 'vein': A['glow'], 'cord': A['strap']}
    s = np.linspace(BOW_GRIP, half, 40)
    r = 0.018 - 0.007 * s / half   # the stave's girth, thickest at the grip (build_bow's)
    pieces = []
    for sign in (1.0, -1.0):
        c = np.stack([np.zeros_like(s), np.zeros_like(s), sign * s], axis=1)
        back = np.tile([0.0, -1.0, 0.0], (len(s), 1))
        pieces += bows.limb(bows.look(metal), c, back, r, r, (1.0, 0.0, 0.0), seen='side', span=half - BOW_GRIP)
    grip = np.linspace(-BOW_GRIP - 0.004, BOW_GRIP + 0.004, 6)
    ring = np.full(len(grip), 0.0195)
    pieces.append((*bows.tube(np.stack([0 * grip, 0 * grip, grip], axis=1), [[1.0, 0.0, 0.0]] * len(grip),
                              [[0.0, -1.0, 0.0]] * len(grip), ring, ring, n=10), 'cord'))
    names = list(stuffs)
    vs, fs, ms, base = [], [], [], 0
    for v, q, stuff in pieces:
        vs.append(v)
        fs.append(np.asarray(q) + base)
        ms.append(np.full(len(q), names.index(stuff)))
        base += len(v)
    name = f'bow_{kind}'
    me = bpy.data.meshes.new(name)
    me.from_pydata(np.concatenate(vs).tolist(), [], np.concatenate(fs).tolist())
    for n in names:
        me.materials.append(stuffs[n])
    me.polygons.foreach_set('material_index', np.concatenate(ms).tolist())
    me.update()
    me.shade_smooth()
    rest_attr(me)
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    return [ob]


def bow_tips(draw=0.0, kind='long'):
    import shape
    half = BOW_HALF * BOW_KINDS[kind][0]
    return tuple(Vector(shape.bow_point((0, 0, z), draw=draw, kind=kind)) for z in (half, -half))


def string_mesh(M, a, nock, b):
    return tube_path('bowstring', [a, nock, b], 0.003, M['string'], n=4, subsurf=0)


def arrow_mesh(M, nock, tip):
    return tube_path('arrow', [nock, tip], 0.005, M['wood'], n=4, subsurf=0)


WEAPONS = {'axe': build_axe, 'sword': build_sword}   # each weapon a spec may name
