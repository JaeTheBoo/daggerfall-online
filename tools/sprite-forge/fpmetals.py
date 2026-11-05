"""The long blade's and the staff's first-person frames for each metal: the first-person forge's own render of
WEAPON04.CIF (or, `--weapon staff`, WEAPON01.CIF), its fitted poses, lights and grade, with each metal's blade
(blades.py) or staff (staffs.py) in the hand.

    python -I tools/sprite-forge/fpmetals.py --out public/art/studio/forge/WEAPON04 [--metals Iron,Daedric]
    python -I tools/sprite-forge/fpmetals.py --weapon staff --out public/art/studio/forge/WEAPON01

Writes `WEAPON04.CIF_<record>-<frame>_<Metal>.png` beside the forge's metal-less frames, which stay the steel's. The
blade is still rendered grey and the game still dyes it: a metal's frames give it its own shape, its dye its colour. A
daedric blade's veins glow in a colour of their own, which no dye touches."""
import argparse
import os
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import blades  # noqa: E402
import fpforge  # noqa: E402
import fpmodel  # noqa: E402

SPECS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs')
SPEC = {'longblade': os.path.join(SPECS, 'WEAPON04.json'), 'staff': os.path.join(SPECS, 'WEAPON01.json')}
LASH = (0.3, 0.19, 0.1)   # an orcish staff's rawhide lashings


GLOW = (1.0, 0.42, 0.06)   # a daedric vein's light: past any lamp's, and never grey, so no dye touches it


def _glow():
    import bpy
    m = bpy.data.materials.new('glow')
    m.use_nodes = True
    b = m.node_tree.nodes['Principled BSDF']
    b.inputs['Base Color'].default_value = (*GLOW, 1)
    b.inputs['Emission Color'].default_value = (*GLOW, 1)
    b.inputs['Emission Strength'].default_value = 4.0
    return m


def wield(metal):
    """Put `metal`'s blade in the first-person forge's hand: its mesh and materials, its length and its girth. Gives
    back what to restore."""
    base, palette = dict(fpmodel.WEAPONS['longblade']), fpmodel.palette
    look = lambda S: blades.shape(S, metal)   # noqa: E731
    fpmodel.WEAPONS['longblade'] = {
        **base,
        'parts': {'blade': lambda S: blades.long_blade(S, metal)},
        'mats': blades.materials(metal),
        'length': lambda S, part: look(S)['blade_len'],
        'girth': lambda S, part: look(S)['blade_w'] * (0.6 + 0.4 * look(S)['narrow']),
        'root_r': lambda S, part: look(S)['blade_w'] / 2,
    }
    if 'glow' in blades.materials(metal):
        fpmodel.palette = lambda: {**palette(), 'glow': _glow()}
    return base, palette


def wield_staff(metal):
    """Put `metal`'s staff in the first-person forge's hand: its mesh in the staff's materials, its cord graded as its
    wood is. Gives back what to restore."""
    import materials
    base, palette, load = dict(fpmodel.WEAPONS['staff']), fpmodel.palette, fpforge.load
    fpmodel.WEAPONS['staff'] = {**base, 'parts': {'staff': fpmodel.metal_staff(metal)}, 'mats': fpmodel.STAFF_MATS}
    fpmodel.palette = lambda: {**palette(), 'lash': fpmodel._diffuse(materials.plain('lash', LASH, rough=0.9)),
                               'glow': _glow()}

    def graded(path):
        spec = load(path)
        fpforge.GRADE.setdefault('lash', fpforge.GRADE.get('staff'))
        return spec
    fpforge.load = graded
    return base, palette, load


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--weapon', default='longblade', choices=tuple(SPEC))
    ap.add_argument('--metals', default=','.join(m for m in blades.METALS if m != 'Steel'))
    ap.add_argument('--records', default='')
    ap.add_argument('--samples', type=int, default=64)
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    for metal in [m for m in args.metals.split(',') if m]:
        work = tempfile.mkdtemp(prefix=f'fpmetal-{metal}-')
        staff = args.weapon == 'staff'
        held = wield_staff(metal) if staff else wield(metal)
        try:
            sys.argv = ['fpforge.py', '--spec', SPEC[args.weapon], '--out', work, '--samples', str(args.samples),
                        '--records', args.records]
            fpforge.main()
        finally:
            if staff:
                fpmodel.WEAPONS['staff'], fpmodel.palette, fpforge.load = held
            else:
                fpmodel.WEAPONS['longblade'], fpmodel.palette = held
        for name in sorted(os.listdir(work)):
            stem, ext = os.path.splitext(name)
            shutil.move(os.path.join(work, name), os.path.join(args.out, f'{stem}_{metal}{ext}'))
        os.rmdir(work)
        print(f'{metal}: its frames into {args.out}', flush=True)


if __name__ == '__main__':
    main()
