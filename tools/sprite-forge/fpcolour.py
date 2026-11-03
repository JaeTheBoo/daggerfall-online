"""Grade a first-person weapon's colours onto the classic record's: render every fitted frame, and map each metal's
brightness onto the reference's metal, share for share, over every frame. Every other material's brightness is mapped
onto the reference's other texels the same way, keeping its own hue.

    python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json

The reference (reference.mjs) stays outside the repo; only the grade's curves are written, beside the spec as
<spec>-grade.json. The game snaps a metal's grey into the palette's metal band, so the grade lays the forge's metal on
the band's steps as Daggerfall used them."""
import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fpforge  # noqa: E402

GRADE_AT = (0.5, 2, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 95, 98, 99.5)   # the shares a grade maps


def reference_pixels(spec, ref, cls):
    """Every texel of class `cls` over the fitted records' frames, its brightness (0-255)."""
    out = []
    for r, rec in enumerate(spec['records']):
        if 'mirror' in rec:
            continue
        cw, ch = rec['canvas']
        for f in range(rec['frames']):
            c = np.array([int(x) for x in ref['records'][r]['frames'][f]]).reshape(ch, cw)
            rgb = np.frombuffer(bytes.fromhex(ref['records'][r]['rgb'][f]), dtype=np.uint8).reshape(ch, cw, 3)
            out.append(rgb[c == cls].astype(np.float64).mean(axis=1))
    return np.concatenate(out)


def own_pixels(eye, spec):
    """Each material's own rendered brightness over the fitted frames, inside each record's canvas."""
    out = {n: [] for n in eye.names}
    for r, rec in enumerate(spec['records']):
        if 'mirror' in rec:
            continue
        for f in range(rec['frames']):
            pose = fpforge.FIT[f'{r}:{f}']
            work = eye.screen(pose, raw=True)
            ids = eye.id_map(pose)
            x, y, cw, ch = fpforge.rect(rec)
            keep = np.zeros(ids.shape, dtype=bool)
            keep[y:y + ch, x:x + cw] = True
            keep &= work[..., 3] > 0
            lum = work[..., :3].astype(np.float64).mean(axis=2)
            for k, n in enumerate(eye.names):
                m = keep & (ids == k + 1)
                if m.any():
                    out[n].append(lum[m])
    return {n: np.concatenate(v) for n, v in out.items() if v}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--spec', required=True)
    ap.add_argument('--ref', required=True)
    ap.add_argument('--samples', type=int, default=32)
    args = ap.parse_args(sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:])
    spec = fpforge.load(args.spec)
    ref = json.load(open(args.ref))
    eye = fpforge.Eye(spec, args.samples)
    own = own_pixels(eye, spec)
    grade = {}
    for n in eye.names:
        mine = own.get(n)
        theirs = reference_pixels(spec, ref, fpforge.CLASSES.get(n, 1))
        if mine is None or len(mine) < 40 or len(theirs) < 40:
            continue
        src = np.percentile(mine, GRADE_AT)
        dst = np.percentile(theirs, GRADE_AT)
        src = np.maximum.accumulate(src + np.arange(len(src)) * 1e-3)   # rising, so the map is one-to-one
        grade[n] = {'lum': [src.round(2).tolist(), dst.round(1).tolist()]}
        print(f'{n}: ours {np.percentile(mine, (10, 50, 90)).round()} reference {np.percentile(theirs, (10, 50, 90)).round()}')
    with open(args.spec[:-len('.json')] + '-grade.json', 'w') as fh:
        fh.write(json.dumps(grade, indent=1) + '\n')


if __name__ == '__main__':
    main()
