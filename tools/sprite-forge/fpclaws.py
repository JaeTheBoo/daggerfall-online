"""The first-person forge's beast arm (WEAPON11.CIF, a werecreature's claws): the arm a lycanthrope strikes with, the
forge's own jointed hand (fphand.py) under a pelt instead of a glove, its forearm a shaggy fur sleeve, a long claw
past every finger's and the thumb's tip, its nail bed pink, and dark paw pads on the palm and the fingers, as
Daggerfall's palm shows them. Daggerfall draws the claws in the metal band, so they are grey, as a blade is.

The arm's space is fpmodel's: the elbow at the origin, the forearm up +Z to the wrist at WRIST, the back of the hand
+Y, a left hand's thumb toward -X."""
import math

import numpy as np

import fphand

CLAW_LEN = 0.055    # a claw past its finger's tip, at hand 1: Daggerfall's reach well past the fingers
CLAW_R = 0.0068     # its girth at the root: thick enough to read a pixel wide
CLAW_HOOK = 0.45    # how far it hooks toward the palm over its length, a share of its length
BED = 0.006         # the pink nail bed's reach back over the finger's tip
THUMB_CLAW = 0.85   # the thumb's claw against a finger's
FUR = 0.012         # how far the sleeve's tufts stand out, at sleeve 1
TUFTS = 9           # the tufts round the sleeve at one height


def _cone(a, way, hook, length, r0, n=10, rows=8):
    """A claw from `a` along `way`, bent `hook` (a unit vector across `way`) as it goes, tapering from `r0` to a point.
    (vertices, triangles)."""
    way = way / np.linalg.norm(way)
    side = np.cross(way, hook)
    side /= np.linalg.norm(side)
    up = np.cross(side, way)
    verts, tris = [], []
    for j in range(rows):
        t = j / (rows - 1)
        c = a + way * (length * t) + hook * (CLAW_HOOK * length * t * t)
        r = r0 * (1.0 - t) ** 0.8 + 1e-4
        for i in range(n):
            th = 2 * math.pi * i / n
            verts.append(c + side * (r * math.cos(th)) + up * (r * 0.8 * math.sin(th)))
    for j in range(rows - 1):
        for i in range(n):
            a0, a1 = j * n + i, j * n + (i + 1) % n
            b0, b1 = a0 + n, a1 + n
            tris += [(a0, b0, b1), (a0, b1, a1)]
    base = len(verts)
    verts.append(a)
    tris += [(base, (i + 1) % n, i) for i in range(n)]
    return np.array(verts), np.array(tris)


def _tip(i, long=1.0):
    """Finger `i`'s tip and its way, straight (fphand's rest), the finger `long` times its length."""
    a = fphand._knuckle(i)
    d = fphand._fan(fphand.FINGER_FAN[i])
    return a + d * sum(fphand.FINGER_LEN[i]) * long, d


def _blob(c, radii, axes, n=12, rows=7):
    """An ellipsoid at `c`, `radii` along `axes` (three unit vectors): (vertices, triangles)."""
    verts = []
    for j in range(rows + 1):
        ph = math.pi * j / rows
        for i in range(n):
            th = 2 * math.pi * i / n
            u = np.array((math.sin(ph) * math.cos(th), math.sin(ph) * math.sin(th), math.cos(ph)))
            verts.append(c + sum(u[a] * radii[a] * axes[a] for a in range(3)))
    tris = []
    for j in range(rows):
        for i in range(n):
            a0, a1 = j * n + i, j * n + (i + 1) % n
            tris += [(a0, a1 + n, a1), (a0, a0 + n, a1 + n)]
    return np.array(verts), np.array(tris)


PALM_PAD = (0.026, 0.0045, 0.019)   # the palm's pad's half width, depth and height, at hand 1
TOE_PAD = 0.0045                     # a finger's pads' depth


