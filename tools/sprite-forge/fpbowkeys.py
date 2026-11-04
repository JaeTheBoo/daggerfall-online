"""The bow's keys (specs/WEAPON09-keys.json) from Daggerfall's landmarks: each frame's pose placed so the grip's middle,
the wrap's upper collar, the arrow's point and its nock stand where Daggerfall's do on the screen, the bow arm's elbow
below the screen and the drawing arm's past its right edge, as Daggerfall's leave the frame. The outline cannot place a
bow's arms (the fitter crossed them over the stave), but these few points can; the fitter refines the poses after.

    python -I tools/sprite-forge/fpbowkeys.py

The landmarks are screen points read off WEAPON09.CIF's frames, numbers only. Each key holds the arrow, the drawing
hand and the draw (the frame's stage of the shot) and the drawing hand's fingers; the fitter is free in the rest."""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fpbow  # noqa: E402
import fpmodel  # noqa: E402
import fpstage  # noqa: E402

SPEC = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'WEAPON09.json')
# each frame: the grip's middle, the upper collar, the arrow's point and its nock on the 320x200 screen (None where not
# seen), and its stage: the arrow nocked, the drawing hand there, how far the string is drawn
LANDMARKS = {
    0: dict(grip=(209, 195), collar=(254, 173), head=(191, 156), nock=None, arrow=1, hand=0, draw=0.0),
    1: dict(grip=(192, 160), collar=(242, 126), head=(181, 136), nock=(220, 171), arrow=1, hand=1, draw=0.05),
    2: dict(grip=(194, 138), collar=(237, 101), head=(192, 119), nock=(234, 138), arrow=1, hand=1, draw=0.5),
    3: dict(grip=(193, 136), collar=(236, 99), head=(191, 117), nock=(276, 147), arrow=1, hand=1, draw=1.0),
    4: dict(grip=(191, 135), collar=(234, 99), head=None, nock=None, arrow=0, hand=0, draw=0.0),
    5: dict(grip=(191, 144), collar=(233, 107), head=None, nock=None, arrow=0, hand=0, draw=0.0),
    6: dict(grip=(205, 186), collar=(251, 166), head=None, nock=None, arrow=0, hand=0, draw=0.0),
}
DRAWING = {'r_knuckle': 15.0, 'r_fold': 85.0, 'r_thumb_in': 40.0, 'r_thumb_bend': 30.0}   # three fingers hooked
FREE = ['bu', 'bv', 'depth', 'tu', 'tv', 'roll', 'draw', 'l_turn', 'l_lean', 'r_yaw', 'r_pitch', 'r_roll']


def _points(S, p, elbows):
    """The landmarks' points in the bow's space at pose `p`, and each arm's elbow."""
    nock = fpbow.nock_point(S, p['draw'])
    d = fpbow.rest_point(S) - nock
    out = {'grip': np.zeros(3), 'collar': np.array([0.0, 0.0, 0.45 * S['grip_len']]), 'nock': nock,
           'head': nock + d / np.linalg.norm(d) * S['arrow_len']}
    turn = fpbow._rot([0, 0, 1], p['l_turn']) @ fpbow._rot([1, 0, 0], p['l_lean'])
    lv = fpbow._arm_in_bow(S, 'L', fpbow.FIST, np.array([0.0, 0.0, S['fist_z']]), turn)[0]
    out['elbow_L'] = lv[elbows['L']].mean(0)
    right = {**{k[2:]: v for k, v in DRAWING.items()}, 'spread': 0.0, 'wrist': 0.0, 'tilt': 0.0}
    turn = fpbow._rot([0, 0, 1], -p['r_yaw']) @ fpbow._rot([1, 0, 0], p['r_pitch']) @ fpbow._rot([0, 1, 0], p['r_roll'])
    rv = nock + (fpbow._arm_in_bow(S, 'R', right, nock, turn)[0] - nock) * S['draw_hand']
    out['elbow_R'] = rv[elbows['R']].mean(0)
    return out


def _pose(x):
    p = dict(zip(FREE, x))
    return {'base': [p['bu'], p['bv']], 'depth': p['depth'], 'tip': [p['tu'], p['tv']], **{k: p[k] for k in FREE[5:]}}


