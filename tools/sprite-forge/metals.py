"""The metals' own look, made for any weapon: each metal's materials, and the parts a hilt is built of.

Each metal is a culture's work, and its weapons share one language of parts (`HILTS`): iron a smith's plain bar and
wheel, steel's squared and collared, silver's scrolled, the Altmer's elven in layered wings and a leaf, the Dwemer's
dwarven in stepped blocks and bolts, mithril fine and thin, adamantium broad and riveted, the Dunmer's ebony in black
spikes, the Orsimer's orcish in horns and claws, the daedric in horns, barbs and glow. A part is built in the weapon's
own frame, in metres: the grip's middle on the Z axis, the blade's plane XZ, its faces toward -Y and +Y.

The parts: `sweep` runs a section along a path (a quillon, a horn, a spike), `lathe` turns a profile about an axis (a
pommel, a collar, a rivet; few sides make it faceted), `grip` wraps a section in leather or cord, `block` is a chamfered
box. Each metal's colours are its own (`LOOK`); the first-person blade is still dyed by the game."""
import math

import numpy as np
from mathutils import Vector

from body import rest_attr

# each metal's colours (sRGB): its metal, its fittings' metal, its grip, an accent (gold, a gem), and how metallic and
# how rough the metal is
LOOK = {
    'Iron': {'metal': (112, 112, 124), 'fit': (92, 92, 102), 'grip': (72, 46, 26), 'metallic': 0.5, 'rough': 0.6},
    'Steel': {'metal': (176, 176, 182), 'fit': (120, 120, 126), 'grip': (64, 40, 24), 'metallic': 0.6, 'rough': 0.35},
    'Silver': {'metal': (214, 214, 230), 'fit': (200, 200, 216), 'grip': (40, 34, 70), 'metallic': 0.7, 'rough': 0.22},
    'Elven': {'metal': (222, 218, 206), 'fit': (212, 170, 70), 'grip': (204, 192, 150), 'accent': (212, 170, 70),
              'gem': (190, 214, 236), 'metallic': 0.6, 'rough': 0.25},
    'Dwarven': {'metal': (190, 150, 60), 'fit': (170, 128, 48), 'grip': (60, 36, 22), 'metallic': 0.85, 'rough': 0.35},
    'Mithril': {'metal': (120, 150, 200), 'fit': (150, 176, 214), 'grip': (30, 40, 80), 'accent': (40, 80, 200),
                'metallic': 0.7, 'rough': 0.25},
    'Adamantium': {'metal': (82, 90, 86), 'fit': (70, 78, 74), 'grip': (44, 42, 40), 'metallic': 0.75, 'rough': 0.3},
    'Ebony': {'metal': (34, 32, 36), 'fit': (28, 26, 30), 'grip': (18, 16, 18), 'metallic': 0.5, 'rough': 0.08},
    'Orcish': {'metal': (78, 100, 56), 'fit': (66, 84, 48), 'grip': (78, 54, 32), 'metallic': 0.55, 'rough': 0.6},
    'Daedric': {'metal': (70, 20, 16), 'fit': (52, 14, 12), 'grip': (22, 10, 10), 'glow': (255, 90, 20),
                'metallic': 0.7, 'rough': 0.25},
}


# each metal's surface, read off the part's rest position so it rides the part: its pattern and how far it darkens,
# how high it raises the surface, and the texture's scale (metres)
SURFACE = {
    'Iron': ('hammered', 0.78, 0.35, 70.0),     # hammer marks under a mottled patina
    'Steel': ('brushed', 0.9, 0.06, 6.0),       # fine grain drawn along the blade
    'Silver': ('etched', 0.88, 0.12, 30.0),     # polish over faint etched swirls
    'Elven': ('flowing', 0.86, 0.12, 18.0),     # flowing lines, as the Altmer work their metal
    'Dwarven': ('panels', 0.78, 0.3, 26.0),     # the Dwemer's square panels
    'Mithril': ('brushed', 0.84, 0.05, 3.0),    # a long sheen
    'Adamantium': ('crystal', 0.8, 0.18, 45.0),  # crystalline facets
    'Ebony': ('glass', 0.86, 0.04, 10.0),       # volcanic glass's streaks
    'Orcish': ('pitted', 0.68, 0.55, 110.0),    # pitted, rough-forged
    'Daedric': ('cracked', 0.6, 0.3, 40.0),     # cracks in dark metal
}


