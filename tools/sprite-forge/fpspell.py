"""The casting hands' light: each element's, drawn round the forged hand a record at a time, as Daggerfall's gathers -
strands reaching in from the edges of the sight, running down onto the hand, netting round it, drawn into a ball before
the fingers, and flung away. The light is the forge's own drawing, made from numbers here, never traced: only its
colours are Daggerfall's, each element's ramp read from its own casting archive's light (`<spec>-elements.json`), so
the brightest strand is that element's brightest.

Each strand lies in front of the hand or behind it; the hand (its fitted pose, as the fitter rasters it) cuts what lies
behind, so the layer drawn over the hand's layers shows the light wrapping round the fingers.

    python -I tools/sprite-forge/fpspell.py --spec tools/sprite-forge/specs/CAST.json --ref /tmp/ref-CAST.json --grade
    python -I tools/sprite-forge/fpspell.py --spec tools/sprite-forge/specs/CAST.json --out public/art/cast

The first reads the ramps from the reference (outside the repo); the second draws every element's frames from them."""
import argparse
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fparm  # noqa: E402
import fpforge  # noqa: E402
import fphand  # noqa: E402
import fpmodel  # noqa: E402
import fpstage  # noqa: E402

AT = (0.5, 2, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 95, 98, 99.5)   # the shares a ramp maps, as fpcolour's grade
BINS = 12   # a ramp's colours: the reference's light in this many steps of brightness
SUPER = 3   # each texel drawn from this many samples a side, so a strand's edge falls between texels as a painter's does

# Each element's drawing: `kind` web (strands with a bright core and a dark rim) or flame (broad tongues licking
# upward); `core` and `rim` the strand's half-width and its rim's, texels; `jag` how far a strand wanders; `net` the
# cells round the hand, texels across; `stars` sparkles a frame; `burst` the shape it leaves the hand in.
STYLE = {
    'fire': {'kind': 'flame', 'core': 4.5, 'rim': 2.5, 'jag': 0.12, 'net': 30.0, 'stars': 0, 'burst': 'ball'},
    'frost': {'kind': 'web', 'core': 1.5, 'rim': 1.2, 'jag': 0.15, 'net': 18.0, 'stars': 14, 'burst': 'shard'},
    'poison': {'kind': 'web', 'core': 2.3, 'rim': 1.4, 'jag': 0.12, 'net': 15.0, 'stars': 0, 'burst': 'blob'},
    'shock': {'kind': 'web', 'core': 1.2, 'rim': 1.0, 'jag': 0.19, 'net': 19.0, 'stars': 0, 'burst': 'flash'},
    'magic': {'kind': 'web', 'core': 1.4, 'rim': 1.1, 'jag': 0.16, 'net': 18.0, 'stars': 26, 'burst': 'flare'},
}
ELEMENTS = tuple(STYLE)   # the game's order (src/combat/fpsSpellCasting.js ELEMENT_TYPES)
MIDDLE = 150.0   # the casting screen's middle (300 wide): where the right hand's mirrored light meets the left's

# Each record's light, as Daggerfall's cast runs: (how far along its strands the light has come, from where to where -
# a share of each strand's run; the net round the hand, its reach as a share of the hand's height, or 0; the ball before
# the fingers, its reach, or 0; the burst flung off, or not)
STAGES = (
    {'strands': None, 'net': 0.0, 'ball': 0.0, 'burst': False},
    {'strands': (0.0, 0.32), 'net': 0.0, 'ball': 0.0, 'burst': False},
    {'strands': (0.0, 1.0), 'net': 0.0, 'ball': 0.0, 'burst': False},
    {'strands': (0.45, 1.0), 'net': 0.6, 'ball': 0.0, 'burst': False},
    {'strands': (0.8, 1.0), 'net': 0.0, 'ball': 0.5, 'burst': False},
    {'strands': None, 'net': 0.0, 'ball': 0.22, 'burst': True},
)


# ---- the hand: where it is and what it covers ------------------------------------------------------------------------

