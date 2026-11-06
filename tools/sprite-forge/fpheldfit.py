"""Fit what the left hand holds (the torch, fpheld.py; the shields, fpshield.py) to the picture the game drew there
before: the mod's own sprite, read from the repo (vendor/), so the forge's frame stands where the mod's stood and the
mod's placement draws it unchanged. Only the outline is fitted, and the glove and the sleeve inside it: the flame (above
a record's `flame_cut`) is drawn from numbers, never fitted.

    python -I tools/sprite-forge/fpheldfit.py --spec tools/sprite-forge/specs/TORCH.json [--records 0] [--frames 0]
        [--iters 300] [--restarts 2] [--shape] [--report]

A record's frames are fitted to its `pictures` (one a frame) or its one `picture`. Writes the poses beside the spec
(`<spec>-fit.json`); `--shape` fits the arm's and the held thing's sizes over every frame in its pose."""
import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fpforge  # noqa: E402
import fpmodel  # noqa: E402
import fpstage  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
STEPS = np.array([6.0, 6.0, 0.05, 6.0, 6.0, 12.0])   # base u, v (px), depth (m), far end u, v (px), roll (degrees)
WEIGHTS = {'sil': 0.6, 6: 0.25, 5: 0.15, 7: 0.25}   # the outline, the glove (leather), the sleeve (grey), the held metal
OUTSIDE = 1.0   # what a texel drawn past the canvas costs, against one missed inside it
# a material's class as the picture reads its colours: the glove's leather 6, the sleeve's grey cloth 5, the held
# thing's metal 7 (a record's grey above its `held_above` row: the torch's cage over the fist), the rest 1
CLASS = {'gauntlet': 6, 'linen': 5, 'cage': 7, 'rim': 7, 'boss': 7, 'rivet': 7}


def picture_classes(path):
    """A sprite's texels as classes: 0 clear, 6 leather (warmer than grey by a fifth of its red), else 5; as
    reference.mjs reads a painting. Gives (classes, rgba)."""
    from PIL import Image
    a = np.asarray(Image.open(os.path.join(ROOT, path)).convert('RGBA')).astype(np.int64)
    r, b, al = a[..., 0], a[..., 2], a[..., 3]
    cls = np.where(al < 128, 0, np.where(r - b > np.maximum(0.2 * r, 8), 6, 5)).astype(np.int8)
    return cls, a


class Target:
    """One frame's picture on the whole screen: its classes, and which texels its canvas covers."""

    def __init__(self, rec, path):
        x, y, cw, ch = fpforge.rect(rec)
        cls, _ = picture_classes(path)
        cut = rec.get('flame_cut')
        if cut is not None:   # the flame is drawn, not fitted: the canvas starts below it
            cls[:cut] = 0
        above = rec.get('held_above')
        if above is not None:   # grey over the hand is the held thing's metal, not the sleeve
            top = cls[:above]
            top[top == 5] = 7
        self.keys = rec.get('keys')
        self.ref = np.zeros((fpstage.H, fpstage.W), np.int8)
        self.canvas = np.zeros((fpstage.H, fpstage.W), bool)
        top = y + (cut or 0)
        self.ref[y:y + ch, x:x + cw] = cls
        self.canvas[top:y + ch, x:x + cw] = True