def _residuals(x, S, t, elbows):
    p = _pose(x)
    M, short = fpstage.pose_matrix(p, S, fpbow.AXIS)
    pts = _points(S, p, elbows)
    P = np.array([M[:3, :3] @ v + M[:3, 3] for v in pts.values()])
    u, w, d = fpstage.project(P, S)
    at = {k: (u[i], w[i], d[i]) for i, k in enumerate(pts)}
    r = []
    for k in ('grip', 'collar', 'head', 'nock'):
        if t.get(k) is not None:
            r += [at[k][0] - t[k][0], at[k][1] - t[k][1]]
    # the bow arm's elbow under the screen in the fist's own column and toward the eye: the forearm foreshortened
    # behind the fist, as Daggerfall's is, never laid along the stave
    u, v, d = at['elbow_L']
    girth = S['focal'] * 0.06 * S['arm_r'] / max(d, 0.05)   # the sleeve's open end, as big as it draws
    r += [max(0.0, 215 + girth - v) * 0.5, max(0.0, abs(u - t['grip'][0]) - 25) * 0.8, max(0.0, 0.18 - d) * 200,
          max(0.0, d - 0.75 * at['grip'][2]) * 150]
    if t['hand']:   # the drawing arm's past the right edge, level with the hand or below it; never at the eye
        u, v, d = at['elbow_R']
        r += [max(0.0, 340 - u) * 0.5, max(0.0, 130 - v) * 0.5, max(0.0, 0.12 - d) * 200,
              max(0.0, 0.25 - at['nock'][2]) * 300]
    return np.array(r + [short * 300, (p['draw'] - t['draw']) * (20 if t['hand'] else 50)], float)


def solve(S, f, t):
    from scipy.optimize import least_squares
    elbows = {side: np.nonzero(fpbow._rest_arm(S, side)[0][:, 2] < 0.012)[0] for side in ('L', 'R')}
    g, c = np.array(t['grip'], float), np.array(t['collar'], float)
    axis = (c - g) / np.linalg.norm(c - g)
    lo = [g[0] - 60, g[1] - 60, 0.2, -2000, -2000, -400, 0.0, -90, -90, -70, -70, -90]
    hi = [g[0] + 60, g[1] + 60, 1.2, 2000, 2000, 400, 1.0, 90, 90, 70, 70, 90]
    best = None
    for roll in (-170.0, -140.0, 170.0, 150.0):   # the archer's side of the bow toward the eye
        for turn in (-30.0, 0.0, 30.0):
            x0 = [g[0], g[1], 0.62, g[0] + axis[0] * 500, g[1] + axis[1] * 500, roll, t['draw'], turn, 30.0, 20.0,
                  -30.0, 0.0]
            sol = least_squares(_residuals, x0, args=(S, t, elbows), bounds=(lo, hi), diff_step=1e-3, max_nfev=400)
            if best is None or sol.cost < best.cost:
                best = sol
    p = _pose(best.x)
    p['roll'] = (p['roll'] + 180.0) % 360.0 - 180.0
    return p, float(best.cost)


def _num(v):
    return [round(float(a), 3) for a in v] if isinstance(v, list) else round(float(v), 3)


def _rows(table, drop):
    """A pose table a frame a line, without the fields in `drop`."""
    return ',\n'.join(f'  "{k}": ' + json.dumps({a: b for a, b in v.items() if a not in drop})
                      for k, v in table.items())


def main():
    import fpforge
    fpforge.load(SPEC)
    S = dict(fpmodel.SHAPE)
    base = SPEC[:-len('.json')]
    order = ['base', 'depth', 'tip', 'roll', 'draw', 'arrow', 'hand_r', 'r_yaw', 'r_pitch', 'r_roll', *DRAWING,
             'l_turn', 'l_lean']
    keys = {}
    for f, t in LANDMARKS.items():
        p, cost = solve(S, f, t)
        p.update(arrow=float(t['arrow']), hand_r=float(t['hand']), draw=t['draw'], **DRAWING)
        hold = ['arrow', 'draw', 'hand_r', *DRAWING] + ([] if t['hand'] else ['r_pitch', 'r_roll', 'r_yaw'])
        keys[f'0:{f}'] = {**{k: _num(p[k]) for k in order}, 'hold': sorted(hold)}
        print(f'frame {f}: {cost:.1f} off its landmarks', flush=True)
    with open(base + '-keys.json', 'w') as fh:
        fh.write('{\n' + _rows(keys, ()) + '\n}\n')
    with open(base + '-fit.json', 'w') as fh:
        fh.write('{\n' + _rows(keys, ('hold',)) + '\n}\n')
    print(f'{len(keys)} keys -> {base}-keys.json, and the fit started from them')


if __name__ == '__main__':
    main()