def surface(m, metal, rgb=None, grey=None):
    """Lay `metal`'s surface on material `m`: its pattern darkens the colour (`rgb`, linear, or a `grey` level) to its
    share in the pattern's hollows, and raises the surface by its bump."""
    kind, low, bump, scale = SURFACE[metal]
    nt, L = m.node_tree, m.node_tree.links
    b = nt.nodes['Principled BSDF']
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type, at.attribute_name = 'GEOMETRY', 'rest'
    mp = nt.nodes.new('ShaderNodeMapping')
    stretch = {'brushed': (60.0, 60.0, 1.0), 'glass': (25.0, 25.0, 1.0)}.get(kind, (1.0, 1.0, 1.0))
    mp.inputs['Scale'].default_value = tuple(scale * k for k in stretch)
    L.new(at.outputs['Vector'], mp.inputs['Vector'])
    if kind in ('hammered', 'crystal', 'cracked'):
        tex = nt.nodes.new('ShaderNodeTexVoronoi')
        tex.feature = 'DISTANCE_TO_EDGE' if kind == 'cracked' else 'F1'
        out = tex.outputs['Distance']
    elif kind == 'panels':
        tex = nt.nodes.new('ShaderNodeTexBrick')
        tex.inputs['Mortar Size'].default_value = 0.03
        out = tex.outputs['Fac']
    elif kind == 'flowing':
        tex = nt.nodes.new('ShaderNodeTexWave')
        tex.wave_type = 'BANDS'
        tex.inputs['Distortion'].default_value = 10.0
        tex.inputs['Detail'].default_value = 3.0
        out = tex.outputs['Fac']
    else:   # brushed, etched, glass, pitted: noise
        tex = nt.nodes.new('ShaderNodeTexNoise')
        tex.inputs['Detail'].default_value = 8.0 if kind == 'pitted' else 4.0
        out = tex.outputs['Fac']
    tex.inputs['Scale'].default_value = 1.0
    L.new(mp.outputs['Vector'], tex.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    # where the pattern reads as a hollow: a crack's edge, a panel's seam, a pit; elsewhere the bare metal
    lo_at, hi_at = {'cracked': (0.0, 0.05), 'panels': (0.0, 1.0), 'pitted': (0.55, 0.62), 'hammered': (0.1, 0.5),
                    'crystal': (0.0, 0.6)}.get(kind, (0.3, 0.7))
    base = (grey,) * 3 if grey is not None else rgb
    hollow = tuple(c * low for c in base)
    if kind == 'panels':   # brick's Fac is 1 on the mortar: the seam the hollow
        ramp.color_ramp.elements[0].color, ramp.color_ramp.elements[1].color = (*base, 1), (*hollow, 1)
    else:
        ramp.color_ramp.elements[0].color, ramp.color_ramp.elements[1].color = (*hollow, 1), (*base, 1)
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[1].position = lo_at, hi_at
    L.new(out, ramp.inputs['Fac'])
    L.new(ramp.outputs['Color'], b.inputs['Base Color'])
    bp = nt.nodes.new('ShaderNodeBump')
    bp.inputs['Strength'].default_value = bump
    bp.inputs['Distance'].default_value = 0.002
    L.new(out, bp.inputs['Height'])
    L.new(bp.outputs['Normal'], b.inputs['Normal'])
    if kind == 'glass':
        b.inputs['Roughness'].default_value = 0.05
    return m


def _linear(c):
    return tuple(((v / 255) / 12.92 if v / 255 <= 0.04045 else ((v / 255 + 0.055) / 1.055) ** 2.4) for v in c)


def palette(metal):
    """`metal`'s materials by role: its blade's metal, its fittings, its grip, its accent and its glow. Each is named
    for the palette's own (`steel.Iron` a steel, `blade.Iron` a blade, `haft.Iron` a haft) so the fitter reads it in
    the class of the material it stands for."""
    import materials
    L = LOOK[metal]
    out = {'metal': surface(materials.plain(f'steel.{metal}', _linear(L['metal']), metal=L['metallic'],
                                            rough=L['rough'], spec=0.6), metal, rgb=_linear(L['metal'])),
           'fit': surface(materials.plain(f'blade.{metal}', _linear(L['fit']), metal=min(L['metallic'] + 0.2, 1.0),
                                          rough=L['rough']), metal, rgb=_linear(L['fit'])),
           'grip': materials.plain(f'haft.{metal}', _linear(L['grip']), rough=0.7, spec=0.3)}
    out['accent'] = (materials.plain(f'edge.{metal}', _linear(L['accent']), metal=1.0, rough=0.2)
                     if 'accent' in L else out['fit'])
    if 'gem' in L:
        out['gem'] = materials.plain(f'edge.{metal}.gem', _linear(L['gem']), rough=0.05, spec=1.0)
    if 'glow' in L:
        m = materials.plain(f'edge.{metal}.glow', _linear(L['glow']), rough=0.5)
        b = m.node_tree.nodes['Principled BSDF']
        b.inputs['Emission Color'].default_value = (*_linear(L['glow']), 1)
        b.inputs['Emission Strength'].default_value = 6.0
        out['glow'] = m
    return out


# ---- the parts

def _object(name, verts, faces, mat, smooth=True):
    import bpy
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(map(float, v)) for v in verts], [], [tuple(int(i) for i in f) for f in faces])
    me.materials.append(mat)
    me.update()
    if smooth:
        me.shade_smooth()
    else:
        me.shade_flat()
    rest_attr(me)
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def rings(name, loops, mat, caps=(True, True), smooth=True):
    """A closed surface through `loops` (each the same number of points, in order round), capped at either end."""
    loops = [np.asarray(lp, dtype=np.float64) for lp in loops]
    n = len(loops[0])
    verts = np.concatenate(loops)
    faces = [(i * n + k, i * n + (k + 1) % n, (i + 1) * n + (k + 1) % n, (i + 1) * n + k)
             for i in range(len(loops) - 1) for k in range(n)]
    verts = list(verts)
    for end, at in ((0, caps[0]), (len(loops) - 1, caps[1])):
        if not at:
            continue
        centre = len(verts)
        verts.append(loops[end].mean(axis=0))
        for k in range(n):
            a, b = end * n + k, end * n + (k + 1) % n
            faces.append((centre, b, a) if end == 0 else (centre, a, b))
    return _object(name, verts, faces, mat, smooth)


