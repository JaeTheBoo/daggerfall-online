"""The shop's mount looks as geometry on the Courser: each look's own pieces, cut from the body's own surface as the
tack is (tack.py) and skinned to the hide under them, so they ride every stride the hide rides. The forge wears them
(horse.py `Courser.look_objects`), each look a layer of its own under a rider (riding.py `LOOK_LAYERS`); `--bake`
writes them for the game's 3D horse.

    python -I tools/sprite-forge/barding.py --bake src/assets/horse

- warhorse: Daedric plate barding in black over a red glow that shows through its seams: a chanfron down the face, a
  crinet of lames along the crest, a peytral over the chest and a crupper over the rump, with horns on the chanfron.
- automaton: Dwemer brass plates over the neck, chest, flanks and rump, rivets along their edges, a joint ring at
  each knee and hock and a blue core on the chest, a blue glow showing between the plates.
- spectral: cold wisps trailing back from the crest, the tail and the fetlocks.
- dawnfire: tongues of flame up off the crest and along the tail, and a ring of fire round each coronet.

A piece's UV points into the swatches (`SWATCHES`): u its stripe, v along the piece (a flame's root to its tip). The
picture's alpha says how much a texel glows (255 none, 0 all), which the game's character pass and the forge both
read. Pure: numpy alone."""
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import horse  # noqa: E402
import tack  # noqa: E402

LOOKS = ('warhorse', 'spectral', 'dawnfire', 'automaton')
# each swatch: its colour at a piece's root and at its tip (sRGB), how much it glows (0..1) and whether it is metal
SWATCHES = {
    'daedric': ((30, 22, 26), (30, 22, 26), 0.0, True),
    'daedricrim': ((70, 30, 30), (70, 30, 30), 0.0, True),
    'ember': ((170, 18, 6), (240, 64, 20), 0.65, False),
    'brass': ((178, 128, 58), (178, 128, 58), 0.0, True),
    'bronze': ((104, 70, 38), (104, 70, 38), 0.0, True),
    'rivet': ((222, 186, 104), (222, 186, 104), 0.0, True),
    'aether': ((40, 150, 255), (150, 230, 255), 0.9, False),
    'wisp': ((110, 170, 230), (200, 236, 255), 0.6, False),
    'flame': ((210, 60, 8), (255, 236, 150), 0.95, False),
}
STRIPE = (16, 32)   # a stripe's width and height in the picture
LIFT = 0.006


def body():
    return tack.body_mesh()


def skin_near(pos):
    """Each point's bones and weights: the body vertex nearest it, its own four, so a plate bends as the hide does."""
    b = horse.bake()
    m = next(x for x in b['meshes'] if x['part'] == 'body')
    p = np.array(m['positions'], dtype=np.float64).reshape(-1, 3)
    j = np.array(m['joints'], dtype=np.int64).reshape(-1, 4)
    w = np.array(m['weights'], dtype=np.float64).reshape(-1, 4)
    near = np.argmin(((pos[:, None, :] - p[None, :, :]) ** 2).sum(axis=2), axis=1)
    return j[near], w[near]


def part(name, material, pos, tris, v=None):
    """A piece skinned to the hide under it, `v` each point's place along it (0 its root, 1 its tip)."""
    pos = np.asarray(pos, dtype=np.float64)
    j, w = skin_near(pos)
    pc = tack.piece(name, material, pos, tris, j, w)
    pc['v'] = np.zeros(len(pos)) if v is None else np.asarray(v, dtype=np.float64)
    return pc


def shell_rows(origins, normals, pick, lift, k=13, keep=None):
    """Rows over the body, one a cross-section through each origin square to its normal: the section's points `pick`
    keeps (a function of the chain's points, answering a mask), resampled to `k`, lifted `lift` off the hide. Gives
    (points, outward normals) a row."""
    p, t, n = body()
    rows, nrms = [], []
    for o, nv in zip(origins, normals):
        chains = tack.section(p, t, n, np.asarray(o, dtype=np.float64), nv, keep)
        if not chains:
            continue
        chain = max(chains, key=len)
        q = np.array([c[0] for c in chain])
        mask = pick(q)
        kept = [c for c, m in zip(chain, mask) if m]
        if len(kept) < 3:
            continue
        nv = np.asarray(nv, dtype=np.float64) / np.linalg.norm(nv)
        centre = q.mean(axis=0)
        u = np.array([1.0, 0.0, 0.0]) - nv * nv[0]
        u = u / np.linalg.norm(u) if np.linalg.norm(u) > 1e-6 else np.array([0.0, 1.0, 0.0])
        w = np.cross(nv, u)
        mid = np.mean([c[0] for c in kept], axis=0) - centre
        a0 = math.atan2(mid @ w, mid @ u)

        def angle(c):   # round the section from the arc's middle, so a kept arc is in order whatever its span
            d = c[0] - centre
            return (math.atan2(d @ w, d @ u) - a0 + math.pi) % (2 * math.pi) - math.pi
        kept.sort(key=angle)
        pts, nr = tack.resample(kept, k)
        rows.append(pts + nr * lift)
        nrms.append(nr)
    return np.array(rows), np.array(nrms)


