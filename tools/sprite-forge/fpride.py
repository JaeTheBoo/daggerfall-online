"""The first-person forge's ride: the Courser (horse.py) as its rider sees it from the saddle, its head and mane before
the eye, through a stand, a walk and a gallop. It takes the place of Daggerfall's riding picture (MRED00I0.CFA), drawn
where the game draws that picture (src/systems/riding.js `ridingRect`): on the bottom of the screen, in its middle.

    python -I tools/sprite-forge/fpride.py --out public/art/ride [--samples 64] [--preview <dir>]

The eye is the rider's own: the seated forge body as riding.py poses it, its head carried by the horse's back through
each gait and leaning into the gallop. The camera is the first-person forge's (fpstage.py, the running arms' focal),
its texels 0.8 as wide as tall, as the game draws the riding picture (riding.js `SCALE_FACTOR_X`). So a frame is drawn
by that picture's own law, and the horse keeps its true shape on any screen.

At that lens the Courser's head is the size of Daggerfall's, so only the look down is chosen: each gait's puts the
ears' tips, on average over its stride, on the classic picture's top row (`look_down`). The head stands where
Daggerfall's does and bobs about it as the stride carries it: a little at the walk, more at the gallop, where the head
carries lower and the rider looks further down the neck.

The coat and the mane are graded onto Daggerfall's riding picture, colour for colour at the grade's shares, as the
sprite forge grades its bodies (forge.py `grade_frame`, specs/RIDE-grade.json): the warm, bright hide and the black mane
with its few bright glints. The mane is its strands (horse.py) and its cards, told from the coat by a render with the
coat held out. `--reference` (from rideReference.mjs, outside the repo) fits the grade again from the ungraded frames.

Writes `RIDE_<gait>-<frame>.png` for each gait's frames (`GAITS`), every frame on one canvas: the whole of the screen's
width the horse reaches in any frame, from the highest row it reaches to the screen's foot.

`--cart` forges the cart's picture (MRED01I0.CFA) instead, as `CART_<gait>-<frame>.png`: the Small Cart's driver rides
the horse in its shafts, so the eye is the same, and the horse wears the driving harness over its tack (tack.py
`collar_pieces`, `blinker_pieces`). The cart is never dyed, so it has no coat maps."""
import argparse
import json
import math
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402
import numpy as np  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import forge  # noqa: E402
import fpstage  # noqa: E402
import horse  # noqa: E402
import riding  # noqa: E402
import stage  # noqa: E402

# each gait the riding picture plays (riding.js `RidingAnimator`: four frames on its clock, the first alone standing),
# the rider's mounted animation it is seen from, and its frames: the gait's stride spread over them
GAITS = {'stand': ('horseidle', 1), 'walk': ('horsewalk', 4), 'gallop': ('horsegallop', 4)}
FOCAL = 300.447   # the first-person forge's eye (specs/RUN-shape.json, CLIMB-shape.json)
# the classic riding picture's top row on the 200-row screen: MRED00I0.CFA is 105 rows, drawn on the screen's foot
CLASSIC_TOP = 200 - 105
EARS = ('Ear.L', 'Ear.R')   # the bake's bones the ears' tips hang on
TEXEL_X = 0.8   # a texel's width on the screen, against its height (riding.js SCALE_FACTOR_X)
# the eyes before and over the head's joint (rig.py `head`), in its own frame: +Y back, +Z up
EYES = (0.0, -0.1, 0.1)
# the light from over the rider's left shoulder, as Daggerfall lights its riding picture: the crest of the neck and
# the left ear bright, the far side of the head in shade; a faint ambient round it
LIGHT = {'lamp': [0.0, 0.0, 0.0, 0.0], 'sun': [0.35, 0.6, -1.0, 40.0], 'world': 10.0}
GRADE_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'RIDE-grade.json')
PARTS = ('horse', 'mane')   # the grade's parts, a texel's part counted from 1 (0 none)
CARDS = True
HARNESS = []   # set by --cart: the horse in the Small Cart's harness, and no coat maps


def eye_at(anim, frame):
    """The rider's eye in the bake's frame (+Y ahead), and the stride's gait and time, for third-person frame `frame`
    of mounted animation `anim` (riding.py `astride`)."""
    pose, gear = riding.astride(anim, frame, 0.0)
    W = pose.world()
    eye = W['head'] @ Vector(EYES)
    stride = gear['horse']
    return Vector((-eye.x, -eye.y, eye.z)), stride.gait, stride.time   # the forge's -Y ahead turned to the bake's +Y


def view_of(eye, down):
    """The bake's frame into the camera's (fpstage.py: +Y forward, +Z up): the eye at the origin, looking `down`
    degrees under the level."""
    return Matrix.Rotation(math.radians(down), 4, 'X') @ Matrix.Translation(-eye)


def ears_below(anim, frame):
    """Degrees under the level from the rider's eye to the higher ear's tip, at third-person frame `frame` of `anim`."""
    eye, gait, time = eye_at(anim, frame)
    b = horse.bake()
    mesh = next(m for m in b['meshes'] if m['part'] == 'body')
    p = horse.posed(mesh, horse.skins(b, horse.worlds(b, gait, time)))
    joints = np.array(mesh['joints']).reshape(-1, 4)
    weights = np.array(mesh['weights']).reshape(-1, 4)
    names = [bone['name'] for bone in b['bones']]
    on = np.zeros(len(p), dtype=bool)
    for ear in EARS:
        on |= (weights * (joints == names.index(ear))).sum(axis=1) > 0.5
    tip = p[on][p[on][:, 2].argmax()]
    return math.degrees(math.atan2(eye.z - tip[2], tip[1] - eye.y))


