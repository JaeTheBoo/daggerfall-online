"""The life skills' tools in first person: each tool's frames, rendered by the first-person forge as a weapon's are.

    python -I tools/sprite-forge/fptools.py --out public/art/tools [--tools woodaxe,pickaxe] [--samples 96]
    python -I tools/sprite-forge/fptools.py --preview /tmp/out --tools rod --samples 16

Where a tool is drawn in a weapon's frames today, it moves as that weapon does, one for one. The Wood-Axe takes the
battleaxe's fitted poses, lights and grade (WEAPON08.CIF), its head on the battleaxe's haft. The Pick-Axe's poses are
fitted to the warhammer's frames (WEAPON07.CIF, specs/PICKAXE.json) with a warhammer's block of a head, and the pick is
drawn in them. The Skinning Knife is fitted to the dagger's idle (WEAPON02.CIF, specs/KNIFE.json). The Sickle, the Spade,
the Basket and the Fishing Rod have no frames of Daggerfall's to stand in: their poses are keyed by hand
(specs/<TOOL>-fit.json), in the long blade's light and grade or the battleaxe's.

Each record's frames share one canvas, anchored at the screen's bottom right as a weapon's are, and as big as the tool
needs over all of them: nothing is cut at a borrowed frame's edge. The frames go to `<out>/<tool>/<state>-<frame>.png`."""
import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fpcolour  # noqa: E402
import fpforge  # noqa: E402
import fpmodel  # noqa: E402
import fpstage  # noqa: E402
import lifetools  # noqa: E402

SPECS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs')
# each tool: its spec, the records it draws, and where a tool is drawn in another's place, the part it takes over;
# `light` and `grade` borrow a weapon's (the archive's alone where the flag is off: its records mean other moves), the
# grade only for the materials named: a keyed tool's wood keeps its own colours, a battleaxe's grade fitted to its own
TOOLS = {
    'woodaxe': {'spec': 'WEAPON08.json', 'records': (0, 5),
                'swap': {'weapon': 'battleaxe', 'parts': {'axe': lifetools.wood_axe}, 'mats': ('axehead', 'haft')}},
    'pickaxe': {'spec': 'PICKAXE.json', 'records': (0, 1),
                'swap': {'weapon': 'pickfit', 'parts': {'pick': lambda S: lifetools.pick_axe(lifetools.pick_from_hammer(S))},
                         'mats': ('axehead', 'haft')}},
    'knife': {'spec': 'KNIFE.json', 'records': None, 'light': ('WEAPON04', False)},
    'sickle': {'spec': 'SICKLE.json', 'records': None, 'light': ('WEAPON04', False)},
    'spade': {'spec': 'SPADE.json', 'records': None, 'light': ('WEAPON08', False)},
    'basket': {'spec': 'BASKET.json', 'records': None, 'light': ('WEAPON08', False)},
    'rod': {'spec': 'ROD.json', 'records': None, 'light': ('WEAPON08', False), 'grade': ('WEAPON08', False, ('axehead',))},
}
W, H = 320, 200
# each tool's materials graded onto Daggerfall's own tones for their like (its archive, its material): the iron onto the
# battleaxe's or the warhammer's, the blades onto the long blade's steel, the wood onto a haft's or the staff's. Ours
# are read off the tool's own render, over every frame it draws; so its shadows fall as deep and its highlights flare
# as bright as Daggerfall's, whatever light it is drawn in
TONES = {
    'woodaxe': {'axehead': ('WEAPON08', 'axehead'), 'haft': ('WEAPON08', 'haft')},
    'pickaxe': {'axehead': ('PICKAXE', 'axehead'), 'haft': ('PICKAXE', 'haft')},
    'knife': {'blade': ('WEAPON04', 'blade'), 'staff': ('WEAPON08', 'haft')},
    'sickle': {'blade': ('WEAPON04', 'blade'), 'haft': ('WEAPON08', 'haft')},
    'spade': {'axehead': ('WEAPON08', 'axehead'), 'rodwood': ('PICKAXE', 'haft')},
    'basket': {'wicker': ('PICKAXE', 'haft')},
    'rod': {'axehead': ('WEAPON08', 'axehead'), 'rodwood': ('PICKAXE', 'haft')},
}