def pads(paw, long=1.0, slim=1.0, thumb=1.0):
    """The dark paw pads: one broad pad on the palm below the knuckles, flanked by two lobes, and a pad on the
    first and last joint of every finger and the thumb's tip, each on the palm's side, on fingers `long` times as long
    and `slim` times as thick and a thumb `thumb` times as thick. (vertices, triangles, material, piece) as `claws`."""
    ex, ey, ez = np.eye(3)
    palm_at = np.array((0.0, -0.0225, fphand.WRIST + 0.045))   # under the palm's skin, which lies at y -0.025
    out = [(*_blob(palm_at, PALM_PAD, (ex, ey, ez)), paw, 0)]
    for x in (1.0, -1.0):
        out.append((*_blob(palm_at + np.array((0.02 * x, 0.0015, 0.016)), (0.011, 0.004, 0.012), (ex, ey, ez)), paw, 0))
    for i in range(4):
        d = fphand._fan(fphand.FINGER_FAN[i])
        side = np.cross(d, ey)
        r = fphand.FINGER_R[i] * slim
        L = [x * long for x in fphand.FINGER_LEN[i]]
        for s, length in ((0.5 * L[0], 0.4 * L[0]), (L[0] + L[1] + 0.45 * L[2], 0.4 * L[2])):
            at = fphand._knuckle(i) + d * s - ey * (r * 0.8)
            out.append((*_blob(at, (r * 0.75, TOE_PAD, length), (side, ey, d)), paw, i + 1))
    way = fphand._unit(fphand.THUMB_WAY)
    Lm, Lp, Ld = fphand.THUMB_LEN
    tip = np.array(fphand.THUMB_ROOT) + np.array([0.0, 0.0, fphand.WRIST]) + way * (Lm + Lp + 0.5 * Ld)
    tr = fphand.THUMB_R[2] * thumb
    out.append((*_blob(tip - ey * tr * 0.8, (tr * 0.7, TOE_PAD, 0.4 * Ld),
                       (np.cross(way, ey) / np.linalg.norm(np.cross(way, ey)), ey, way)), paw, 0))
    return out


def claws(k, r, cuff_z, claw=2, bed=3, paw=None, long=1.0, slim=1.0, thumb=1.0):
    """The claws and their nail beds as fparm.arm's `armour` lays them on the hand grown `k`, and the paw pads with
    `paw`: (vertices, triangles, material index, the hand's piece each rides). `claw`, `bed`, `paw`: their materials'
    indices among the weapon's. `long`, `slim`, `thumb`: the hand's own (fparm.arm's `fingers`, `slim`, `thumb`), so
    each claw stands on its finger's tip."""
    wrist = np.array([0.0, 0.0, fphand.WRIST])
    palm = np.array([0.0, -1.0, 0.0])   # the palm's side: a claw hooks toward it
    out = []
    for i in range(4):
        tip, d = _tip(i, long)
        root = tip - d * 0.004
        v, t = _cone(root, d, palm, CLAW_LEN, CLAW_R * (1.0 if i < 3 else 0.85))
        out.append((wrist + (v - wrist) * k, t, claw, i + 1))
        bv, bt = _cone(tip - d * BED, d, palm, BED + 0.002, fphand.FINGER_R[i] * slim * 0.72, n=10, rows=4)
        out.append((wrist + (bv - wrist) * k, bt, bed, i + 1))
    Lm, Lp, Ld = fphand.THUMB_LEN
    way = fphand._unit(fphand.THUMB_WAY)
    ttip = np.array(fphand.THUMB_ROOT) + np.array([0.0, 0.0, fphand.WRIST]) + way * (Lm + Lp + Ld)
    v, t = _cone(ttip - way * 0.004, way, palm, CLAW_LEN * THUMB_CLAW, CLAW_R)
    out.append((wrist + (v - wrist) * k, t, claw, 0))
    for v, t, m, piece in (pads(paw, long, slim, thumb) if paw is not None else ()):
        out.append((wrist + (v - wrist) * k, t, m, piece))
    return out


def fur_sleeve(k, r, cuff_z):
    """The forearm's pelt from the elbow into the hand's at the wrist: thicker than a sleeve, its outline broken by
    tufts standing out of it, longest on the back of the arm (+Y), where Daggerfall's claws draw the fur spiky."""
    from fpmodel import _axis_loft
    z = np.linspace(0.0, cuff_z + 0.012 * k, 64)
    t = z / fphand.WRIST
    rad = (0.056 - 0.014 * t) * r

    def tufts(i, th):
        back = 0.5 + 0.5 * np.sin(th)   # the back of the arm takes the longest
        wave = np.maximum(0.0, np.sin(TUFTS * th + 7.0 * z[i] + 1.3 * math.sin(31.0 * z[i]))) ** 3
        return (FUR / max(rad[i], 1e-6)) * (0.35 + 0.65 * back) * wave * min(1.0, (cuff_z - z[i]) / 0.03 + 0.2)
    return _axis_loft(z, rad, rad * 0.9, caps=(True, False), n=48, swell=tufts)
