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
    'knife': {'spec': 'KNIFE.json', 'records': (0,), 'light': ('WEAPON04', True), 'grade': ('WEAPON04', True, ('blade',))},
    'sickle': {'spec': 'SICKLE.json', 'records': (0,), 'light': ('WEAPON04', True), 'grade': ('WEAPON04', True, ('blade',))},
    'spade': {'spec': 'SPADE.json', 'records': None, 'light': ('WEAPON08', False)},
    'basket': {'spec': 'BASKET.json', 'records': None, 'light': ('WEAPON08', False)},
    'rod': {'spec': 'ROD.json', 'records': None, 'light': ('WEAPON08', False), 'grade': ('WEAPON08', False, ('axehead',))},
}
W, H = 320, 200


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
        out = {}
        for r, rec in enumerate(spec['records']):
            if t['records'] is not None and r not in t['records']:
                continue
            if keyed_only and any(f'{r}:{f}' not in fpforge.FIT for f in range(rec['frames'])):
                continue   # a preview while the record's poses are still being keyed
            part = fpforge.part_of(spec, rec)
            out[r] = (rec['state'], [eye.screen(posed(fpforge.FIT[f'{r}:{f}'], spec), part, record=r, frame=f)
                                     for f in range(rec['frames'])])
        return out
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
        for r, (state, frames) in recs.items():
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
        print(f'{tool}: {json.dumps(table[tool])}', flush=True)


if __name__ == '__main__':
    main()
