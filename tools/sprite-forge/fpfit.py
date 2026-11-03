"""Fit each first-person frame's pose to the classic record it stands in for: where the weapon's root and far end show
on the screen, how deep its root sits and how it is turned about its axis, until the forge's weapon, seen as the eye
sees it, covers the record's outline and its metal best.

    python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json \\
        [--records 0,6] [--iters 300] [--restarts 2]
    python -I tools/sprite-forge/fpfit.py ... --shape    # the weapon's shape and the eye's lens over every frame

The reference (reference.mjs) stays outside the repo; only the poses and the shape are written, beside the spec. A
frame with no pose yet is seeded from its outline: the far end where the outline narrows, the root where it widens, its
width giving the depth. A mirrored record is never fitted: it is its source flipped."""
import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fpforge  # noqa: E402
import fpmodel  # noqa: E402
import fpstage  # noqa: E402

# the outline, the metal, the rest, and the light: how the brightness over the metal both draw ranks against the
# reference's (the grade maps one onto the other, so only its order counts). The light tells a blade's two faces apart,
# and its near end from its far one, where the outline alone reads either way.
WEIGHTS = {'sil': 0.6, 5: 0.3, 1: 0.1, 'light': 0.25}
STEPS = np.array([6.0, 6.0, 0.04, 3.0, 3.0, 15.0])   # base u, v (px), depth (m), far end u, v (px), roll (degrees)
SHORT_PULL = 2.0   # score lost a metre the far end falls short of its screen point
# the hand holding the weapon is never on the screen and never over the eye: its root lies past the screen's left,
# right or foot, below its middle. Score lost a pixel the root stands inside that, and a metre its depth leaves an
# arm's reach
ROOT_PULL, REACH, REACH_PULL = 0.02, (0.12, 0.9), 2.0
EDGE = 3   # texels of outline on a canvas's edge that say Daggerfall's canvas cut the weapon there
# what --shape fits, by weapon: a blade's length is the depths' to set, as an arm's and a leg's are
SHAPE_KEYS = {'longblade': ('focal', 'blade_w', 'blade_t', 'narrow', 'tip', 'tip_k', 'curve'),
              'fists': ('focal', 'arm_r', 'fist', 'boot_r', 'foot', 'ankle')}
SHAPE_STEP = {'focal': 20.0, 'blade_w': 0.004, 'blade_t': 0.04, 'narrow': 0.05, 'tip': 0.04, 'tip_k': 0.2,
              'curve': 0.01, 'arm_r': 0.05, 'fist': 0.05, 'boot_r': 0.05, 'foot': 0.05, 'ankle': 5.0}
BOUNDS = {'focal': (120.0, 900.0), 'blade_w': (0.01, 0.2), 'blade_t': (0.05, 0.8), 'narrow': (0.3, 1.2),
          'tip': (0.05, 0.9), 'tip_k': (0.5, 4.0), 'curve': (-0.15, 0.15), 'arm_r': (0.6, 1.6), 'fist': (0.6, 1.6),
          'boot_r': (0.6, 1.6), 'foot': (0.6, 1.6), 'ankle': (70.0, 150.0)}


def pose_of(x):
    return {'base': [float(x[0]), float(x[1])], 'depth': float(x[2]), 'tip': [float(x[3]), float(x[4])],
            'roll': float(x[5])}


def vector_of(p):
    return np.array([*p['base'], p['depth'], *p['tip'], p.get('roll', 0.0)], dtype=np.float64)


class Frame:
    """One record's frame of the reference, on the whole screen: its classes, its brightness, and which pixels its
    canvas covers."""

    def __init__(self, rec, classes, lum):
        x, y, cw, ch = fpforge.rect(rec)
        self.ref = np.zeros((fpstage.H, fpstage.W), dtype=np.int8)
        self.ref[y:y + ch, x:x + cw] = classes
        self.lum = np.zeros((fpstage.H, fpstage.W))
        self.lum[y:y + ch, x:x + cw] = lum
        self.canvas = np.zeros((fpstage.H, fpstage.W), dtype=bool)
        self.canvas[y:y + ch, x:x + cw] = True
        self.rect = (x, y, cw, ch)
        # past an edge the outline runs into, Daggerfall's canvas cut the weapon off: it may go on there
        self.free = np.zeros_like(self.canvas)
        on = classes > 0
        if on[:, 0].sum() >= EDGE:
            self.free[:, :x] = True
        if on[:, -1].sum() >= EDGE:
            self.free[:, x + cw:] = True
        if on[0].sum() >= EDGE:
            self.free[:y] = True
        if on[-1].sum() >= EDGE:
            self.free[y + ch:] = True


