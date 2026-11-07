"""The dagger's frames as two layers the game lays together: the hand alone in each armour set and bare, and the dagger
alone in each metal's own make (fpdaggers.py), each pixel with its depth. The game draws the nearer layer at each
pixel and dyes each by its own metal: the hand by the gauntlets', the dagger by its own. So any gauntlets hold any
dagger, and a dagger's dye never reaches the sleeve.

    python -I tools/sprite-forge/fplayers.py --out public/art/studio/forge/WEAPON02/layers [--sets Iron,Chain]
        [--metals Steel,Daedric] [--samples 256]

Writes `WEAPON02.CIF_<record>-<frame>_hand[_<Set>].png` (`_hand` the bare hand, in the glove and sleeve every picture
wears) and `..._weapon[_<Metal>].png` (`_weapon` steel's), each with its depth beside it
(`..._z.png`: the distance before the eye in tenths of a millimetre, its high byte red and its low byte green). Each
layer is rendered with the other in place, hidden from the eye alone, so each still shades and shadows the other."""
import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fparm  # noqa: E402
import fpdagger  # noqa: E402
import fpdaggers  # noqa: E402
import fpforge  # noqa: E402
import fpmodel  # noqa: E402
import fpstage  # noqa: E402
import fpwear  # noqa: E402

SPEC = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'WEAPON02.json')
SETS = ('Leather', 'Chain', 'Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony',
        'Orcish', 'Daedric')
METALS = ('Steel',) + fpdaggers.METALS
DEPTH = 10000.0   # depth's units a metre: tenths of a millimetre, sixteen bits reaching past six metres


def dress(material):
    """Put `material`'s set on the dagger's hand (None: bare): its garments and plate, as the fists wear them
    (fparmour.py), its materials counted past the dagger's, plate and mail read as metal (graded grey, dyed in the
    game). Gives back what to restore."""
    import fparmour
    import fpforge
    saved = dict(fpdagger.WEAR), dict(fpmodel.WEAPONS['dagger']), fpmodel.palette, dict(fpforge.CLASSES)
    if material is None:
        return saved
    kind = fparmour.style(material).get('kind', 'plate')
    outfit = fparmour.OUTFITS.get(material, fparmour.OUTFITS['plate'])
    past = len(fparm.mats(outfit)) + len(fpdagger.DAGGER_MATS)   # where the set's own materials count from

    def plate(k, r, cuff_z):   # its plate's materials past the dagger's, the glove's own leather as it was
        make = (fparmour.chain_pieces(material) if kind == 'chain' else fparmour.leather_pieces(material)
                if kind == 'leather' else fparmour.hand_pieces(material, fpmodel.SHAPE.get('thumb') or 1.0))
        return [(v, t, m - fparmour.BASE + past if m >= fparmour.BASE else m, p) for v, t, m, p in make(k, r, cuff_z)]
    fpdagger.WEAR.update(outfit=outfit, armour=plate)
    fpmodel.WEAPONS['dagger'] = {**saved[1], 'mats': fparm.mats(outfit) + fpdagger.DAGGER_MATS + fparmour.EXTRA}
    fpmodel.palette = fparmour.dressed(saved[2], material)
    fpforge.CLASSES.update(fparmour.ARMOUR_CLASSES)
    return saved


def undress(saved):
    import fpforge
    fpdagger.WEAR.clear()
    fpdagger.WEAR.update(saved[0])
    fpmodel.WEAPONS['dagger'] = saved[1]
    fpmodel.palette = saved[2]
    fpforge.CLASSES.clear()
    fpforge.CLASSES.update(saved[3])


def hand_names(names):
    """The hand's materials among a dressed dagger's: all but the dagger's own."""
    return tuple(n for n in names if n not in fpdagger.DAGGER_MATS)


def depth_map(eye, pose, part, record, ids):
    """Each pixel's distance before the eye of the nearest triangle of materials `ids` (their indices among the
    weapon's), by the fitter's raster (0 none): where the ray through the pixel's middle meets that triangle's plane."""
    S, _, (v, t, c) = eye.drawn(part, record)
    keep = np.isin(c, [i + 1 for i in ids])
    t = t[keep]
    v = fpmodel.posed(eye.weapon, part, v, pose, S)
    M, _ = fpstage.pose_matrix(pose, S, fpmodel.length(eye.weapon, S, part))
    P = v @ M[:3, :3].T + M[:3, 3]
    tri = fpstage.raster(*fpstage.project(P, S), t)
    out = np.zeros(tri.shape)
    on = tri >= 0
    if not on.any():
        return out
    ys, xs = np.nonzero(on)
    ray = np.stack([(xs + 0.5 - fpstage.CX) / S['focal'], np.ones(len(xs)),
                    -(ys + 0.5 - fpstage.CY) / (S['focal'] * S['aspect'])], axis=1)
    k = t[tri[on]]
    a, b, c3 = P[k[:, 0]], P[k[:, 1]], P[k[:, 2]]
    n = np.cross(b - a, c3 - a)
    den = (n * ray).sum(axis=1)
    y = np.where(np.abs(den) > 1e-12, (n * a).sum(axis=1) / np.where(np.abs(den) > 1e-12, den, 1.0), a[:, 1])
    out[on] = np.clip(y, fpstage.NEAR, None)
    return out