def section(kind, a, b=None, n=24):
    """A closed section, `a` across and `b` deep (half-sizes): round, square (rounded), octagon, diamond, lens, star."""
    b = a if b is None else b
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    c, s = np.cos(t), np.sin(t)
    if kind == 'round':
        return np.stack([a * c, b * s], 1)
    if kind == 'square':
        p = 4.0
        return np.stack([a * np.sign(c) * np.abs(c) ** (2 / p), b * np.sign(s) * np.abs(s) ** (2 / p)], 1)
    if kind == 'octagon':
        k = np.cos(np.pi / 8) / np.cos(((t + np.pi / 8) % (np.pi / 4)) - np.pi / 8)
        return np.stack([a * c * k, b * s * k], 1)
    if kind == 'diamond':
        k = 1 / (np.abs(c) + np.abs(s))
        return np.stack([a * c * k, b * s * k], 1)
    if kind == 'lens':   # two arcs meeting in edges along the across axis
        return np.stack([a * c, b * s * np.abs(s) ** 0.3], 1)
    if kind == 'star':   # a ridged horn: six ridges round it
        k = 1 + 0.25 * np.cos(6 * t)
        return np.stack([a * c * k, b * s * k], 1)
    raise KeyError(kind)


def sweep(name, path, sec, mat, scale=lambda t: (1.0, 1.0), up=(0.0, 0.0, 1.0), caps=(True, True), smooth=True,
          point=False):
    """`sec` (a section's points, its first axis across the path's side, its second toward `up`) run along `path`,
    sized by `scale(t)` at each share `t` of the way; with `point` the far end closes to a point."""
    path = [Vector(p) for p in path]
    up = Vector(up)
    loops = []
    for i, p in enumerate(path):
        tan = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        side = tan.cross(up)
        if side.length < 1e-6:
            side = tan.cross(Vector((0, 1, 0)))
        side.normalize()
        upv = side.cross(tan).normalized()
        su, sv = scale(i / (len(path) - 1))
        if point and i == len(path) - 1:
            su, sv = 1e-4, 1e-4
        loops.append([p + side * (u * su) + upv * (v * sv) for u, v in sec])
    return rings(name, loops, mat, caps=(caps[0], caps[1] and not point), smooth=smooth)


def lathe(name, profile, mat, sides=24, axis='Z', at=(0.0, 0.0, 0.0), phase=0.0, smooth=True, squash=1.0):
    """`profile` (each a radius and a height along `axis`, in order) turned about the axis through `at`. Few sides make
    it faceted; `squash` flattens it across Y."""
    at = Vector(at)
    t = np.linspace(0, 2 * np.pi, sides, endpoint=False) + phase
    loops = []
    for r, h in profile:
        r = max(r, 1e-5)
        if axis == 'Z':
            loops.append([at + Vector((r * math.cos(a), r * math.sin(a) * squash, h)) for a in t])
        elif axis == 'Y':
            loops.append([at + Vector((r * math.cos(a), h, r * math.sin(a))) for a in t])
        else:
            loops.append([at + Vector((h, r * math.cos(a) * squash, r * math.sin(a))) for a in t])
    return rings(name, loops, mat, smooth=smooth)


def block(name, centre, size, mat, bevel=0.2):
    """A box `size` (full sizes x, y, z) at `centre`, its edges along Z chamfered by `bevel` of the smaller side."""
    cx, cy, cz = centre
    hx, hy, hz = (s / 2 for s in size)
    c = bevel * min(hx, hy)
    ring = [(hx, hy - c), (hx - c, hy), (-hx + c, hy), (-hx, hy - c), (-hx, -hy + c), (-hx + c, -hy), (hx - c, -hy),
            (hx, -hy + c)]
    e = bevel * hz
    loops = [[(cx + x * k, cy + y * k, cz + z) for x, y in ring] for z, k in
             ((-hz, 1 - bevel * 0.5), (-hz + e, 1.0), (hz - e, 1.0), (hz, 1 - bevel * 0.5))]
    return rings(name, loops, mat, smooth=False)


def grip(name, z0, z1, r, mat, kind='round', wrap='strip', aspect=1.0, pitch=0.02, depth=0.0012, swell=0.07,
         n=48, rows=110, risers=0):
    """A grip from `z0` up to `z1`: `kind`'s section, `r` across (times `aspect` along X, the blade's edges), swelling
    a little in its middle, wrapped: `strip` a leather strip spiralled on with each turn overlapping the last, `cord`
    a cord wound close, `cross` two cords crossed, `bands` ribbed, `plain` bare. `risers` cords laid round the core
    under the wrap stand up through it as rings."""
    sec = section(kind, r * aspect, r, n)
    th = np.arctan2(sec[:, 1], sec[:, 0])
    loops = []
    for z in np.linspace(z0, z1, rows):
        u = (z - z0) / (z1 - z0)
        k = 1 + swell * math.sin(math.pi * u)
        ends = min(1.0, min(z - z0, z1 - z) / 0.004)   # the wrap eases off where a collar or the guard covers it
        ph = (z - z0) / pitch + th / (2 * np.pi)
        if wrap == 'strip':
            d = depth * (ph - np.floor(ph))
        elif wrap == 'cord':
            d = depth * np.sqrt(np.abs(np.sin(np.pi * ph)))
        elif wrap == 'cross':
            q = (z - z0) / pitch - th / (2 * np.pi)
            d = depth * np.maximum(1 - np.abs(2 * (ph % 1) - 1), 1 - np.abs(2 * (q % 1) - 1)) ** 2
        elif wrap == 'bands':
            d = depth * np.full(len(th), max(0.0, math.cos(2 * math.pi * (z - z0) / pitch)) ** 4)
        else:
            d = np.zeros(len(th))
        if risers:   # each riser a soft ring, evenly spaced between the ends
            at = (np.arange(risers) + 1) / (risers + 1)
            d = d + 2.2 * depth * float(np.exp(-((u - at[:, None]) / 0.028) ** 2).sum())
        rad = np.hypot(sec[:, 0], sec[:, 1])
        grow = (rad * k + d * ends) / np.maximum(rad, 1e-9)
        loops.append(np.stack([sec[:, 0] * grow, sec[:, 1] * grow, np.full(len(th), z)], 1))
    return rings(name, loops, mat)


