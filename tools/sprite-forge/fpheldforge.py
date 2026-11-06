"""Render what the left hand holds in layers, as the bow's are (fpbowlayers.py): the held thing alone (the torch with
its flame, fpheld.py; a shield, fpshield.py), the hands unseen but still shading it, and the hands alone in the bare
glove (`_Hands`) or an armour set's gauntlets (`_HandsDaedric`, `_HandsChain`; fparmour.py), cut where the held thing
lies nearer the eye. So the game lays any hands over it. Every set holds it as the bare hand does.

    python -I tools/sprite-forge/fpheldforge.py --spec tools/sprite-forge/specs/TORCH.json \\
        --out public/art/studio/forge/held [--hands Hands,Leather,Daedric] [--objects] [--samples 128]

Writes `<archive>_<record>-<frame>_<layer>.png` cut to each record's canvas. A record that holds `still` draws its hands
once (frame 0): only what it holds moves. Metal, plate and mail are rendered grey and the game dyes them: the held thing
by its own metal (a shield's), the hands by the gauntlets'."""
import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import fpmodel  # noqa: E402

METALS = ('Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric')
SETS = ('Leather', 'Chain') + METALS   # the armour sets, as the fists wear them (fistArmour.js)
HANDS = 'Hands'


def _flame_light(eye, held, pose, part):
    """A warm point light where the held thing burns (its `glow` point, if it has one): the flame lights the hand."""
    import bpy
    import numpy as np
    point = getattr(held, 'glow_point', None)
    if not point:
        return
    S = fpmodel.SHAPE
    M = eye.matrix(pose, part, S)
    at = (M @ np.array([*point(S), 1.0]))[:3]
    ob = bpy.data.objects.get('flame')
    if ob is None:
        ld = bpy.data.lights.new('flame', 'POINT')
        ld.shadow_soft_size = 0.02
        ld.color = (1.0, 0.62, 0.3)
        ob = bpy.data.objects.new('flame', ld)
        bpy.context.scene.collection.objects.link(ob)
    ob.location = at.tolist()
    ob.data.energy = held.GLOW_POWER


def _eye(spec, samples, held):
    """The eye over the spec's parts, each decorated as the held thing asks (a shield's boards read their plane)."""
    import fpforge
    eye = fpforge.Eye(spec, samples)
    for part in eye.obs:
        getattr(held, 'decorate', lambda *a: None)(eye, part, fpmodel.SHAPE)
    return eye


def render(spec_path, out, samples, sets, objects, records=None):
    """Every layer of the spec's records into `out`: the held thing's (with `objects`) and the hands' in each of `sets`
    (None the bare glove)."""
    import fparmour
    import fpforge
    import fpheld
    import fpstage
    import stage
    weapon_name = None
    jobs = ([('object', None)] if objects else []) + [('hands', s) for s in sets]
    for kind, armour in jobs:
        spec = fpforge.load(spec_path)
        held = __import__(spec.get('module', 'fpheld'))
        weapon_name = spec['weapon']
        saved = (dict(fpmodel.WEAPONS[weapon_name]), fpmodel.palette, dict(fpforge.CLASSES))
        try:
            fpmodel.SHAPE.update(armour=armour)
            names = fpheld.mats(armour, held.OWN)
            fpmodel.WEAPONS[weapon_name] = {**saved[0], 'mats': names}
            fpmodel.palette = fpheld.with_torch(saved[1], held.palette)
            fpforge.CLASSES.update(held.CLASSES)
            fpforge.CLASSES.update(fparmour.ARMOUR_CLASSES)
            for n, g in fparmour.METAL_GRADE.items():
                fpforge.GRADE.setdefault(n, g)
            own = tuple(held.OWN)
            arms = tuple(n for n in names if n not in own)
            eye = _eye(spec, samples, held)
            for r, rec in enumerate(spec['records']):
                if records is not None and r not in records:
                    continue
                part = fpforge.part_of(spec, rec)
                frames = range(1 if (kind == 'hands' and rec.get('still')) else rec['frames'])
                for variant in (held.variants(rec) if kind == 'object' else (None,)):
                    if variant is not None:
                        held.set_variant(fpmodel.SHAPE, variant)
                        eye = _eye(spec, samples, held)
                    for f in frames:
                        pose = fpforge.FIT[f'{r}:{0 if rec.get("still") else f}']
                        _flame_light(eye, held, pose, part)
                        if kind == 'object':
                            scr = eye.screen(pose, part, only=own, record=r, frame=f, sheets=held.SHEETS)
                            scr = held.over(eye, scr, pose, part, f)
                            name = held.object_name(rec, variant)
                        else:
                            # the hands' garments are one layer, so none hides its inner faces (as the bow's hands)
                            scr = eye.screen(pose, part, only=arms, under=own, record=r, frame=f, sheets=arms)
                            name = HANDS + (armour or '')
                        pic = fpstage.crop(scr, fpforge.rect(rec))
                        # the hands are the archive's record 0's: a spec of several archives (the shields') keys each by it
                        rec_name = held.record_name(rec, r, variant) if kind == 'object' else (0 if 'archive' in rec else r)
                        archive = rec.get('archive', spec['archive'])
                        stage.write_png(os.path.join(out, f"{archive}_{rec_name}-{f}_{name}.png"), pic)
        finally:
            fpmodel.WEAPONS[weapon_name], fpmodel.palette = saved[0], saved[1]
            fpforge.CLASSES.clear()
            fpforge.CLASSES.update(saved[2])
            fpmodel.SHAPE.pop('armour', None)
        print(f'{kind} {armour or ""}: its frames into {out}', flush=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--spec', required=True)
    ap.add_argument('--out', required=True)
    ap.add_argument('--hands', default=','.join((HANDS,) + SETS), help=f'{HANDS} for the bare glove, or an armour set')
    ap.add_argument('--objects', action='store_true', help='render the held thing\'s own layers too')
    ap.add_argument('--no-hands', action='store_true')
    ap.add_argument('--samples', type=int, default=128)
    ap.add_argument('--records', default='')
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    sets = [] if args.no_hands else [None if h == HANDS else h for h in args.hands.split(',') if h]
    render(args.spec, args.out, args.samples, sets, args.objects, {int(r) for r in args.records.split(',') if r} or None)


if __name__ == '__main__':
    main()
