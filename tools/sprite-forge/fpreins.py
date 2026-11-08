"""The first-person forge's hands on the reins: the fists' own arm (the running arms' fit, specs/RUN.json) holding a
rein to the Courser's bit, in the ride's frames (fpride.py), the leather glove's and each armour set's gauntlets.

    python -I tools/sprite-forge/fpreins.py --out public/art/ride [--samples 64] [--sets Iron,Daedric]

The right fist is drawn; the game draws the left as its mirror about the screen's middle, as the running hands are
(src/systems/horse/rideForge.js). Each frame is the ride's own frame, seen by the same eye: the horse is there, held
out, so the head hides a rein where it passes behind the jaw. The fist rides the bit's motion through the stride, so
the hands stand still at a stand, give a little with the head at the walk and push with it at the gallop.

Writes `RIDE_<gait>-<frame>_hands.png` (the leather glove's) and `RIDE_<gait>-<frame>_hands_<Set>.png`, every frame on
one canvas centred on the screen's middle, from the highest row a hand reaches to the screen's foot. Plate and mail are
grey, which the game dyes as it dyes the fists' gauntlets."""
import argparse
import math
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402
import numpy as np  # noqa: E402

import fparmour  # noqa: E402
import fpforge  # noqa: E402
import fpmodel  # noqa: E402
import fpride  # noqa: E402
import fpstage  # noqa: E402
import horse  # noqa: E402
import materials  # noqa: E402
import riding  # noqa: E402
import stage  # noqa: E402
import tack  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = os.path.join(HERE, 'specs', 'RUN.json')   # the fists' arm, fitted, as the running hands wear it
RUN_ART = os.path.join(HERE, '..', '..', 'public', 'art', 'run')
# the fist closed round a rein: the jab's fist, its thumb a little higher over the knuckles
FIST = {'knuckle': 88.0, 'fold': 86.0, 'spread': 0.0, 'thumb_in': 45.0, 'thumb_bend': 25.0}
# each gait's hold: the knuckles' screen point and depth, the elbow's screen point (below the view), the fist's roll
# and tilt; and how far the fist follows the bit's stride (a share of its travel on the screen). At a gallop the hands
# sit lower and further forward; the head travels furthest there, so a smaller share still gives the most
HOLD = {'stand': {'tip': (252.0, 152.0), 'depth': 0.36, 'elbow': (318.0, 330.0), 'follow': 0.0},
        'walk': {'tip': (252.0, 152.0), 'depth': 0.36, 'elbow': (318.0, 330.0), 'follow': 0.35},
        'gallop': {'tip': (250.0, 156.0), 'depth': 0.39, 'elbow': (314.0, 334.0), 'follow': 0.3}}
ROLL, TILT = 40.0, 10.0
# the first person lifts the hands into view, above where the rein lies along the neck, so the rein runs from the bit
# straight to the fist, sagging a little: no point of it is taken along the neck (shares of the way from the bit to the
# third-person fist, tack.py's rein)
NECK = ()
REIN_R = 0.007   # metres round: a strap two or three pixels wide at the fist
REIN_SAG = 0.04   # metres the rein hangs below its straight line, halfway
REIN = (0.10, 0.05, 0.025)   # its leather, dark


def rein_rest():
    """The right rein at rest in the bake's frame: the bit's ring (on the horse's right, +X) and the third-person
    rider's fist it runs to (tack.py), and the bones that carry each end."""
    ring = tack.bits()[0]
    hand = np.array(tack.SEAT) + np.array([tack.REIN_SIDE, tack.REIN_AHEAD * riding.HEIGHT, tack.REIN_UP * riding.HEIGHT])
    return ring, hand


def rein_path(gait, time, view):
    """The rein's lie in the camera's space at `time` of `gait`: the bit, and its points along the neck (`NECK`), each
    carried as tack.py's rein is, its weight passing from the head's bone to the spine's."""
    b = horse.bake()
    S = horse.skins(b, horse.worlds(b, gait, time))
    head, spine = tack.bone('Head'), tack.bone('Spine')
    ring, hand = rein_rest()
    V = np.array(view)
    out = []
    for share in (0.0, *NECK):
        q = np.append(ring + (hand - ring) * share - np.array([0.0, 0.0, 0.05 * math.sin(math.pi * share)]), 1.0)
        p = (1 - share) * (S[head] @ q) + share * (S[spine] @ q)
        out.append((V @ p)[:3])
    return out