def iou(a, b, outside=0):
    u = (a | b).sum() + outside
    return (a & b).sum() / u if u else None


def ranks(a):
    r = np.empty(len(a))
    r[np.argsort(a, kind='stable')] = np.arange(len(a))
    return r


def light_match(light, fr, inside):
    """How the weapon's light ranks against the reference's where both draw the same class (each class apart, so a
    material's own shade is never read as light), weighed by their texels: 0 opposed, 1 in step."""
    total, n = 0.0, 0
    for cls in (5, 1):
        both = (inside == cls) & (fr.ref == cls)
        if both.sum() < 30:
            continue
        a, b = ranks(light[both]), ranks(fr.lum[both])
        sa, sb = a.std(), b.std()
        if sa < 1e-9 or sb < 1e-9:
            continue
        total += both.sum() * (0.5 + 0.5 * float(((a - a.mean()) * (b - b.mean())).mean() / (sa * sb)))
        n += both.sum()
    return total / n if n else None


def score(img, fr, light=None):
    """How well a screen (`img`, classes; `light`, its brightness) covers a frame: inside the canvas against its
    outline, classes and light. What the weapon draws on the screen past the canvas counts against the outline, as
    Daggerfall's canvas holds all it draws, but past an edge the outline runs into (Frame.free)."""
    inside = img * fr.canvas
    outside = int(((img > 0) & ~fr.canvas & ~fr.free).sum())
    total, wsum = 0.0, 0.0
    for key, w in WEIGHTS.items():
        if key == 'sil':
            v = iou(inside > 0, fr.ref > 0, outside)
        elif key == 'light':
            v = light_match(light, fr, inside) if light is not None else None
        else:
            if (fr.ref == key).sum() < 40 and not (inside == key).any():
                continue
            v = iou(inside == key, fr.ref == key)
        if v is not None:
            total += w * v
            wsum += w
    return total / wsum if wsum else 0.0


class Weapon:
    """The fitter's weapon: each part's triangles in the current shape."""

    def __init__(self, weapon, S=None):
        self.weapon = weapon
        self.set_shape(S or fpmodel.SHAPE)

    def set_shape(self, S):
        self.S = dict(S)
        self.geo = {}
        for part in fpmodel.parts(self.weapon):
            v, t, c = fpmodel.triangles(self.weapon, fpforge.CLASSES, self.S, part)
            self.geo[part] = (v, t, c, fpmodel.length(self.weapon, self.S, part))

    def image(self, pose, part, light=None):
        """The screen with `part` at `pose`: (classes, light, metres the far end falls short)."""
        v, t, c, length = self.geo[part]
        M, short = fpstage.pose_matrix(pose, self.S, length)
        P = v @ M[:3, :3].T + M[:3, 3]
        tri = fpstage.raster(*fpstage.project(P, self.S), t)
        on = tri >= 0
        cls = np.where(on, c[np.maximum(tri, 0)], 0).astype(np.int8)
        lit = np.where(on, fpstage.shade(P, t, light)[np.maximum(tri, 0)], 0.0)
        return cls, lit, short


def off_screen(u, v):
    """Pixels a root at screen point (u, v) stands from the region it may lie in: past the screen's left, right or foot,
    below its middle."""
    return max(0.0, fpstage.CY - v) + max(0.0, min(u, fpstage.W - u, fpstage.H - v))


def evaluate(wpn, fr, x):
    pose = pose_of(x)
    if pose['depth'] <= fpstage.NEAR * 2:
        return -1.0
    img, light, short = wpn.image(pose, fr.part)
    lo, hi = REACH
    reach = max(0.0, lo - pose['depth'], pose['depth'] - hi)
    return (score(img, fr, light) - SHORT_PULL * short - ROOT_PULL * off_screen(*pose['base'])
            - REACH_PULL * reach)


