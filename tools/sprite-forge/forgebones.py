"""The forge's skeleton under every third-person picture it draws: each body's joints in each animation, view and keyed
frame, posed exactly as the layer renderer poses them (layers.py `pose`, with the forge's own carry) and projected as
it projects the body (fit.py `project`). No picture is rendered: the pose is the picture's.

    python -I tools/sprite-forge/forgebones.py [--out src/systems/studioArt/forgeBones.json]

Each joint is written in the picture's own metres (`BILLBOARD`): `x` right of the cell's root pixel and `y` up from it,
as the picture's pixels lie (the camera's 62 px a metre, `stage.PX_PER_M`), and `z` how far behind the ground under
the body it stood, level along the view (nearer the eye negative). So a joint laid on a billboard by its `x` and `y`
lands on the very pixel it was drawn at, in every view; `z` is how far before or behind the card it stood. The game
hangs auras and armour on them."""
import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402,F401  (Blender's mathutils, which the rig needs, comes with it)
import numpy as np  # noqa: E402

import anatomy  # noqa: E402
import fit  # noqa: E402
import layers  # noqa: E402
import poses  # noqa: E402
import rig  # noqa: E402
import stage  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, '..', '..'))
LOOKS = os.path.join(ROOT, 'src', 'systems', 'studioArt', 'forgeLooks.json')
OUT = os.path.join(ROOT, 'src', 'systems', 'studioArt', 'forgeBones.json')
JOINTS = tuple(j for j in rig.ORDER if j != 'root')
BILLBOARD = 'x right of the root pixel, y up from it, z level along the view (nearer the eye negative), metres'


def frame_bones(anim, key, view, per):
    """One keyed frame's joints, each [x, y, z] in the picture's metres, millimetre-rounded."""
    p, _ = layers.pose(anim, key, view, per)
    W = p.world()
    pts = np.array([list(W[j].translation) for j in JOINTS])
    px, py, _ = fit.project(pts, 1.0)
    k = stage.PX_PER_M
    x = (px - stage.ROOT_PX[0]) / k
    y = (stage.ROOT_PX[1] - py) / k
    z = pts[:, 1]   # the camera looks along +Y: level depth past the ground under the body
    return [[round(float(a), 3), round(float(b), 3), round(float(c), 3)] for a, b, c in zip(x, y, z)]


def body_bones(body, anims):
    """Every animation's joints for `body`: {anim: [view][key] -> [joint] -> [x, y, z]}."""
    anatomy.use(body)
    poses.CARRY[0] = True   # the forge's own carry in the walk and the idle, as layers.py main sets it
    _, per = layers.load_body(body)
    out = {}
    for anim, cell in anims.items():
        if anim not in per:
            continue
        out[anim] = [[frame_bones(anim, key, view, per) for key in range(cell['frames'])] for view in range(5)]
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default=OUT)
    args = ap.parse_args()
    looks = json.load(open(LOOKS))
    table = {'joints': list(JOINTS), 'units': BILLBOARD, 'px_per_m': stage.PX_PER_M, 'bodies': {}}
    for body, B in looks['bodies'].items():
        table['bodies'][body] = body_bones(body, B['anims'])
        print(f"{body}: {len(table['bodies'][body])} animations", flush=True)
    with open(args.out, 'w') as fh:
        json.dump(table, fh, separators=(',', ':'))
        fh.write('\n')
    print(f'the skeleton into {args.out}')


if __name__ == '__main__':
    main()