def plate(name, material, rows, nrms, thick=0.008):
    """A plate through `rows` (the hide's side), `thick` deep."""
    return part(name, material, *tack.solid(rows + nrms * thick, rows))


def lames(name, material, rows, nrms, per=3, thick=0.008, gap=0.35):
    """`rows` cut into lames of `per` rows each, a gap between each two (`gap` of a row's step), each a plate of its own,
    the next lame lapping the one before it a little higher off the hide."""
    out = []
    for i, k0 in enumerate(range(0, len(rows) - 1, per)):
        k1 = min(len(rows), k0 + per + 1)
        r, nr = rows[k0:k1].copy(), nrms[k0:k1]
        if len(r) < 2:
            break
        r[0] += (r[1] - r[0]) * gap / 2
        r[-1] -= (r[-1] - r[-2]) * gap / 2
        out.append(plate(f'{name}_{i}', material, r + nr * (0.002 * (i % 2)), nr, thick))
    return out


def under(name, material, rows, nrms):
    """The glow under a plate's seams: a sheet on the hide the plates' gaps show."""
    return part(name, material, *tack.sheet(rows - nrms * 0.003))


def neck_path(n):
    """Points up the neck's crest axis, withers to poll, and the axis' way there."""
    a, b = np.array([0.0, 0.55, 1.28]), np.array([0.0, 1.1, 1.72])
    way = (b - a) / np.linalg.norm(b - a)
    return [a + (b - a) * s for s in np.linspace(0.0, 1.0, n)], way


def neck_rows(lift, top_share=0.55, n=13, k=13):
    """The neck's top `top_share` of each section, withers to poll."""
    p, t, _ = body()
    keep = ((p[t][:, :, 1] > 0.4) & (p[t][:, :, 1] < 1.25)).all(axis=1)
    origins, way = neck_path(n)

    def pick(q):
        z = q[:, 2]
        return z >= z.max() - (z.max() - z.min()) * top_share
    return shell_rows(origins, [way] * len(origins), pick, lift, k, keep)


def face_rows(lift, n=9, k=11):
    """The face's front, from the brow to above the nostrils: the head's sections' upper half."""
    p, t, _ = body()
    keep = (p[t][:, :, 1] > 1.12).all(axis=1)
    a, b = np.array([0.0, 1.2, 1.78]), np.array([0.0, 1.47, 1.52])
    way = (b - a) / np.linalg.norm(b - a)

    def pick(q):
        z = q[:, 2]
        return z >= z.max() - (z.max() - z.min()) * 0.45
    return shell_rows([a + (b - a) * s for s in np.linspace(0, 1, n)], [way] * n, pick, lift, k, keep)


def chest_rows(lift, n=9, k=13):
    """The chest's front from the neck's foot down between the forelegs: horizontal sections' front half."""
    p, t, _ = body()
    keep = (p[t][:, :, 1] > 0.35).all(axis=1) & (p[t][:, :, 2] > 0.95).all(axis=1) & (p[t][:, :, 2] < 1.5).all(axis=1)

    def pick(q):
        return q[:, 1] >= q[:, 1].max() - 0.16
    origins = [np.array([0.0, 0.7, z]) for z in np.linspace(1.42, 1.02, n)]
    return shell_rows(origins, [np.array([0.0, 0.0, 1.0])] * n, pick, lift, k, keep)


def rump_rows(lift, y0=-0.42, y1=-0.8, drop=0.42, n=9, k=15):
    """Over the croup and down its sides, from behind the saddlebags to the buttocks."""
    p, t, _ = body()

    def pick(q):
        return q[:, 2] >= q[:, 2].max() - drop
    origins = [np.array([0.0, y, 0.0]) for y in np.linspace(y0, y1, n)]
    return shell_rows(origins, [np.array([0.0, 1.0, 0.0])] * n, pick, lift, k)


