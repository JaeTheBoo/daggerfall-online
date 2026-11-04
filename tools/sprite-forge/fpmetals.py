"""The long blade's first-person frames for each metal: the first-person forge's own render of WEAPON04.CIF, its fitted
poses, lights and grade, with each metal's blade (blades.py) in the hand.

    python -I tools/sprite-forge/fpmetals.py --out public/art/studio/forge/WEAPON04 [--metals Iron,Daedric]

Writes `WEAPON04.CIF_<record>-<frame>_<Metal>.png` beside the forge's metal-less frames, which stay the steel's. The
blade is still rendered grey and the game still dyes it: a metal's frames give it its own shape, its dye its colour."""
import argparse
import os
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import blades  # noqa: E402
import fpforge  # noqa: E402
import fpmodel  # noqa: E402

SPEC = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'WEAPON04.json')


def wield(metal):
    """Put `metal`'s blade in the first-person forge's hand: its mesh, its length and its girth."""
    base = dict(fpmodel.WEAPONS['longblade'])
    look = lambda S: blades.shape(S, metal)   # noqa: E731
    fpmodel.WEAPONS['longblade'] = {
        **base,
        'parts': {'blade': lambda S: blades.long_blade(S, metal)},
        'length': lambda S, part: look(S)['blade_len'],
        'girth': lambda S, part: look(S)['blade_w'] * (0.6 + 0.4 * look(S)['narrow']),
        'root_r': lambda S, part: look(S)['blade_w'] / 2,
    }
    return base


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--metals', default=','.join(m for m in blades.METALS if m != 'Steel'))
    ap.add_argument('--samples', type=int, default=64)
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    for metal in [m for m in args.metals.split(',') if m]:
        work = tempfile.mkdtemp(prefix=f'fpmetal-{metal}-')
        base = wield(metal)
        try:
            sys.argv = ['fpforge.py', '--spec', SPEC, '--out', work, '--samples', str(args.samples)]
            fpforge.main()
        finally:
            fpmodel.WEAPONS['longblade'] = base
        for name in sorted(os.listdir(work)):
            stem, ext = os.path.splitext(name)
            shutil.move(os.path.join(work, name), os.path.join(args.out, f'{stem}_{metal}{ext}'))
        os.rmdir(work)
        print(f'{metal}: its frames into {args.out}', flush=True)


if __name__ == '__main__':
    main()