def borrow(tool):
    """Lay the weapon's light and grade a tool borrows over its own: the light whole, the grade where it names its
    materials (or the ones listed) and the tool has none of its own."""
    t = TOOLS[tool]
    if 'light' in t:
        name, records = t['light']
        fpstage.load_light(os.path.join(SPECS, f'{name}-light.json'))
        if not records:
            fpstage.RECORD_LIGHT.clear()
    if 'grade' in t:
        name, records, *only = t['grade']
        table = json.load(open(os.path.join(SPECS, f'{name}-grade.json')))
        recs = table.pop('records', {})
        table.pop('frames', None)
        for n, g in table.items():
            if not only or n in only[0]:
                fpforge.GRADE.setdefault(n, g)
        if records:
            for r, g in recs.items():
                fpforge.RECORD_GRADE.setdefault(r, g)


def tones(eye, spec, tool, frames, own):
    """The tool's own grade (TONES): each material's brightness, or each channel of a wood's, at the grade's shares
    over the raw render of every frame in `frames` ((record, frame, pose, part)), onto Daggerfall's at the same shares.
    A tool drawn in the frames of the archive it borrows (`own`, its spec's) takes each frame's own metal tones where
    Daggerfall's frame has them, so a frame lit dim or bright is as dim or bright as Daggerfall drew it. Answers (the
    archive's grade, each frame's)."""
    at = lambda v: fpcolour.rising(np.percentile(v, fpcolour.GRADE_AT)).round(2).tolist()   # noqa: E731
    seen = {n: {} for n in TONES.get(tool, {}) if n in eye.names}
    for r, f, pose, part in frames:
        work = eye.screen(pose, part, raw=True, record=r, frame=f)
        ids = eye.id_map(pose, part, record=r)
        for n in seen:
            seen[n][f'{r}:{f}'] = work[(work[..., 3] > 0) & (ids == eye.names.index(n) + 1)][:, :3].astype(np.float64)
    whole, each = {}, {}
    for n, by in seen.items():
        px = np.concatenate(list(by.values())) if by else np.zeros((0, 3))
        name, mat = TONES[tool][n]
        table = json.load(open(os.path.join(SPECS, f'{name}-grade.json')))
        theirs = table[mat]
        if len(px) >= 40:
            whole[n] = ({'lum': [at(px.mean(axis=1)), theirs['lum'][1]]} if 'lum' in theirs
                        else {'rgb': [[at(px[:, c]), theirs['rgb'][c][1]] for c in range(3)]})
        if name != own:
            continue
        for key, fpx in by.items():   # the frame's own, onto Daggerfall's same frame
            theirs_f = table.get('frames', {}).get(key, {}).get(mat)
            if theirs_f and 'lum' in theirs_f and len(fpx) >= 40:
                each.setdefault(key, {})[n] = {'lum': [at(fpx.mean(axis=1)), theirs_f['lum'][1]]}
    return whole, each


def wield(tool):
    """Put a tool in the place of the weapon it is drawn for (`swap`). Gives back what to restore."""
    swap = TOOLS[tool].get('swap')
    if not swap:
        return None
    w = swap['weapon']
    base = dict(fpmodel.WEAPONS[w])
    fpmodel.WEAPONS[w] = {**base, 'parts': swap['parts'], 'mats': swap['mats']}
    return w, base


def screens(tool, samples, keyed_only=False):
    """Every frame of the tool's records, whole screens by record: {record: (state, [screen...])}."""
    t = TOOLS[tool]
    spec_path = os.path.join(SPECS, t['spec'])
    spec = fpforge.load(spec_path)
    borrow(tool)
    held = wield(tool)
    try:
        eye = fpforge.Eye(spec, samples)
        drawn = {}
        for r, rec in enumerate(spec['records']):
            if t['records'] is not None and r not in t['records']:
                continue
            if keyed_only and any(f'{r}:{f}' not in fpforge.FIT for f in range(rec['frames'])):
                continue   # a preview while the record's poses are still being keyed
            part = fpforge.part_of(spec, rec)
            drawn[r] = (rec['state'], [(r, f, posed(fpforge.FIT[f'{r}:{f}'], spec), part) for f in range(rec['frames'])])
        if tool in TONES:   # graded on its own render, never on the frames of the weapon it stands in for
            fpforge.RECORD_GRADE.clear()
            fpforge.FRAME_GRADE.clear()
            whole, each = tones(eye, spec, tool, [x for _, fs in drawn.values() for x in fs], t['spec'][:-len('.json')])
            fpforge.GRADE.update(whole)
            fpforge.FRAME_GRADE.update(each)
        return {r: (state, [eye.screen(pose, part, record=r, frame=f) for r, f, pose, part in fs],
                    [tip(spec, pose) for _, _, pose, _ in fs] if tool == 'rod' else None)
                for r, (state, fs) in drawn.items()}
    finally:
        if held:
            fpmodel.WEAPONS[held[0]] = held[1]


