"""The first-person forge's arm: the one arm every first-person picture with a hand in it wears, the punches
(WEAPON10.CIF's fists) and the climbing hands alike. Its look is its garments: one covers the forearm (the arm's
layer), one the hand (the hand's layer). An outfit names a garment for each layer; armour is a garment more, so a
gauntlet or a vambrace swaps without touching the rest. Under them is fphand.py's jointed hand. A right arm is the left
one mirrored.

The arm's space is fpmodel's: the elbow at the origin, the forearm up +Z to the wrist at WRIST, the back of the hand
+Y, a left hand's thumb toward -X."""
import numpy as np

import fphand

WRIST = fphand.WRIST
LAYERS = ('arm', 'hand')           # drawn in this order: the hand's garment over the arm's
OUTFIT = ('linen', 'gauntlet')     # what the arm wears unless armour says otherwise


def _sleeve(k, r, cuff_z):
    """A linen sleeve from the elbow to inside the cuff: loose toward the elbow, close at the wrist, creased slantwise
    as cloth creases, the creases deeper and closer where it bunches into the cuff."""
    from fpmodel import _axis_loft
    z = np.linspace(0.0, cuff_z + 0.02 * k, 64)
    t = z / WRIST
    rad = (0.052 - 0.032 * t) * r
    bunch = np.clip((z - (cuff_z - 0.09)) / 0.09, 0.0, 1.0)
    gather = np.clip((cuff_z - 0.004 - z) / 0.016, 0.0, 1.0)   # drawn smooth into the cuff, never through it
    return _axis_loft(z, rad, rad * 0.88, caps=(True, False), n=48,
                      swell=lambda i, th: gather[i] * _creases(z[i], th, bunch[i]))


# a sleeve's creases: (along, slant, phase, weight) - along in radians a metre, slant how far a crease climbs (radians
# of `along`) a radian round from the sleeve's top
_CREASES = ((150.0, 2.4, 0.3, 1.0), (118.0, 1.8, 2.1, 0.5), (210.0, 3.0, 4.0, 0.25))


def _creases(z, th, bunch):
    """Creases: sharp valleys, broad ridges between, in chevrons down the sleeve as a sleeve pushed up the arm
    buckles, their points on its top (+Y, the back of the hand's side), and a slow drape under them."""
    off = np.abs((th - np.pi / 2 + np.pi) % (2 * np.pi) - np.pi)   # round from the top, either way
    wave = sum(w * (2.0 * np.abs(np.sin(a * z + m * off + p)) ** 0.6 - 1.0) for a, m, p, w in _CREASES)
    wave /= sum(w for *_, w in _CREASES)
    return (0.12 + 0.08 * bunch) * wave + 0.03 * np.sin(z * 14.0 + 0.9 * np.cos(th))


def _gauntlet(k, r, cuff_z, lip, c):
    """A leather gauntlet's cuff: flaring from the wrist over the sleeve, wrinkled where it bunches at the wrist, its
    mouth a rolled rim drawn in onto the sleeve. The hand inside it is fphand's, gloved."""
    from fpmodel import _axis_loft
    # its profile from the rim to the hand: (height over the rim, across, deep), at hand 1 and cuff 1: the cuff's length
    # is its own (`c`), the wrist and the hand's the hand's
    snug = (lip * 1.1 / k, lip * 0.97 / k)   # its mouth closes on the sleeve: no hole shows
    prof = np.array([(-0.004, lip * 1.02 / k, lip * 0.9 / k), (-0.001, *snug), (0.004, snug[0] + 0.006, snug[1] + 0.005),
                     (0.012, 0.042, 0.035), (0.03, 0.04, 0.032), (0.055, 0.037, 0.028), (0.07, 0.036, 0.027),
                     (0.08, 0.033, 0.024), (0.088, 0.028, 0.019)])   # its top tucked inside the wrist: no seam
    gz = np.linspace(prof[0, 0], prof[-1, 0], 30)
    ga = np.interp(gz, prof[:, 0], prof[:, 1]) * k
    gb = np.interp(gz, prof[:, 0], prof[:, 2]) * k
    gz = cuff_z + np.minimum(gz, 0.08) * c + np.maximum(gz - 0.08, 0.0) * k
    bunch = np.clip((gz - cuff_z - 0.02 * c) / (0.06 * c), 0.0, 1.0)   # its wrinkles bunch toward the wrist
    return _axis_loft(gz, ga, gb, n=40, swell=lambda i, th: bunch[i] * _wrinkles(gz[i], th))


def _wrinkles(z, th):
    """A gauntlet's cuff wrinkles: creases ringing it, a little slanted, sharp in their valleys and broad between, as
    leather bunches at a bent wrist."""
    ring = 2.0 * np.abs(np.sin(z * 200.0 + 0.6 * np.cos(th) + 0.4 * np.sin(2 * th))) ** 0.6 - 1.0
    return 0.035 * ring + 0.012 * np.sin(z * 520.0 + th)


# each garment: the layer it covers and the material it is drawn in
GARMENTS = {
    'linen': {'layer': 'arm', 'mat': 'linen'},
    'gauntlet': {'layer': 'hand', 'mat': 'gauntlet'},
}


def mats(outfit=OUTFIT):
    """An outfit's materials, in the order its pieces' material indices count them."""
    return tuple(GARMENTS[g]['mat'] for g in outfit)


_RIGS = {}   # (side, hand size, vertices) -> the arm's rig, made with its mesh


def arm(k, r, side='L', outfit=OUTFIT, cuff=None):
    """The arm in `outfit`, its hand grown `k`, its sleeve `r`, its gauntlet's cuff `cuff` long (by default as the hand):
    (vertices, triangles, material index a triangle), its fingers straight (`posed` bends them). A right arm is the
    left mirrored, its faces turned to keep facing out."""
    from fpmodel import _join
    c = k if cuff is None else cuff
    cuff_z = WRIST - 0.08 * c   # where the hand's garment opens over the arm's
    lip = (0.052 - 0.032 * cuff_z / WRIST) * r
    wrist = np.array([0.0, 0.0, WRIST])
    out, piece = [], []
    for g in outfit:
        layer, m = GARMENTS[g]['layer'], outfit.index(g)
        if layer == 'arm':
            v, t = _sleeve(k, r, cuff_z)
            out.append((v, t, m))
            piece.append(np.full(len(v), -1))
        else:
            v, t = _gauntlet(k, r, cuff_z, lip, c)
            out.append((v, t, m))
            piece.append(np.full(len(v), -1))
            for i, (name, (hv, ht)) in enumerate(fphand.meshes().items()):
                assert fphand.PIECES[i] == name
                out.append((wrist + (hv - wrist) * k, ht, m))
                piece.append(np.full(len(hv), i))
    v, q, m = _join(out)
    _RIGS[(k, len(v))] = fphand.rig(v, np.concatenate(piece), k)
    if side == 'R':
        return v * np.array([-1.0, 1.0, 1.0]), q[:, ::-1].copy(), m
    return v, q, m


MIRROR = np.array([-1.0, 1.0, 1.0])


def posed(v, pose, k, side='L'):
    """The arm's rest vertices `v` with the hand bent as `pose` bends its joints (fphand.JOINTS): a right arm is bent as
    the left is, and mirrored back."""
    if (k, len(v)) not in _RIGS:
        return v
    R = _RIGS[(k, len(v))]
    if side == 'R':
        return fphand.pose(v * MIRROR, R, pose) * MIRROR
    return fphand.pose(v, R, pose)


def has_rig(k, n):
    return (k, n) in _RIGS
