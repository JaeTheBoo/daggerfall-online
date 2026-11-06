"""The held map's picture (HELDMAP, fitted to public/art/held-map.png): a parchment sheet held up before the eye in both
hands, one part posed as one picture.

The part's space: its root the middle of the sheet's foot, its axis +Z up the sheet to the middle of its head, its
width along X (+X on the eye's left, as fpstage.pose_matrix lays a part), its face toward +Y, the eye. The sheet is a
plane cut ragged at its edge and curled a little toward the eye at its sides (`bend`).

The hands are ours: the one arm every first-person hand wears (fparm.py), the climbing and casting hands' own - its
leather glove over its linen sleeve, at the size they were fitted to (`HANDS`), in their colours (fpforge.load). The
painting sets only the sheet, where the hands hold it and how they grip it. The left arm's wrist stands where the fit
puts it, by the sheet's left side; its forearm leans in from below and from nearer the eye and turns about itself; its
hand bends at the hand's own joints, the thumb on the sheet's face and the fingers behind it. The right arm is the left
mirrored across the sheet's middle: the painting holds the sheet alike in both hands.

    python -I tools/sprite-forge/fpheld.py --out public/art

renders the game's two pictures (`NAMES`): the whole picture, and the hands alone, cut where the sheet lies nearer the
eye. Each is rendered on the painting's grid and drawn `GRID` times its size, at the painting's size (`SIZE`)."""
import argparse
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fparm  # noqa: E402
import fphand  # noqa: E402

SHAPE = {
    'sheet_w': 0.5,      # metres across the sheet
    'sheet_h': 0.33,     # and up it
    'bend': 0.01,        # how far its sides curl toward the eye (m)
    'rag': 0.006,        # how deep its edge is torn (m)
}
HANDS = 'CLIMB'   # the spec whose hands these are: their size (its shape) and their colours (its grade)
HAND_KEYS = ('hand', 'arm_r', 'cuff', 'thumb', 'fingers')   # the arm's own values, as fparm.arm takes them
HAND_MATS = fparm.mats()   # the arm's materials: graded as the hands' own, never onto the painting
# the left arm's place on the sheet and its hand's grip: (name, the fit's step, its bounds, the prior's unit, its rest).
# The wrist: `wx` metres in from the sheet's left side (+X; below 0, outside it), `wy` in front of its face, `wz` up
# from its foot. The forearm: `lean` degrees in from upright toward the sheet's middle, `reach` away from the eye,
# `turn` about itself (at 0 the back of the hand faces out, away from the sheet's middle, and its thumb the eye: the
# sheet's edge lies in the crook between the thumb and the index). Then the hand's own joints (fphand.JOINTS), at rest
# pinching the sheet: the fingers nearly straight behind it, the thumb turned in across its face
PLACE = (
    ('wx', 0.01, (-0.2, 0.15), 0.04, -0.03),
    ('wy', 0.01, (-0.15, 0.02), 0.04, 0.0),
    ('wz', 0.01, (-0.15, 0.4), 0.04, 0.05),
    ('lean', 4.0, (-80.0, 85.0), 15.0, 40.0),
    ('reach', 4.0, (-80.0, 85.0), 15.0, 35.0),
    ('turn', 8.0, (-180.0, 180.0), 30.0, 0.0),
)
GRIP = {'knuckle': 10.0, 'fold': 10.0, 'spread': 2.0, 'thumb_in': 50.0, 'thumb_bend': 10.0, 'wrist': 0.0, 'tilt': 0.0}
JOINTS = PLACE + tuple((n, step, lim, unit, GRIP[n]) for n, step, lim, unit, _ in fphand.JOINTS)
REST = {j[0]: j[4] for j in JOINTS}
MATS = ('parchment',) + HAND_MATS
PAPER = 0
COLS, ROWS = 150, 100    # the sheet's grid: about a texel a cell at the picture's size
EDGE_CELLS = 2.5         # how far in from the edge a tear reaches, in cells
GRID = 6                 # the painting's texels are this many of its pixels


def length(S):
    """The sheet's foot to its head: the length a pose aims along."""
    return S['sheet_h']


def _tear(t, seed):
    """How deep the edge is torn at `t` (0 to 1 along a side), 0 to 1: a few waves of their own, never quite 0."""
    rng = np.random.default_rng(seed)
    out = np.zeros_like(t)
    for k, amp in ((7, 0.4), (17, 0.3), (41, 0.2), (83, 0.15)):
        out += amp * (0.5 + 0.5 * np.sin(2 * np.pi * k * t + rng.uniform(0, 2 * np.pi)))
    return out / 1.05