def outline(fr):
    """The outline's texels (columns, rows), its largest connected piece only: a stray texel is no weapon."""
    from scipy import ndimage as ndi
    lab, n = ndi.label(fr.ref > 0, structure=np.ones((3, 3)))
    if n == 0:
        return np.zeros(0, dtype=int), np.zeros(0, dtype=int)
    k = int(np.argmax(ndi.sum(np.ones_like(lab), lab, range(1, n + 1)))) + 1
    ys, xs = np.nonzero(lab == k)
    return xs, ys


def seed(fr, S, weapon):
    """A first pose from the outline alone: its long axis, the narrow end the far end, the wide end the root (carried on
    past the canvas's edge when the outline runs into it), the root's width giving its depth."""
    ys, xs = np.nonzero(fr.ref > 0)
    if len(xs) < 20:   # nothing drawn: the weapon held below the screen
        return {'base': [fpstage.CX + 60, fpstage.H + 80], 'depth': 0.4, 'tip': [fpstage.CX + 50, fpstage.H + 20],
                'roll': 0.0}
    pts = np.stack([xs + 0.5, ys + 0.5], axis=1)
    mean = pts.mean(axis=0)
    _, _, vt = np.linalg.svd(pts - mean, full_matrices=False)
    axis = vt[0]
    t = (pts - mean) @ axis
    n = (pts - mean) @ np.array([-axis[1], axis[0]])
    lo, hi = t.min(), t.max()
    span = max(hi - lo, 1.0)
    near_lo, near_hi = t < lo + 0.12 * span, t > hi - 0.12 * span
    spread = lambda m: np.ptp(n[m]) if m.sum() > 1 else 0.0   # noqa: E731
    if spread(near_lo) < spread(near_hi):
        far, root, sign = lo, hi, 1.0
    else:
        far, root, sign = hi, lo, -1.0
    tip = mean + axis * far
    base = mean + axis * root
    x, y, cw, ch = fr.rect
    width = max(spread(near_hi if sign > 0 else near_lo), 2.0)
    edge = base[0] <= x + 2 or base[0] >= x + cw - 2 or base[1] <= y + 2 or base[1] >= y + ch - 2
    if edge:   # the outline runs on past the canvas: the root lies further along
        base = base + axis * sign * 0.35 * span
    depth = float(np.clip(S['focal'] * fpmodel.girth(weapon, S, fr.part) / width, 0.12, 2.5))
    return {'base': [float(base[0]), float(base[1])], 'depth': depth, 'tip': [float(tip[0]), float(tip[1])], 'roll': 0.0}


def edge_seeds(fr, S, weapon):
    """First poses for an outline that runs off its canvas: the root past each edge it runs into, the far end at the
    outline's texel farthest from that edge."""
    xs, ys = outline(fr)
    if len(xs) < 20:
        return []
    x, y, cw, ch = fr.rect
    on = np.zeros((ch, cw), dtype=bool)
    on[ys - y, xs - x] = True
    out = []
    for touched, dist, root in (
            (on[:, 0].sum() >= EDGE, xs - x, lambda m: (x - 30.0, ys[m].mean() + 30.0)),
            (on[:, -1].sum() >= EDGE, x + cw - 1 - xs, lambda m: (x + cw + 30.0, ys[m].mean() + 30.0)),
            (on[-1].sum() >= EDGE, y + ch - 1 - ys, lambda m: (xs[m].mean(), y + ch + 30.0))):
        if not touched:
            continue
        k = int(np.argmax(dist))
        edge = dist <= 1
        base = root(edge)
        depth = float(np.clip(S['focal'] * fpmodel.girth(weapon, S, fr.part) / max(edge.sum(), 2.0), 0.12, 0.9))
        out.append({'base': [float(base[0]), float(base[1])], 'depth': depth,
                    'tip': [float(xs[k]) + 0.5, float(ys[k]) + 0.5], 'roll': 0.0})
    return out


