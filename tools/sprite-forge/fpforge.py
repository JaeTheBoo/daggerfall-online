"""DFO first-person forge: render a first-person weapon archive from the forge's own weapon, seen by the player's eye.

    python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/WEAPON04.json --out <dir> [--records 0,6]

Needs Blender as a Python module (`pip install bpy==5.2.3`, Python 3.13). Each frame is rendered over the whole
320 x 200 screen and cut to its record's canvas where the game draws that record (the spec's `screen`). A record with
`mirror` is another record's screen flipped, as Daggerfall's own is. Writes `<archive>_<record>-<frame>.png`; `--work`
writes the whole screens instead. Metal comes out grey and nothing else does: the game reads grey as the metal the
dye recolours (src/combat/forgeFrames.js)."""
import argparse
import json
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402

import fpmodel  # noqa: E402
import fpstage  # noqa: E402

# a material's class in the reference (reference.mjs): 5 the metal band, else 1
CLASSES = {'blade': 5, 'head': 5, 'spike': 5}
FIT = {}     # '<record>:<frame>' -> the frame's pose (fpstage.pose_matrix's)
GRADE = {}   # material -> {'lum': [its brightness at GRADE_AT shares, the reference's]} (fpcolour.py)


def load(spec_path):
    """The spec and every table beside it laid on: shape, poses, grade, lights."""
    spec = json.load(open(spec_path))
    base = spec_path[:-len('.json')]
    fpmodel.load_shape(base + '-shape.json')
    FIT.clear()
    if os.path.exists(base + '-fit.json'):
        FIT.update(json.load(open(base + '-fit.json')))
    GRADE.clear()
    if os.path.exists(base + '-grade.json'):
        GRADE.update(json.load(open(base + '-grade.json')))
    fpstage.load_light(base + '-light.json')
    return spec


def rect(rec):
    return [*rec['screen'], *rec['canvas']]


def write_table(path, table):
    """A table of frames, one line a frame, numbers rounded."""
    def rnd(v):
        if isinstance(v, dict):
            return {k: rnd(x) for k, x in v.items()}
        if isinstance(v, list):
            return [rnd(x) for x in v]
        return round(v, 3) if isinstance(v, float) else v
    keys = sorted(table, key=lambda k: tuple(int(n) for n in k.split(':')))
    rows = ',\n'.join(f'  {json.dumps(k)}: {json.dumps(rnd(table[k]))}' for k in keys)
    with open(path, 'w') as fh:
        fh.write('{\n' + rows + '\n}\n')


class Eye:
    """The weapon before the eye, in Blender, and the fitter's raster of the same weapon for its material map."""

    def __init__(self, spec, samples=64):
        import bpy
        bpy.ops.wm.read_factory_settings(use_empty=True)
        fpstage.setup(fpmodel.SHAPE, samples)
        self.weapon = spec['weapon']
        self.M = fpmodel.palette()
        self.ob = fpmodel.build(self.weapon, self.M)
        self.names = list(fpmodel.WEAPONS[self.weapon][1])
        self.ids = fpmodel.triangles(self.weapon, {n: k + 1 for k, n in enumerate(self.names)})
        self.tmp = os.path.join(tempfile.mkdtemp(), 'f.png')

    def matrix(self, pose):
        S = fpmodel.SHAPE
        M, _ = fpstage.pose_matrix(pose, S, fpmodel.length(self.weapon))
        return np.diag([1.0, 1.0, S['aspect'], 1.0]) @ M   # the screen's pixel aspect, laid on the scene

    def id_map(self, pose):
        """Each pixel's material (its index in `names`, from 1; 0 none), by the fitter's raster."""
        v, t, c = self.ids
        M, _ = fpstage.pose_matrix(pose, fpmodel.SHAPE, fpmodel.length(self.weapon))
        P = v @ M[:3, :3].T + M[:3, 3]
        tri = fpstage.raster(*fpstage.project(P, fpmodel.SHAPE), t)
        return np.where(tri >= 0, c[np.maximum(tri, 0)], 0)

    def screen(self, pose, raw=False):
        """The whole screen with the weapon at `pose`, graded (or `raw`, as rendered): (h, w, 4) uint8."""
        from mathutils import Matrix
        import stage
        self.ob.matrix_world = Matrix(self.matrix(pose).tolist())
        work = stage.render_rgba(self.tmp)
        return work if raw else finish(work, self.id_map(pose), self.names)


GRADE_AT = (1, 10, 25, 50, 75, 90, 99)


def finish(work, ids, names):
    """Each material's pixels through its grade. A metal's come out grey, its brightness mapped onto the reference's;
    every other material's keep their hue and are never quite grey."""
    out = work.copy()
    on = work[..., 3] > 0
    if (on & (ids == 0)).any():   # a pixel the render covers and the raster misses by a hair: its nearest material's
        from scipy import ndimage as ndi
        _, (iy, ix) = ndi.distance_transform_edt(ids == 0, return_indices=True)
        ids = ids[iy, ix]
    rgb = work[..., :3].astype(np.float64)
    lum = rgb.mean(axis=2)
    for k, n in enumerate(names):
        m = on & (ids == k + 1)
        if not m.any():
            continue
        g = GRADE.get(n)
        if CLASSES.get(n) == 5:
            want = np.interp(lum[m], *g['lum']) if g else lum[m]
            out[m, :3] = np.clip(np.round(want), 0, 255).astype(np.uint8)[:, None]
            continue
        if g:
            want = np.interp(lum[m], *g['lum'])
            out[m, :3] = np.clip(np.round(rgb[m] * (want / np.maximum(lum[m], 1.0))[:, None]), 0, 255).astype(np.uint8)
        px = out[m, :3].astype(np.int16)
        grey = (px[:, 0] == px[:, 1]) & (px[:, 1] == px[:, 2])
        px[grey, 0] = np.where(px[grey, 0] < 255, px[grey, 0] + 1, 254)   # not metal: never grey
        out[m, :3] = px.astype(np.uint8)
    return out


def screens(eye, spec, records=None):
    """Every frame's whole screen, by record: a mirrored record is its source's flipped."""
    out = {}

    def of(r):
        if r in out:
            return out[r]
        rec = spec['records'][r]
        if 'mirror' in rec:
            out[r] = [s[:, ::-1].copy() for s in of(rec['mirror'])]
        else:
            out[r] = [eye.screen(FIT[f'{r}:{f}']) for f in range(rec['frames'])]
        return out[r]
    for r in range(len(spec['records'])):
        if records is None or r in records:
            of(r)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--spec', required=True)
    ap.add_argument('--out', required=True)
    ap.add_argument('--records', default='')
    ap.add_argument('--work', action='store_true', help='write the whole screens')
    ap.add_argument('--samples', type=int, default=64)
    args = ap.parse_args(sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:])
    spec = load(args.spec)
    eye = Eye(spec, args.samples)
    only = {int(r) for r in args.records.split(',') if r != ''} or None
    os.makedirs(args.out, exist_ok=True)
    import stage
    n = 0
    for r, frames in sorted(screens(eye, spec, only).items()):
        if only and r not in only:
            continue
        rec = spec['records'][r]
        for f, scr in enumerate(frames):
            name = f"{spec['archive']}_{r}-{f}.png"
            pic = scr if args.work else fpstage.crop(scr, rect(rec))
            stage.write_png(os.path.join(args.out, name), pic)
            n += 1
    print(f'forged {n} frames into {args.out}')


if __name__ == '__main__':
    main()
