"""The first-person forge's hands on the reins, in two kinds of frame the game lays one over the other: each rein from
its fist to the Courser's bit in every frame the ride is drawn in (fpride.py `shots`), and each fist apart, in the
leather glove and each armour set the running hands wear (the fists' own arm, specs/RUN.json).

    python -I tools/sprite-forge/fpreins.py --out public/art/ride [--samples 64] [--sets Iron,Daedric]

Each hand is its own: its hold on the screen, its roll and its tilt differ, and through a stride it gives to the rider's
own motion, never to the horse's head, on a beat of four, the left a beat behind the right (`HOLD`, `GIVE`, `PHASE`).
In a turn the inside hand draws its rein out and back and the outside hand gives forward (`STEER`); the horse's head
follows into the turn (fpride.py `turned`). The left hand is drawn as a right hand in a mirrored world, and the game
turns it back about the screen's middle (src/systems/horse/rideHands.js).

A rein frame is the rein alone, the fist hidden from the eye and the horse held out, so the head hides a rein where it
passes behind the jaw; the game draws the fist over it. Writes `REIN_<shot>_<side>.png` and
`FIST_<pose>_<side>{_<Set>}.png` on one canvas centred on the screen's middle, from the highest row a hand or a rein
reaches to the screen's foot. Plate and mail are grey, which the game dyes as it dyes the fists' gauntlets.

`--bench` draws a bench wagon's lines instead (fpbench.py). The fists are the ride's, drawn in toward the middle and
down (`BENCH_HANDS`), as a driver holds a pair's lines before the body. From each fist one line runs forward and forks
(`FORK`): its draught rein to the horse on its side, its coupling rein across to the other horse, each over its horse's
back through the terrets on that side (the pad's, then the hame's) to the bit. The couplings cross between the backs.
The pair, the pole and the traces are held out. Writes `BENCHREIN_<kind>_<shot>_<side>.png` on `BENCH_CANVAS`."""
import argparse
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402
import numpy as np  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import fparmour  # noqa: E402
import fpbench  # noqa: E402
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
SIDES = ('R', 'L')
# each hand's hold on its own screen (the left's as a right hand in the mirrored world): the knuckles' point and depth,
# the elbow's point below the view, the fist's roll and tilt. The left sits a little lower, nearer and flatter
HOLD = {'R': {'tip': (252.0, 152.0), 'depth': 0.36, 'elbow': (318.0, 330.0), 'roll': 40.0, 'tilt': 10.0},
        'L': {'tip': (248.0, 156.0), 'depth': 0.37, 'elbow': (323.0, 334.0), 'roll': 33.0, 'tilt': 15.0}}
# the rider's own give through a stride, a beat a frame of the knuckles (screen dx, dy and depth): a lilt at the walk,
# a push down and forward at the gallop, no beat a mirror of another. Each hand plays it a beat apart (`PHASE`)
GIVE = {'walk': ((0.0, 0.0, 0.0), (0.9, -0.7, 0.004), (0.4, 0.6, 0.002), (-0.7, 0.2, -0.003)),
        'gallop': ((0.0, 0.0, 0.0), (1.3, 1.8, 0.007), (0.5, 2.6, 0.004), (-0.9, 1.0, -0.002))}
PHASE = {'R': 0, 'L': 1}
# steering: the inside hand draws its rein out and back toward the rider, the outside hand gives forward and in
# (screen dx outward, dy down, depth, roll)
STEER = {'in': (24.0, 10.0, -0.06, 16.0), 'out': (-10.0, -5.0, 0.05, -8.0)}
POSES = ('stand-0', *(f'{g}-{k}' for g in ('walk', 'gallop') for k in range(4)), 'steerIn', 'steerOut')
REIN_R = 0.007   # metres round: a strap two or three pixels wide at the fist
REIN = (0.10, 0.05, 0.025)   # its leather, dark
# a bench line's leather: matte, so a line lying along the view does not shine grey down its length
LINE_FINISH = {'rough': 0.85, 'spec': 0.1}
MIRROR = Matrix.Scale(-1.0, 4, (1.0, 0.0, 0.0))   # the camera's world turned over about the screen's middle
# a bench wagon's lines on one canvas, centred on the screen's middle, from the highest row a line reaches to the
# screen's foot, in texels (the game's rideForge.js BENCH_REINS_CANVAS; a line past it fails the forge)
BENCH_CANVAS = (400, 96)
# on the bench the right fist is drawn this far in toward the middle and down from its ride's place, in texels of the
# 400-texel screen (rideForge.js BENCH_HANDS), the left the mirror: the hands sit between the horses, below their pads
BENCH_HANDS = (-70, 8)
# a line forks this share of the way back from its draught horse's pad terret to the fist, sagging this far (metres):
# the coupling rein buckles on there, and from below the pads the two couplings rise across and cross between the backs
FORK, SAG = 0.5, 0.08