def hand_of(r, S=None):
    """A record's hand as the fitter rasters it: (its cover on the screen, its depth there, the palm's middle, the
    fingertips', the hand's height on the screen in texels)."""
    S = S or fpmodel.shape_for(r)
    pose = {k: v for k, v in fpforge.FIT[f'{r}:0'].items() if k != 'hold'}
    v, t, _ = fpmodel.arrays('castarm', S, 'arm')[:3]
    k, c = S['hand'], S.get('cuff') or S['hand']
    rig = fparm._RIGS[(k, c, len(v))]
    vv = fpmodel.posed('castarm', 'arm', v, pose, S)
    M, _ = fpstage.pose_matrix(pose, S, fpmodel.length('castarm', S, 'arm'))
    P = vv @ M[:3, :3].T + M[:3, 3]
    u, w, d = fpstage.project(P, S)
    tri = fpstage.raster(u, w, d, t)
    cover = tri >= 0
    depth = np.where(cover, d[t[np.maximum(tri, 0)]].mean(axis=-1), np.inf)
    uv = np.stack([u, w], axis=1)
    palm = uv[rig['piece'] == fphand.PIECES.index('palm')].mean(axis=0)
    tips = []
    for i in range(4):
        on = rig[f'f{i}']['on']
        along = (v[on] - rig[f'f{i}']['mcp']) @ rig[f'f{i}']['way']
        tips.append(uv[on][int(np.argmax(along))])
    ys = np.nonzero(cover.any(axis=1))[0]
    return cover, depth, palm, np.array(tips), float(fpstage.H - ys.min()) if len(ys) else 80.0


# ---- the strands -----------------------------------------------------------------------------------------------------

def bolt(rng, a, b, jag, levels=6):
    """A wandering path from `a` to `b`: each run split at its middle, the middle pushed aside by `jag` of its length."""
    pts = [np.asarray(a, float), np.asarray(b, float)]
    for lv in range(levels):
        out = [pts[0]]
        for p, q in zip(pts[:-1], pts[1:]):
            d = q - p
            n = np.array([-d[1], d[0]]) / (np.linalg.norm(d) + 1e-9)
            out += [(p + q) / 2 + n * rng.normal(0.0, jag) * np.linalg.norm(d), q]
        pts = out
    return np.array(pts)


def part(path, lo, hi):
    """The share `lo` to `hi` of a path's run."""
    seg = np.linalg.norm(np.diff(path, axis=0), axis=1)
    s = np.concatenate([[0.0], np.cumsum(seg)]) / max(seg.sum(), 1e-9)
    keep = (s >= lo) & (s <= hi)
    a, b = np.interp(lo, s, path[:, 0]), np.interp(lo, s, path[:, 1])
    c, d = np.interp(hi, s, path[:, 0]), np.interp(hi, s, path[:, 1])
    return np.vstack([[a, b], path[keep], [c, d]])


def branches(rng, path, jag, n):
    """Shorter strands forking off a path at random places, turned off its way."""
    out = []
    for _ in range(n):
        i = int(rng.integers(2, max(len(path) - 2, 3)))
        way = path[min(i + 1, len(path) - 1)] - path[i - 1]
        ang = math.atan2(way[1], way[0]) + rng.choice([-1, 1]) * rng.uniform(0.4, 1.1)
        length = rng.uniform(0.12, 0.3) * np.linalg.norm(path[-1] - path[0])
        end = path[i] + length * np.array([math.cos(ang), math.sin(ang)])
        out.append(bolt(rng, path[i], end, jag, levels=4))
    return out


def net(rng, centre, reach, cell, jag):
    """A net of cells round `centre` out to `reach` texels, each cell about `cell` across: the edges of the cells of
    points scattered there, each edge wandering a little."""
    from scipy.spatial import Voronoi
    n = max(int((reach / cell) ** 2 * 3.2), 6)
    ang, rad = rng.uniform(0, 2 * math.pi, n), reach * np.sqrt(rng.uniform(0, 1, n)) * 1.25
    pts = centre + np.stack([np.cos(ang) * rad, np.sin(ang) * rad], axis=1)
    vor = Voronoi(pts)
    out = []
    for a, b in vor.ridge_vertices:
        if a < 0 or b < 0:
            continue
        p, q = vor.vertices[a], vor.vertices[b]
        if max(np.linalg.norm(p - centre), np.linalg.norm(q - centre)) > reach:
            continue
        out.append(bolt(rng, p, q, jag * 0.5, levels=2))
    return out


# ---- drawing ---------------------------------------------------------------------------------------------------------

def _distance(h, w, path, pad):
    """Each sample's distance from a path, texels, within `pad` of it (inf further)."""
    dist = np.full((h, w), np.inf)
    for p, q in zip(path[:-1], path[1:]):
        x0, x1 = int(max(min(p[0], q[0]) - pad, 0)), int(min(max(p[0], q[0]) + pad + 1, w))
        y0, y1 = int(max(min(p[1], q[1]) - pad, 0)), int(min(max(p[1], q[1]) + pad + 1, h))
        if x0 >= x1 or y0 >= y1:
            continue
        ys, xs = np.mgrid[y0:y1, x0:x1] + 0.5
        d = q - p
        t = np.clip(((xs - p[0]) * d[0] + (ys - p[1]) * d[1]) / max(d @ d, 1e-9), 0.0, 1.0)
        dd = np.hypot(xs - (p[0] + t * d[0]), ys - (p[1] + t * d[1]))
        dist[y0:y1, x0:x1] = np.minimum(dist[y0:y1, x0:x1], dd)
    return dist