def collar(name, z, h, r, mat, kind='round', aspect=1.0, n=48, beads=0):
    """A ferrule round a grip at `z`, `h` tall, chamfered at both ends; `beads` rings of beading along it."""
    sec = section(kind, r * aspect, r, n)
    hs = np.linspace(-h / 2, h / 2, 9 if beads else 4)
    loops = []
    for i, dz in enumerate(hs):
        e = min(i, len(hs) - 1 - i)
        k = 0.92 if e == 0 else 1.0
        if beads and 0 < e:
            k += 0.06 * abs(math.sin(math.pi * beads * (dz + h / 2) / h))
        loops.append(np.stack([sec[:, 0] * k, sec[:, 1] * k, np.full(n, z + dz)], 1))
    return rings(name, loops, mat)


def rivet(name, at, mat, r=0.004, face=-1.0):
    """A domed rivet head on a face (its normal along Y, `face` -1 the front, 1 the back)."""
    prof = [(r * math.cos(a), r * 0.6 * math.sin(a) * face) for a in np.linspace(0, math.pi / 2, 6)]
    return lathe(name, prof, mat, sides=12, axis='Y', at=at)


def mirror_x(fn):
    """A part built for the right side (+X) and again for the left."""
    return [fn(1.0, 'R'), fn(-1.0, 'L')]


# ---- the hilts: each metal's guard, grip and pommel, the grip from the pommel (GRIP_FOOT) up into the guard

GRIP_FOOT = -0.172


def _bar(name, half, z, mat, kind, a, b, droop=0.0, flare=1.0, n=13):
    """A cross guard's bar along X through z, `half` long each way, ends drooping `droop` and grown `flare` times."""
    xs = np.linspace(-half, half, n)
    path = [(x, 0.0, z - droop * (x / half) ** 2) for x in xs]
    return sweep(name, path, section(kind, b, a, 16), mat,
                 scale=lambda t: (1 + (flare - 1) * abs(2 * t - 1) ** 2,) * 2)


def _iron(P):
    obs = [_bar('sword_guard', 0.086, 0.031, P['fit'], 'square', 0.0095, 0.0125, droop=0.008, flare=0.85),
           block('sword_guard_block', (0, 0, 0.031), (0.026, 0.03, 0.026), P['fit'])]
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.022, 0.0165, P['grip'], aspect=1.12, wrap='strip', pitch=0.024,
                    depth=0.0014, risers=3))
    obs.append(collar('sword_collar', 0.016, 0.008, 0.0192, P['fit'], aspect=1.12))
    obs.append(lathe('sword_pommel', [(0.0, 0.013), (0.025, 0.013), (0.031, 0.009), (0.032, 0.0), (0.031, -0.009),
                                      (0.025, -0.013), (0.0, -0.013)], P['fit'], sides=28, axis='Y',
                     at=(0, 0, -0.203), smooth=False))
    obs.append(block('sword_peen', (0, 0, -0.234), (0.012, 0.012, 0.008), P['fit']))
    return obs, 0.044


def _steel(P):
    obs = [_bar('sword_guard', 0.094, 0.033, P['fit'], 'square', 0.0085, 0.012, flare=1.3)]
    obs += mirror_x(lambda x, s: block(f'sword_guard_{s}', (0.1 * x, 0, 0.033), (0.014, 0.03, 0.022), P['fit']))
    for y, s in ((-0.0128, 'F'), (0.0128, 'B')):   # a diamond langet over the blade's root on each face
        diamond = [(0.0, 0.012), (0.017, 0.033), (0.0, 0.058), (-0.017, 0.033)]
        obs.append(sweep(f'sword_langet_{s}', [(0, y - 0.0015, 0.0), (0, y + 0.0015, 0.0)],
                         [(x, z) for x, z in diamond], P['fit'], up=(0, 0, 1), smooth=False))
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.022, 0.016, P['grip'], aspect=1.06, wrap='strip', pitch=0.016,
                    depth=0.0009))
    obs += [collar('sword_collar_top', 0.017, 0.009, 0.0185, P['fit'], aspect=1.06),
            collar('sword_collar_foot', GRIP_FOOT + 0.004, 0.01, 0.0185, P['fit'], aspect=1.06)]
    obs.append(lathe('sword_pommel', [(0.0, 0.0145), (0.011, 0.0145), (0.013, 0.012), (0.024, 0.012), (0.03, 0.007),
                                      (0.03, -0.007), (0.024, -0.012), (0.013, -0.012), (0.011, -0.0145),
                                      (0.0, -0.0145)], P['fit'], sides=12, axis='Y', at=(0, 0, -0.203), smooth=False))
    obs.append(block('sword_peen', (0, 0, -0.238), (0.011, 0.011, 0.007), P['fit']))
    return obs, 0.045


