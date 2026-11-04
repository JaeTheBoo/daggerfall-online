"""Fit a beast's colours to the classic records, as colour.py fits the fighter's: tint each material until its pixels'
mean colour (in linear light) is the record's over the same pixels, then grade it. A material with a colour class of
its own in the reference (the rat's red eyes, its white teeth) maps each channel of its own pixels onto that class's,
share for share. A hide that covers the creature (the creature's GRADE_RGB: the rat's fur, the spider's legs) maps
each channel onto every reference pixel under it, lit or shadowed, whatever its class, so its shadows take
Daggerfall's hue and depth as well as its brightness; the others map their brightness alone.

    python -I tools/sprite-forge/beasts/beastcolour.py --spec tools/sprite-forge/beasts/specs/255.json \\
        --ref /tmp/forge-ref-255.json

The reference stays outside the repo; only the tints (<spec>-colour.json) and the grade (<spec>-grade.json) are
written."""
import argparse
import json
import os
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]

import numpy as np  # noqa: E402

import beastfit  # noqa: E402
import beastforge  # noqa: E402
import beastshape  # noqa: E402
import fit  # noqa: E402
import forge  # noqa: E402
import materials  # noqa: E402
from colour import GRADE_AT, interior, linear  # noqa: E402

MIN_PIXELS = 40   # a material shown on fewer pixels than this over the archive is left as it is


def frames_of(beast, ids, spec, ref, refs, tmp, grade=False):
    """Every frame's pixels: (material index, ours sRGB, the reference's sRGB, the reference's class) where both draw
    and the pixel lies inside its material's region; and each material's own pixels wherever it shows."""
    ids_all, ours_all, theirs_all, cls_all, own = [], [], [], [], {}
    for r, rec in enumerate(spec['records']):
        beastforge.aim(beastforge.density(rec) * beastshape.SHAPE['scale'])
        ids.scale = 1.0
        for f in range(rec['frames']):
            work = beastforge.render_frame(beast, rec, f, tmp, ids if grade else None)
            pic, _ = forge.crop(work, rec['canvas'], rec['place'])
            m = fit.crop(ids.image(beast.pose(rec, f)), rec['canvas'], rec['place'])
            cw, ch = rec['canvas']
            df = np.frombuffer(bytes.fromhex(ref['records'][r]['rgb'][f]), dtype=np.uint8).reshape(ch, cw, 3)
            dfc = refs[r][f]
            shown = (pic[..., 3] > 0) & (m > 0)
            for k in np.unique(m[shown]):
                own.setdefault(int(k), []).append(pic[shown & (m == k)][:, :3].astype(np.float64))
            keep = interior(m) & (dfc > 0) & shown
            ids_all.append(m[keep])
            ours_all.append(pic[keep][:, :3].astype(np.float64))
            theirs_all.append(df[keep].astype(np.float64))
            cls_all.append(dfc[keep])
    own = {k: np.concatenate(v) for k, v in own.items()}
    return (np.concatenate(ids_all), np.concatenate(ours_all), np.concatenate(theirs_all), np.concatenate(cls_all),
            own)


def class_pixels(ref, refs, cls):
    """Every reference texel of class `cls`, sRGB."""
    out = []
    for r, rec in enumerate(ref['records']):
        cw, ch = rec['canvas']
        for f, h in enumerate(rec['rgb']):
            rgb = np.frombuffer(bytes.fromhex(h), dtype=np.uint8).reshape(ch, cw, 3)
            out.append(rgb[refs[r][f] == cls])
    return np.concatenate(out).astype(np.float64)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--spec', required=True)
    ap.add_argument('--ref', required=True)
    ap.add_argument('--rounds', type=int, default=3)
    ap.add_argument('--samples', type=int, default=32)
    args = ap.parse_args()
    spec = beastforge.read_spec(args.spec, fitting=True)[0]
    ref = json.load(open(args.ref))
    beastforge.load_tables(args.spec)
    beastforge.GRADE.clear()   # the tints are fitted to the ungraded render; the grade is fitted after them
    tints = {k: list(v) for k, v in materials.TINT.items()}
    beast = beastforge.setup(spec, args.samples)
    fit.MAX_EDGE = 1.8 / (max(beastforge.density(rec) for rec in spec['records']) * beastshape.SHAPE['scale'] * 1.15)
    classify = beastfit.material_ids(beast)
    names = classify.names
    ids = beastfit.Cloud(beast, classify)
    refs = beastfit.reference(ref, beast)
    tmp = os.path.join(tempfile.mkdtemp(), 'c.png')
    cls_of = np.array([beast.kind.CLASS.get(n, 1) for n in names])
    tint_path = args.spec.replace('.json', '-colour.json')
    for rnd in range(args.rounds):
        m, ours, theirs, dfc, _ = frames_of(beast, ids, spec, ref, refs, tmp)
        agree = dfc == cls_of[np.maximum(m, 1) - 1]
        report = []
        for k, n in enumerate(names):
            sel = agree & (m == k + 1)
            if sel.sum() < MIN_PIXELS:
                continue
            a, b = linear(ours[sel]).mean(axis=0), linear(theirs[sel]).mean(axis=0)
            factor = np.clip((b + 1e-4) / (a + 1e-4), 0.25, 4.0) ** 0.85
            materials.tint(beast.M[n], list(factor))
            tints[n] = [round(float(t * g), 4) for t, g in zip(tints.get(n, [1.0, 1.0, 1.0]), factor)]
            report.append(f'{n} {np.abs(a - b).mean():.3f}')
        print(f'round {rnd}: ' + ', '.join(report), flush=True)
        with open(tint_path, 'w') as fh:
            fh.write(json.dumps(dict(sorted(tints.items())), indent=1) + '\n')
    m, ours, theirs, dfc, own = frames_of(beast, ids, spec, ref, refs, tmp)
    grade = {}
    for k, n in enumerate(names):
        c = int(cls_of[k])
        mine = own.get(k + 1)
        if mine is None or len(mine) < MIN_PIXELS:
            continue
        if n in getattr(beast.kind, 'GRADE_RGB', ()):   # a hide: each channel onto every reference pixel under it
            sel = (m == k + 1) & (dfc > 0)
            if sel.sum() >= MIN_PIXELS:
                grade[n] = {'rgb': [[np.percentile(ours[sel][:, ch], GRADE_AT).round(1).tolist(),
                                     np.percentile(theirs[sel][:, ch], GRADE_AT).round(1).tolist()] for ch in range(3)]}
            continue
        if c != 1:   # a class of its own: each channel onto the class's pixels, share for share
            theirs_c = class_pixels(ref, refs, c)
            if len(theirs_c) < MIN_PIXELS:
                continue
            grade[n] = {'rgb': [[np.percentile(mine[:, ch], GRADE_AT).round(1).tolist(),
                                 np.percentile(theirs_c[:, ch], GRADE_AT).round(1).tolist()] for ch in range(3)]}
            continue
        sel = (m == k + 1) & (dfc == 1)
        if sel.sum() < MIN_PIXELS:
            continue
        lo, lt = ours[sel].mean(axis=1), theirs[sel].mean(axis=1)   # brightness as grade_frame reads it
        grade[n] = {'lum': [np.percentile(lo, GRADE_AT).round(1).tolist(), np.percentile(lt, GRADE_AT).round(1).tolist()]}
    with open(args.spec.replace('.json', '-grade.json'), 'w') as fh:
        fh.write(json.dumps(grade, indent=1) + '\n')
    print('graded: ' + ', '.join(sorted(grade)), flush=True)


if __name__ == '__main__':
    main()