def fit_frame(wpn, fr, iters, restarts, rng, init=None, seed_pose=None, near=()):
    """CMA-ES in units of each parameter's step, from the frame's last pose, from its neighbours' in the swing (`near`),
    from its seed turned three ways (a blade flat to the eye, or edge on either way), and (with `restarts`) again from
    the best so far; the best is kept."""
    import cma
    starts = [(vector_of(init), 0.5)] if init else []
    starts += [(vector_of(p), 0.8) for p in near]
    starts += [(vector_of(p), 0.8) for p in edge_seeds(fr, wpn.S, wpn.weapon)]
    if seed_pose:
        starts += [(vector_of(dict(seed_pose, roll=a)), 1.0) for a in (0.0, 70.0, -70.0)]
    best_x = starts[0][0]
    best = first = evaluate(wpn, fr, best_x)
    for x0, sigma in starts + [(None, 0.4)] * max(0, restarts - 1):
        x0 = best_x.copy() if x0 is None else x0
        es = cma.CMAEvolutionStrategy(np.zeros(len(STEPS)), sigma, {
            'popsize': 12, 'maxfevals': iters * 12, 'verbose': -9, 'seed': int(rng.integers(1, 2 ** 31)),
            'tolfun': 1e-5})
        while not es.stop():
            zs = es.ask()
            vals = []
            for z in zs:
                x = x0 + np.asarray(z) * STEPS
                v = evaluate(wpn, fr, x)
                vals.append(-v)
                if v > best:
                    best, best_x = v, x
            es.tell(zs, vals)
    return pose_of(best_x), first, best


_JOB = {}


def _fit_one(key):
    r, f = key
    wpn, frames, iters, restarts = _JOB['wpn'], _JOB['frames'], _JOB['iters'], _JOB['restarts']
    fr = frames[(r, f)]
    rng = np.random.default_rng(11 + 7 * r + f)
    init = fpforge.FIT.get(f'{r}:{f}')
    near = [fpforge.FIT[k] for k in (f'{r}:{f - 1}', f'{r}:{f + 1}') if k in fpforge.FIT]
    pose, first, best = fit_frame(wpn, fr, iters, restarts, rng, init, seed(fr, wpn.S, wpn.weapon), near)
    return key, pose, first, best


def _shape_value(x):
    S = dict(_JOB['wpn'].S)
    for k, v in zip(_JOB['keys'], x):
        lo, hi = BOUNDS[k]
        S[k] = float(np.clip(v, lo, hi))
    wpn = Weapon(_JOB['wpn'].weapon, S)
    return float(np.mean([evaluate(wpn, fr, vector_of(fpforge.FIT[f'{r}:{f}'])) for (r, f), fr in _JOB['frames'].items()]))


def fit_shape(wpn, frames, keys, iters, rng):
    import cma
    import multiprocessing
    base = np.array([wpn.S[k] for k in keys], dtype=np.float64)
    steps = np.array([SHAPE_STEP[k] for k in keys])
    _JOB.update(wpn=wpn, frames=frames, keys=keys)
    first = best = _shape_value(base)
    x = base.copy()
    es = cma.CMAEvolutionStrategy(np.zeros(len(base)), 0.6, {'popsize': 16, 'maxiter': iters, 'verbose': -9,
                                                              'seed': int(rng.integers(1, 2 ** 31))})
    with multiprocessing.get_context('fork').Pool(4) as pool:
        i = 0
        while not es.stop():
            zs = es.ask()
            cands = [base + np.asarray(z) * steps for z in zs]
            vals = pool.map(_shape_value, cands)
            es.tell(zs, [-v for v in vals])
            k = int(np.argmax(vals))
            if vals[k] > best:
                x, best = cands[k], vals[k]
            print(f'shape {i}: {best:.4f}', flush=True)
            i += 1
    print(f'shape: {first:.4f} -> {best:.4f}', flush=True)
    out = dict(wpn.S)
    for k, v in zip(keys, x):
        out[k] = float(np.clip(v, *BOUNDS[k]))
    return out


def _light_value(x):
    lamp = [float(x[0]), float(x[1]), float(x[2]), fpstage.LIGHT['lamp'][3]]
    light = dict(fpstage.LIGHT, lamp=lamp)
    wpn, vals = _JOB['wpn'], []
    for (r, f), fr in _JOB['frames'].items():
        cls, lit, _ = wpn.image(fpforge.FIT[f'{r}:{f}'], fr.part, light)
        v = light_match(lit, fr, cls * fr.canvas)
        if v is not None:
            vals.append(v)
    return float(np.mean(vals))