def _scroll(name, end, side, mat):
    """A scroll curled at a quillon's end: one turn, tightening, out and back up."""
    pts = []
    for k in range(20):
        a = -math.pi / 2 + k / 19 * 1.7 * math.pi
        r = 0.0075 * (1 - 0.6 * k / 19)
        pts.append((end[0] + side * (0.0055 + r * math.cos(a)), 0.0, end[2] + 0.0075 + r * math.sin(a)))
    return sweep(name, [end] + pts, section('round', 0.0032), mat, scale=lambda t: (1 - 0.45 * t,) * 2)


def _silver(P):
    path = [(x, 0.0, 0.034 - 0.032 * (abs(x) / 0.088) ** 2.2) for x in np.linspace(-0.088, 0.088, 17)]
    obs = [sweep('sword_guard', path, section('diamond', 0.0075, 0.0085, 16), P['fit'],
                 scale=lambda t: (1 - 0.4 * abs(2 * t - 1),) * 2)]
    obs += mirror_x(lambda x, s: _scroll(f'sword_scroll_{s}', (0.088 * x, 0.0, 0.002), x, P['fit']))
    obs += [lathe(f'sword_boss_{s}', [(0.0, y), (0.012, y), (0.014, y * 0.88), (0.0145, y * 0.75)], P['fit'],
                  sides=24, axis='Y', at=(0, 0, 0.032)) for s, y in (('F', -0.0125), ('B', 0.0125))]
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.022, 0.0155, P['grip'], wrap='cross', pitch=0.012, depth=0.0011))
    obs += [collar('sword_collar_top', 0.017, 0.01, 0.0178, P['fit'], beads=2),
            collar('sword_collar_foot', GRIP_FOOT + 0.003, 0.01, 0.0178, P['fit'], beads=2)]
    obs.append(lathe('sword_pommel', [(0.006, -0.172), (0.012, -0.176), (0.0175, -0.184), (0.0205, -0.193),
                                      (0.0205, -0.199), (0.0175, -0.208), (0.012, -0.214), (0.007, -0.216),
                                      (0.0065, -0.222), (0.0, -0.226)], P['fit'], sides=28))
    return obs, 0.042


def _elven(P):
    obs = []

    def wing(x, s, k, path):
        return sweep(f'sword_wing{k}_{s}', [(px * x, 0.0, pz) for px, pz in path], section('lens', 0.011, 0.0055, 16),
                     P['fit'], up=(0, 1, 0), scale=lambda t: (1 - 0.82 * t ** 1.3, 1 - 0.6 * t), point=True)
    upper = [(0.008, 0.032), (0.04, 0.038), (0.066, 0.056), (0.082, 0.082), (0.088, 0.11)]
    for x, s in ((1.0, 'R'), (-1.0, 'L')):   # layered wings sweeping up beside the blade, the upper the longer
        obs.append(wing(x, s, 1, upper))
        obs.append(wing(x, s, 2, [(0.006, 0.025), (0.036, 0.026), (0.056, 0.036), (0.068, 0.054)]))
        for y, f in ((-0.0048, 'F'), (0.0048, 'B')):   # a fine raised line of filigree down each face of the wing
            obs.append(sweep(f'sword_filigree_{s}{f}', [(px * x * 0.97, y, pz - 0.002) for px, pz in upper[:-1]],
                             section('round', 0.0011), P['accent'], scale=lambda t: (1 - 0.6 * t,) * 2))
    gem = [(0.0, -0.007), (0.006, -0.002), (0.0055, 0.003), (0.0, 0.0072)]
    obs += [lathe(f'sword_moonstone_{s}', [(r, h + y) for r, h in gem], P['gem'], sides=16, axis='Y',
                  at=(0, 0, 0.03)) for s, y in (('F', -0.0125), ('B', 0.0125))]
    obs.append(block('sword_guard', (0, 0, 0.03), (0.03, 0.026, 0.02), P['fit'], bevel=0.45))
    for y, s in ((-0.0115, 'F'), (0.0115, 'B')):   # a leaf climbing the blade from the guard on each face
        leaf = [(0.012 * math.sin(math.pi * t) * (1 - 0.3 * t), 0.036 + 0.05 * t) for t in np.linspace(0, 1, 9)]
        outline = leaf + [(-x, z) for x, z in reversed(leaf[1:-1])]
        obs.append(sweep(f'sword_leaf_{s}', [(0, y - 0.001, 0.0), (0, y + 0.001, 0.0)], outline, P['accent'],
                         up=(0, 0, 1), smooth=False))
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.022, 0.0142, P['grip'], aspect=1.15, wrap='strip', pitch=0.014,
                    depth=0.0008))
    for x, s in ((1.0, 'R'), (-1.0, 'L')):   # a spine of gold down each edge of the grip
        obs.append(sweep(f'sword_spine_{s}', [(0.0168 * x, 0.0, z) for z in np.linspace(GRIP_FOOT, 0.02, 12)],
                         section('lens', 0.0022, 0.0035, 10), P['accent'], up=(1, 0, 0)))
    obs += [collar('sword_collar_top', 0.017, 0.008, 0.0165, P['accent'], aspect=1.15),
            collar('sword_collar_foot', GRIP_FOOT + 0.003, 0.008, 0.0165, P['accent'], aspect=1.15)]
    obs.append(lathe('sword_pommel', [(0.006, -0.17), (0.011, -0.178), (0.016, -0.19), (0.0155, -0.204),
                                      (0.01, -0.22), (0.004, -0.233), (0.0, -0.24)], P['fit'], sides=24))
    return obs, 0.045