class Raster:
    """The part's triangles, classed, posed and laid on the screen as Cycles samples it (fpstage.raster)."""

    def __init__(self, weapon, part, held, foot):
        self.weapon, self.part, self.held = weapon, part, held
        self.foot = foot   # the canvas's foot on the screen: the elbow comes from below it
        self.reshape()

    def reshape(self):
        names = fpmodel.WEAPONS[self.weapon]['mats']
        ids = {n: k + 1 for k, n in enumerate(names)}
        v, t, c = fpmodel.triangles(self.weapon, ids, None, self.part)
        self.v, self.t = v, t
        self.cls = np.array([0] + [CLASS.get(n, 1) for n in names], np.int8)[c]

    def classes(self, pose):
        S = fpmodel.SHAPE
        v = fpmodel.posed(self.weapon, self.part, self.v, pose, S)
        M, short = fpstage.pose_matrix(pose, S, fpmodel.length(self.weapon, S, self.part))
        M = np.diag([1.0, 1.0, S['aspect'], 1.0]) @ M
        P = v @ M[:3, :3].T + M[:3, 3]
        tri = fpstage.raster(*fpstage.project(P, S), self.t)
        return np.where(tri >= 0, self.cls[np.maximum(tri, 0)], 0), short


def iou(a, b, outside=0):
    u = (a | b).sum() + outside
    return (a & b).sum() / u if u else None


def score(img, tg):
    inside = img * tg.canvas
    outside = int(((img > 0) & ~tg.canvas).sum() * OUTSIDE)
    total, wsum = 0.0, 0.0
    for key, w in WEIGHTS.items():
        if key == 'sil':
            v = iou(inside > 0, tg.ref * tg.canvas > 0, outside)
        else:
            v = iou(inside == key, (tg.ref == key) & tg.canvas)
        if v is not None:
            total, wsum = total + w * v, wsum + w
    return total / wsum if wsum else 0.0


def pose_of(x, joints):
    p = {'base': [float(x[0]), float(x[1])], 'depth': float(x[2]), 'tip': [float(x[3]), float(x[4])],
         'roll': float((x[5] + 180.0) % 360.0 - 180.0)}
    for j, v in zip(joints, x[6:]):
        p[j[0]] = float(np.clip(v, *j[2]))
    return p


def vector_of(p, joints):
    return np.array([*p['base'], p['depth'], *p['tip'], p.get('roll', 0.0), *(p.get(j[0], j[4]) for j in joints)])


REACH_OUT = 0.12   # metres the wrist must lie deeper than the elbow: the arm reaches out from the eye
ELBOW_LOW = 0.0    # and the elbow comes up from below the canvas's foot, as an arm held out before the eye does
ARM_PULL = 4.0     # score lost a metre (and a hundred pixels) past either


def arm_cost(ras, pose):
    """What the arm's place costs: its elbow deeper than its wrist less REACH_OUT, or above the canvas's foot."""
    marks = getattr(ras.held, 'arm_marks', None)
    if not marks:
        return 0.0
    S = fpmodel.SHAPE
    elbow, wrist = marks(S, pose, ras.held.held_radius(S), ras.held.OWN)
    M, _ = fpstage.pose_matrix(pose, S, fpmodel.length(ras.weapon, S, ras.part))
    e, w = M[:3, :3] @ elbow + M[:3, 3], M[:3, :3] @ wrist + M[:3, 3]
    _, ev, _ = fpstage.project(e[None], S)
    cost = max(0.0, REACH_OUT - (w[1] - e[1]))
    cost += max(0.0, ras.foot - float(ev[0])) / 100.0
    return ARM_PULL * cost


KEY_PULL = 0.004   # score lost a pixel a key's screen point is off
BACK_PULL = 0.3    # and for the back of the hand turned from the key's way (1 - the cosine)
AXIS_PULL = 1.5    # and for the held thing's axis and the forearm turned from theirs