def sheet(S):
    """The sheet: a grid in the XZ plane, its edge torn (each side's rim drawn in by `rag` times its tear, fading over
    EDGE_CELLS cells), its sides curled toward the eye. Answers (vertices, triangles); its face count is fixed."""
    w, h, rag = S['sheet_w'], S['sheet_h'], S.get('rag', 0.0)
    u, v = np.meshgrid(np.linspace(0.0, 1.0, COLS + 1), np.linspace(0.0, 1.0, ROWS + 1))
    x, z = (u - 0.5) * w, v * h
    fade = lambda cells: np.clip(1.0 - cells / EDGE_CELLS, 0.0, 1.0)   # noqa: E731
    x = x + rag * _tear(v, 1) * fade(u * COLS) - rag * _tear(v, 2) * fade((1 - u) * COLS)
    z = z + rag * _tear(u, 3) * fade(v * ROWS) - rag * _tear(u, 4) * fade((1 - v) * ROWS)
    y = S.get('bend', 0.0) * (2 * x / w) ** 2
    P = np.stack([x, y, z], axis=-1)
    idx = np.arange((ROWS + 1) * (COLS + 1)).reshape(ROWS + 1, COLS + 1)
    a, b, c, d = idx[:-1, :-1], idx[:-1, 1:], idx[1:, 1:], idx[1:, :-1]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    return P.reshape(-1, 3), t


_ARMS = {}


def hands():
    """Our hands' own values (`HANDS`' shape, as fitted there): their size, girth and cuff."""
    import json
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', f'{HANDS}-shape.json')
    table = json.load(open(path))
    return {k: table[k] for k in HAND_KEYS if k in table}


def _rest_arm():
    H = hands()
    key = tuple(sorted(H.items()))
    if key not in _ARMS:
        _ARMS[key] = (fparm.arm(H['hand'], H['arm_r'], 'L', cuff=H.get('cuff'), thumb=H.get('thumb'),
                                fingers=H.get('fingers')), H)
    return _ARMS[key]


def _rot(axis, deg):
    a = math.radians(deg)
    x, y, z = np.asarray(axis, float) / np.linalg.norm(axis)
    c, s = math.cos(a), math.sin(a)
    return np.array([[c + x * x * (1 - c), x * y * (1 - c) - z * s, x * z * (1 - c) + y * s],
                     [y * x * (1 - c) + z * s, c + y * y * (1 - c), y * z * (1 - c) - x * s],
                     [z * x * (1 - c) - y * s, z * y * (1 - c) + x * s, c + z * z * (1 - c)]])


def arm_frame(p):
    """The left forearm's turn in the part's space: its axis (the arm's +Z) leaning `lean` in toward the sheet's middle
    (-X) and `reach` away from the eye (-Y), turned `turn` about itself; at 0 the back of the hand (the arm's +Y) faces
    out (+X), its palm the sheet's middle, so its thumb (the arm's -X) is the finger nearest the eye."""
    axis = _rot([0, 1, 0], -p['lean']) @ _rot([1, 0, 0], p['reach']) @ np.array([0.0, 0.0, 1.0])
    out = np.array([1.0, 0.0, 0.0])
    back = out - axis * (out @ axis)
    if np.linalg.norm(back) < 1e-6:
        back = np.array([0.0, 1.0, 0.0])
    back /= np.linalg.norm(back)
    R = np.column_stack([np.cross(back, axis), back, axis])
    return _rot(axis, p['turn']) @ R


def left_arm(S, p):
    """The left arm placed at pose `p`: its hand bent at its joints, its wrist where `wx`, `wy`, `wz` put it."""
    (v, q, m), H = _rest_arm()
    vp = fparm.posed(v, {j: p[j] for j, *_ in fphand.JOINTS}, H['hand'], 'L', H.get('cuff'))
    wrist = np.array([S['sheet_w'] / 2 - p['wx'], p['wy'], p['wz']])
    return (vp - np.array([0.0, 0.0, fparm.WRIST])) @ arm_frame(p).T + wrist, q, m + 1   # past the parchment


def scene(S, pose=None):
    """The whole picture at `pose`'s joints (its rest where it has none): (vertices, triangles, material a triangle)."""
    from fpmodel import _join
    p = {**REST, **(pose or {})}
    sv, sq = sheet(S)
    lv, lq, lm = left_arm(S, p)
    rv, rq = lv * np.array([-1.0, 1.0, 1.0]), lq[:, ::-1].copy()   # the right arm: the left mirrored
    return _join([(sv, sq, PAPER), (lv, lq, lm), (rv, rq, lm)])


