"""Whether any held weapon can go white: each of its materials on a ball under a body's lights and grade.

    python -I tools/sprite-forge/ballcheck.py --body male [--need] [--json out.json]

A ball turns a face every way to the eye, and the lights ride the camera, so the brightest texel of a material's ball
is the most that material reaches in any frame of any animation. A texel is white where its graded colour's mean is
over `WHITE`, brighter than any metal Daggerfall draws. Each layer's share is its worst material's. The staff's lit
knob is Daggerfall's own light, not a metal's highlight, and is left out. `--need` finds, for a material that goes
white, the least roughness that keeps it under, and the share of its colour that does at its own roughness and at
0.8. Exits 1 if any layer can go white."""
import argparse
import json
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402
import numpy as np  # noqa: E402

import beastfolk  # noqa: E402
import blunts3p  # noqa: E402
import bows  # noqa: E402
import daggers3p  # noqa: E402
import forge  # noqa: E402
import gear  # noqa: E402
import hair  # noqa: E402
import layers  # noqa: E402
import materials  # noqa: E402
import playing  # noqa: E402
import riding  # noqa: E402
import stage  # noqa: E402

WHITE = 225   # brighter than any metal Daggerfall draws (its brightest, 220)
LIT = ('staffglow',)   # Daggerfall's own light


def held(M):
    """Every held weapon's objects by layer, the bow's string and arrow with the bows."""
    made = {'sword': gear.build_sword(M), 'axe': gear.build_axe(M), 'staff': gear.build_staff(M),
            'bow': gear.build_bow(M)}
    for metal in bows.METALS:
        made[f'sword_{metal.lower()}'] = gear.build_sword(M, metal)
        made[f'axe_{metal.lower()}'] = gear.build_axe(M, metal)
        made[f'staff_{metal.lower()}'] = gear.build_staff(M, metal)
        for kind in gear.BOW_KINDS:
            made[f'bow_{kind}_{metal.lower()}'] = gear.build_metal_bow(M, metal, kind)
    for metal in daggers3p.METALS:
        made[f'dagger_{metal.lower()}'] = daggers3p.build(metal)
    made.update(blunts3p.build_all())
    for metal in gear.CROSSBOW_METALS:
        made[f'crossbow_{metal}'] = gear.build_crossbow(metal)
    return made


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--body', default='male')
    ap.add_argument('--need', action='store_true')
    ap.add_argument('--json', default='')
    args = ap.parse_args()
    layers.load_body(args.body)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stage.setup(16)
    stage.resize(*layers.WORK)
    probe = forge.Fighter('naked', args.body, 'axe')
    names = sorted({*probe.M, 'garb', 'accent', 'metal', 'armourmail', 'bowmetal', 'paint', 'spark', 'staffwood',
                    'staffglow', 'crimson', *playing.materials(), *beastfolk.materials_(), *hair.materials_(),
                    *riding.horse.MATERIAL_OF.values()})
    for ob in list(bpy.data.objects):
        if ob.type == 'MESH':
            bpy.data.objects.remove(ob, do_unlink=True)
    M = materials.palette()
    mats = {}
    for layer, obs in held(M).items():
        for ob in obs:
            ob.hide_render = True
            for m in ob.data.materials:
                if m is not None:
                    mats.setdefault(m.name, (m, set()))[1].add(layer)
    bowed = {'bow', *(f'bow_{kind}_{metal.lower()}' for kind in gear.BOW_KINDS for metal in bows.METALS)}
    for m in (M['string'], M['wood']):   # the string and the arrow, drawn with every bow as it shoots
        mats.setdefault(m.name, (m, set()))[1].update(bowed)
    stage.resize(100, 100)   # the ball alone: the root 12 px over the frame's foot, the ball's middle at its middle
    bpy.ops.mesh.primitive_uv_sphere_add(segments=96, ring_count=48, radius=0.6, location=(0, 0, 38 / 62))
    ball = bpy.context.active_object
    bpy.ops.object.shade_smooth()
    tmp = os.path.join(tempfile.mkdtemp(), 'ball.png')

    def white(m):
        ball.data.materials.clear()
        ball.data.materials.append(m)
        img = stage.render_rgba(tmp)
        on = img[..., 3] > 0
        base = m.name.split('.')[0]
        gid = names.index(base) + 1 if base in names else 0
        graded = forge.grade_frame(img, np.where(on, gid, 0), names, 2) if gid else img
        lum = graded[..., :3].astype(float).mean(2)
        return float((on & (lum > WHITE)).sum() / on.sum())

    def first(steps, ok):
        """The first of `steps` that passes `ok`, which once passed passes on along them; None if none does."""
        lo, hi, found = 0, len(steps) - 1, None
        while lo <= hi:
            mid = (lo + hi) // 2
            if ok(steps[mid]):
                found, hi = steps[mid], mid - 1
            else:
                lo = mid + 1
        return found

    res = {}
    for name, (m, users) in sorted(mats.items()):
        b = next((n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'), None)
        v = {'users': sorted(users), 'white': white(m)}
        if args.need and v['white'] and b is not None and not name.startswith(LIT):
            rough, colour = b.inputs['Roughness'].default_value, tuple(b.inputs['Base Color'].default_value)

            def rough_ok(r):
                b.inputs['Roughness'].default_value = r
                return white(m) == 0
            v['rough'] = round(rough, 3)
            v['need_rough'] = first([x / 20 for x in range(int(rough * 20) + 1, 21)], rough_ok)
            for at in sorted({round(rough, 2), max(round(rough, 2), 0.8)}):
                b.inputs['Roughness'].default_value = at

                def share_ok(k):
                    b.inputs['Base Color'].default_value = (*(c * k for c in colour[:3]), colour[3])
                    return white(m) == 0
                v[f'need_share@{at:.2f}'] = first([x / 20 for x in range(19, 3, -1)], share_ok)
                b.inputs['Base Color'].default_value = colour
            b.inputs['Roughness'].default_value = rough
        res[name] = v
    by_layer = {}
    for name, v in res.items():
        if name.startswith(LIT):
            continue
        for u in v['users']:
            by_layer[u] = max(by_layer.get(u, 0.0), v['white'])
    if args.json:
        json.dump({'materials': res, 'layers': by_layer}, open(args.json, 'w'), indent=1)
    bad = {k: w for k, w in by_layer.items() if w}
    print(f'{args.body}: {len(res)} materials, {len(by_layer)} layers; {len(bad)} can go white')
    for name, v in sorted(res.items(), key=lambda kv: -kv[1]['white']):
        if v['white'] and not name.startswith(LIT):
            need = {k: x for k, x in v.items() if k.startswith('need')}
            print(f"  {name:30} {v['white'] * 100:5.1f}% {need} {','.join(v['users'][:4])}")
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