def _noise(h, w, scale, seed, octaves=3, tall=1.0):
    """Smooth noise, -1 to 1, its features about `scale` samples across and `tall` times that high."""
    rng = np.random.default_rng(seed)
    out = np.zeros((h, w))
    amp, total = 1.0, 0.0
    for o in range(octaves):
        s = scale / 2 ** o
        gh, gw = int(h / (s * tall)) + 3, int(w / s) + 3
        g = rng.uniform(-1, 1, (gh, gw))
        ys, xs = np.mgrid[0:h, 0:w] / s
        ys = ys / tall
        y0, x0 = ys.astype(int), xs.astype(int)
        fy, fx = ys - y0, xs - x0
        fy, fx = fy * fy * (3 - 2 * fy), fx * fx * (3 - 2 * fx)
        top = g[y0, x0] * (1 - fx) + g[y0, x0 + 1] * fx
        bot = g[y0 + 1, x0] * (1 - fx) + g[y0 + 1, x0 + 1] * fx
        out += amp * (top * (1 - fy) + bot * fy)
        total += amp
        amp *= 0.5
    return out / total


def strand_light(dist, style):
    """A web strand's light by its distance: brightest on its line, dimming to its edge, then a dark rim."""
    core, rim = style['core'], style['rim']
    lit = np.where(dist <= core, 1.0 - 0.55 * (dist / core) ** 1.5, 0.0)
    return np.where((dist > core) & (dist <= core + rim), 0.32 - 0.14 * (dist - core) / rim, lit)


def flame_light(dist, style, h, w, seed):
    """A flame's light along a path: a broad, ragged sheet, white-hot along its line, its tongues licking upward
    from it - tall, narrow and each its own height."""
    half = (style['core'] + style['rim']) * SUPER
    near = np.minimum(dist, 1e4)
    ragged = _noise(h, w, 6.0 * SUPER, seed)
    tongues = np.clip(_noise(h, w, 3.0 * SUPER, seed + 1, tall=3.5), 0.0, 1.0)
    above = np.clip(-np.gradient(near, axis=0), 0.0, 1.0)   # 1 where the line lies below, so a tongue rises from it
    f = 1.0 - near / half + 0.55 * ragged + 2.2 * above * tongues * np.clip(1.0 - near / (3.5 * half), 0.0, 1.0)
    return np.where(f > 0, 0.15 + 0.85 * np.clip(f, 0.0, 1.0) ** 0.8, 0.0)


def star(h, w, at, size):
    """A sparkle: a bright point with four short rays."""
    out = np.zeros((h, w))
    x, y = int(at[0]), int(at[1])
    for k in range(-size, size + 1):
        for dx, dy in ((k, 0), (0, k)):
            if 0 <= x + dx < w and 0 <= y + dy < h:
                out[y + dy, x + dx] = max(out[y + dy, x + dx], 1.0 - 0.45 * abs(k) / max(size, 1))
    return out


def burst_light(h, w, at, radius, shape, seed):
    """What leaves the hand: a ball of the element's light `radius` texels across at `at`, in its element's shape."""
    ys, xs = np.mgrid[0:h, 0:w] + 0.5
    dx, dy = xs - at[0], ys - at[1]
    r = np.hypot(dx, dy)
    ang = np.arctan2(dy, dx)
    n = _noise(h, w, radius * 0.6, seed)
    if shape == 'shard':   # an ice crystal: a star of long facets
        edge = radius * (0.45 + 0.55 * np.abs(np.cos(ang * 3.0 + 0.4)) ** 3)
        facet = 0.55 + 0.45 * np.cos(ang * 6.0 + 0.4)
        return np.where(r < edge, 0.35 + 0.6 * facet * (1.0 - r / np.maximum(edge, 1e-6)), 0.0)
    if shape == 'flare':   # a star of light: a hot core and long thin rays
        rays = np.abs(np.cos(ang * 4.0)) ** 24 + 0.6 * np.abs(np.cos(ang * 4.0 + math.pi / 4)) ** 24
        edge = radius * (0.4 + 1.1 * rays)
        return np.where(r < edge, np.clip(1.0 - r / np.maximum(edge, 1e-6), 0.0, 1.0) ** 0.7, 0.0)
    if shape == 'flash':   # a lightning ball: a white core, its rim crackling
        edge = radius * (0.8 + 0.35 * n)
        return np.where(r < edge, np.clip(1.15 - r / np.maximum(edge, 1e-6), 0.0, 1.0) ** 0.6, 0.0)
    if shape == 'blob':   # a bubbling blob: cells of light
        edge = radius * (0.85 + 0.3 * n)
        cells = 0.5 + 0.5 * np.cos(dx * 0.9 / SUPER + n * 3) * np.cos(dy * 0.9 / SUPER - n * 3)
        return np.where(r < edge, 0.3 + 0.7 * cells * np.clip(1.1 - r / np.maximum(edge, 1e-6), 0.0, 1.0), 0.0)
    edge = radius * (0.9 + 0.35 * n)   # a ball of fire
    return np.where(r < edge, 0.25 + 0.75 * np.clip(1.0 - r / np.maximum(edge, 1e-6), 0.0, 1.0) ** 0.6, 0.0)