def screen_of(q):
    """A camera-space point's place on the 320 x 200 screen."""
    return np.array([fpstage.CX + fpride.FOCAL * q[0] / q[1], fpstage.CY - fpride.FOCAL * q[2] / q[1]])


def hold(gait, bit, mean):
    """The fist's pose for a frame whose bit stands at `bit` on the screen, `mean` its place over the stride."""
    h = HOLD[gait]
    tip = np.array(h['tip']) + h['follow'] * (bit - mean)
    return {'base': [float(h['elbow'][0]), float(h['elbow'][1])], 'depth': h['depth'], 'tip': tip.round(3).tolist(),
            'roll': ROLL, 'wrist': 0.0, 'tilt': TILT, **FIST}


def rein_curve():
    """The rein as a round strap: a curve, its points set each frame (`lay_rein`)."""
    c = bpy.data.curves.new('rein', 'CURVE')
    c.dimensions = '3D'
    c.bevel_depth = REIN_R
    c.bevel_resolution = 2
    sp = c.splines.new('POLY')
    sp.points.add(31)
    c.materials.append(materials.plain('rein', REIN, rough=0.55, spec=0.3))
    ob = bpy.data.objects.new('rein', c)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def lay_rein(ob, grip, path):
    """The rein from the bit along the neck (`path`, rein_path's) and up into the fist, smooth through them, and its
    slack hanging from the fist below the view."""
    pts = ob.data.splines[0].points
    n = len(pts)
    tail = grip + np.array([-0.03, -0.02, -0.35])   # down past the screen's foot, toward the body's middle
    ctrl = [tail, grip, *path[::-1]]   # from the slack's end up into the fist, then out along the neck to the bit
    seg = np.concatenate([[0.0], np.cumsum([np.linalg.norm(b - a) for a, b in zip(ctrl, ctrl[1:])])])
    at = np.linspace(0.0, seg[-1], n)
    for i, s_ in enumerate(at):
        k = min(len(ctrl) - 2, int(np.searchsorted(seg, s_, side='right') - 1))
        u = (s_ - seg[k]) / max(seg[k + 1] - seg[k], 1e-9)
        p0, p1 = ctrl[max(0, k - 1)], ctrl[k]
        p2, p3 = ctrl[k + 1], ctrl[min(len(ctrl) - 1, k + 2)]
        q = 0.5 * ((2 * p1) + (-p0 + p2) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u * u
                   + (-p0 + 3 * p1 - 3 * p2 + p3) * u ** 3)   # Catmull-Rom through the points
        pts[i].co = (*q, 1.0)


def run_sets():
    """The sets the running hands are drawn in: the leather glove's (None), then each the run's folder holds."""
    names = {f.split('_', 2)[2][:-4] for f in os.listdir(RUN_ART) if f.startswith('RUN_0-0_')}
    return [None, *sorted(names)]