def _dwarven(P):
    f = P['fit']
    obs = [block('sword_guard', (0, 0, 0.033), (0.05, 0.042, 0.03), f, bevel=0.15),
           block('sword_guard_low', (0, 0, 0.015), (0.13, 0.032, 0.012), f, bevel=0.15),
           block('sword_guard_high', (0, 0, 0.0485), (0.09, 0.036, 0.008), f, bevel=0.15)]
    obs += mirror_x(lambda x, s: block(f'sword_guard_{s}', (0.07 * x, 0, 0.022), (0.016, 0.04, 0.032), f, bevel=0.2))
    for x in (-0.015, 0.0, 0.015):   # bolts across each face of the middle block
        obs += [rivet(f'sword_bolt_{x:+.3f}_F', (x, -0.021, 0.033), f, r=0.0036, face=-1.0),
                rivet(f'sword_bolt_{x:+.3f}_B', (x, 0.021, 0.033), f, r=0.0036, face=1.0)]
    for y, s in ((-0.0212, 'F'), (0.0212, 'B')):   # a raised square frame round the bolts, the Dwemer's panel
        for k, (c, size) in enumerate((((0, y, 0.045), (0.046, 0.002, 0.003)), ((0, y, 0.021), (0.046, 0.002, 0.003)),
                                       ((0.0215, y, 0.033), (0.003, 0.002, 0.024)),
                                       ((-0.0215, y, 0.033), (0.003, 0.002, 0.024)))):
            obs.append(block(f'sword_frame_{s}{k}', c, size, f, bevel=0.1))
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.012, 0.018, P['grip'], kind='square', wrap='strip', pitch=0.02,
                    depth=0.0008))
    obs += [collar(f'sword_band_{k}', z, 0.008, 0.0205, f, kind='square') for k, z in
            enumerate((-0.13, -0.08, -0.03))]
    obs += [collar('sword_collar_foot', GRIP_FOOT + 0.004, 0.01, 0.021, f, kind='square')]
    obs.append(lathe('sword_pommel', [(0.02, -0.17), (0.02, -0.178), (0.028, -0.18), (0.028, -0.205),
                                      (0.022, -0.208), (0.022, -0.214), (0.014, -0.216), (0.014, -0.222),
                                      (0.0, -0.224)], f, sides=6, phase=math.pi / 6, smooth=False))
    obs.append(collar('sword_pommel_ring', -0.1925, 0.006, 0.0295, f, kind='octagon'))
    return obs, 0.052


def _mithril(P):
    path = [(x, 0.0, 0.03 + 0.036 * (abs(x) / 0.082) ** 2) for x in np.linspace(-0.082, 0.082, 21)]
    obs = [sweep('sword_guard', path, section('lens', 0.0045, 0.0072, 16), P['fit'], up=(0, 0, 1),
                 scale=lambda t: (1 - 0.45 * abs(2 * t - 1),) * 2)]
    orb = [(0.0065 * math.sin(a), 0.0065 * math.cos(a)) for a in np.linspace(0, math.pi, 7)]
    obs += mirror_x(lambda x, s: lathe(f'sword_finial_{s}', orb, P['fit'], sides=8, at=(0.084 * x, 0, 0.066),
                                       smooth=False))
    gem = [(0.0, -0.0055), (0.0055, 0.0), (0.0, 0.0055)]
    obs += [lathe(f'sword_gem_{s}', [(r, h * 0.7 + y) for r, h in gem], P['accent'], sides=6, axis='Y',
                  at=(0, 0, 0.03), smooth=False) for s, y in (('F', -0.0095), ('B', 0.0095))]
    obs.append(block('sword_guard_block', (0, 0, 0.031), (0.022, 0.018, 0.018), P['fit'], bevel=0.4))
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.022, 0.0145, P['grip'], wrap='cord', pitch=0.006, depth=0.0008))
    obs += [collar('sword_collar_top', 0.018, 0.006, 0.0162, P['fit']),
            collar('sword_collar_foot', GRIP_FOOT + 0.003, 0.006, 0.0162, P['fit'])]
    ball = [(0.017 * math.sin(a), -0.19 + 0.017 * math.cos(a)) for a in np.linspace(0, math.pi, 9)]
    obs.append(lathe('sword_pommel', [(0.007, -0.172)] + ball[2:] + [(0.004, -0.212), (0.0, -0.226)], P['fit'],
                     sides=8, smooth=False))
    return obs, 0.044


