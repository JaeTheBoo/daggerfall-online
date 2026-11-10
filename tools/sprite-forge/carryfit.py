"""Fit the carry (poses.py `carried`, specs/carry.json) to Daggerfall's carriers, view by view and frame by frame.

    python -I tools/sprite-forge/carryfit.py --refs /tmp/forge-ref-{archive}.json --marks /tmp/carry-marks.json

`--refs` names each archive's reference (reference.mjs, outside the repo): the sword's archives 482 and 481 and the
axe's 488, 487 and 399. Each carry is fitted to its own archives (`ARCHIVES`): the sword's walk and idle, and their
twins the axe's and the guard's (poses.py `CARRY_TWINS`). Each walk and idle frame is marked where it shows the fist and the weapon's far end: first where
the archive's own fit holds its weapon (`<archive>-fit.json`), then where `--marks` says (outside the repo too: it
reads Daggerfall's frames). A mark gives the `fist` and the `far` end in canvas pixels, or the `butt` where only the
end behind the fist shows; `hidden` where the fist is behind the body, `noangle` where the weapon points at the eye.
The line is fitted to the weapon's texels between the marks: none skin, teal or green, and dark for a sword.

Each body's keyed frame is then fitted in body space, its fist, its line and its shoulder's drop. One fist and line
first, for all five views, which sets the depth no view shows; then each view's own, near it, so its fist and line lie
on Daggerfall's on screen and the line is as short as Daggerfall draws it, turned toward the eye. The weapon is kept
clear of the hips and legs and the wrist within the arm's reach, the collarbone turned as far as it may to bring it
(poses.py `reach_out`). Writes specs/carry.json and prints each frame's misses."""
import argparse
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402,F401
import numpy as np  # noqa: E402
from scipy.optimize import least_squares  # noqa: E402

import forge  # noqa: E402
import layers  # noqa: E402
import poses  # noqa: E402
import shape  # noqa: E402
import stage  # noqa: E402
from gear import SWORD_TIP  # noqa: E402
from rig import reach  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
SPECS = os.path.join(HERE, 'specs')
ROOT = os.path.normpath(os.path.join(HERE, '..', '..'))
# each body's carries and the archives each is fitted to: the sword's (the walk and the idle), the axe's and the guard's
ARCHIVES = {'male': {'': ('482',), '_axe': ('488',), '_guard': ('399',)}, 'female': {'': ('481',), '_axe': ('487',)}}
SWORDS = ('482', '481')
FAR, BUTT = 1.0, -0.2   # the weapon's span either side of the fist kept clear of the body: the sword's
DROP = 14.0   # the most degrees the weapon's shoulder drops
START = {'walk': (-0.35, -0.16, 0.86, -0.10, -1.0, 0.02), 'idle': (-0.30, -0.28, 0.86, -0.18, -1.0, 0.13)}   # fist, line
E = math.radians(stage.ELEVATION)
UP = np.array([0.0, math.sin(E), math.cos(E)])


def fitted_marks(archive):
    """Where the archive's own fit holds its weapon in each walk and idle frame: the fist and the far end, in canvas
    pixels (forge.py's crop: the root on the record's place)."""
    path = os.path.join(SPECS, f'{archive}.json')
    spec = json.load(open(path))
    poses.load_fit(path.replace('.json', '-fit.json'))
    poses.load_spec(spec)
    poses.CARRY[0], poses.BODY[0] = False, 'male'   # as the archives were fitted (fit.py)
    shape.load_shape(path.replace('.json', '-shape.json'))
    far = (SWORD_TIP if spec.get('weapon') == 'sword' else 0.92) * shape.SHAPE['axe']
    k = 62.0 * shape.SHAPE['scale']
    out = {}
    for r, rec in enumerate(spec['records']):
        if rec['anim'] not in ('walk', 'idle'):
            continue
        for f in range(rec['frames']):
            p, gear = poses.pose_for(rec['anim'], f, rec['view'], forge.VIEW_YAW[rec['view']])
            M = np.array(gear['axe'])
            hand = np.array(p.world()['hand_R'])
            fist = hand[:3, 3] - hand[:3, 2] * poses.FIST
            o, z = M[:3, 3], M[:3, 2]
            on = o + z * ((fist - o) @ z)
            out[f'{r}_{f}'] = {key: [rec['place'][0] + q[0] * k, rec['place'][1] - (q @ UP) * k]
                               for key, q in (('fist', on), ('far', on + z * far))}
    return out


