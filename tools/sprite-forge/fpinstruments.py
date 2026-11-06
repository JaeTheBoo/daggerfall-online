"""The bard's instruments in first person, and their pictures in the pack: each instrument's frames rendered by the
first-person forge as a tool's are (fptools.py), both our arms holding it (instruments.py).

    python -I tools/sprite-forge/fpinstruments.py --out public/art/tools [--kinds lute,flute] [--samples 128]
    python -I tools/sprite-forge/fpinstruments.py --icons public/art/instruments [--samples 128]
    python -I tools/sprite-forge/fpinstruments.py --preview /tmp/out --kinds lute --samples 16

No frame of Daggerfall's holds an instrument, so their poses are keyed by hand (specs/<KIND>-fit.json): the Lute's rest
and its pluck, each pipe's rest and the fingering of each of its eight notes, the Tambourine's rest, stroke and shake.
They are lit as our hands are, in the climbing hands' light, and the arms wear the climbing hands' colours. Each
instrument's materials are graded on its own render (`tones`), its brightness or every channel at the grade's shares
over all its frames, onto Daggerfall's tones for its like (`TONES`): the dark woods onto a haft's, the pale
ones (the Lute's spruce belly, the Flute's boxwood) and the Tambourine's vellum onto the held map's parchment. Materials graded together (the Lute's two woods of staves) share one
grade, so the pale staves stay paler than the dark. Gut, bone, brass, ebony and the rose keep their own colours: the
game's palette snap finds Daggerfall's for them.

The frames go to `<out>/<kind>/<state>-<frame>.png`, a state's frames on one canvas, and `<out>/<kind>/frames.json`
says where each canvas stands on the 320 x 200 screen (`rect`), as the tools' do (combat/toolArt.js draws them).

The icons (`--icons`) are each instrument alone, no arms, turned to show itself as Daggerfall's icons show a thing,
graded as its frames are and outlined dark: `<icons>/<kind>-icon.png` (systems/instruments/instrumentItems.js)."""
import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fpcolour  # noqa: E402
import fpforge  # noqa: E402
import fpstage  # noqa: E402
import instruments  # noqa: E402

SPECS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs')
KINDS = ('lute', 'flute', 'recorder', 'tambourine')
LIGHT = 'CLIMB'   # the light our hands were fitted in
# each instrument's materials graded together onto Daggerfall's tones for their like: (archive, its material)
TONES = {
    'lute': {('ribpale', 'ribdark'): ('WEAPON08', 'haft'), ('soundboard',): ('HELDMAP', 'parchment')},
    'flute': {('boxwood',): ('HELDMAP', 'parchment')},
    'recorder': {('pipewood',): ('WEAPON08', 'haft')},
    'tambourine': {('hoop',): ('WEAPON08', 'haft'), ('vellum',): ('HELDMAP', 'parchment')},
}
# the icons' poses: the instrument alone in the middle of the screen, turned to show its face and its depth
ICON_POSES = {
    'lute': {'base': [192, 150], 'depth': 1.6, 'tip': [128, 52], 'roll': -35.0, 'bare': 1},
    'flute': {'base': [214, 140], 'depth': 1.0, 'tip': [110, 62], 'roll': -50.0, 'bare': 1},
    'recorder': {'base': [178, 64], 'depth': 0.75, 'tip': [146, 140], 'roll': -40.0, 'bare': 1},
    'tambourine': {'base': [160, 100], 'depth': 0.62, 'tip': [166, 64], 'roll': -28.0, 'bare': 1},
}
ICON_SIZE = 56          # the icon's longest side, texels: as large as Daggerfall's largest item pictures
ICON_OUTLINE = 0.45     # the outline's darkness, a share of the edge texel's colour


def spec_path(kind):
    return os.path.join(SPECS, f'{kind.upper()}.json')


def setup(kind, samples):
    """The instrument's spec laid on, our hands' light borrowed, and the eye that renders it."""
    spec = fpforge.load(spec_path(kind))
    fpstage.load_light(os.path.join(SPECS, f'{LIGHT}-light.json'))
    fpstage.RECORD_LIGHT.clear()
    return spec, fpforge.Eye(spec, samples)


def frames_of(spec):
    """Every frame the spec keys: [(record, frame, state, pose)]."""
    out = []
    for r, rec in enumerate(spec['records']):
        for f in range(rec['frames']):
            out.append((r, f, rec['state'], fpforge.FIT[f'{r}:{f}']))
    return out