def _adamantium(P):
    f = P['fit']
    obs = [_bar('sword_guard', 0.105, 0.032, f, 'octagon', 0.0115, 0.0205, flare=1.3)]
    for x in (-0.085, -0.05, 0.05, 0.085):
        obs += [rivet(f'sword_rivet_{x:+.3f}_F', (x, -0.0195, 0.032), f, r=0.0048, face=-1.0),
                rivet(f'sword_rivet_{x:+.3f}_B', (x, 0.0195, 0.032), f, r=0.0048, face=1.0)]
    for y, s in ((-0.0182, 'F'), (0.0182, 'B')):   # a langet down over the grip on each face, pointed
        out = [(-0.012, 0.024), (0.012, 0.024), (0.012, 0.0), (0.0, -0.016), (-0.012, 0.0)]
        obs.append(sweep(f'sword_langet_{s}', [(0, y - 0.0015, 0.0), (0, y + 0.0015, 0.0)], out, f, up=(0, 0, 1),
                         smooth=False))
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.016, 0.018, P['grip'], kind='octagon', wrap='bands', pitch=0.014,
                    depth=0.0016))
    obs += mirror_x(lambda x, s: block(f'sword_cap_{s}', (0.112 * x, 0, 0.032), (0.014, 0.046, 0.03), f,
                                       bevel=0.45))
    obs += [collar('sword_collar_foot', GRIP_FOOT + 0.005, 0.012, 0.0215, f, kind='octagon')]
    obs.append(lathe('sword_pommel', [(0.018, -0.17), (0.028, -0.178), (0.03, -0.183), (0.03, -0.213),
                                      (0.026, -0.22), (0.012, -0.226), (0.0, -0.228)], f, sides=4,
                     phase=math.pi / 4, smooth=False))
    return obs, 0.05


def _spike(name, path, r, mat, kind='diamond', flat=0.8, up=(0.0, 0.0, 1.0)):
    return sweep(name, path, section(kind, r, r * flat, 12), mat, scale=lambda t: (1 - 0.85 * t,) * 2, point=True,
                 smooth=False, up=up)


def _ebony(P):
    f = P['fit']
    obs = [block('sword_guard', (0, 0, 0.032), (0.046, 0.032, 0.03), f, bevel=0.5)]
    obs += mirror_x(lambda x, s: _spike(f'sword_spike_{s}', [(0.018 * x, 0, 0.038), (0.05 * x, 0, 0.046),
                                                           (0.076 * x, 0, 0.068), (0.088 * x, 0, 0.1),
                                                           (0.09 * x, 0, 0.135)], 0.012, f, 'diamond',
                                                          flat=0.35, up=(0, 1, 0)))
    obs += mirror_x(lambda x, s: _spike(f'sword_spur_{s}', [(0.022 * x, 0, 0.032), (0.05 * x, 0, 0.034),
                                                          (0.072 * x, 0, 0.05), (0.08 * x, 0, 0.072)], 0.007, f,
                                        'diamond', flat=0.35, up=(0, 1, 0)))
    obs += mirror_x(lambda x, s: _spike(f'sword_hook_{s}', [(0.02 * x, 0, 0.024), (0.042 * x, 0, 0.014),
                                                          (0.052 * x, 0, -0.008)], 0.008, f, 'diamond',
                                                          flat=0.4, up=(0, 1, 0)))
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.02, 0.016, P['grip'], kind='octagon', wrap='strip', pitch=0.015,
                    depth=0.0009))
    obs += [collar(f'sword_ring_{k}', z, 0.006, 0.0182, f, kind='octagon') for k, z in enumerate((-0.11, -0.05))]
    obs += [collar('sword_collar_foot', GRIP_FOOT + 0.004, 0.009, 0.0185, f, kind='octagon')]
    obs.append(lathe('sword_pommel', [(0.012, -0.17), (0.02, -0.184), (0.016, -0.204), (0.0, -0.25)], f, sides=4,
                     phase=math.pi / 4, smooth=False))
    return obs, 0.046


def _orcish(P):
    f = P['fit']
    obs = [_bar('sword_guard', 0.074, 0.032, f, 'square', 0.0115, 0.015, flare=1.15)]
    obs += mirror_x(lambda x, s: sweep(f'sword_horn_{s}', [(0.066 * x, 0, 0.032), (0.084 * x, 0, 0.042),
                                                           (0.098 * x, 0, 0.062), (0.1 * x, 0, 0.084),
                                                           (0.094 * x, 0, 0.1)], section('round', 0.011, 0.012, 14),
                                       f, scale=lambda t: (1 - 0.85 * t,) * 2, point=True))
    for x in (-0.045, 0.0, 0.045):   # studs hammered into the bar's faces
        obs += [rivet(f'sword_stud_{x:+.3f}_F', (x, -0.0148, 0.032), f, r=0.005, face=-1.0),
                rivet(f'sword_stud_{x:+.3f}_B', (x, 0.0148, 0.032), f, r=0.005, face=1.0)]
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.022, 0.018, P['grip'], aspect=1.1, wrap='strip', pitch=0.028,
                    depth=0.0018, risers=2))
    obs += [lathe(f'sword_binding_{k}', [(0.0172, -0.0035), (0.0185, -0.002), (0.0185, 0.002), (0.0172, 0.0035)],
                  P['grip'], sides=16, axis='X', at=(x, 0, 0.032), squash=1.0) for k, x in
            enumerate((-0.022, -0.012, 0.012, 0.022))]
    obs.append(collar('sword_knot', GRIP_FOOT + 0.012, 0.012, 0.022, P['grip'], aspect=1.1, beads=1))
    obs.append(lathe('sword_pommel', [(0.01, -0.172), (0.016, -0.178), (0.019, -0.19), (0.016, -0.202),
                                      (0.01, -0.208), (0.0, -0.21)], f, sides=10))
    obs += [_spike(f'sword_claw_{k}', [(0.014 * math.cos(a), 0.014 * math.sin(a), -0.19),
                                        (0.026 * math.cos(a), 0.026 * math.sin(a), -0.202),
                                        (0.024 * math.cos(a), 0.024 * math.sin(a), -0.226)], 0.0045, f, 'round')
            for k, a in enumerate(np.linspace(0, 2 * math.pi, 4, endpoint=False) + math.pi / 4)]
    obs.append(_spike('sword_spike', [(0, 0, -0.205), (0, 0, -0.245)], 0.006, f, 'round'))
    return obs, 0.044