def flank_rows(lift, side, y0=0.38, y1=-0.12, n=7, k=9):
    """A flank's plate under the saddle's flap, its top below the flap's foot."""
    p, t, _ = body()

    def pick(q):
        return (q[:, 0] * side > 0.12) & (q[:, 2] < 1.32) & (q[:, 2] > 1.0)
    origins = [np.array([0.0, y, 0.0]) for y in np.linspace(y0, y1, n)]
    return shell_rows(origins, [np.array([0.0, 1.0, 0.0])] * n, pick, lift, k)


def horn(name, material, base, way, length, radius, m=8):
    """A horn swept back from `base` along `way`, curving up, tapering to a point."""
    way = np.asarray(way, dtype=np.float64) / np.linalg.norm(way)
    s = np.linspace(0.0, 1.0, 9)
    pts = base[None, :] + way[None, :] * (length * s[:, None]) + np.array([0.0, 0.0, 1.0]) * (0.35 * length * s ** 2)[:, None]
    pos, tris = tack.tube(pts, radius, m)
    r = (1 - s * 0.92)
    centre = np.repeat(pts, m, axis=0)
    pos = centre + (pos - centre) * np.repeat(r, m)[:, None]
    return part(name, material, pos, tris, np.repeat(s, m))


def tongue(name, material, root, way, length, radius, wave=0.0, m=6, seed=0):
    """A tapering tongue of flame or a wisp from `root` along `way`, waving `wave` metres across as it rises."""
    rng = np.random.default_rng(seed)
    way = np.asarray(way, dtype=np.float64) / np.linalg.norm(way)
    across = np.cross(way, [1.0, 0.0, 0.0])
    if np.linalg.norm(across) < 1e-6:
        across = np.array([0.0, 1.0, 0.0])
    across /= np.linalg.norm(across)
    s = np.linspace(0.0, 1.0, 8)
    phase = rng.uniform(0, 2 * math.pi)
    pts = root[None, :] + way[None, :] * (length * s[:, None]) \
        + across[None, :] * (wave * np.sin(phase + s * 2.6 * math.pi) * s)[:, None]
    pos, tris = tack.tube(pts, radius, m)
    centre = np.repeat(pts, m, axis=0)
    r = np.repeat(np.sin(math.pi * np.clip(s * 0.85 + 0.15, 0, 1)) * (1 - s) ** 0.6 + 0.05, m)
    pos = centre + (pos - centre) * r[:, None]
    return part(name, material, pos, tris, np.repeat(s, m))


def crest_points(n):
    """Points along the mane's crest, withers to poll, on the hide's top."""
    rows, nrms = neck_rows(0.0, top_share=0.08, n=n, k=3)
    return rows[:, 1], nrms[:, 1]


def tail_points(n):
    """Points down the tail's dock and hair, as the bake's cards hang it at rest."""
    b = horse.bake()
    cards = next(m for m in b['meshes'] if m['alpha'])
    p = np.array(cards['positions'], dtype=np.float64).reshape(-1, 3)
    tail = p[p[:, 1] < -0.6]
    if not len(tail):
        return np.zeros((0, 3))
    order = np.argsort(-tail[:, 2])
    tail = tail[order]
    picks = np.linspace(0, len(tail) - 1, n).astype(int)
    return tail[picks]


def coronets():
    """Each hoof's coronet: the ring round the leg at the hooves' crown (horseModel.js horseHide's crown)."""
    b = horse.bake()
    p, _, _ = body()
    out = []
    for bone in b['bones']:
        if 'Hoof' not in bone['name']:
            continue
        x, y, z = bone['bind'][12], bone['bind'][13], bone['bind'][14]
        near = p[(np.abs(p[:, 2] - 0.09) < 0.03) & (np.hypot(p[:, 0] - x, p[:, 1] - y) < 0.12)]
        c = near.mean(axis=0) if len(near) else np.array([x, y, 0.09])
        r = np.hypot(near[:, 0] - c[0], near[:, 1] - c[1]).max() if len(near) else 0.05
        out.append((c, r))
    return out