def texels(ref, r, f):
    """A reference frame's weapon texels (none skin, teal or green) and its skin, as pixel centres, and its texels'
    brightness."""
    w, h = ref['records'][r]['canvas']
    cls = np.frombuffer(ref['records'][r]['frames'][f].encode(), np.uint8).reshape(h, w) - 48
    hexes = ref['records'][r]['rgb'][f]
    rgb = np.array([int(hexes[i:i + 2], 16) for i in range(0, len(hexes), 2)], float).reshape(h, w, 3)
    lum = rgb.mean(axis=2)
    skin = (cls == 2) & (lum > 95)
    weapon = (cls > 0) & (cls != 3) & (cls != 4) & ~skin
    centre = lambda m: np.stack(np.nonzero(m)[::-1], 1) + 0.5   # noqa: E731
    return centre(weapon), lum[weapon], centre(skin)


def fit_line(P, c, u, lo, hi, widths):
    """The line through the texels `P` within each width of the line through `c` along `u`, between `lo` and `hi`
    along it: its foot under `c` and its way, refitted at each width in turn."""
    for w in widths:
        d = P - c
        t, n = d @ u, np.abs(d @ np.array([-u[1], u[0]]))
        Q = P[(n <= w) & (t >= lo) & (t <= hi)]
        if len(Q) < 4:
            break
        m = Q.mean(axis=0)
        v = np.linalg.svd(Q - m)[2][0]
        u = v if v @ u > 0 else -v
        c = m + u * ((c - m) @ u)
    return c, u


def measure(ref, r, f, mark, sword):
    """A frame's mark refined on its texels: the fist, the way toward the far end on screen and the far end's distance
    (None where it does not show), or None where the weapon points at the eye."""
    P, lum, S = texels(ref, r, f)
    if sword:
        P = P[lum < 150]
    F = np.array(mark['fist'], float) + 0.5
    out = {'fist': list(F - 0.5), 'hidden': bool(mark.get('hidden')), 'dir': None, 'len': None}
    if mark.get('noangle'):
        return out
    view = r % 15 if r >= 15 else r
    end = np.array(mark.get('far', mark.get('butt')), float) + 0.5
    u = (end - F) / np.linalg.norm(end - F) * (-1 if 'butt' in mark else 1)
    if mark.get('marked') and view in (0, 4):   # front and back: the marks as read, the weapon's texels too few
        out.update(dir=list(u), len=float(np.linalg.norm(end - F)) if 'far' in mark else None)
        return out
    if 'butt' in mark:
        c, u = fit_line(P, F, u, -np.linalg.norm(end - F) - 4, -1.0, (3.0, 2.5))
        out.update(fist=list(c - 0.5), dir=list(u))
        return out
    L = np.linalg.norm(end - F)
    c, u = fit_line(P, F, u, -40.0 if mark.get('hidden') else 5.0, L + 12, (4.0, 3.0, 2.5))
    d = P - c
    t, n = d @ u, np.abs(d @ np.array([-u[1], u[0]]))
    far = (n <= (3.0 if sword else 10.0)) & (t > L * 0.5) & (t < L + 14)
    out.update(fist=list(c - 0.5), dir=list(u), len=float(t[far].max()) if far.any() else float(L))
    return out


def soles(body, anim, index):
    """Each view's and keyed frame's lowest foot row in the bare body's strip, as forgeLayers.js `solesOf` reads it."""
    from PIL import Image
    z = np.asarray(Image.open(os.path.join(ROOT, 'public/art/studio/forge/layers', body, f'body_{anim}_z.png'))
                   .convert('RGBA'))
    cell = index['bodies'][body]['anims'][anim]
    (cw, ch), n = cell['cell'], cell['frames']
    out = {}
    for v in range(5):
        for k in range(n):
            c = z[v * ch:(v + 1) * ch, k * cw:(k + 1) * cw]
            rows = np.nonzero(((c[..., 3] > 0) & np.isin(c[..., 2], (7, 8))).any(axis=1))[0]
            out[(v, k)] = int(rows.max()) if len(rows) else None
    return out