def key_cost(ras, pose, keys):
    """What a record's keys cost (`keys`): its root's and far end's screen points, its elbow's (off the canvas, as the
    arm's is), and the way the back of the hand faces in camera space."""
    if not keys:
        return 0.0
    cost = 0.0
    for name in ('base', 'tip'):
        if name in keys:
            cost += KEY_PULL * float(np.hypot(*(np.asarray(pose[name]) - keys[name])))
    S = fpmodel.SHAPE
    M, _ = fpstage.pose_matrix(pose, S, fpmodel.length(ras.weapon, S, ras.part))
    if 'elbow' in keys:
        elbow, _ = ras.held.arm_marks(S, pose, ras.held.held_radius(S), ras.held.OWN)
        u, v, _ = fpstage.project((M[:3, :3] @ elbow + M[:3, 3])[None], S)
        cost += KEY_PULL * float(np.hypot(u[0] - keys['elbow'][0], v[0] - keys['elbow'][1]))
    if 'axis' in keys:   # the held thing's axis in camera space: a torch stands near upright
        axis = M[:3, :3] @ np.array([0.0, 0.0, 1.0])
        want = np.asarray(keys['axis'], float)
        cost += AXIS_PULL * (1.0 - float(axis @ want / np.linalg.norm(want)))
    if 'forearm' in keys:   # the forearm's way from the elbow to the wrist: rising toward the hand
        elbow, wrist = ras.held.arm_marks(S, pose, ras.held.held_radius(S), ras.held.OWN)
        f = M[:3, :3] @ (wrist - elbow)
        want = np.asarray(keys['forearm'], float)
        cost += AXIS_PULL * (1.0 - float(f @ want / (np.linalg.norm(f) * np.linalg.norm(want))))
    if 'back' in keys:
        back = M[:3, :3] @ ras.held.back_of_hand(S, pose, ras.held.held_radius(S))
        want = np.asarray(keys['back'], float)
        cost += BACK_PULL * (1.0 - float(back @ want / (np.linalg.norm(back) * np.linalg.norm(want))))
    return cost


def objective(ras, tg, joints, x):
    p = pose_of(x, joints)
    if not 0.05 < p['depth'] < 3.0:
        return 1.0
    img, short = ras.classes(p)
    return -(score(img, tg) - 2.0 * short - arm_cost(ras, p) - key_cost(ras, p, tg.keys))


def fit_frame(ras, tg, seed, joints, iters, restarts, turns=(0.0,)):
    """A frame's pose: settled from its seed turned each of `turns` about the held thing's axis (a round handle reads
    the same at any turn; only the arm tells them apart), then refined from the best `restarts` times."""
    import cma
    steps = np.append(STEPS, [j[1] for j in joints])
    best = None
    for k, turn in enumerate(turns):
        x0 = vector_of({**seed, 'roll': seed.get('roll', 0.0) + turn}, joints)
        es = cma.CMAEvolutionStrategy(x0 / steps, 1.0, {'maxiter': iters, 'verbose': -9, 'seed': 7 + k, 'popsize': 14})
        es.optimize(lambda z: objective(ras, tg, joints, np.asarray(z) * steps))
        x = np.asarray(es.result.xbest) * steps
        f = objective(ras, tg, joints, x)
        if best is None or f < best[0]:
            best = (f, x)
    for k in range(restarts):
        es = cma.CMAEvolutionStrategy(best[1] / steps, 0.5, {'maxiter': iters, 'verbose': -9, 'seed': 31 + k,
                                                             'popsize': 14})
        es.optimize(lambda z: objective(ras, tg, joints, np.asarray(z) * steps))
        x = np.asarray(es.result.xbest) * steps
        f = objective(ras, tg, joints, x)
        if f < best[0]:
            best = (f, x)
    return pose_of(best[1], joints), -best[0]


def frames_of(rec):
    """A record's frames to fit, each with its picture: one, if the record holds still (only what it holds moves)."""
    pics = rec.get('pictures') or [rec['picture']] * rec['frames']
    return list(enumerate(pics[:1] if rec.get('still') else pics))