def part(S):
    return scene(S)


def posed(v, pose, S):
    """The part at `pose`: the picture made again at its joints (its vertices are the rest's, one for one)."""
    out = scene(S, pose)[0]
    assert len(out) == len(v), 'every pose keeps the part\'s vertices'
    return out


# what fpfit.py --shape fits, its steps and bounds
SHAPE_KEYS = ('focal', 'sheet_w', 'sheet_h', 'bend', 'rag')   # never the hands': they are ours as they are
SHAPE_STEP = {'sheet_w': 0.02, 'sheet_h': 0.015, 'bend': 0.006, 'rag': 0.002}
BOUNDS = {'sheet_w': (0.2, 1.2), 'sheet_h': (0.12, 0.8), 'bend': (-0.05, 0.1), 'rag': (0.0, 0.03)}
# the reference's class each material is read against (reference.mjs heldClasses): the glove 6, the parchment 7
CLASSES = {'parchment': 7}
# how the fitter reads our arm against the painting's: all of it as the painting's glove, which runs where our sleeve does
READ = {'linen': 6, 'gauntlet': 6}


def parchment():
    """The parchment: cream, mottled in broad stains and a fine grain, cracked in thin dark lines, and burnt dark along
    its edge, the burn reaching in raggedly. Its edge is read off the sheet's own size (fpmodel.SHAPE), so the burn
    keeps to the rim at any size the fit gives it."""
    import fpmodel
    import materials
    S = {**SHAPE, **fpmodel.SHAPE}
    w, h = S['sheet_w'], S['sheet_h']
    m, b = materials._principled('parchment', (0.62, 0.47, 0.29), rough=1.0, spec=0.0)
    nt = m.node_tree

    def op(kind, a, b_=None, val=None):
        n = nt.nodes.new('ShaderNodeMath')
        n.operation = kind
        nt.links.new(a, n.inputs[0])
        if b_ is not None:
            nt.links.new(b_, n.inputs[1])
        elif val is not None:
            n.inputs[1].default_value = val
        return n.outputs['Value']

    rest = materials._rest(nt)
    xyz = nt.nodes.new('ShaderNodeSeparateXYZ')
    nt.links.new(rest, xyz.inputs['Vector'])
    # how far in from the nearest side, in metres
    side = op('SUBTRACT', op('ABSOLUTE', xyz.outputs['X']), val=w / 2)
    edge = op('MINIMUM', op('MULTIPLY', side, val=-1.0), op('MINIMUM', xyz.outputs['Z'], op('SUBTRACT', op(
        'MULTIPLY', xyz.outputs['Z'], val=-1.0), val=-h)))

    def noise(scale, detail=2.0):
        n = nt.nodes.new('ShaderNodeTexNoise')
        n.inputs['Scale'].default_value = scale
        n.inputs['Detail'].default_value = detail
        nt.links.new(rest, n.inputs['Vector'])
        return n.outputs['Fac']

    burn_w = 0.022 * w   # the burn's reach, wavering
    burnt = op('SUBTRACT', edge, op('MULTIPLY', noise(30.0, 4.0), val=1.4 * burn_w))
    burn = nt.nodes.new('ShaderNodeMapRange')   # 1 at the very edge, 0 past the burn
    burn.inputs['From Min'].default_value = -burn_w * 0.6
    burn.inputs['From Max'].default_value = burn_w * 0.4
    burn.inputs['To Min'].default_value = 1.0
    burn.inputs['To Max'].default_value = 0.0
    nt.links.new(burnt, burn.inputs['Value'])
    stain = nt.nodes.new('ShaderNodeValToRGB')   # broad stains and a fine grain over the cream
    stain.color_ramp.elements[0].position, stain.color_ramp.elements[0].color = 0.2, (0.56, 0.42, 0.25, 1)
    stain.color_ramp.elements[1].position, stain.color_ramp.elements[1].color = 0.8, (0.66, 0.51, 0.32, 1)
    mott = op('ADD', op('MULTIPLY', noise(5.0, 2.0), val=0.7), op('MULTIPLY', noise(90.0, 1.0), val=0.3))
    nt.links.new(mott, stain.inputs['Fac'])
    crack = nt.nodes.new('ShaderNodeTexVoronoi')   # cracks: the edges between cells, kept where a noise allows
    crack.feature = 'DISTANCE_TO_EDGE'
    crack.inputs['Scale'].default_value = 24.0   # cells a metre: short cracks, a few texels long
    nt.links.new(rest, crack.inputs['Vector'])
    line = nt.nodes.new('ShaderNodeMapRange')
    line.inputs['From Min'].default_value = 0.0
    line.inputs['From Max'].default_value = 0.04
    line.inputs['To Min'].default_value = 1.0
    line.inputs['To Max'].default_value = 0.0
    nt.links.new(crack.outputs['Distance'], line.inputs['Value'])
    keep = nt.nodes.new('ShaderNodeMapRange')
    keep.inputs['From Min'].default_value = 0.56   # most cell edges left whole: the cracks scattered
    keep.inputs['From Max'].default_value = 0.64
    near = nt.nodes.new('ShaderNodeMapRange')   # the cracks gather toward the burnt edge, as the painting's do
    near.inputs['From Min'].default_value = 0.0
    near.inputs['From Max'].default_value = 0.15 * w
    near.inputs['To Min'].default_value = 0.14
    near.inputs['To Max'].default_value = 0.0
    nt.links.new(edge, near.inputs['Value'])
    nt.links.new(op('ADD', noise(7.0, 1.0), near.outputs['Result']), keep.inputs['Value'])
    cracked = op('MULTIPLY', line.outputs['Result'], keep.outputs['Result'])
    mix = nt.nodes.new('ShaderNodeMix')
    mix.data_type = 'RGBA'
    nt.links.new(cracked, mix.inputs['Factor'])
    nt.links.new(stain.outputs['Color'], mix.inputs['A'])
    mix.inputs['B'].default_value = (0.36, 0.2, 0.07, 1)
    mix2 = nt.nodes.new('ShaderNodeMix')
    mix2.data_type = 'RGBA'
    nt.links.new(burn.outputs['Result'], mix2.inputs['Factor'])
    nt.links.new(mix.outputs['Result'], mix2.inputs['A'])
    mix2.inputs['B'].default_value = (0.16, 0.06, 0.02, 1)
    nt.links.new(mix2.outputs['Result'], b.inputs['Base Color'])
    return m