def render_set(material, samples, tmp):
    """Every gait's frames of the right hand on its rein in `material`'s gauntlets (None: the leather glove), over the
    whole 400-texel screen: {gait: [rgba, ...]}."""
    saved = fparmour.wear(material) if material else None
    try:
        spec = fpforge.load(SPEC)
        eye = fpforge.Eye(spec, samples)
        sc = bpy.context.scene
        sc.render.resolution_x = round(fpstage.W / fpride.TEXEL_X)
        sc.render.pixel_aspect_x, sc.render.pixel_aspect_y = fpride.TEXEL_X, 1.0
        courser = horse.Courser(tack_height=riding.HEIGHT, reins=False)
        held = horse._holdout()
        for ob in courser.objects:
            ob.data.materials[0] = held
        rein = rein_curve()
        cols = np.minimum((np.arange(sc.render.resolution_x) * fpride.TEXEL_X).astype(int), fpstage.W - 1)
        length = fpmodel.length('fists', fpmodel.SHAPE, 'fist')
        out = {}
        for gait, (anim, n) in fpride.GAITS.items():
            down = fpride.look_down(anim, n)
            frames = [fpride.eye_at(anim, k * riding.RIDE[anim] // n) for k in range(n)]
            views = [fpride.view_of(e, down) for e, _, _ in frames]
            paths = [rein_path(g, t, v) for (_, g, t), v in zip(frames, views)]
            mean = np.mean([screen_of(p[0]) for p in paths], axis=0)
            out[gait] = []
            for (_, g, t), view, path in zip(frames, views, paths):
                courser.pose(g, t, 180.0)
                for ob in courser.objects:
                    ob.matrix_world = view
                pose = hold(gait, screen_of(path[0]), mean)
                M = eye.matrix(pose, 'fist')
                grip = (M @ np.array([0.0, 0.0, length - 0.045, 1.0]))[:3]   # inside the fist, behind its knuckles
                lay_rein(rein, grip, path)
                rein.hide_render = True   # the hand alone first: its materials graded as the fists' are
                work = eye.screen(pose, 'fist', raw=True)
                ids = eye.id_map(pose, 'fist')[:, cols]
                hand = fpforge.finish(work, ids, eye.names, fpforge.GRADE)
                rein.hide_render = False
                with_rein = eye.screen(pose, 'fist', raw=True)
                both = np.where(hand[..., 3:4] > 0, hand, with_rein)   # the fist over its rein, the rein as drawn
                out[gait].append(both)
        return out
    finally:
        if saved:
            fparmour.unwear(saved)


def render_alone(material, samples, work):
    """`material`'s frames rendered in a process of its own, as raw arrays in `work`: Blender's state grows with each
    set's scene, and a process a set keeps a long run from failing part way."""
    name = os.path.join(work, f'{material or "none"}.npz')
    subprocess.run([sys.executable, '-I', os.path.abspath(__file__), '--raw', name, '--samples', str(samples),
                    '--sets', material or 'none'], check=True)
    with np.load(name) as z:
        return {g: [z[f'{g}-{k}'] for k in range(n)] for g, (_, n) in fpride.GAITS.items()}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out')
    ap.add_argument('--samples', type=int, default=64)
    ap.add_argument('--sets', default='', help='these sets alone (the leather glove is `none`), all by default')
    ap.add_argument('--raw', help='render the one set named and keep its frames as raw arrays here')
    args = ap.parse_args()
    sets = run_sets() if not args.sets else [None if s == 'none' else s for s in args.sets.split(',')]
    tmp = os.path.join(tempfile.mkdtemp(), 'h.png')
    if args.raw:
        frames = render_set(sets[0], args.samples, tmp)
        np.savez_compressed(args.raw, **{f'{g}-{k}': f for g, fs in frames.items() for k, f in enumerate(fs)})
        return
    if not args.out:
        ap.error('--out is needed')
    work = tempfile.mkdtemp(prefix='fpreins-')
    shots = {}
    for material in sets:
        shots[material] = render_alone(material, args.samples, work)
        print(f'{material or "leather glove"}: rendered', flush=True)
    every = {f'{m}:{g}:{k}': f for m, gaits in shots.items() for g, fs in gaits.items() for k, f in enumerate(fs)}
    alpha = np.any([f[..., 3] > 0 for f in every.values()], axis=0)
    rows, cols = np.nonzero(alpha)
    h, w = alpha.shape
    half = int(max(w / 2 - cols.min(), cols.max() + 1 - w / 2))
    x0, y0, cw, ch = w // 2 - half, int(rows.min()), 2 * half, h - int(rows.min())
    os.makedirs(args.out, exist_ok=True)
    for material, gaits in shots.items():
        for gait, fs in gaits.items():
            for k, f in enumerate(fs):
                name = f'RIDE_{gait}-{k}_hands{"_" + material if material else ""}.png'
                stage.write_png(os.path.join(args.out, name), f[y0:y0 + ch, x0:x0 + cw])
    print(f'canvas {cw} x {ch}, from texel {x0}, {y0} of the screen; {len(shots)} sets')


if __name__ == '__main__':
    main()
