"""The first-person forge's touch: my horse up close as I pet it or feed it by hand, on foot at its head (the classic
lanes' close-up; the Morrowind lane's 3D horse takes the same turns in the world, src/systems/horse/touchPose.js).

    python -I tools/sprite-forge/fptouch.py --out public/art/ride [--samples 64] [--only keys] [--loose]

The eye is the standing eye (player/motor.js EYE_HEIGHT) a step out from the horse's head on its right, where the neck
is bare (the mane falls to the left), and looks at the head. The horse is the ride's Courser (fpride.py), groomed and
bridled, in its idle. Its head turns toward the eye, lowered a little for a pet and to the hand for a feed, ears
forward, the jaw chewing a feed: touchPose.js's turns, bone for bone (`SHARE`, `LOWER`, `EARS`, `CHEW`), so both lanes
react alike.

The shots (`shots`): a pet's eight (the head turning in, four strokes with a nod, turning away) and a feed's ten (the
muzzle lowered to the palm, the bite, four chews, lifting away), one feed for the apple and the oats alike. Writes
`TOUCH_<shot>.png` and its coat map `TOUCH_<shot>_uv.png` (fpride.py `texel_picture`) on one canvas (`CANVAS`), graded
as the ride is (specs/RIDE-grade.json). The hands and the food are fpreins.py's `--touch`: nearer the eye than the
horse, they are drawn over it."""
import argparse
import math
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import fpride  # noqa: E402  (bpy, and mathutils with it)
import numpy as np  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import horse  # noqa: E402
import riding  # noqa: E402
import stage  # noqa: E402

# the eye in the bake's frame (+X the horse's right, +Y ahead, +Z up, the horse standing on the origin): the standing
# eye's height, a step out on its right and ahead of its head; and the point it looks at, the head turned toward it
EYE = (1.3, 2.55, 1.7)
TARGET = (0.1, 1.05, 1.5)
# touchPose.js's turns: the head toward the eye shared down the neck (at most `MOST` degrees), each kind's lowering
# about the side, the ears forward, and the jaw's chewing between its two openings (degrees)
MOST = 55.0
SHARE = {'NeckBase': 0.3, 'NeckUpper': 0.35, 'Head': 0.35}
LOWER = {'pet': {'NeckBase': -6.0, 'Head': -8.0}, 'feed': {'NeckBase': -14.0, 'NeckUpper': -6.0, 'Head': -10.0}}
EARS = -15.0
CHEW = (3.0, 8.0)
# each shot: its key, the kind, how far the turn has eased in, a nod of the head (degrees, up positive) and the jaw's
# opening (0 to 1 between CHEW's two)
SHOTS = (
    ('pet-0', 'pet', 0.4, 0.0, None), ('pet-1', 'pet', 0.8, 0.0, None),
    ('pet-2', 'pet', 1.0, -2.0, None), ('pet-3', 'pet', 1.0, 0.0, None),
    ('pet-4', 'pet', 1.0, 2.0, None), ('pet-5', 'pet', 1.0, 0.0, None),
    ('pet-6', 'pet', 0.7, 0.0, None), ('pet-7', 'pet', 0.3, 0.0, None),
    ('feed-0', 'feed', 0.35, 0.0, None), ('feed-1', 'feed', 0.7, 0.0, None), ('feed-2', 'feed', 1.0, 0.0, 0.0),
    ('feed-3', 'feed', 1.0, 0.0, 1.0), ('feed-4', 'feed', 1.0, 3.0, 0.2), ('feed-5', 'feed', 1.0, 3.0, 0.7),
    ('feed-6', 'feed', 1.0, 3.0, 1.0), ('feed-7', 'feed', 1.0, 3.0, 0.5),
    ('feed-8', 'feed', 0.6, 2.0, 0.4), ('feed-9', 'feed', 0.25, 0.0, None),
)
# every frame on one canvas, in texels: the screen's width, from the highest row the horse reaches to the screen's foot
# (rideForge.js TOUCH_CANVAS; a horse past it fails the forge)
CANVAS = (400, 200)
IDLE_TIME = 0.0   # the idle's moment every shot stands in


def bearing():
    """The eye's bearing from the horse, degrees, positive to its right (touchPose.js bearingTo)."""
    return math.degrees(math.atan2(EYE[0], EYE[1]))


def extra_of(kind, ease, nod=0.0, jaw=None):
    """The bones' turns for a shot (horse.py `worlds`' `extra`): touchPose.js touchTurns' at `ease`, the head nodded
    `nod` degrees further, the jaw open `jaw` of the way between CHEW's two (None: shut)."""
    toward = max(-MOST, min(MOST, bearing()))
    out, head = {}, 0.0
    for bone, share in SHARE.items():
        turn = -toward * share * ease
        head += turn
        down = LOWER[kind].get(bone, 0.0) * ease + (nod if bone == 'Head' else 0.0)
        out[bone] = [((1.0, 0.0, 0.0), down), ((0.0, 0.0, 1.0), turn)]
    across = (math.cos(math.radians(head)), math.sin(math.radians(head)), 0.0)   # the head's side, turned with it
    out['Ear.L'] = [(across, EARS * ease)]
    out['Ear.R'] = [(across, EARS * ease)]
    if jaw is not None:
        out['Jaw'] = [(across, -(CHEW[0] + (CHEW[1] - CHEW[0]) * jaw) * ease)]
    return out