SIZE = (1648, 1086)   # the painting's own pixels (src/ui/heldMap.js SPRITE): the game's pictures are laid where it was
NAMES = {'whole': 'held-map-forge.png', 'hands': 'held-map-forge-hands.png'}


def picture(native, size=SIZE):
    """The game's picture from a native one (RGBA, the painting's grid): each texel `GRID` pixels square, on a canvas of
    the painting's size, clear where the native one does not reach."""
    from PIL import Image
    src = Image.fromarray(native)
    big = src.resize((src.width * GRID, src.height * GRID), Image.NEAREST)
    canvas = Image.new('RGBA', size, (0, 0, 0, 0))
    canvas.paste(big.crop((0, 0, min(big.width, size[0]), min(big.height, size[1]))), (0, 0))
    return canvas


def main():
    import fpforge
    import fpstage
    ap = argparse.ArgumentParser()
    ap.add_argument('--spec', default=os.path.join(os.path.dirname(os.path.abspath(__file__)), 'specs', 'HELDMAP.json'))
    ap.add_argument('--out', required=True, help='the folder the two pictures go to (public/art)')
    ap.add_argument('--samples', type=int, default=128)
    args = ap.parse_args()
    spec = fpforge.load(args.spec)
    eye = fpforge.Eye(spec, args.samples)
    rec = spec['records'][0]
    x, y = rec['screen']
    rect = [x, y, rec['canvas'][0], SIZE[1] // GRID]   # the painting's whole height: the arms run on past its foot
    pose = fpforge.FIT['0:0']
    whole = eye.screen(pose, rec['part'], record=0, frame=0)
    # the hands alone, cut where the sheet lies nearer the eye: the layer the game lays over the ink. It is the whole
    # picture's own pixels where that render draws, so it lies over the sheet with no seam
    cover = eye.screen(pose, rec['part'], record=0, frame=0, only=HAND_MATS, under=('parchment',))[..., 3:] > 0
    shots = {'whole': whole, 'hands': np.where(cover, whole, 0).astype(whole.dtype)}
    for kind, shot in shots.items():
        path = os.path.join(args.out, NAMES[kind])
        picture(fpstage.crop(shot, rect)).save(path)
        print(f'the held map\'s {kind} picture -> {path}')


if __name__ == '__main__':
    main()