def _daedric(P):
    f = P['fit']
    obs = [block('sword_guard', (0, 0, 0.032), (0.05, 0.032, 0.026), f, bevel=0.4)]
    obs += mirror_x(lambda x, s: sweep(f'sword_horn_{s}', [(0.02 * x, 0, 0.034), (0.05 * x, 0, 0.036),
                                                           (0.08 * x, 0, 0.044), (0.108 * x, 0, 0.068),
                                                           (0.118 * x, 0, 0.1), (0.11 * x, 0, 0.13),
                                                           (0.096 * x, 0, 0.146)], section('star', 0.015, 0.013, 24),
                                       f, scale=lambda t: (1 - 0.92 * t ** 0.75,) * 2, point=True))
    obs += mirror_x(lambda x, s: _spike(f'sword_hook_{s}', [(0.022 * x, 0, 0.022), (0.046 * x, 0, 0.01),
                                                          (0.05 * x, 0, -0.012), (0.04 * x, 0, -0.026)], 0.006, f))
    for x, s in ((1.0, 'R'), (-1.0, 'L')):   # spines standing off the outside of each horn
        for k, (bx, bz, tx, tz) in enumerate(((0.07, 0.04, 0.078, 0.024), (0.1, 0.056, 0.116, 0.046),
                                              (0.117, 0.088, 0.134, 0.088))):
            obs.append(_spike(f'sword_spine_{s}{k}', [(bx * x, 0, bz), (tx * x, 0, tz)], 0.0045, f))
    for y, s in ((-0.0162, 'F'), (0.0162, 'B')):   # a spike of a langet down each face, a glowing eye above it
        obs.append(sweep(f'sword_langet_{s}', [(0, y - 0.0015, 0.0), (0, y + 0.0015, 0.0)],
                         [(-0.013, 0.03), (0.013, 0.03), (0.0, -0.02)], f, up=(0, 0, 1), smooth=False))
        obs.append(lathe(f'sword_eye_{s}', [(0.0, y * 1.06), (0.0055, y * 1.06), (0.0045, y * 1.12), (0.0, y * 1.14)],
                         P['glow'], sides=12, axis='Y', at=(0, 0, 0.032)))
    obs.append(grip('sword_hilt', GRIP_FOOT, 0.02, 0.016, P['grip'], kind='octagon', wrap='cross', pitch=0.013,
                    depth=0.0011))
    obs += [collar('sword_collar_top', 0.015, 0.008, 0.0186, f, kind='octagon'),
            collar('sword_ring_glow', 0.006, 0.003, 0.0172, P['glow'], kind='octagon'),
            collar('sword_collar_foot', GRIP_FOOT + 0.004, 0.01, 0.0186, f, kind='octagon')]
    obs.append(_spike('sword_pommel', [(0, 0, -0.17), (0, 0, -0.2), (0, 0, -0.252)], 0.013, f, 'star'))
    obs += mirror_x(lambda x, s: _spike(f'sword_prong_{s}', [(0.006 * x, 0, -0.18), (0.022 * x, 0, -0.19),
                                                           (0.03 * x, 0, -0.214)], 0.005, f))
    obs.append(lathe('sword_core', [(0.0, -0.19), (0.0075, -0.186), (0.0075, -0.18), (0.0, -0.176)], P['glow'],
                     sides=12))
    return obs, 0.045


# each metal's guard's top, where its blade's root sits
TOPS = {'Iron': 0.044, 'Steel': 0.045, 'Silver': 0.042, 'Elven': 0.045, 'Dwarven': 0.052, 'Mithril': 0.044,
        'Adamantium': 0.05, 'Ebony': 0.046, 'Orcish': 0.044, 'Daedric': 0.045}
HILTS = {'Iron': _iron, 'Steel': _steel, 'Silver': _silver, 'Elven': _elven, 'Dwarven': _dwarven,
         'Mithril': _mithril, 'Adamantium': _adamantium, 'Ebony': _ebony, 'Orcish': _orcish, 'Daedric': _daedric}


def hilt(metal, P=None):
    """`metal`'s sword hilt: its parts, the grip from the pommel up into the guard, whose top is `TOPS[metal]`."""
    obs, top = HILTS[metal](P or palette(metal))
    assert abs(top - TOPS[metal]) < 1e-9, metal
    return obs