def pose_of(strip, k, turn, side):
    """The fist pose `side`'s hand holds in shot `strip`-`k` (turned `turn`, '' none): steering in a turn, the
    stride's beat on the move (a beat a frame, the left a beat behind), else still."""
    if turn:
        return 'steerIn' if turn == side else 'steerOut'
    if strip in GIVE:
        return f'{strip}-{(k + PHASE[side]) % 4}'
    return 'stand-0'


def hold(pose, side):
    """The fist's pose (fpforge's) for fist pose `pose` of `side`'s hand."""
    h = HOLD[side]
    tip, depth, roll = np.array(h['tip']), h['depth'], h['roll']
    if pose.startswith('steer'):
        dx, dy, dd, dr = STEER['in' if pose == 'steerIn' else 'out']
        tip, depth, roll = tip + (dx, dy), depth + dd, roll + dr
    elif pose != 'stand-0':
        gait, beat = pose.split('-')
        dx, dy, dd = GIVE[gait][int(beat)]
        tip, depth = tip + (dx, dy), depth + dd
    return {'base': [float(h['elbow'][0]), float(h['elbow'][1])], 'depth': float(depth), 'tip': tip.round(3).tolist(),
            'roll': float(roll), 'wrist': 0.0, 'tilt': float(h['tilt']), **FIST}


def bit_at(shot, side):
    """The bit's ring `side`'s rein runs to, in the camera's space of `shot` (turned over for the left)."""
    b = horse.bake()
    S = horse.skins(b, horse.worlds(b, shot['gait'], shot['time'], shot['extra'], shot['calm']))
    ring = tack.bits()[0 if side == 'R' else 1]   # the horse's right ring, +X, on the screen's right
    q = S[tack.bone('Head')] @ np.append(ring, 1.0)
    p = (np.array(fpride.view_of(shot['eye'], shot['down'], shot['roll'], shot['yaw'])) @ q)[:3]
    return p * np.array([-1.0, 1.0, 1.0]) if side == 'L' else p


def rein_curve(rough=0.55, spec=0.3):
    """The rein as a round strap: a curve, its points set each frame (`lay_rein`)."""
    c = bpy.data.curves.new('rein', 'CURVE')
    c.dimensions = '3D'
    c.bevel_depth = REIN_R
    c.bevel_resolution = 2
    sp = c.splines.new('POLY')
    sp.points.add(31)
    c.materials.append(materials.plain(f'rein{rough}', REIN, rough=rough, spec=spec))
    ob = bpy.data.objects.new('rein', c)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def lay_rein(ob, grip, bit, via=()):
    """The rein from its slack below the view up into the fist and on to the bit, smooth through them (and through
    the rings `via` between, in order: a driving line's terrets)."""
    pts = ob.data.splines[0].points
    n = len(pts)
    tail = grip + np.array([-0.03, -0.02, -0.35])   # down past the screen's foot, toward the body's middle
    ctrl = [tail, grip, *via, bit]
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


def eye_for(samples):
    """The fists' eye on the ride's screen: 400 texels across, each 0.8 as wide as tall."""
    eye = fpforge.Eye(fpforge.load(SPEC), samples)
    sc = bpy.context.scene
    sc.render.resolution_x = round(fpstage.W / fpride.TEXEL_X)
    sc.render.pixel_aspect_x, sc.render.pixel_aspect_y = fpride.TEXEL_X, 1.0
    return eye


def render_fists(material, samples):
    """Every fist pose of each hand in `material`'s gauntlets (None: the leather glove), graded as the fists are, over
    the whole screen: {f'{pose}_{side}': rgba}."""
    saved = fparmour.wear(material) if material else None
    try:
        eye = eye_for(samples)
        cols = np.minimum((np.arange(bpy.context.scene.render.resolution_x) * fpride.TEXEL_X).astype(int),
                          fpstage.W - 1)
        out = {}
        for side in SIDES:
            for pose in POSES:
                p = hold(pose, side)
                work = eye.screen(p, 'fist', raw=True)
                out[f'{pose}_{side}'] = fpforge.finish(work, eye.id_map(p, 'fist')[:, cols], eye.names, fpforge.GRADE)
        return out
    finally:
        if saved:
            fparmour.unwear(saved)