def warhorse():
    out = []
    rows, nrms = neck_rows(LIFT + 0.006, top_share=0.62)
    out.append(under('crinet_glow', 'ember', rows, nrms))
    out += lames('crinet', 'daedric', rows, nrms, per=2, thick=0.012, gap=0.3)
    rows, nrms = face_rows(LIFT + 0.006)
    out += lames('chanfron', 'daedric', rows, nrms, per=4, thick=0.01, gap=0.7)
    brow = rows[1][len(rows[1]) // 2]
    for i, side in enumerate((1.0, -1.0)):
        out.append(horn(f'horn_{i}', 'daedricrim', brow + np.array([side * 0.05, -0.02, 0.02]),
                        [side * 0.5, -1.0, 0.25], 0.2, 0.026))
    rows, nrms = chest_rows(LIFT + 0.006)
    out.append(under('peytral_glow', 'ember', rows, nrms))
    out += lames('peytral', 'daedric', rows, nrms, per=3, thick=0.012, gap=0.3)
    rows, nrms = rump_rows(LIFT + 0.008)
    out.append(under('crupper_glow', 'ember', rows, nrms))
    out += lames('crupper', 'daedric', rows, nrms, per=2, thick=0.012, gap=0.3)
    return out


def automaton():
    out = []
    for name, (rows, nrms), per in (('neck', neck_rows(LIFT + 0.006, top_share=0.75), 2),
                                    ('chest', chest_rows(LIFT + 0.006), 4),
                                    ('rump', rump_rows(LIFT + 0.008, drop=0.5), 3),
                                    ('flankL', flank_rows(LIFT + 0.006, 1.0), 3),
                                    ('flankR', flank_rows(LIFT + 0.006, -1.0), 3)):
        if len(rows) < 2:
            continue
        out.append(under(f'{name}_glow', 'aether', rows, nrms))
        made = lames(name, 'brass', rows, nrms, per=per, thick=0.01, gap=0.42)
        out += made
        for i, k0 in enumerate(range(0, len(rows) - 1, per)):   # rivets along each lame's leading edge
            edge = rows[min(len(rows) - 1, k0)] + nrms[min(len(rows) - 1, k0)] * 0.012
            for j in range(2, edge.shape[0] - 2, 4):
                out.append(part(f'{name}_rivet_{i}_{j}', 'rivet', *tack.box(edge[j], (0.014, 0.014, 0.014), 0.006, 1)))
    b = horse.bake()
    for bone in b['bones']:   # a joint ring at each knee and hock
        if not any(k in bone['name'] for k in ('Cannon',)):
            continue
        c = np.array(bone['bind'][12:15])
        out.append(part(f'joint_{bone["name"]}', 'bronze', *tack.ring(c, [1.0, 0.0, 0.0], 0.055, 0.016, 16, 6)))
        out.append(part(f'jointcore_{bone["name"]}', 'aether',
                        *tack.ring(c + np.array([0.0, 0.0, 0.0]), [1.0, 0.0, 0.0], 0.032, 0.008, 12, 5)))
    rows, nrms = chest_rows(LIFT + 0.024)
    mid = rows[len(rows) // 3][rows.shape[1] // 2]
    out.append(part('core', 'aether', *tack.ring(mid, nrms[len(rows) // 3][rows.shape[1] // 2], 0.04, 0.012, 16, 6)))
    out.append(part('core_bezel', 'bronze', *tack.ring(mid, nrms[len(rows) // 3][rows.shape[1] // 2], 0.06, 0.012, 16, 6)))
    return out


def spectral():
    out = []
    pts, nrms = crest_points(12)
    for i, (p, n) in enumerate(zip(pts, nrms)):
        out.append(tongue(f'wisp_crest_{i}', 'wisp', p + n * 0.01, n * 0.5 + np.array([0.0, -1.0, 0.25]),
                          0.32, 0.034, 0.06, seed=i))
    for i, p in enumerate(tail_points(8)):
        out.append(tongue(f'wisp_tail_{i}', 'wisp', p, [0.0, -1.0, -0.4 - 0.1 * i], 0.3, 0.034, 0.06, seed=40 + i))
    for i, (c, r) in enumerate(coronets()):
        for k in range(3):
            a = 2 * math.pi * k / 3 + i
            root = c + np.array([math.cos(a) * r, math.sin(a) * r, 0.02])
            out.append(tongue(f'wisp_hoof_{i}_{k}', 'wisp', root, [math.cos(a) * 0.3, -1.0, 0.5], 0.2, 0.022, 0.03,
                              seed=80 + i * 3 + k))
    return out


def dawnfire():
    out = []
    pts, nrms = crest_points(14)
    for i, (p, n) in enumerate(zip(pts, nrms)):
        out.append(tongue(f'flame_crest_{i}', 'flame', p + n * 0.005, n + np.array([0.0, -0.45, 0.0]),
                          0.2 + 0.06 * math.sin(i * 1.7), 0.026, 0.03, seed=i))
    for i, p in enumerate(tail_points(9)):
        out.append(tongue(f'flame_tail_{i}', 'flame', p, [0.0, -0.6, 0.6 - 0.12 * i], 0.18, 0.026, 0.03, seed=30 + i))
    for i, (c, r) in enumerate(coronets()):
        out.append(part(f'coronet_{i}', 'flame', *tack.ring(c + np.array([0.0, 0.0, 0.01]), [0.0, 0.0, 1.0],
                                                           r + 0.01, 0.012, 16, 5)))
    return out


BUILD = {'warhorse': warhorse, 'spectral': spectral, 'dawnfire': dawnfire, 'automaton': automaton}


def pieces(look):
    """Every piece of mount look `look`."""
    return BUILD[look]()


def swatch_uv(material, v):
    """A point's UV in the swatches: its stripe across, its place along the piece down it (v up from the foot)."""
    names = list(SWATCHES)
    u = (names.index(material) + 0.5) / len(names)
    return np.stack([np.full(len(v), u), 0.03 + 0.94 * np.asarray(v)], axis=1)


def swatch_picture():
    """The swatches: a stripe each, its colour from its root (the picture's foot) to its tip, its alpha 255 less its
    glow."""
    names = list(SWATCHES)
    w, h = STRIPE
    img = np.zeros((h, w * len(names), 4), np.uint8)
    for i, n in enumerate(names):
        root, tip, glow, _ = SWATCHES[n]
        for y in range(h):
            s = 1.0 - (y + 0.5) / h   # the foot is the root
            img[y, i * w:(i + 1) * w, :3] = np.round(np.array(root) + (np.array(tip) - np.array(root)) * s)
            img[y, i * w:(i + 1) * w, 3] = round(255 * (1 - glow))
    return img


def _short(values):
    """Numbers as the bake writes them: a whole one without its point, so the file stays small."""
    return [int(v) if v == int(v) else v for v in values]


def bake_mesh(look, made):
    """A look's pieces as one mesh of the game's bake, its UVs into the swatches."""
    pos, nrm, uv, jj, ww, idx = [], [], [], [], [], []
    base = 0
    for pc in made:
        p, t = pc['positions'], pc['triangles']
        normals = np.zeros_like(p)
        a, b, c = p[t[:, 0]], p[t[:, 1]], p[t[:, 2]]
        fn = np.cross(b - a, c - a)
        for k in range(3):
            np.add.at(normals, t[:, k], fn)
        normals /= np.maximum(np.linalg.norm(normals, axis=1, keepdims=True), 1e-9)
        pos.append(p)
        nrm.append(normals)
        uv.append(swatch_uv(pc['material'], pc['v']))
        jj.append(pc['joints'])
        ww.append(pc['weights'])
        idx.append(t + base)
        base += len(p)
    return {'part': f'look_{look}', 'texture': 'barding', 'alpha': False,
            'positions': _short(np.round(np.concatenate(pos), 3).ravel().tolist()),
            'normals': _short(np.round(np.concatenate(nrm), 2).ravel().tolist()),
            'uvs': _short(np.round(np.concatenate(uv), 3).ravel().tolist()),
            'joints': np.concatenate(jj).ravel().tolist(),
            'weights': _short(np.round(np.concatenate(ww), 2).ravel().tolist()),
            'indices': np.concatenate(idx).ravel().tolist()}


def bake_barding(out_dir):
    """The looks as the game's 3D horse reads them: `barding.json`, a mesh a look skinned to the bake's bones, and
    `barding.png`, the swatches."""
    from PIL import Image
    meshes = [bake_mesh(look, pieces(look)) for look in LOOKS]
    with open(os.path.join(out_dir, 'barding.json'), 'w') as fh:
        json.dump({'barding': 1, 'looks': list(LOOKS), 'swatches': list(SWATCHES), 'meshes': meshes}, fh,
                  separators=(',', ':'))
        fh.write('\n')
    Image.fromarray(swatch_picture()).save(os.path.join(out_dir, 'barding.png'), optimize=True)
    return {m['part']: len(m['positions']) // 3 for m in meshes}


if __name__ == '__main__':
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument('--bake', required=True, help='the folder the game reads the horse from')
    args = ap.parse_args()
    print(bake_barding(args.bake))