def capsule(q, a, b, r):
    """How far point `q` lies inside the capsule from `a` to `b` of radius `r`, with 2 cm to spare."""
    ab = b - a
    t = np.clip((q - a) @ ab / (ab @ ab), 0.0, 1.0)
    return max(0.0, r + 0.02 - np.linalg.norm(q - (a + ab * t)))


def fit_body(body, marks, refs, index, report, archives, twin=''):
    """`body`'s carry fitted to `archives`: by animation (its `twin`'s, poses.py `CARRY_TWINS`), view and keyed frame,
    the fist, the line and the shoulder's drop."""
    _, per = layers.load_body(body)
    poses.CARRY[0] = True
    k_px = 62.0 * shape.SHAPE['scale']
    most = reach('R')
    out = {}
    for anim, n in (('walk', 4), ('idle', 1)):
        root_y = index['bodies'][body]['anims'][anim]['root'][1]
        sole = soles(body, anim, index)
        seen = {}   # (view, keyed frame) -> the frames that show it: a look plays its walk's keyed frames in order
        for a in archives:
            spec = json.load(open(os.path.join(SPECS, f'{a}.json')))
            whole = sorted(m['len'] for m in marks[a].values() if m['view'] in (1, 2) and m['len'] and not m['hidden'])
            for r, rec in enumerate(spec['records']):
                for f in range(rec['frames'] if rec['anim'] == anim else 0):
                    m = marks[a].get(f'{r}_{f}')
                    if not m:
                        continue
                    v, low = rec['view'], sole[(rec['view'], f)]
                    lift = rec['canvas'][1] - 1 - (low - root_y + rec['place'][1]) if low is not None else 0
                    shows = m['len'] and v in (1, 2, 3) and not m['hidden']
                    seen.setdefault((v, f), []).append(dict(m, archive=a, place=rec['place'], lift=lift,
                                                            ratio=min(1.0, m['len'] / whole[-2]) if shows else None))
        stood, shoulders = {}, {}
        real = poses.carried
        for v in range(5):
            for key in range(n):
                for drop in (0.0, DROP):   # the stance alone: any carry, its shoulder dropped so far
                    poses.carried = lambda a_, v_, k_, d=drop: ((-0.35, -0.16, 0.86), (0.0, -1.0, 0.0), d)
                    p, _ = layers.pose(anim, key, v, per, 'sword')
                    W = p.world()
                    # every place the collarbone's turns put the shoulder (poses.py `reach_out`), the stance's first
                    base = p.rot.get('clav_R', (0.0, 0.0, 0.0))
                    grid = [np.array(W['uarm_R'].translation)]
                    for x in poses.REACH_STEPS:
                        for z in poses.REACH_STEPS:
                            p.rot['clav_R'] = (base[0] + x, base[1], base[2] + z)
                            grid.append(np.array(p.world()['uarm_R'].translation))
                    shoulders[(v, key, drop)] = np.array(grid)
                    if not drop:
                        stood[(v, key)] = (np.array(poses.root_matrix(p)), {j: np.array(m.translation) for j, m in W.items()})
        poses.carried = real

        def on_screen(q, o):
            return np.array([o['place'][0] + q[0] * k_px, o['place'][1] + o['lift'] - (q @ UP) * k_px])

        def misses(R, fist, line, seen_):
            """The fist's and the line's misses on screen against each frame's measure, in pixels."""
            f_w, d_w = R[:3, :3] @ fist + R[:3, 3], R[:3, :3] @ line
            out_ = []
            for o in seen_:
                at, s = on_screen(f_w, o), np.array(o['dir']) if o['dir'] else None
                wf = 1.0 if o['view'] in (1, 2) else 0.6
                if o['hidden'] and s is not None:   # behind the body: on the line, no more
                    out_ += [(at - o['fist']) @ np.array([-s[1], s[0]]) * wf, 0.0]
                else:
                    out_ += list((at - o['fist']) * wf)
                if s is None:
                    out_ += [0.0, 0.0]
                    continue
                drawn = np.array([d_w[0], -(d_w @ UP)])   # the line's way and length on screen, a metre long
                wd = 1.0 if o['view'] in (1, 2, 3) else 0.35
                if o['ratio']:
                    out_ += list((drawn - o['ratio'] * s) * 40 * wd)
                else:
                    ln = np.linalg.norm(drawn)
                    out_ += list((drawn / max(ln, 1e-3) - s) * 25 * wd * min(1.0, ln / 0.25))
            return out_

        def clear(R, J, fist, line, shoulder):
            """How far the weapon lies inside the hips, legs or trunk, and the fist past the arm's reach."""
            f_w, d_w = R[:3, :3] @ fist + R[:3, 3], R[:3, :3] @ line
            hips = [(J['pelvis'] + R[:3, :3] @ np.array(c), r) for c, r in
                    (((0, 0, -0.04), 0.13), ((0.09, 0, -0.06), 0.11), ((-0.09, 0, -0.06), 0.11))]
            out_ = []
            for t in np.linspace(BUTT, FAR, 14):
                q = f_w + d_w * t
                inside = max([capsule(q, J[f'thigh_{s}'], J[f'shin_{s}'], 0.085) for s in 'LR']
                             + [capsule(q, J[f'shin_{s}'], J[f'foot_{s}'], 0.06) for s in 'LR']
                             + [max(0.0, r + 0.02 - np.linalg.norm(q - c)) for c, r in hips]
                             + [capsule(q, J['spine'], J['neck'], 0.15)])
                out_.append(inside * 300)
            k = f_w - shoulder[0]   # the wrist as the fist closes on the line (poses.py `grip`), within the reach of
            k = k - d_w * (k @ d_w) / (d_w @ d_w)   # one of the shoulder's places
            wrist = f_w - k / max(np.linalg.norm(k), 1e-6) * poses.FIST
            out_.append(max(0.0, np.linalg.norm(wrist - shoulder, axis=1).min() - most) * 400)
            return out_

        table = [[None] * n for _ in range(5)]
        start = np.array(START[anim])
        start[3:] /= np.linalg.norm(start[3:])
        for key in range(n):
            def shared(x):
                fist, line = x[:3], x[3:] / np.linalg.norm(x[3:])
                res = [(np.linalg.norm(x[3:]) - 1) * 50] + list((fist - start[:3]) * 2)
                for v in range(5):
                    R, J = stood[(v, key)]
                    res += misses(R, fist, line, seen.get((v, key), [])) + clear(R, J, fist, line, shoulders[(v, key, 0.0)])
                return res
            got = least_squares(shared, start, loss='soft_l1', f_scale=3.0).x
            fist0, line0 = got[:3], got[3:] / np.linalg.norm(got[3:])
            for v in range(5):
                R, J = stood[(v, key)]
                seen_ = seen.get((v, key), [])
                shoulder = lambda d, v=v: shoulders[(v, key, 0.0)] + (shoulders[(v, key, DROP)] - shoulders[(v, key, 0.0)]) * min(max(d / DROP, 0.0), 1.0)  # noqa: E731

                def own(x, R=R, J=J, seen_=seen_, shoulder=shoulder):
                    fist, line, drop = x[:3], x[3:6] / np.linalg.norm(x[3:6]), x[6]
                    return ([(np.linalg.norm(x[3:6]) - 1) * 50] + misses(R, fist, line, seen_)
                            + clear(R, J, fist, line, shoulder(drop)) + list((fist - fist0) * 8)
                            + list((line - line0) * 6) + [drop * 0.04, max(0.0, -drop) * 20, max(0.0, drop - DROP) * 20])
                # from the shared fist, and from it nearer and further, its shoulder dropped half way: the best kept,
                # as one start can settle in a fold of the reach and the clearance that misses Daggerfall's fist
                starts = [np.concatenate([fist0 + np.array(d), line0, [drop]])
                          for d in ((0, 0, 0), (0, -0.06, 0), (0, 0.06, 0), (0.05, 0, 0)) for drop in (0.0, DROP / 2)]
                x = min((least_squares(own, x0, loss='soft_l1', f_scale=3.0) for x0 in starts), key=lambda r: r.cost).x
                fist, line, drop = x[:3], x[3:6] / np.linalg.norm(x[3:6]), min(max(x[6], 0.0), DROP)
                table[v][key] = {'fist': [round(float(c), 3) for c in fist], 'line': [round(float(c), 3) for c in line],
                                 'drop': round(float(drop), 1)}
                f_w, d_w = R[:3, :3] @ fist + R[:3, 3], R[:3, :3] @ line
                for o in seen_:
                    at, drawn = on_screen(f_w, o), np.array([d_w[0], -(d_w @ UP)])
                    turn = None
                    if o['dir']:
                        want = math.degrees(math.atan2(-o['dir'][1], o['dir'][0]))
                        turn = (math.degrees(math.atan2(-drawn[1], drawn[0])) - want + 180) % 360 - 180
                    miss = at - o['fist']
                    if o['hidden'] and o['dir']:   # a fist behind the body misses by how far it lies off the line
                        miss = miss @ np.array([-o['dir'][1], o['dir'][0]])
                    report.append((body, anim + twin, v, key, o['archive'], float(np.linalg.norm(miss)), turn,
                                   float(np.linalg.norm(drawn)), o['hidden']))
        out[anim] = table
    return out