def render_reins(samples, harness=False):
    """Every shot's rein of each hand, the fist hidden from the eye and the horse held out: {f'{key}_{side}': rgba}."""
    eye = eye_for(samples)
    # the mane the ride draws, so the head and the mane hide the reins as they stand
    courser = horse.Courser(tack_height=riding.HEIGHT, reins=False, harness=harness, groomed=True)
    held = horse._holdout()
    for ob in courser.objects:
        ob.data.materials[0] = held
    rein = rein_curve()
    length = fpmodel.length('fists', fpmodel.SHAPE, 'fist')
    out = {}
    for shot in fpride.shots():
        courser.pose(shot['gait'], shot['time'], 180.0, shot['extra'], shot['calm'])
        view = fpride.view_of(shot['eye'], shot['down'], shot['roll'], shot['yaw'])
        for side in SIDES:
            for ob in courser.objects:
                ob.matrix_world = (MIRROR @ view) if side == 'L' else view
            p = hold(pose_of(shot['strip'], shot['k'], shot['turn'], side), side)
            grip = (eye.matrix(p, 'fist') @ np.array([0.0, 0.0, length - 0.045, 1.0]))[:3]   # behind the knuckles
            lay_rein(rein, grip, bit_at(shot, side))
            out[f'{shot["key"]}_{side}'] = eye.screen(p, 'fist', raw=True, only=())   # the rein, the fist unseen
        print(shot['key'], flush=True)
    return out


def bench_bits(pair, shot, side):
    """The ring on `side` of each horse of the pair, in the camera's space of `shot` (turned over for the left)."""
    b = horse.bake()
    ring = tack.bits()[0 if side == 'R' else 1]
    out = []
    for i, (t, extra) in enumerate(zip(shot['times'], fpbench.pair_extra(shot))):
        S = horse.skins(b, horse.worlds(b, shot['gait'], t, extra, shot['calm']))
        q = S[tack.bone('Head')] @ np.append(ring, 1.0)
        p = (np.array(fpbench.placed(pair.kind, shot, i)) @ q)[:3]
        out.append(p * np.array([-1.0, 1.0, 1.0]) if side == 'L' else p)
    return out


def terrets(h, side):
    """A horse's terrets on `side`, back to front (the pad's, the hame's), in the camera's space as its pieces stand
    (the matrix they were last laid on: turned over for the left)."""
    at = 0 if side == 'R' else 1   # tack.py's pieces: _0 on the horse's right, +X
    out = []
    for name in (f'pad_terret_{at}', f'terret_{at}'):
        ob = next(o for o, pc in h.tack if pc['name'] == name)
        local = np.mean([v.co for v in ob.data.vertices], axis=0)
        out.append(np.array(ob.matrix_world @ Vector(local)))
    return out


def bench_grip(grip):
    """A fist's grip (camera space) where the bench draws it: its screen point moved by `BENCH_HANDS`, at its depth."""
    S = fpmodel.SHAPE
    u, v, y = (a[0] for a in fpstage.project(np.array([grip]), S))
    dx, dy = BENCH_HANDS
    return fpstage.unproject(u + dx * fpride.TEXEL_X, v + dy, y, S)


def render_bench_reins(kind, samples):
    """Every shot of a kind's bench, each hand's line forked to both horses' rings on its side, the fist hidden from
    the eye and the pair held out: {f'{key}_{side}': rgba}."""
    eye = eye_for(samples)
    pair = fpbench.Pair(kind)
    held = horse._holdout()
    for ob in pair.objects:
        ob.data.materials[0] = held
    lines = [rein_curve(**LINE_FINISH), rein_curve(**LINE_FINISH)]
    length = fpmodel.length('fists', fpmodel.SHAPE, 'fist')
    out = {}
    for shot in fpbench.shots(kind):
        pair.pose(shot)
        own = {ob: ob.matrix_world.copy() for ob in pair.objects}
        for side in SIDES:
            for ob in pair.objects:
                ob.matrix_world = (MIRROR @ own[ob]) if side == 'L' else own[ob]
            p = hold(pose_of(shot['strip'], shot['k'], shot['turn'], side), side)
            grip = bench_grip((eye.matrix(p, 'fist') @ np.array([0.0, 0.0, length - 0.045, 1.0]))[:3])
            via = [terrets(h, side) for h in pair.horses]
            pad = via[1 if side == 'R' else 0][0]   # the draught horse's: on the hand's side, on the screen's right
            fork = pad + (grip - pad) * FORK - np.array([0.0, 0.0, SAG])
            for line, v, bit in zip(lines, via, bench_bits(pair, shot, side)):
                lay_rein(line, grip, bit, (fork, *v))   # over the horse's back, through its terrets
            # the lines, the fist unseen and where the ride holds it: the game draws it moved by BENCH_HANDS
            out[f'{shot["key"]}_{side}'] = eye.screen(p, 'fist', raw=True, only=())
        print(kind, shot['key'], flush=True)
    return out