def fit_light(wpn, frames, iters, rng):
    """The lamp's place (camera space) that ranks the weapon's light most as the reference's, over every frame."""
    import cma
    import multiprocessing
    base = np.array(fpstage.LIGHT['lamp'][:3], dtype=np.float64)
    steps = np.array([0.08, 0.08, 0.08])
    _JOB.update(wpn=wpn, frames=frames)
    first = best = _light_value(base)
    x = base.copy()
    es = cma.CMAEvolutionStrategy(np.zeros(3), 0.8, {'popsize': 12, 'maxiter': iters, 'verbose': -9,
                                                     'seed': int(rng.integers(1, 2 ** 31))})
    with multiprocessing.get_context('fork').Pool(4) as pool:
        while not es.stop():
            zs = es.ask()
            cands = [base + np.asarray(z) * steps for z in zs]
            vals = pool.map(_light_value, cands)
            es.tell(zs, [-v for v in vals])
            k = int(np.argmax(vals))
            if vals[k] > best:
                x, best = cands[k], vals[k]
    print(f'light: {first:.4f} -> {best:.4f} at {x.round(3).tolist()}', flush=True)
    return dict(fpstage.LIGHT, lamp=[*[round(float(a), 3) for a in x], fpstage.LIGHT['lamp'][3]])


def reference_frames(spec, ref):
    """Every fitted record's frames, from the reference: {(record, frame): Frame}."""
    out = {}
    for r, rec in enumerate(spec['records']):
        if 'mirror' in rec:
            continue
        cw, ch = rec['canvas']
        assert ref['records'][r]['canvas'] == [cw, ch], f'record {r}: the spec\'s canvas is not the reference\'s'
        for f in range(rec['frames']):
            cls = np.array([int(c) for c in ref['records'][r]['frames'][f]], dtype=np.int8).reshape(ch, cw)
            rgb = np.frombuffer(bytes.fromhex(ref['records'][r]['rgb'][f]), dtype=np.uint8).reshape(ch, cw, 3)
            out[(r, f)] = Frame(rec, cls, rgb.astype(np.float64).mean(axis=2))
            out[(r, f)].part = fpforge.part_of(spec, rec)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--spec', required=True)
    ap.add_argument('--ref', required=True)
    ap.add_argument('--records', default='')
    ap.add_argument('--iters', type=int, default=300)
    ap.add_argument('--restarts', type=int, default=1)
    ap.add_argument('--jobs', type=int, default=4)
    ap.add_argument('--shape', action='store_true', help='fit the shape and the lens instead of the poses')
    ap.add_argument('--keys', default='', help='with --shape, only these (comma-separated)')
    ap.add_argument('--report', action='store_true', help='print each frame\'s score and stop')
    ap.add_argument('--light', action='store_true', help='fit the lamp\'s place instead of the poses')
    args = ap.parse_args(sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:])
    spec = fpforge.load(args.spec)
    ref = json.load(open(args.ref))
    base = args.spec[:-len('.json')]
    frames = reference_frames(spec, ref)
    only = {int(r) for r in args.records.split(',') if r != ''}
    if only:
        frames = {k: v for k, v in frames.items() if k[0] in only}
    wpn = Weapon(spec['weapon'])
    if args.report:
        vals = []
        for (r, f), fr in sorted(frames.items()):
            p = fpforge.FIT.get(f'{r}:{f}') or seed(fr, wpn.S, wpn.weapon)
            v = evaluate(wpn, fr, vector_of(p))
            vals.append(v)
            print(f'record {r} frame {f}: {v:.3f}')
        print(f'mean {np.mean(vals):.3f}')
        return
    if args.light:
        with open(base + '-light.json', 'w') as fh:
            fh.write(json.dumps(fit_light(wpn, frames, args.iters, np.random.default_rng(5)), indent=1) + '\n')
        return
    if args.shape:
        keys = [k for k in args.keys.split(',') if k] or list(SHAPE_KEYS[spec['weapon']])
        fpmodel.write_shape(base + '-shape.json', fit_shape(wpn, frames, keys, args.iters, np.random.default_rng(3)))
        return
    _JOB.update(wpn=wpn, frames=frames, iters=args.iters, restarts=args.restarts)
    fitted = dict(fpforge.FIT)
    import multiprocessing
    with multiprocessing.get_context('fork').Pool(args.jobs) as pool:
        for (r, f), pose, first, best in pool.imap_unordered(_fit_one, sorted(frames)):
            fitted[f'{r}:{f}'] = pose
            print(f'record {r} frame {f}: {first:.3f} -> {best:.3f}', flush=True)
            fpforge.write_table(base + '-fit.json', fitted)


if __name__ == '__main__':
    main()