def depth_picture(pic, depth):
    """A layer's depth as a picture: each drawn texel's distance in DEPTH's units, high byte red and low green; where
    the render draws and the raster misses by a hair, its nearest texel's."""
    on = pic[..., 3] > 127
    if (on & (depth <= 0)).any() and (depth > 0).any():
        from scipy import ndimage as ndi
        _, (iy, ix) = ndi.distance_transform_edt(depth <= 0, return_indices=True)
        depth = depth[iy, ix]
    q = np.clip(np.round(depth * DEPTH), 0, 65535).astype(np.int64)
    out = np.zeros(pic.shape[:2] + (4,), dtype=np.uint8)
    out[..., 0], out[..., 1], out[..., 3] = q >> 8, q & 255, np.where(on, 255, 0)
    out[~on, :2] = 0
    return out


def layers(eye, spec, which, records=None):
    """Every frame's layer `which` ('hand' or 'weapon') and its depth, whole screens by record: a mirrored record its
    source's flipped."""
    names = eye.names
    hand = hand_names(names)
    only = hand if which == 'hand' else fpdagger.DAGGER_MATS
    ids = [i for i, n in enumerate(names) if n in only]
    out = {}

    def of(r):
        if r in out:
            return out[r]
        rec = spec['records'][r]
        if 'mirror' in rec:
            out[r] = [(fpforge.flipped(p, rec), fpforge.flipped(z, rec)) for p, z in of(rec['mirror'])]
            return out[r]
        frames = []
        for f in range(rec['frames']):
            pose, part = fpforge.FIT[f'{r}:{f}'], fpforge.part_of(spec, rec)
            scr = eye.screen(pose, part, only=only, record=r, solid=fpdagger.DAGGER_MATS)
            frames.append((scr, depth_map(eye, pose, part, r, ids)))
        out[r] = frames
        return out[r]
    for r in range(len(spec['records'])):
        if records is None or r in records:
            of(r)
    return out


def write(spec, screens, out_dir, stem, records=None):
    import stage
    n = 0
    for r, frames in sorted(screens.items()):
        if records is not None and r not in records:
            continue
        rec = spec['records'][r]
        for f, (scr, depth) in enumerate(frames):
            pic = fpstage.crop(scr, fpforge.rect(rec))
            z = depth_picture(pic, fpstage.crop(depth[..., None], fpforge.rect(rec))[..., 0])
            name = f"{spec['archive']}_{r}-{f}_{stem}"
            stage.write_png(os.path.join(out_dir, f'{name}.png'), pic)
            stage.write_png(os.path.join(out_dir, f'{name}_z.png'), z)
            n += 1
    return n


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--spec', default=SPEC)
    ap.add_argument('--sets', default='bare,' + ','.join(SETS), help='`bare` the hand every picture wears')
    ap.add_argument('--metals', default=','.join(METALS))
    ap.add_argument('--records', default='')
    ap.add_argument('--samples', type=int, default=256)
    ap.add_argument('--wear-only', action='store_true', help="the dagger layers' wear maps alone, no hand (fpwear.py)")
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    only = {int(r) for r in args.records.split(',') if r != ''} or None
    for s in [s for s in args.sets.split(',') if s and not args.wear_only]:
        saved = dress(None if s == 'bare' else s)
        try:
            spec = fpforge.load(args.spec)
            if s != 'bare':   # plate and mail graded as the fists' are: onto the metal band, grey for the dye
                import fparmour
                fpforge.GRADE.update(fparmour.grades(s))
            eye = fpforge.Eye(spec, args.samples)
            n = write(spec, layers(eye, spec, 'hand', only), args.out, 'hand' + ('' if s == 'bare' else f'_{s}'), only)
        finally:
            undress(saved)
        print(f'hand {s}: {n} frames into {args.out}', flush=True)
    for metal in [m for m in args.metals.split(',') if m]:
        saved = fpdaggers.design(metal)
        try:
            spec = fpforge.load(args.spec)
            eye = fpforge.Eye(spec, args.samples, render=not args.wear_only)
            stem = 'weapon' + ('' if metal == 'Steel' else f'_{metal}')
            n = (fpwear.layer(eye, spec, fpdagger.DAGGER_MATS, args.out, stem, only) if args.wear_only else
                 write(spec, layers(eye, spec, 'weapon', only), args.out, stem, only))
        finally:
            fpdaggers.undesign(saved)
        print(f'weapon {metal}: {n} frames into {args.out}', flush=True)


if __name__ == '__main__':
    main()