def frame_light(r, element, seed=7):
    """A record's light for one element on the whole screen: (its brightness 0-1 where drawn, 0 elsewhere). One seed
    for every record of an element, so its strands are the same strands frame to frame."""
    style, stage = STYLE[element], STAGES[r]
    cover, depth, palm, tips, tall = hand_of(r)
    h, w = fpstage.H * SUPER, fpstage.W * SUPER
    rng = np.random.default_rng(seed + ELEMENTS.index(element))
    pad = (style['core'] + style['rim']) * SUPER * (3.0 if style['kind'] == 'flame' else 1.0) + 2
    front, back = np.zeros((h, w)), np.zeros((h, w))

    def lay(path, in_front, scale=1.0):
        d = _distance(h, w, path * SUPER, pad) / max(scale, 1e-6)
        if style['kind'] == 'flame':
            lit = flame_light(d, style, h, w, int(rng.integers(1, 1 << 30)))
        else:
            lit = strand_light(d / SUPER, style)
        tgt = front if in_front else back
        np.maximum(tgt, lit, out=tgt)

    # the strands: from the sight's top and its near edge, each to a fingertip or the palm - the same for every record
    starts = [(rng.uniform(0.15, 0.45) * fpstage.W * 0.5, -6.0) for _ in range(2)]
    starts += [(-6.0, rng.uniform(0.3, 0.7) * fpstage.H) for _ in range(2)]
    starts += [(rng.uniform(0.0, 0.25) * fpstage.W * 0.5, fpstage.H + 4.0)]
    goals = list(tips) + [palm]
    paths = []
    for i, a in enumerate(starts):
        b = goals[i % len(goals)]
        path = bolt(rng, a, b, style['jag'])
        paths.append((path, branches(rng, path, style['jag'], 1), bool(rng.uniform() < 0.35)))
    if stage['strands']:
        lo, hi = stage['strands']
        for path, forks, in_front in paths:
            lay(part(path, lo, hi), in_front)
            for f in forks:
                # a fork shows once the strand has come past where it forks
                if np.linalg.norm(f[0] - path[0]) / max(np.linalg.norm(path[-1] - path[0]), 1e-6) <= hi:
                    lay(f, in_front)
    reach = tips.mean(axis=0)   # where the fingers reach: the light gathers before them, not at the heel of the hand
    if stage['net']:
        for i, edge in enumerate(net(rng, (palm + reach) / 2, stage['net'] * tall, style['net'], style['jag'])):
            lay(edge, i % 5 < 2)
    ball_at = reach + np.array([0.3 * tall, 0.08 * tall])
    if stage['ball']:
        # the ball wraps the fingers it is gathered in: a third of it before them, the rest behind; a flame's own
        # breadth makes its ball as wide, so it is gathered smaller
        size = stage['ball'] * tall * (0.75 if style['kind'] == 'flame' else 1.0)
        for i, edge in enumerate(net(rng, ball_at, size, style['net'] * 0.7, style['jag'])):
            lay(edge, i % 3 == 0)
        for k, tip in enumerate(tips[1:]):
            lay(bolt(rng, tip, ball_at, style['jag'] * 0.6, levels=4), k == 0)
    if stage['burst']:
        # whole within the hand's own canvas and touching the middle: two hands' meet there as one bolt, and a lone
        # spell hand's is a whole ball, never one cut in half
        size = stage['ball'] * tall * 1.6
        at = np.array([MIDDLE - 0.9 * size, reach[1] + 0.05 * tall])
        np.maximum(front, burst_light(h, w, at * SUPER, size * SUPER, style['burst'], int(rng.integers(1, 1 << 30))),
                   out=front)
        for tip in tips[1:]:
            lay(part(bolt(rng, tip, at, style['jag'] * 0.6, levels=4), 0.25, 0.8), True)
    for _ in range(style['stars'] if (stage['strands'] or stage['net'] or stage['ball']) else 0):
        anchor = (palm + reach) / 2 + rng.normal(0.0, 0.4 * tall, 2) if r >= 3 else np.array(
            [rng.uniform(0, fpstage.W * 0.45), rng.uniform(0, fpstage.H)])
        np.maximum(front, star(h, w, anchor * SUPER, int(rng.integers(1, 3)) * SUPER), out=front)
    # what lies behind the hand is cut where the hand is drawn
    cut = np.kron(cover, np.ones((SUPER, SUPER), bool))
    lit = np.maximum(front, np.where(cut, 0.0, back))
    # each texel the mean of its samples, drawn where most of them are lit
    lit = lit.reshape(fpstage.H, SUPER, fpstage.W, SUPER)
    on = (lit > 0).mean(axis=(1, 3)) >= 0.4
    val = lit.sum(axis=(1, 3)) / np.maximum((lit > 0).sum(axis=(1, 3)), 1)
    return np.where(on, val, 0.0)


