"""The bow's layers (WEAPON09.CIF), so the game lays any bow under any gauntlets: each bow type in each metal alone
(`_LongIron`, `_ShortDaedric`), and the hands over it in the leather glove (`_Hands`) or in an armour set's gauntlets
(`_HandsDaedric`, `_HandsChain`; fparmour.py), all at the fitted poses, lights and grade. A bow layer is the whole bow:
the hands are unseen in it but still shade it and cast their shadows. A hands layer is cut where the bow lies nearer
the eye, so the hands laid over the bow draw what is in front. Every set holds the bow as the bare hands do (fpbow.py
`bare`), so one bow serves every set's hands.

    python -I tools/sprite-forge/fpbowlayers.py --out public/art/studio/forge/WEAPON09 [--bows Long,Short]
        [--metals Iron,Daedric] [--hands Hands,Leather,Daedric] [--samples 128]

Metal, plate and mail are rendered grey and the game dyes them: the bow by its metal, the hands by the gauntlets'. A
metal the forge keeps in its own colours, as its armour, is graded in them and takes no dye (`own_grade`)."""
import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import fpbow  # noqa: E402
import fpmodel  # noqa: E402

SPEC = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'WEAPON09.json')
METALS = ('Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric')
SETS = ('Leather', 'Chain') + METALS   # the armour sets, as the fists wear them (fistArmour.js)
HANDS = 'Hands'   # the hands' layer: alone, the leather glove with nothing over it
# the metals whose bow is graded as their armour's plate is up close (armour.py `CLOSE_UP`): elven's, dwarven's,
# adamantium's and daedric's in the forge's own colours, never grey, so no dye touches them; silver's, ebony's and
# orcish's still grey for their dye, held where their armour holds it. Iron's, steel's and mithril's keep the archive's
OWN = ('Silver', 'Elven', 'Dwarven', 'Adamantium', 'Ebony', 'Orcish', 'Daedric')


def own_grade(metal):
    """The grade of `metal`'s bow, its limb's metal, its grip and its arrow's point, where it is graded as its armour
    is: each frame's light share for share, by each face's tone, its texture laid back at half its contrast (a grip's
    worked lumps, stretched texel by texel, came out as speckle). Empty where the archive's grade stands."""
    if metal not in OWN:
        return {}
    import bpy  # noqa: F401  (armour.py reads mathutils, which Blender brings)
    import armour
    g = {**armour.CLOSE_UP[metal]['grade']['plate'], 'detail': [5, 0.5, 2.5]}
    return {n: g for n in ('wrap', 'collar', 'head')}


def layers(bows, metals, sets):
    """Each layer to render: (its name, its bow type, its metal, the armour set its arms wear, whether it is the
    hands'). A hands layer holds the long bow of steel, whose grip, string and arrow every bow shares."""
    return ([(f'{kind}{metal}', kind, metal, None, False) for kind in bows for metal in metals] +
            [(HANDS + (s or ''), 'Long', 'Steel', s, True) for s in sets])


def render(out, samples, name, kind, metal, armour, hands):
    """One layer's frames into `out`, as `WEAPON09.CIF_0-<frame>_<name>.png`."""
    import fparmour
    import fpforge
    import fpstage
    import stage
    weapon, palette, classes = dict(fpmodel.WEAPONS['bow']), fpmodel.palette, dict(fpforge.CLASSES)
    try:
        spec = fpforge.load(SPEC)
        fpmodel.SHAPE.update(fpbow.typed(fpmodel.SHAPE, kind), metal=metal, armour=armour)
        names = fpbow.mats(armour)
        fpmodel.WEAPONS['bow'] = {**weapon, 'mats': names}
        if armour:
            fpmodel.palette = fparmour.dressed(palette, armour)
            fpforge.CLASSES.update(fparmour.ARMOUR_CLASSES)
            for n, g in fparmour.grades(armour).items():
                fpforge.GRADE.setdefault(n, g)
            own = fparmour.style(armour).get('grade', {})   # its own glove leather over the bow's (the brotherhood's
            fpforge.GRADE.update({n: g for n, g in own.items() if n in ('gauntlet', 'boot')})   # black)
        if not hands:
            fpforge.GRADE.update(own_grade(metal))
        bow = tuple(n for n in names if n in fpbow.BOW_MATS)
        arms = tuple(n for n in names if n not in fpbow.BOW_MATS)
        eye = fpforge.Eye(spec, samples)
        rec = spec['records'][0]
        for f in range(rec['frames']):
            # the hands' garments are one layer, so none hides its inner faces: every face is drawn as a whole frame
            # draws it (the armour's are not all wound outward)
            scr = eye.screen(fpforge.FIT[f'0:{f}'], rec['part'], only=arms if hands else bow,
                             under=bow if hands else (), record=0, sheets=fpbow.SHEETS + (arms if hands else ()))
            pic = fpstage.crop(scr, fpforge.rect(rec))
            stage.write_png(os.path.join(out, f"{spec['archive']}_0-{f}_{name}.png"), pic)
    finally:
        fpmodel.WEAPONS['bow'], fpmodel.palette = weapon, palette
        fpforge.CLASSES.clear()
        fpforge.CLASSES.update(classes)
    print(f'{name}: its frames into {out}', flush=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--bows', default=','.join(fpbow.BOW_TYPES))
    ap.add_argument('--metals', default=','.join(METALS))
    ap.add_argument('--hands', default=','.join((HANDS,) + SETS), help=f'{HANDS} for the bare glove, or an armour set')
    ap.add_argument('--samples', type=int, default=128)
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    split = lambda s: [a for a in s.split(',') if a]   # noqa: E731
    sets = [None if h == HANDS else h for h in split(args.hands)]
    for name, kind, metal, armour, hands in layers(split(args.bows), split(args.metals), sets):
        render(args.out, args.samples, name, kind, metal, armour, hands)


if __name__ == '__main__':
    main()