def view():
    """The bake's frame into the camera's (fpstage.py: +Y forward, +Z up): the eye turned to the target, then tilted."""
    eye, target = Vector(EYE), Vector(TARGET)
    d = target - eye
    yaw = math.degrees(math.atan2(d.x, d.y))
    down = math.degrees(math.atan2(-d.z, math.hypot(d.x, d.y)))
    return Matrix.Rotation(math.radians(down), 4, 'X') @ Matrix.Rotation(math.radians(yaw), 4, 'Z') @ \
        Matrix.Translation(-eye)


def shots():
    """Every shot: {key, kind, extra}."""
    return [{'key': key, 'kind': kind, 'extra': extra_of(kind, ease, nod, jaw)} for key, kind, ease, nod, jaw in SHOTS]


def frames(samples, only=None):
    """Every shot over the whole screen, its parts and its coat texels: {key: (rgba, parts, texels)}."""
    fpride.setup(samples)
    courser = horse.Courser(tack_height=riding.HEIGHT, reins=False, groomed=True, coat=fpride.COAT)
    tmp = os.path.join(tempfile.mkdtemp(), 'r.png')
    render = lambda: stage.render_rgba(tmp)   # noqa: E731
    camera = view()
    out = {}
    for sh in shots():
        if only and sh['key'] not in only:
            continue
        courser.pose('idle', IDLE_TIME, 180.0, sh['extra'], None)   # back to the bake's frame
        for ob in courser.objects:
            ob.matrix_world = camera
        shot = render()
        parts = courser.mane_where(shot, render)
        out[sh['key']] = (shot, parts, courser.coat_texels(parts == 1, render))
        print(sh['key'], flush=True)
    return out


def warm_greys(frame, ids):
    """The coat's greys warmed: the sky's blue lies on the muzzle's grey skin up close, and the grade turns it lilac,
    so a coat texel bluer than it is green takes its green for its blue and keeps its red at least as high."""
    out = frame.copy()
    coat = (ids == 1) & (out[..., 3] > 0)
    rgb = out[..., :3].astype(np.int16)
    blue = coat & (rgb[..., 2] > rgb[..., 1])
    rgb[..., 2] = np.where(blue, rgb[..., 1], rgb[..., 2])
    rgb[..., 0] = np.where(blue, np.maximum(rgb[..., 0], rgb[..., 1]), rgb[..., 0])
    out[..., :3] = rgb.astype(np.uint8)
    return out


def canvas_of(shots_):
    """The canvas on the whole screen's texels, its middle the screen's and its foot the screen's: (x0, y0, w, h)."""
    alpha = np.any([f[..., 3] > 0 for f in shots_.values()], axis=0)
    rows, cols = np.nonzero(alpha)
    h, w = alpha.shape
    cw, ch = CANVAS
    x0, y0 = w // 2 - cw // 2, h - ch
    if cols.min() < x0 or cols.max() >= x0 + cw or rows.min() < y0:
        raise ValueError(f'the horse reaches past its canvas: columns {cols.min()}..{cols.max()}, '
                         f'from row {rows.min()}')
    return x0, y0, cw, ch


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--samples', type=int, default=64)
    ap.add_argument('--only', default='', help='these shots alone, comma-separated')
    ap.add_argument('--loose', action='store_true', help='cut on the frames\' own reach, not CANVAS (to measure it)')
    args = ap.parse_args()
    rendered = frames(args.samples, set(args.only.split(',')) if args.only else None)
    graded = fpride.graded({k: (f, ids) for k, (f, ids, _) in rendered.items()})
    shots_ = {k: warm_greys(f, rendered[k][1]) for k, f in graded.items()}
    if args.loose:
        alpha = np.any([f[..., 3] > 0 for f in shots_.values()], axis=0)
        rows, cols = np.nonzero(alpha)
        print(f'reaches columns {cols.min()}..{cols.max()}, from row {rows.min()} of the screen')
        x0, y0, cw, ch = 0, 0, alpha.shape[1], alpha.shape[0]
    else:
        x0, y0, cw, ch = canvas_of(shots_)
    os.makedirs(args.out, exist_ok=True)
    for key, f in shots_.items():
        stage.write_png(os.path.join(args.out, f'TOUCH_{key}.png'), f[y0:y0 + ch, x0:x0 + cw])
        _, ids, texels = rendered[key]
        stage.write_png(os.path.join(args.out, f'TOUCH_{key}_uv.png'),
                        fpride.texel_picture(texels, ids == 1)[y0:y0 + ch, x0:x0 + cw])
    print(f'canvas {cw} x {ch}, from texel {x0}, {y0} of the screen; {len(shots_)} frames', flush=True)


if __name__ == '__main__':
    main()