def posed(pose, spec):
    """A frame's pose as the forge draws it: a rod's line, keyed in the eye's frame, turned into the rod's own."""
    if 'line_cam' not in pose:
        return pose
    S = fpmodel.SHAPE
    M, _ = fpstage.pose_matrix(pose, S, fpmodel.length(spec['weapon'], S))
    return {**{k: v for k, v in pose.items() if k != 'line_cam'}, **lifetools.line_in_rod(pose, S, M)}


def tip(spec, pose):
    """Where a rod's tip lands on the screen at `pose` (its bend's own), [u, v] in the screen's texels: where the game
    ties the line it runs to the float."""
    S = {**fpmodel.SHAPE, **{j[0]: pose.get(j[0], j[4]) for j in lifetools.ROD_JOINTS}}
    M, _ = fpstage.pose_matrix(pose, fpmodel.SHAPE, fpmodel.length(spec['weapon'], fpmodel.SHAPE))
    end = lifetools.rod_spine(S)[0][-1]
    u, v, _ = fpstage.project((M[:3, :3] @ end + M[:3, 3])[None, :], fpmodel.SHAPE)
    return [round(float(u[0]), 1), round(float(v[0]), 1)]


def canvas(frames):
    """The canvas a record's frames share: anchored at the screen's bottom right, out to the farthest drawn texel."""
    on = np.zeros((H, W), dtype=bool)
    for scr in frames:
        on |= scr[..., 3] > 0
    ys, xs = np.nonzero(on)
    x0, y0 = (int(xs.min()), int(ys.min())) if len(xs) else (W - 1, H - 1)
    return [x0, y0, W - x0, H - y0]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default='')
    ap.add_argument('--preview', default='', help='write whole screens over a grey ground instead')
    ap.add_argument('--tools', default=','.join(TOOLS))
    ap.add_argument('--samples', type=int, default=96)
    args = ap.parse_args()
    import stage
    from PIL import Image
    table = {}
    for tool in [x for x in args.tools.split(',') if x]:
        recs = screens(tool, args.samples, keyed_only=bool(args.preview))
        table[tool] = {}
        tips = {}
        for r, (state, frames, at) in recs.items():
            if at is not None:
                tips[state] = at
            if args.preview:
                os.makedirs(args.preview, exist_ok=True)
                for f, scr in enumerate(frames):
                    ground = Image.new('RGBA', (W, H), (72, 80, 72, 255))
                    ground.alpha_composite(Image.fromarray(scr.astype(np.uint8), 'RGBA'))
                    ground.resize((W * 2, H * 2), Image.NEAREST).save(os.path.join(args.preview, f'{tool}-{state}-{f}.png'))
                continue
            rect = canvas(frames)
            os.makedirs(os.path.join(args.out, tool), exist_ok=True)
            for f, scr in enumerate(frames):
                stage.write_png(os.path.join(args.out, tool, f'{state}-{f}.png'), fpstage.crop(scr, rect))
            table[tool][state] = {'frames': len(frames), 'size': rect[2:]}
        if tips and not args.preview:   # the rod's tip a frame, for the line the game runs to the float
            with open(os.path.join(args.out, tool, 'tips.json'), 'w') as fh:
                fh.write(json.dumps(tips, separators=(',', ':')) + '\n')
        print(f'{tool}: {json.dumps(table[tool])}', flush=True)


if __name__ == '__main__':
    main()
