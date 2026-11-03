"""Grade a first-person weapon's colours onto the classic record's: render every fitted frame, and map each metal's
brightness onto the reference's metal, share for share, over every frame. Every other material's channels are mapped,
share for share, onto the reference's colours where both draw it.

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


def own_pixels(eye, spec, ref):
    """Each material's rendered pixels over the fitted frames, inside each record's canvas: {name: (all its colours,
    its colours where the reference draws its class, the reference's colours there)}. The pairs are read a texel inside
    the material's edge, where the two outlines may not line up."""
    from scipy import ndimage as ndi
    out = {n: ([], [], []) for n in eye.names}
    for r, rec in enumerate(spec['records']):
        if 'mirror' in rec:
            continue
        for f in range(rec['frames']):
            pose, part = fpforge.FIT[f'{r}:{f}'], fpforge.part_of(spec, rec)
            work = eye.screen(pose, part, raw=True)
            ids = eye.id_map(pose, part)
            x, y, cw, ch = fpforge.rect(rec)
            keep = np.zeros(ids.shape, dtype=bool)
            keep[y:y + ch, x:x + cw] = True
            keep &= work[..., 3] > 0
            theirs = np.zeros(ids.shape + (3,))
            theirs[y:y + ch, x:x + cw] = np.frombuffer(bytes.fromhex(ref['records'][r]['rgb'][f]),
                                                       dtype=np.uint8).reshape(ch, cw, 3)
            cls = np.zeros(ids.shape, dtype=np.int8)
            cls[y:y + ch, x:x + cw] = np.array([int(c) for c in ref['records'][r]['frames'][f]]).reshape(ch, cw)
            for k, n in enumerate(eye.names):
                m = keep & (ids == k + 1)
                if not m.any():
                    continue
                pair = ndi.binary_erosion(m) & fpforge.pairs_with(n, cls)
                out[n][0].append(work[m][:, :3].astype(np.float64))
                out[n][1].append(work[pair][:, :3].astype(np.float64))
                out[n][2].append(theirs[pair])
    return {n: tuple(np.concatenate(a) for a in v) for n, v in out.items() if v[0]}


def rising(src):
    """A grade's source shares, made to rise (so the map is one-to-one) and kept within 0-255."""
    return np.clip(np.maximum.accumulate(src + np.arange(len(src)) * 1e-3), 0.0, 255.0)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--spec', required=True)
    ap.add_argument('--ref', required=True)
    ap.add_argument('--samples', type=int, default=32)
    args = ap.parse_args(sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:])
    spec = fpforge.load(args.spec)
    ref = json.load(open(args.ref))
    eye = fpforge.Eye(spec, args.samples)
    own = own_pixels(eye, spec, ref)
    grade = {}
    for n in eye.names:
        if n not in own:
            continue
        mine, paired, theirs_here = own[n]
        if fpforge.CLASSES.get(n) == 5:   # drawn grey: its brightness onto the band's, over every frame
            lum = mine.mean(axis=1)
            theirs = reference_pixels(spec, ref, 5)
            if len(lum) < 40 or len(theirs) < 40:
                continue
            src, dst = rising(np.percentile(lum, GRADE_AT)), np.percentile(theirs, GRADE_AT)
            grade[n] = {'lum': [src.round(2).tolist(), dst.round(1).tolist()]}
            print(f'{n}: ours {np.percentile(lum, (10, 50, 90)).round()} reference {np.percentile(theirs, (10, 50, 90)).round()}')
            continue
        if len(paired) < 40:
            continue
        # any other material: each channel onto the reference's colours under it, share for share
        grade[n] = {'rgb': [[rising(np.percentile(paired[:, c], GRADE_AT)).round(2).tolist(),
                             np.percentile(theirs_here[:, c], GRADE_AT).round(1).tolist()] for c in range(3)]}
        print(f'{n}: ours {paired.mean(axis=0).round()} reference {theirs_here.mean(axis=0).round()} ({len(paired)} texels)')
    with open(args.spec[:-len('.json')] + '-grade.json', 'w') as fh:
        fh.write(json.dumps(grade, indent=1) + '\n')


if __name__ == '__main__':
    main()