def fit_shape(spec, keys, steps, bounds, iters, ras_for, targets):
    """The sizes in `keys` over every fitted frame in its pose."""
    import cma
    S0 = dict(fpmodel.SHAPE)
    x0 = np.array([S0[k] for k in keys])
    st = np.array([steps[k] for k in keys])

    def f(z):
        x = np.asarray(z) * st
        for k, v in zip(keys, x):
            fpmodel.SHAPE[k] = float(np.clip(v, *bounds[k]))
        total = 0.0
        for (r, part), tgs in targets.items():
            ras = ras_for(part)
            for fr, tg in tgs:
                pose = fpforge.FIT[f'{r}:{fr}']
                img, short = ras.classes(pose)
                total += score(img, tg) - 2.0 * short - arm_cost(ras, pose) - key_cost(ras, pose, tg.keys)
        return -total / sum(len(t) for t in targets.values())
    es = cma.CMAEvolutionStrategy(x0 / st, 0.5, {'maxiter': iters, 'verbose': -9, 'seed': 3, 'popsize': 12})
    es.optimize(f)
    best = np.asarray(es.result.xbest) * st
    for k, v in zip(keys, best):
        fpmodel.SHAPE[k] = float(np.clip(v, *bounds[k]))
    return -f(best / st)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--spec', required=True)
    ap.add_argument('--records', default='')
    ap.add_argument('--frames', default='')
    ap.add_argument('--iters', type=int, default=200)
    ap.add_argument('--restarts', type=int, default=2)
    ap.add_argument('--shape', default='', help='comma-separated shape keys to fit over every frame')
    ap.add_argument('--report', action='store_true')
    ap.add_argument('--turns', type=float, nargs='*', help='seed turns about the held thing\'s axis (degrees)')
    args = ap.parse_args()
    spec = fpforge.load(args.spec)
    held = __import__(spec.get('module', 'fpheld'))
    fpforge.CLASSES.update(held.CLASSES)
    base = args.spec[:-len('.json')]
    only = {int(r) for r in args.records.split(',') if r}
    frames = {int(f) for f in args.frames.split(',') if f}
    rasters = {}

    def ras_for(part, rec=spec['records'][0]):
        if part not in rasters:
            x, y, cw, ch = fpforge.rect(rec)
            rasters[part] = Raster(spec['weapon'], part, held, y + ch)
        return rasters[part]
    targets = {}
    for r, rec in enumerate(spec['records']):
        if 'mirror' in rec or (only and r not in only):
            continue
        part = fpforge.part_of(spec, rec)
        targets[(r, part)] = [(f, Target(rec, path)) for f, path in frames_of(rec) if not frames or f in frames]
    if args.report:
        for (r, part), tgs in targets.items():
            for f, tg in tgs:
                pose = fpforge.FIT[f'{r}:{f}']
                img, short = ras_for(part).classes(pose)
                print(f'{r}:{f} {score(img, tg):.3f} short {short:.3f} arm {arm_cost(ras_for(part), pose):.3f} '
                      f'keys {key_cost(ras_for(part), pose, tg.keys):.3f}')
        return
    if args.shape:
        keys = [k for k in args.shape.split(',') if k]
        got = fit_shape(spec, keys, held.SHAPE_STEP, held.BOUNDS, args.iters, lambda p: (ras_for(p).reshape(), ras_for(p))[1],
                        targets)
        fpmodel.write_shape(base + '-shape.json', fpmodel.SHAPE)
        print(f'shape {got:.3f}', {k: round(fpmodel.SHAPE[k], 4) for k in keys})
        return
    for (r, part), tgs in targets.items():
        joints = fpmodel.joints(spec['weapon'], part)
        ras = ras_for(part)
        for f, tg in tgs:
            key = f'{r}:{f}'
            seed = fpforge.FIT.get(key) or fpforge.FIT.get(f'{r}:{f - 1}') or spec['records'][r]['seed']
            turns = tuple(args.turns) if args.turns else (0.0,)
            pose, s = fit_frame(ras, tg, seed, joints, args.iters, args.restarts, turns)
            fpforge.FIT[key] = pose
            fpforge.write_table(base + '-fit.json', fpforge.FIT)
            print(f'{key} {s:.3f}', flush=True)


if __name__ == '__main__':
    main()