# ---- the ramps -------------------------------------------------------------------------------------------------------

def fit_ramps(spec, ref):
    """Each element's ramp from its archive's light: its brightness at the shares AT, and its colour in BINS steps of
    brightness."""
    out = {}
    for name, records in ref['elements'].items():
        px = []
        for rec in records:
            on = np.array([c == '1' for c in rec['light']])
            rgb = np.frombuffer(bytes.fromhex(rec['rgb']), np.uint8).reshape(-1, 3).astype(np.float64)
            px.append(rgb[on])
        px = np.concatenate(px)
        lum = px.mean(axis=1)
        order = np.argsort(lum)
        bins = np.array_split(order, BINS)
        out[name] = {'lum': np.percentile(lum, AT).round(1).tolist(),
                     'at': [round(float(lum[b].mean()), 1) for b in bins],
                     'rgb': [px[b].mean(axis=0).round(1).tolist() for b in bins]}
        print(f'{name}: {len(px)} texels, brightness {np.percentile(lum, (10, 50, 90)).round()}')
    return out


def colour(light, ramp, ours):
    """Brightness 0-1 onto the element's: share for share against `ours` (every drawn texel of the element's frames),
    then the colour its archive draws at that brightness. RGBA, clear where nothing is drawn."""
    on = light > 0
    out = np.zeros(light.shape + (4,), np.uint8)
    if not on.any():
        return out
    src = np.maximum.accumulate(np.percentile(ours, AT)) + np.arange(len(AT)) * 1e-6
    want = np.interp(light[on], src, ramp['lum'])
    rgb = np.asarray(ramp['rgb'], np.float64)
    px = np.clip(np.round(np.stack([np.interp(want, ramp['at'], rgb[:, c]) for c in range(3)], axis=1)), 0, 255)
    grey = (px[:, 0] == px[:, 1]) & (px[:, 1] == px[:, 2])   # the game reads a grey texel as metal: light never is
    px[grey, 2] = np.where(px[grey, 2] < 255, px[grey, 2] + 1, 254)
    out[on, :3] = px.astype(np.uint8)
    out[on, 3] = 255
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--spec', required=True)
    ap.add_argument('--ref', help='with --grade: the reference the ramps are read from')
    ap.add_argument('--grade', action='store_true', help='read each element\'s ramp from the reference')
    ap.add_argument('--out', help='draw every element\'s frames into this folder')
    ap.add_argument('--elements', default='', help='only these (comma-separated)')
    args = ap.parse_args(sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:])
    spec = fpforge.load(args.spec)
    table = args.spec[:-len('.json')] + '-elements.json'
    if args.grade:
        with open(table, 'w') as fh:
            fh.write(json.dumps(fit_ramps(spec, json.load(open(args.ref))), indent=1) + '\n')
        return
    import stage
    ramps = json.load(open(table))
    only = [e for e in args.elements.split(',') if e] or list(ELEMENTS)
    for element in only:
        frames = [frame_light(r, element) for r in range(len(spec['records']))]
        ours = np.concatenate([f[f > 0] for f in frames])
        os.makedirs(os.path.join(args.out, element), exist_ok=True)
        for r, (rec, light) in enumerate(zip(spec['records'], frames)):
            pic = fpstage.crop(colour(light, ramps[element], ours), fpforge.rect(rec))
            stage.write_png(os.path.join(args.out, element, f"{rec['series']['name']}.png"), pic)
        print(f'{element}: {len(frames)} frames', flush=True)


if __name__ == '__main__':
    main()