def render_alone(what, samples, work):
    """`what` ('reins', or a set's name, 'none' the glove's fists) rendered in a process of its own, as raw arrays in
    `work`: Blender's state grows with each scene, and a process a set keeps a long run from failing part way."""
    name = os.path.join(work, f'{what}.npz')
    subprocess.run([sys.executable, '-I', os.path.abspath(__file__), '--raw', name, '--samples', str(samples),
                    '--what', what], check=True)
    with np.load(name) as z:
        return {k: z[k] for k in z.files}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out')
    ap.add_argument('--samples', type=int, default=64)
    ap.add_argument('--sets', default='', help='these sets alone (the leather glove is `none`), all by default')
    ap.add_argument('--raw', help='render the one `--what` named and keep its frames as raw arrays here')
    ap.add_argument('--what', default='')
    ap.add_argument('--bench', action='store_true', help="a bench wagon's lines (fpbench.py), each kind's")
    args = ap.parse_args()
    if args.raw:
        if args.what.startswith('bench:'):
            frames = render_bench_reins(args.what.split(':', 1)[1], args.samples)
        else:
            frames = render_reins(args.samples) if args.what == 'reins' else \
                render_fists(None if args.what == 'none' else args.what, args.samples)
        np.savez_compressed(args.raw, **frames)
        return
    if not args.out:
        ap.error('--out is needed')
    if args.bench:
        work = tempfile.mkdtemp(prefix='fpreins-')
        for kind in fpbench.KINDS:
            frames = render_alone(f'bench:{kind}', args.samples, work)
            alpha = np.any([f[..., 3] > 0 for f in frames.values()], axis=0)
            rows, cols = np.nonzero(alpha)
            h, w = alpha.shape
            cw, ch = BENCH_CANVAS
            x0, y0 = w // 2 - cw // 2, h - ch
            if cols.min() < x0 or cols.max() >= x0 + cw or rows.min() < y0:
                raise ValueError(f'the {kind} lines reach past their canvas: columns {cols.min()}..{cols.max()}, '
                                 f'from row {rows.min()}')
            os.makedirs(args.out, exist_ok=True)
            for key, f in frames.items():
                stage.write_png(os.path.join(args.out, f'BENCHREIN_{kind}_{key}.png'), f[y0:y0 + ch, x0:x0 + cw])
            print(f'{kind}: {len(frames)} line frames on {cw} x {ch}, from texel {x0}, {y0} (reaching from row '
                  f'{rows.min()})', flush=True)
        return
    sets = run_sets() if not args.sets else [None if s == 'none' else s for s in args.sets.split(',')]
    work = tempfile.mkdtemp(prefix='fpreins-')
    shots = {'reins': render_alone('reins', args.samples, work)}
    print('reins: rendered', flush=True)
    for material in sets:
        shots[material] = render_alone(material or 'none', args.samples, work)
        print(f'{material or "leather glove"}: rendered', flush=True)
    alpha = np.any([f[..., 3] > 0 for fs in shots.values() for f in fs.values()], axis=0)
    rows, cols = np.nonzero(alpha)
    h, w = alpha.shape
    half = int(max(w / 2 - cols.min(), cols.max() + 1 - w / 2))
    x0, y0, cw, ch = w // 2 - half, int(rows.min()), 2 * half, h - int(rows.min())
    os.makedirs(args.out, exist_ok=True)
    for what, frames in shots.items():
        for key, f in frames.items():
            name = f'REIN_{key}.png' if what == 'reins' else f'FIST_{key}{"_" + what if what else ""}.png'
            stage.write_png(os.path.join(args.out, name), f[y0:y0 + ch, x0:x0 + cw])
    print(f'canvas {cw} x {ch}, from texel {x0}, {y0} of the screen; {len(shots) - 1} sets')


if __name__ == '__main__':
    main()