def look_down(anim, n):
    """A gait's look: the ears' tips, on average over its `n` frames, on the classic picture's top row."""
    mean = sum(ears_below(anim, k * riding.RIDE[anim] // n) for k in range(n)) / n
    return mean + math.degrees(math.atan((fpstage.CY - CLASSIC_TOP) / FOCAL))


def setup(samples):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    fpstage.setup({'focal': FOCAL, 'aspect': 1.0}, samples)
    fpstage.set_lights(LIGHT)
    sc = bpy.context.scene
    sc.render.resolution_x = round(fpstage.W / TEXEL_X)
    sc.render.pixel_aspect_x, sc.render.pixel_aspect_y = TEXEL_X, 1.0


def frames(samples):
    """Every gait's frames over the whole screen, and each texel's part: {gait: [((h, w, 4) uint8, (h, w)), ...]}."""
    setup(samples)
    courser = horse.Courser(tack_height=riding.HEIGHT, reins=False, harness=bool(HARNESS))   # the reins in the hands
    courser.parts['hair'][0].hide_render = not CARDS   # so near, the mane is its strands: the cards only lay them out
    tmp = os.path.join(tempfile.mkdtemp(), 'r.png')
    out = {}
    for gait, (anim, n) in GAITS.items():
        out[gait] = []
        down = look_down(anim, n)
        print(f'{gait}: {down:.1f} degrees down', flush=True)
        for k in range(n):
            eye, name, time = eye_at(anim, k * riding.RIDE[anim] // n)
            courser.pose(name, time, 180.0)   # turned back to the bake's own frame
            for ob in courser.objects:
                ob.matrix_world = view_of(eye, down)
            shot = stage.render_rgba(tmp)
            parts = courser.mane_where(shot, lambda: stage.render_rgba(tmp))
            out[gait].append((shot, parts))
            if not HARNESS:
                TEXELS[(gait, k)] = courser.coat_texels(parts == 1, lambda: stage.render_rgba(tmp))
            print(f'{gait} {k}', flush=True)
    return out


TEXELS = {}   # (gait, frame) -> each pixel's coat texel (horse.py `coat_texels`), from the last `frames`


def texel_picture(texels, coat):
    """A frame's coat texels as a picture: red its column, green its row, drawn where the coat is."""
    h, w = coat.shape
    out = np.zeros((h, w, 4), np.uint8)
    out[..., :2] = texels
    out[..., 3] = np.where(coat, 255, 0)
    return out


def fit_grade(shots, ref):
    """The grade: the coat's and the mane's channels in these ungraded frames, against the riding picture's."""
    return horse.fit_grade([got for fs in shots.values() for got in fs], ref, PARTS)


def graded(shots):
    """The frames in the grade (`GRADE_PATH`), or as rendered where there is none."""
    if not os.path.exists(GRADE_PATH):
        return {gait: [shot for shot, _ in fs] for gait, fs in shots.items()}
    forge.GRADE.clear()
    forge.GRADE.update(json.load(open(GRADE_PATH)))
    return {gait: [forge.grade_frame(shot, ids, list(PARTS)) for shot, ids in fs] for gait, fs in shots.items()}


def canvas_of(shots):
    """The one canvas every frame fits: (x0, y0, width, height) on the whole screen's texels, its middle the screen's
    and its foot the screen's foot."""
    alpha = np.any([f[..., 3] > 0 for fs in shots.values() for f in fs], axis=0)
    rows, cols = np.nonzero(alpha)
    h, w = alpha.shape
    half = int(max(w / 2 - cols.min(), cols.max() + 1 - w / 2))
    return w // 2 - half, int(rows.min()), 2 * half, h - int(rows.min())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--samples', type=int, default=64)
    ap.add_argument('--preview', default='', help='also write the whole screen of each frame here')
    ap.add_argument('--reference', default='', help="rideReference.mjs's measure: fit the grade again from it")
    ap.add_argument('--cart', action='store_true', help="the cart's picture: the horse in harness, CART_ frames")
    args = ap.parse_args()
    if args.cart:
        HARNESS.append(True)
    rendered = frames(args.samples)
    if args.reference and not args.cart:
        with open(GRADE_PATH, 'w') as fh:
            json.dump(fit_grade(rendered, json.load(open(args.reference))), fh, indent=1)
            fh.write('\n')
        print(f'the grade -> {GRADE_PATH}')
    shots = graded(rendered)
    x0, y0, cw, ch = canvas_of(shots)
    os.makedirs(args.out, exist_ok=True)
    for gait, fs in shots.items():
        for k, f in enumerate(fs):
            stage.write_png(os.path.join(args.out, f'{"CART" if args.cart else "RIDE"}_{gait}-{k}.png'),
                            f[y0:y0 + ch, x0:x0 + cw])
            if not args.cart:
                coat = rendered[gait][k][1] == 1
                stage.write_png(os.path.join(args.out, f'RIDE_{gait}-{k}_uv.png'),
                                texel_picture(TEXELS[(gait, k)], coat)[y0:y0 + ch, x0:x0 + cw])
            if args.preview:
                os.makedirs(args.preview, exist_ok=True)
                stage.write_png(os.path.join(args.preview, f'screen_{gait}-{k}.png'), f)
    print(f'canvas {cw} x {ch}, from texel {x0}, {y0} of the screen')


if __name__ == '__main__':
    main()
