"""A weapon's first-person frames for each metal: the first-person forge's own render of its archive, its fitted poses,
lights and grade, with each metal's weapon in the hand - the long blade's (blades.py, WEAPON04.CIF), the
battleaxe's (axes.py, WEAPON08.CIF) or the flail's (flails.py, WEAPON06.CIF).

    python -I tools/sprite-forge/fpmetals.py --out public/art/studio/forge/WEAPON04 [--metals Iron,Daedric]
    python -I tools/sprite-forge/fpmetals.py --weapon battleaxe --out public/art/studio/forge/WEAPON08
    python -I tools/sprite-forge/fpmetals.py --weapon flail --out public/art/studio/forge/WEAPON06

Writes `<FILE>.CIF_<record>-<frame>_<Metal>.png` beside the forge's metal-less frames, which stay the steel's. The
metal is still rendered grey and the game still dyes it: a metal's frames give it its own shape, its dye its colour. A
daedric weapon's veins glow in a colour of their own, which no dye touches."""
import argparse
import os
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import axes  # noqa: E402
import blades  # noqa: E402
import flails  # noqa: E402
import fpforge  # noqa: E402
import fpmodel  # noqa: E402

SPECS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs')
SPEC = {'longblade': os.path.join(SPECS, 'WEAPON04.json'), 'battleaxe': os.path.join(SPECS, 'WEAPON08.json'),
        'flail': os.path.join(SPECS, 'WEAPON06.json')}


GLOW = (1.0, 0.42, 0.06)   # a daedric vein's light: past any lamp's, and never grey, so no dye touches it
# its strength before the archive's exposure: the render's exposure lifts it with the rest, so the glow is set against
# it and keeps one colour in every archive (4 under the long blade's exposure of -0.414)
GLOW_STRENGTH = 4.0 * 2.0 ** -0.414


def _glow():
    import bpy
    import fpstage
    m = bpy.data.materials.new('glow')
    m.use_nodes = True
    b = m.node_tree.nodes['Principled BSDF']
    b.inputs['Base Color'].default_value = (*GLOW, 1)
    b.inputs['Emission Color'].default_value = (*GLOW, 1)
    b.inputs['Emission Strength'].default_value = GLOW_STRENGTH * 2.0 ** -fpstage.LIGHT.get('exposure', 0.0)
    return m


def wield(metal, weapon='longblade'):
    """Put `metal`'s weapon in the first-person forge's hand: its mesh and materials, its length and its girth. Gives
    back what to restore. A record drawn in a shape of its own wears the metal's look over that shape."""
    base, palette = dict(fpmodel.WEAPONS[weapon]), fpmodel.palette
    own = {}   # the metal's own materials, each made over the palette's
    if weapon == 'battleaxe':
        look = lambda S: axes.shape(S, metal)   # noqa: E731
        mats = axes.materials(metal)
        fpmodel.WEAPONS[weapon] = {
            **base,
            'parts': {'axe': lambda S: axes.battleaxe(look(S))},
            'mats': mats,
            'length': lambda S, part: axes.length(look(S)),
        }
    elif weapon == 'flail':   # its chain posed in the metal's look, its iron's pieces told apart by that look
        look = lambda S: flails.shape(S, metal)   # noqa: E731
        mats = flails.materials(metal)
        fpmodel.WEAPONS[weapon] = {
            **base,
            'parts': {'flail': lambda S: flails.flail(look(S))},
            'mats': mats,
            'length': lambda S, part: flails.length(look(S)),
            'posed': lambda S, v, pose: flails.posed(look(S), v, pose),
        }
        own['flailiron'] = lambda: flails.iron('flailiron', look({**flails.FLAIL, **fpmodel.SHAPE}))
    else:
        look = lambda S: blades.shape(S, metal)   # noqa: E731
        mats = blades.materials(metal)
        fpmodel.WEAPONS[weapon] = {
            **base,
            'parts': {'blade': lambda S: blades.long_blade(S, metal)},
            'mats': mats,
            'length': lambda S, part: look(S)['blade_len'],
            'girth': lambda S, part: look(S)['blade_w'] * (0.6 + 0.4 * look(S)['narrow']),
            'root_r': lambda S, part: look(S)['blade_w'] / 2,
        }
    if 'glow' in mats:
        own['glow'] = _glow
    if own:
        fpmodel.palette = lambda: {**palette(), **{n: make() for n, make in own.items()}}
    return base, palette


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--weapon', default='longblade', choices=sorted(SPEC))
    ap.add_argument('--metals', default=','.join(m for m in blades.METALS if m != 'Steel'))
    ap.add_argument('--samples', type=int, default=64)
    ap.add_argument('--records', default='', help='only these records (fpforge.py --records)')
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    for metal in [m for m in args.metals.split(',') if m]:
        work = tempfile.mkdtemp(prefix=f'fpmetal-{metal}-')
        base, palette = wield(metal, args.weapon)
        try:
            sys.argv = ['fpforge.py', '--spec', SPEC[args.weapon], '--out', work, '--samples', str(args.samples),
                        *(['--records', args.records] if args.records else [])]
            fpforge.main()
        finally:
            fpmodel.WEAPONS[args.weapon], fpmodel.palette = base, palette
        for name in sorted(os.listdir(work)):
            stem, ext = os.path.splitext(name)
            shutil.move(os.path.join(work, name), os.path.join(args.out, f'{stem}_{metal}{ext}'))
        os.rmdir(work)
        print(f'{metal}: its frames into {args.out}', flush=True)


if __name__ == '__main__':
    main()