def write(carry, path):
    """The carry, a keyed frame a line."""
    lines = ['{']
    for bi, (body, anims) in enumerate(carry.items()):
        lines.append(f' "{body}": {{')
        for ai, (anim, views) in enumerate(anims.items()):
            lines.append(f'  "{anim}": [')
            for vi, row in enumerate(views):
                cells = ',\n    '.join('{"fist": [%s], "line": [%s], "drop": %.1f}' % (
                    ', '.join(f'{c:.3f}' for c in e['fist']), ', '.join(f'{c:.3f}' for c in e['line']), e['drop'])
                    for e in row)
                lines.append(f'   [{cells}]' + (',' if vi < len(views) - 1 else ''))
            lines.append('  ]' + (',' if ai < len(anims) - 1 else ''))
        lines.append(' }' + (',' if bi < len(carry) - 1 else ''))
    open(path, 'w').write('\n'.join(lines + ['}']) + '\n')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--refs', required=True, help="each archive's reference (reference.mjs), '{archive}' in its name")
    ap.add_argument('--marks', default='', help='marks read off the frames where the fit holds its weapon elsewhere')
    ap.add_argument('--out', default=poses.CARRY_PATH[0])
    args = ap.parse_args()
    if os.path.abspath(args.marks or os.sep).startswith(ROOT):
        sys.exit('the marks read Daggerfall\'s frames: keep them outside the repo')
    given = json.load(open(args.marks)) if args.marks else {}
    index = json.load(open(layers.LOOKS))
    marks, refs = {}, {}
    for a in (a for carries in ARCHIVES.values() for archives in carries.values() for a in archives):
        refs[a] = json.load(open(args.refs.format(archive=a)))
        rough = fitted_marks(a) | {key: dict(m, marked=True) for key, m in given.get(a, {}).items()}
        marks[a] = {}
        for key, mark in rough.items():
            r, f = map(int, key.split('_'))
            marks[a][key] = dict(measure(refs[a], r, f, mark, a in SWORDS), view=r % 15 if r >= 15 else r)
    report = []
    carry = {body: {f'{anim}{twin}': table for twin, archives in carries.items()
                    for anim, table in fit_body(body, marks, refs, index, report, archives, twin).items()}
             for body, carries in ARCHIVES.items()}
    write(carry, args.out)
    for archive in (a for carries in ARCHIVES.values() for archives in carries.values() for a in archives):
        for views, name in (((1, 2), 'the sides'), ((3,), 'the back sides'), ((0, 4), 'the front and back')):
            rows = [x for x in report if x[4] == archive and x[2] in views]
            body = archive
            miss = np.array([x[5] for x in rows])
            turns = np.array([abs(x[6]) for x in rows if x[6] is not None and x[7] > 0.4])
            far = max(rows, key=lambda x: x[5])
            print(f'{body}, {name}: fist {miss.mean():.2f} px on average, {(miss <= 2).sum()} of {len(miss)} within 2'
                  f' (at most {far[5]:.2f}, {far[1]} view {far[2]} frame {far[3]});'
                  f' line {turns.mean():.1f} degrees on average, {(turns <= 5).sum()} of {len(turns)} within 5')
    print(f'the carry -> {args.out}')


if __name__ == '__main__':
    main()