def tones(eye, kind, frames, part):
    """The instrument's own grade (TONES): each group's pixels over the raw render of every frame, at the grade's
    shares, onto Daggerfall's at the same shares - its every channel (`rgb`), its brightness (`lum`), or its brightness
    then the reference's own colour at it (`ramp`). One grade a group, laid on each of its materials."""
    at = lambda v: fpcolour.rising(np.percentile(v, fpcolour.GRADE_AT)).round(2).tolist()   # noqa: E731
    seen = {g: [] for g in TONES[kind]}
    for r, f, _, pose in frames:
        work = eye.screen(pose, part, raw=True, record=r, frame=f)
        ids = eye.id_map(pose, part, record=r)
        for g in seen:
            on = (work[..., 3] > 0) & np.isin(ids, [eye.names.index(n) + 1 for n in g])
            seen[g].append(work[on][:, :3].astype(np.float64))
    out = {}
    for g, chunks in seen.items():
        px = np.concatenate(chunks) if chunks else np.zeros((0, 3))
        if len(px) < 40:
            continue
        name, mat = TONES[kind][g]
        theirs = json.load(open(os.path.join(SPECS, f'{name}-grade.json')))[mat]
        if 'rgb' in theirs:
            grade = {'rgb': [[at(px[:, c]), theirs['rgb'][c][1]] for c in range(3)]}
        elif 'ramp' in theirs:
            _, dst, ramp_at, colours = theirs['ramp']
            grade = {'ramp': [at(px.mean(axis=1)), dst, ramp_at, colours]}
        else:
            grade = {'lum': [at(px.mean(axis=1)), theirs['lum'][1]]}
        for n in g:
            out[n] = grade
    return out


def canvas(screens):
    """The canvas a state's frames share on the 320 x 200 screen: [x, y, w, h], out to the farthest drawn texel."""
    on = np.zeros(screens[0].shape[:2], dtype=bool)
    for scr in screens:
        on |= scr[..., 3] > 0
    ys, xs = np.nonzero(on)
    if not len(xs):
        return [0, 0, 1, 1]
    x0, y0 = int(xs.min()), int(ys.min())
    return [x0, y0, int(xs.max()) + 1 - x0, int(ys.max()) + 1 - y0]


def render(kind, samples):
    """Every frame of an instrument, graded: {state: [screen...]} in the spec's order."""
    spec, eye = setup(kind, samples)
    part = fpforge.part_of(spec, spec['records'][0])
    frames = frames_of(spec)
    fpforge.GRADE.update(tones(eye, kind, frames, part))
    out = {}
    for r, f, state, pose in frames:
        out.setdefault(state, []).append(eye.screen(pose, part, record=r, frame=f))
    return out, eye, part


def icon(kind, eye, part):
    """The instrument's picture in the pack: itself alone at ICON_POSES, graded as its frames are, cut to what it draws
    and outlined dark. It is rendered again set back until its longest side is ICON_SIZE, so every texel is a render's
    own and no string breaks up as a shrunk picture's would."""
    pose = dict(ICON_POSES[kind])
    for _ in range(3):
        scr = eye.screen(pose, part, record=0, frame=0)
        x, y, w, h = canvas([scr])
        if abs(max(w, h) - ICON_SIZE) <= 1:
            break
        k = ICON_SIZE / max(w, h)   # drawn k times as large: its two screen points drawn in about their middle, set back
        mid = (np.asarray(pose['base'], dtype=np.float64) + np.asarray(pose['tip'], dtype=np.float64)) / 2
        pose = {**pose, 'base': (mid + (np.asarray(pose['base']) - mid) * k).tolist(),
                'tip': (mid + (np.asarray(pose['tip']) - mid) * k).tolist(), 'depth': pose['depth'] / k}
    pic = np.zeros((h + 2, w + 2, 4), dtype=np.uint8)
    pic[1:-1, 1:-1] = fpstage.crop(scr, [x, y, w, h])
    return fpforge.outlined(pic, ICON_OUTLINE)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default='', help='the tools\' art folder the frames go to (public/art/tools)')
    ap.add_argument('--icons', default='', help='the folder the pack\'s pictures go to (public/art/instruments)')
    ap.add_argument('--preview', default='', help='write whole screens over a grey ground instead')
    ap.add_argument('--kinds', default=','.join(KINDS))
    ap.add_argument('--samples', type=int, default=128)
    args = ap.parse_args()
    import stage
    from PIL import Image
    for kind in [k for k in args.kinds.split(',') if k]:
        states, eye, part = render(kind, args.samples)
        if args.preview:
            os.makedirs(args.preview, exist_ok=True)
            for state, screens in states.items():
                for f, scr in enumerate(screens):
                    ground = Image.new('RGBA', scr.shape[1::-1], (72, 80, 72, 255))
                    ground.alpha_composite(Image.fromarray(scr))
                    ground.resize((ground.width * 2, ground.height * 2), Image.NEAREST).save(
                        os.path.join(args.preview, f'{kind}-{state}-{f}.png'))
        if args.out:
            table = {}
            os.makedirs(os.path.join(args.out, kind), exist_ok=True)
            for state, screens in states.items():
                rect = canvas(screens)
                for f, scr in enumerate(screens):
                    stage.write_png(os.path.join(args.out, kind, f'{state}-{f}.png'), fpstage.crop(scr, rect))
                table[state] = {'rect': rect, 'points': None}
            with open(os.path.join(args.out, kind, 'frames.json'), 'w') as fh:
                fh.write(json.dumps(table, separators=(',', ':')) + '\n')
            print(f'{kind}: {json.dumps({k: v["rect"] for k, v in table.items()})}', flush=True)
        if args.icons:
            os.makedirs(args.icons, exist_ok=True)
            stage.write_png(os.path.join(args.icons, f'{kind}-icon.png'), icon(kind, eye, part))
            print(f'{kind}: icon', flush=True)


if __name__ == '__main__':
    main()
