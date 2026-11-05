"""Each bow's held picture for the layered bodies (src/player/eyeOfTheBeholder/layeredWeapon.js): the long and the short
bow of every metal (bows.py, seen from its side) braced and seen in its own plane, as the paper doll's bow picture is -
its string a line a pixel wide from tip to tip, a gap in the limb at the grip for the hand - so a body holding a bow
holds that metal's own, in that metal's colours (metals.py).

    python -I tools/sprite-forge/bowpics.py --out public/art/studio/forge/bows [--metals Iron,Daedric] [--samples 32]

Writes `<code>.png`, the layered body's weapon code (`lb9` the daedric long bow, `sb0` the iron short bow)."""
import argparse
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import bows  # noqa: E402

PX_CM = 2.0     # pixels a centimetre
HALF = 0.66     # the long bow's limb, grip to tip (gear.py BOW_HALF); the short bow's is SHORT of it
SHORT = 0.75
ARC = 0.336     # radians each braced limb turns from straight (gear.py BOW_ARC)
GAP = 0.045     # metres of the limb either side of the grip the hand covers, left out
STRING = (104, 96, 80, 255)   # the string's colour, as the layered body draws a bow's


def _bent(p, half):
    """Points of the straight bow (limbs along +-Z, its back toward -Y) braced: each limb a circular arc that keeps its
    length, the tips turned ARC and drawn toward +Y (the string's side), as shape.py bends the sprites' bow."""
    k = ARC / half
    a = k * p[:, 2]
    return np.stack([p[:, 0], (1 - np.cos(a)) / k + p[:, 1] * np.cos(a), np.sin(a) / k - p[:, 1] * np.sin(a)], axis=1)


def pieces(metal, half):
    """The bow's pieces, braced: [(vertices, triangles, stuff)], and its tips."""
    s = np.linspace(GAP, half, 40)
    r = 0.018 - 0.007 * s / half   # the stave's girth, thickest at the grip (gear.py)
    out = []
    for sign in (1.0, -1.0):
        c = np.stack([np.zeros_like(s), np.zeros_like(s), sign * s], axis=1)
        back = np.tile([0.0, -1.0, 0.0], (len(s), 1))
        for v, q, kind in bows.limb(bows.look(metal), c, back, r, r, (1.0, 0.0, 0.0), seen='side', span=half - GAP):
            out.append((_bent(v, half), q, kind))
    tips = _bent(np.array([[0.0, 0.0, half], [0.0, 0.0, -half]]), half)
    return out, tips


def render(out, metal, shape, samples):
    import bpy
    import materials
    import metals
    from mathutils import Vector
    bpy.ops.wm.read_factory_settings(use_empty=True)
    half = HALF * (SHORT if shape == 'sb' else 1.0)
    parts, tips = pieces(metal, half)
    P = metals.palette(metal)
    stuff = {'wood': materials.plain('wood', (0.35, 0.17, 0.06), rough=0.5), 'metal': P['metal'],
             'vein': P.get('glow', P['accent']), 'cord': materials.plain('cord', (0.42, 0.33, 0.2), rough=0.9)}
    sc = bpy.context.scene
    for v, q, kind in parts:
        me = bpy.data.meshes.new('bow')
        me.from_pydata(v.tolist(), [], q.tolist())
        me.materials.append(stuff[kind])
        me.update()
        me.shade_smooth()
        sc.collection.objects.link(bpy.data.objects.new('bow', me))
    lo = np.min([v.min(axis=0) for v, _, _ in parts] + [tips.min(axis=0)], axis=0) - 0.02
    hi = np.max([v.max(axis=0) for v, _, _ in parts] + [tips.max(axis=0)], axis=0) + 0.02
    w, h = int(math.ceil((hi[1] - lo[1]) * 100 * PX_CM)), int(math.ceil((hi[2] - lo[2]) * 100 * PX_CM))
    cam = bpy.data.objects.new('eye', bpy.data.cameras.new('eye'))
    sc.collection.objects.link(cam)
    cam.data.type = 'ORTHO'
    cam.data.ortho_scale = max(w, h) / (100 * PX_CM)
    centre = (lo + hi) / 2
    cam.location = (-5.0, centre[1], centre[2])
    cam.rotation_euler = (math.radians(90), 0.0, math.radians(-90))   # looking along +X, up +Z, right -Y
    sc.camera = cam
    for way, energy in (((1.0, 0.6, -0.8), 3.5), ((0.3, -1.0, 0.2), 1.0)):   # a key from the eye's upper left, a fill
        sun = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN'))
        sun.data.energy = energy
        sun.rotation_euler = Vector(way).to_track_quat('-Z', 'Y').to_euler()
        sc.collection.objects.link(sun)
    sc.world = bpy.data.worlds.new('world')
    sc.world.use_nodes = True
    sc.world.node_tree.nodes['Background'].inputs['Color'].default_value = (0.25, 0.25, 0.25, 1)
    sc.render.engine = 'CYCLES'
    sc.cycles.samples = samples
    sc.cycles.filter_width = 0.01   # a pixel's colour is the one surface at its middle: hard edges, as a sprite's
    sc.render.film_transparent = True
    sc.render.resolution_x, sc.render.resolution_y = w, h
    tmp = os.path.join(out, '.bowpic.png')
    sc.render.filepath = tmp
    bpy.ops.render.render(write_still=True)
    import stage
    from PIL import Image
    pic = np.array(Image.open(tmp).convert('RGBA'))
    os.remove(tmp)
    pic[..., 3] = np.where(pic[..., 3] > 127, 255, 0)
    scale = 100 * PX_CM

    def px(p):   # a point to the picture's pixel: right is -Y, up +Z
        return (w / 2 - (p[1] - centre[1]) * scale, h / 2 - (p[2] - centre[2]) * scale)
    (x0, y0), (x1, y1) = px(tips[0]), px(tips[1])
    for t in np.linspace(0.0, 1.0, int(abs(y1 - y0)) * 2 + 2):   # the string, a pixel wide, over the limb's tips
        x, y = int(round(x0 + (x1 - x0) * t)), int(round(y0 + (y1 - y0) * t))
        if 0 <= x < w and 0 <= y < h:
            pic[y, x] = STRING
    path = os.path.join(out, f'{shape}{bows.METALS.index(metal)}.png')
    stage.write_png(path, pic)
    return path


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--metals', default=','.join(bows.METALS))
    ap.add_argument('--samples', type=int, default=32)
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    for metal in [m for m in args.metals.split(',') if m]:
        for shape in ('lb', 'sb'):
            print(render(args.out, metal, shape, args.samples), flush=True)


if __name__ == '__main__':
    main()
