"""The life skills' tools, made from numbers as the weapons are: the Wood-Axe, the Pick-Axe, the Sickle, the Skinning
Knife, the Spade, the Basket and the Fishing Rod. Each lies in its own frame, in metres: its root at the origin where
the hand holds it, the tool up +Z, its working side toward +X and its faces toward -Y and +Y, as an axe's bits are
(axes.py). Iron is grey, so the game's dye recolours it as it does a weapon's metal; wood, wicker, cord and line keep
their own colours.

A tool drawn where a weapon's frames stand (the Wood-Axe in the battleaxe's, the Pick-Axe in the warhammer's) takes
its haft from that weapon's fitted shape, so the haft stands where Daggerfall's stands and only the head is the
tool's own. Each piece is low and faceted, its faces flat, so each takes the lamp as one plane, as Daggerfall's low
models did."""
import math

import numpy as np

import axes

RING = 16   # points round a turned piece: a tool's haft is smaller on the screen than a weapon's

# the Wood-Axe's head over the battleaxe's fitted haft: a felling axe, one wedge of a bit, a flat poll behind
WOOD_AXE = {
    'eye_h': 0.085,      # the head's height along the haft (m): drawn large, as Daggerfall draws a head
    'eye_w': 0.06,       # its width round the haft, front to back (X)
    'eye_t': 1.6,        # its thickness (Y) over the haft's girth
    'bit_reach': 0.18,   # the edge's reach in front of the eye
    'bit_h': 0.21,       # the edge's height, flaring from the eye's
    'beard': 0.06,       # how far the edge's foot hangs below the eye's
    'bit_t': 0.0024,     # the edge's thickness
    'poll': 0.028,       # the poll's reach behind the eye
}
# the Pick-Axe: a haft and a head across its top, curved down at both arms - a point in front, a chisel behind
PICK = {
    'haft_len': 0.7,     # metres from the hand to the head's foot
    'haft_r': 0.017,
    'head_len': 0.21,    # each arm's reach from the haft
    'head_r': 0.022,     # the head's half-girth at the eye
    'droop': 0.18,       # how far each arm's end falls below the eye, over its reach
    'chisel_w': 0.022,   # the chisel's half-width at its edge
    'collar_h': 0.02,    # the collar round the haft under the head
}
# the Skinning Knife: a short broad blade with a full belly, a drop to its point, a wooden handle and an iron bolster
KNIFE = {
    'blade_len': 0.13,
    'blade_w': 0.034,
    'belly': 0.3,        # how far the edge swells past the blade's width, over the half-width
    'drop': 0.25,        # how far the spine drops toward the point, over the width
    'blade_t': 0.0035,   # the spine's thickness
    'handle_len': 0.11,
    'handle_r': 0.011,
}
# the Sickle: a crescent of iron off a short wooden handle, its edge inside the curve
SICKLE = {
    'shank': 0.05,       # the blade's straight shank out of the handle
    'arc_r': 0.1,        # the crescent's radius
    'arc': 1.1,          # how far round it sweeps, in half-turns, from the shank over the top
    'blade_w': 0.032,    # the blade's width at the shank, narrowing to the point
    'blade_t': 0.0028,
    'handle_len': 0.12,
    'handle_r': 0.012,
}
# the Spade: a long haft to a blade dished a little across, its shoulders square and its edge straight
SPADE = {
    'haft_len': 0.62,
    'haft_r': 0.017,
    'blade_len': 0.24,
    'blade_w': 0.17,
    'dish': 0.018,       # how far the blade's middle stands behind its sides
    'blade_t': 0.004,
    'socket': 0.07,      # the iron socket and straps up the haft over the blade
}
# the Basket: a wicker bowl, a rim and a handle arched over it
BASKET = {
    'base_r': 0.085,
    'rim_r': 0.13,
    'depth': 0.11,
    'wall': 0.008,
    'handle_h': 0.15,    # the arch's height over the rim
    'handle_r': 0.008,
}
# the Fishing Rod: a cord-wrapped grip, a long tapering wooden rod with a few iron rings, the line from its tip
ROD = {
    'grip_len': 0.3,     # the grip's reach behind the hand (-Z) and before it
    'grip_r': 0.014,
    'rod_len': 2.1,      # from the hand to the tip
    'rod_r': 0.0095,     # the rod's radius at the grip, tapering to its tip
    'tip_r': 0.0018,
    'rings': 4.0,
    'line_r': 0.011,     # drawn thick, as Daggerfall would: wide enough to stay a whole texel out to the water
}
# a rod's pose of its own, each frame's: how far it bends toward its working side (+X) and where its line runs
ROD_POSE = {'bend': 0.0, 'line_x': 0.0, 'line_y': 0.0, 'line_z': -1.0, 'line_len': 1.5, 'line_out': 1.0}


def _join(pieces):
    """Pieces (vertices, triangles, material) as one mesh: (vertices, triangles, material a triangle)."""
    vs, ts, ms, base = [], [], [], 0
    for v, t, m in pieces:
        vs.append(np.asarray(v, dtype=np.float64))
        ts.append(np.asarray(t, dtype=np.int64) + base)
        ms.append(np.full(len(t), m, dtype=np.int64))
        base += len(v)
    return np.concatenate(vs), np.concatenate(ts), np.concatenate(ms)


def _lathe(z, r, caps=(True, True), ring=RING):
    """A turned piece up +Z, its rings at heights `z` and radii `r`, closed at the ends asked."""
    th = np.linspace(0, 2 * np.pi, ring, endpoint=False)
    z, r = np.asarray(z, dtype=np.float64), np.asarray(r, dtype=np.float64)
    P = np.stack([np.outer(r, np.cos(th)), np.outer(r, np.sin(th)), np.repeat(z[:, None], ring, 1)], -1)
    P = np.concatenate([P, P[:, :1]], axis=1)
    v, t = axes._grid(P)
    v, t = list(v), list(t[:, ::-1])
    n = ring + 1
    for end, (on, i) in enumerate(zip(caps, (0, len(z) - 1))):
        if on:
            mid = len(v)
            v.append([0.0, 0.0, z[i]])
            for j in range(ring):
                p, q = i * n + j, i * n + j + 1
                t.append((mid, p, q) if end == 0 else (mid, q, p))
    return np.array(v, dtype=np.float64), np.array(t, dtype=np.int64)


def _tube(C, rad, ring=8):
    """A tube along the points `C` (n, 3), its radius `rad` at each (a number or n of them), closed at both ends."""
    C = np.asarray(C, dtype=np.float64)
    rad = np.broadcast_to(np.asarray(rad, dtype=np.float64), (len(C),))
    T = np.gradient(C, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1, keepdims=True), 1e-12)
    up = np.where(np.abs(T[:, 1:2]) < 0.9, [[0.0, 1.0, 0.0]], [[1.0, 0.0, 0.0]])
    N = np.cross(T, up)
    N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-12)
    B = np.cross(T, N)
    th = np.linspace(0, 2 * np.pi, ring + 1)
    P = C[:, None, :] + rad[:, None, None] * (np.cos(th)[None, :, None] * N[:, None, :]
                                              + np.sin(th)[None, :, None] * B[:, None, :])
    v, t = axes._grid(P)
    v, t = list(v), list(t)
    n = ring + 1
    for end, i in enumerate((0, len(C) - 1)):
        mid = len(v)
        v.append(C[i].tolist())
        for j in range(ring):
            p, q = i * n + j, i * n + j + 1
            t.append((mid, q, p) if end == 0 else (mid, p, q))
    return np.array(v, dtype=np.float64), np.array(t, dtype=np.int64)


def _block(lo, hi):
    """A closed box from corner `lo` to `hi`, each face its own four vertices, so it shades flat."""
    (x0, y0, z0), (x1, y1, z1) = lo, hi
    faces = [[(x0, y0, z0), (x0, y0, z1), (x1, y0, z1), (x1, y0, z0)], [(x0, y1, z0), (x1, y1, z0), (x1, y1, z1),
             (x0, y1, z1)], [(x0, y0, z0), (x0, y1, z0), (x0, y1, z1), (x0, y0, z1)], [(x1, y0, z0), (x1, y0, z1),
             (x1, y1, z1), (x1, y1, z0)], [(x0, y0, z1), (x0, y1, z1), (x1, y1, z1), (x1, y0, z1)],
             [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0)]]
    v = np.array([p for f in faces for p in f], dtype=np.float64)
    t = np.array([(4 * k + a, 4 * k + b, 4 * k + c) for k in range(6) for a, b, c in ((0, 1, 2), (0, 2, 3))])
    return v, t


def _sheet(F, B):
    """A solid between two faces of the same grid of points (rows, cols, 3), front `F` and back `B`: both faces as
    flat facets, and the strips round their edges."""
    pieces = [axes._flat(F), axes._flat(B[:, ::-1])]
    rim = np.concatenate([np.arange(F.shape[1]), np.full(F.shape[0] - 2, F.shape[1] - 1)])
    for E, G in ((F[0], B[0]), (F[-1], B[-1]), (F[:, 0], B[:, 0]), (F[:, -1], B[:, -1])):
        pieces.append(axes._flat(np.stack([E, G], axis=1)))
    del rim
    v, t = [], []
    for pv, pt in pieces:
        t.append(pt + sum(len(x) for x in v))
        v.append(pv)
    return np.concatenate(v), np.concatenate(t)


def _haft(L, r, below=0.06, flare=0.1):
    """A haft from a little behind the hand to `L` up it, widening a little toward its head."""
    z = np.linspace(-below, L, 14)
    return _lathe(z, r * (1.0 + flare * np.clip(z, 0.0, None) / max(L, 1e-6)))


# --- the Wood-Axe ---------------------------------------------------------------------------------------------------

def wood_axe_shape(S):
    """The Wood-Axe's numbers over a battleaxe's fitted shape `S`: its haft's, and its head's own."""
    return {**WOOD_AXE, **{k: S[k] for k in ('haft_len', 'haft_r', 'sock_len', 'sock_r') if k in S}}


def wood_axe(S):
    """The Wood-Axe (materials 0 its iron, 1 its wood): the battleaxe's haft, and at the battleaxe's head's middle a
    felling axe's head - the eye round the haft, one wedge of a bit before it flaring to a long straight edge that
    hangs into a beard, and a flat poll behind."""
    S = wood_axe_shape(S)
    zc = S['haft_len'] + 0.55 * S.get('sock_len', 0.15)
    h, w = S['eye_h'], S['eye_w']
    d = S['haft_r'] * 2.0 * S['eye_t'] / 2.0
    top = zc + h / 2
    pieces = [(*_haft(top, S['haft_r']), 1), (*_block((-w / 2, -d, zc - h / 2), (w / 2, d, top)), 0),
              (*_block((-w / 2 - S['poll'], -d * 1.04, zc - h * 0.44), (-w / 2, d * 1.04, zc + h * 0.44)), 0)]
    u = np.linspace(0.0, 1.0, 5)[:, None]   # out from the eye to the edge
    s = np.linspace(0.0, 1.0, 5)[None, :]   # from the foot to the top
    x = w / 2 + u * S['bit_reach'] + 0.012 * (1.0 - (2.0 * s - 1.0) ** 2) * u
    lo = zc - h / 2 - S['beard'] * u ** 1.6
    hi = zc + h / 2 + (S['bit_h'] - h - S['beard']) * u ** 1.6
    z = lo + s * (hi - lo)
    t = d * (1.0 - u) ** 2.2 + S['bit_t'] / 2   # the cheeks fall away fast from the eye to a thin blade
    F = np.stack([x + 0 * s, -t + 0 * s, z], axis=-1)
    B = np.stack([x + 0 * s, t + 0 * s, z], axis=-1)
    pieces.append((*_sheet(F, B), 0))
    return _join(pieces)


def wood_axe_length(S):
    S = wood_axe_shape(S)
    return S['haft_len'] + 0.55 * S.get('sock_len', 0.15) + S['eye_h'] / 2


# --- the Pick-Axe ---------------------------------------------------------------------------------------------------

def pick_axe(S):
    """The Pick-Axe (materials 0 its iron, 1 its wood): a haft, an iron collar under the head, and the head across its
    top - square in section, each arm curving down to its end: a point before (+X), a chisel behind, wide across."""
    L, R = S['haft_len'], S['head_r']
    zc = L + R
    pieces = [(*_haft(zc, S['haft_r']), 1),
              (*_lathe([L - S['collar_h'], L - S['collar_h'] + 0.004, L - 0.002, L],
                       S['haft_r'] * np.array([1.12, 1.3, 1.3, 1.15])), 0)]
    s = np.linspace(-1.0, 1.0, 17)
    x = s * S['head_len']
    z = zc - S['droop'] * S['head_len'] * s ** 2
    k = np.clip((np.abs(s) - 0.14) / 0.86, 0.0, 1.0)   # 0 at the eye, 1 at an arm's end
    hz = R * np.clip(1.0 - k, np.where(s > 0, 0.06, 0.1), 1.0) ** 0.8          # its height: to a point, or a chisel's edge
    hy = np.where(s > 0, R * np.clip(1.0 - k, 0.06, 1.0) ** 0.9,             # its width: to the point, or out to the chisel
                  R + (S['chisel_w'] - R) * k ** 1.5)
    dz = np.gradient(z, x)
    nz = 1.0 / np.sqrt(1.0 + dz ** 2)
    nx = -dz * nz
    corners = [(-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1)]
    P = np.stack([np.stack([x + cz * hz * nx, cy * hy, z + cz * hz * nz], axis=-1) for cy, cz in corners], axis=1)
    pieces.append((*axes._flat(P), 0))
    for end in (0, -1):   # each end's face, a quad of its own
        q = P[end, :4]
        pieces.append((q, np.array([(0, 1, 2), (0, 2, 3)] if end else [(0, 2, 1), (0, 3, 2)]), 0))
    return _join(pieces)


def pick_length(S):
    return S['haft_len'] + S['head_r']


# the warhammer the Pick-Axe is fitted as: Daggerfall's frames are a warhammer's, a block of a head on its haft, and a
# pick's long arms would mislead the fit. Its poses are the pick's; the pick's head is drawn where the block was
HAMMER = {'haft_len': 0.7, 'haft_r': 0.017, 'head_len': 0.11, 'head_r': 0.035, 'head_h': 0.045, 'collar_h': 0.02}


def hammer(S):
    """The warhammer stand-in (materials 0 its iron, 1 its wood): the haft, the collar under the head and the head, a
    block `head_len` either side of the haft, `head_r` thick and `head_h` high."""
    L, h = S['haft_len'], S['head_h']
    return _join([(*_haft(L + 2 * h, S['haft_r']), 1),
                  (*_lathe([L - S['collar_h'], L - S['collar_h'] + 0.004, L - 0.002, L],
                           S['haft_r'] * np.array([1.12, 1.3, 1.3, 1.15])), 0),
                  (*_block((-S['head_len'], -S['head_r'], L), (S['head_len'], S['head_r'], L + 2 * h)), 0)])


def pick_from_hammer(S):
    """The pick's numbers over the fitted stand-in's: its haft, and a head slimmer than the block, its arms reaching
    well past the block's ends."""
    return {**PICK, 'haft_len': S['haft_len'], 'haft_r': S['haft_r'], 'head_r': 0.6 * S['head_r'],
            'head_len': 1.6 * S['head_len']}


# --- the Skinning Knife ---------------------------------------------------------------------------------------------

def knife(S):
    """The Skinning Knife (materials 0 its iron, 1 its dark wood): a broad short blade up +Z, its spine (-X) straight and
    dropping to the point, its edge (+X) swelling into a belly; an iron bolster; a swelling wooden handle below."""
    L, W = S['blade_len'], S['blade_w']
    z = np.linspace(0.0, L, 13)
    s = z / L
    edge = W / 2 * (1.0 + S['belly'] * np.sin(np.pi * np.clip(s / 0.85, 0, 1)) ** 2) * np.clip((1.0 - s) / 0.3, 0, 1) ** 0.7
    spine = -W / 2 + S['drop'] * W * np.clip((s - 0.55) / 0.45, 0, 1) ** 1.8
    spine = np.where(s > 0.999, 0.0, spine)
    edge = np.where(s > 0.999, 0.0, edge)
    t = S['blade_t'] / 2 * (1.0 - 0.7 * s)
    cols = np.array([0.0, 0.45, 1.0])   # across, the spine to the edge: the flat, then the bevel
    X = spine[:, None] + cols[None, :] * (edge - spine)[:, None]
    Y = t[:, None] * np.array([1.0, 1.0, 0.04])[None, :]
    Z = np.repeat(z[:, None], len(cols), 1)
    F = np.stack([X, -Y, Z], axis=-1)
    B = np.stack([X, Y, Z], axis=-1)
    hl, hr = S['handle_len'], S['handle_r']
    zh = np.linspace(-hl, -0.008, 9)
    rh = hr * (0.92 + 0.12 * np.sin(np.pi * (zh + hl) / hl) - 0.05 * ((zh + hl) / hl))
    return _join([(*_sheet(F, B), 0), (*_lathe([-0.009, -0.006, 0.0, 0.003], hr * np.array([1.05, 1.2, 1.15, 0.9])), 0),
                  (*_lathe(zh, rh), 1)])


# --- the Sickle -----------------------------------------------------------------------------------------------------

def sickle(S):
    """The Sickle (materials 0 its iron, 1 its wood): a short wooden handle below the hand, an iron ferrule, a shank up
    +Z and the crescent sweeping over toward +X and down, its edge on the inside of the curve."""
    R, sh = S['arc_r'], S['shank']
    th = np.linspace(np.pi, np.pi - S['arc'] * np.pi, 25)
    C = np.array([R, sh])
    zs = np.linspace(0.0, sh, 4)[:-1]
    outer = np.concatenate([np.stack([np.zeros_like(zs), zs], 1), C + R * np.stack([np.cos(th), np.sin(th)], 1)])
    k = np.linspace(0.0, 1.0, len(outer))
    w = S['blade_w'] * (1.0 - k) ** 0.75 + 0.0006
    toward = np.concatenate([np.tile([[1.0, 0.0]], (len(zs), 1)), -np.stack([np.cos(th), np.sin(th)], 1)])
    inner = outer + toward * w[:, None]
    cols = np.array([0.0, 0.5, 1.0])
    XZ = outer[:, None, :] + cols[None, :, None] * (inner - outer)[:, None, :]
    Y = (S['blade_t'] / 2 * (1.0 - 0.6 * k))[:, None] * np.array([1.0, 1.0, 0.05])[None, :]
    F = np.stack([XZ[..., 0], -Y, XZ[..., 1]], axis=-1)
    B = np.stack([XZ[..., 0], Y, XZ[..., 1]], axis=-1)
    hl, hr = S['handle_len'], S['handle_r']
    zh = np.linspace(-hl, -0.01, 8)
    return _join([(*_sheet(F, B), 0), (*_lathe([-0.026, -0.022, -0.004, 0.0], hr * np.array([1.0, 1.12, 1.12, 0.8])), 0),
                  (*_lathe(zh, hr * (1.0 + 0.1 * np.sin(np.pi * (zh + hl) / hl))), 1)])


# --- the Spade ------------------------------------------------------------------------------------------------------

def spade(S):
    """The Spade (materials 0 its iron, 1 its pale ash): a haft from the hand to an iron socket strapped up it, and the
    blade below the socket's foot, flat across but dished a little, its face toward +Y, its edge at the far end."""
    L, W, D = S['haft_len'], S['blade_w'], S['blade_len']
    pieces = [(*_haft(L + 0.02, S['haft_r'], flare=0.05), 1),
              (*_lathe([L - S['socket'], L - S['socket'] + 0.01, L, L + 0.03],
                       S['haft_r'] * np.array([1.1, 1.25, 1.35, 1.6])), 0)]
    for y in (-1.0, 1.0):   # the straps up the haft's faces
        pieces.append((*_block((-0.008, y * S['haft_r'] * 0.95 - 0.002, L - S['socket'] - 0.03),
                               (0.008, y * S['haft_r'] * 0.95 + 0.002, L)), 0))
    u = np.linspace(-1.0, 1.0, 7)[None, :]   # across
    v = np.linspace(0.0, 1.0, 6)[:, None]    # along, from the shoulders to the edge
    x = u * W / 2 * (0.94 + 0.06 * (1.0 - v))
    z = L + 0.03 + v * D
    y = -S['dish'] * (1.0 - u ** 2) + 0 * v
    t = S['blade_t'] / 2 * (1.0 - 0.7 * v)
    F = np.stack([x + 0 * v, y - t, z + 0 * u], axis=-1)
    B = np.stack([x + 0 * v, y + t, z + 0 * u], axis=-1)
    pieces.append((*_sheet(F, B), 0))
    return _join(pieces)


def spade_length(S):
    return S['haft_len'] + 0.03 + S['blade_len']


# --- the Basket -----------------------------------------------------------------------------------------------------

def basket(S):
    """The Basket (material 0 its wicker): a bowl round +Z, wider at its rim than its base, its wall `wall` thick, a
    rolled rim, and a handle arched over it from side to side (across X). Its root is the base's middle."""
    z = np.linspace(0.0, S['depth'], 7)
    r = S['base_r'] + (S['rim_r'] - S['base_r']) * (z / S['depth']) ** 0.8
    outer = _lathe(z, r, caps=(True, False), ring=24)
    inner = _lathe(z[::-1] + S['wall'] * np.r_[np.zeros(len(z) - 1), 1.0][::-1], r[::-1] - S['wall'],
                   caps=(False, True), ring=24)
    a = np.linspace(0.0, 2 * np.pi, 25)
    rim = np.stack([np.cos(a) * (S['rim_r'] - S['wall'] / 2), np.sin(a) * (S['rim_r'] - S['wall'] / 2),
                    np.full_like(a, S['depth'])], 1)
    b = np.linspace(0.0, np.pi, 17)
    arch = np.stack([np.cos(b) * (S['rim_r'] - S['wall']), np.zeros_like(b),
                     S['depth'] + S['handle_h'] * np.sin(b)], 1)
    return _join([(*outer, 0), (*inner, 0), (*_tube(rim, S['wall'] * 0.75), 0),
                  (*_tube(arch, S['handle_r']), 0)])


def basket_length(S):
    return S['depth'] + S['handle_h']


# --- the Fishing Rod ------------------------------------------------------------------------------------------------

def rod_spine(S, n=40):
    """The rod's middle line from the hand to its tip, bent toward +X by `bend` (the tip's fall over its length, the
    bend growing toward the tip), and its radius along it: (points (n, 3), radii (n,))."""
    s = np.linspace(0.0, 1.0, n)
    L, b = S['rod_len'], S.get('bend', 0.0)
    ang = b * 1.6 * s ** 2   # the angle the rod has turned through at each point
    step = L / (n - 1)
    x = np.concatenate([[0.0], np.cumsum(np.sin(ang[1:]) * step)])
    z = np.concatenate([[0.0], np.cumsum(np.cos(ang[1:]) * step)])
    r = S['rod_r'] + (S['tip_r'] - S['rod_r']) * s ** 0.8
    return np.stack([x, np.zeros(n), z], 1), r


def rod(S):
    """The Fishing Rod (materials 0 its iron rings, 1 the rod's wood, 2 the grip's cord, 3 the line): the grip round the
    hand, the rod tapering to its tip, bent as its pose asks, rings along it, and the line from the tip `line_len` long
    toward (`line_x`, `line_y`, `line_z`) in the rod's frame, sagging a little."""
    C, r = rod_spine(S)
    g = S['grip_len']
    pieces = [(*_lathe(np.linspace(-g * 0.8, g * 0.2, 8), S['grip_r'] * np.array([0.9, 1.0, 1.05, 1.05, 1.0, 1.0, 0.95, 0.85])), 2),
              (*_tube(C, r, ring=8), 1)]
    for k in range(1, int(S.get('rings', 0)) + 1):
        i = int(round(k / (S['rings'] + 1) * (len(C) - 1)))
        pieces.append((*_tube(C[i] + np.array([[0, 0, -0.004], [0, 0, 0.004]]), r[i] * 1.9, ring=8), 0))
    tip = C[-1]
    d = np.array([S.get('line_x', 0.0), S.get('line_y', 0.0), S.get('line_z', -1.0)])
    d /= max(np.linalg.norm(d), 1e-9)
    s = np.linspace(0.0, 1.0, 12)[:, None]
    sag = np.array([0.0, 0.0, -1.0]) * 0.06 * S.get('line_out', 1.0) * np.sin(np.pi * s)
    line = tip + d * S.get('line_len', 1.5) * s + sag
    pieces.append((*_tube(line, S['line_r'], ring=5), 3))
    return _join(pieces)


def rod_length(S):
    return S['rod_len']


# --- materials ------------------------------------------------------------------------------------------------------

def wicker(name='wicker'):
    """Woven willow: bands round the bowl crossed by the stakes up it, each strand lit along its round, pale where
    the light takes it and brown in the weave's hollows."""
    import bpy
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    L = nt.links
    b = nt.nodes['Principled BSDF']
    b.inputs['Roughness'].default_value = 0.9
    b.inputs['Specular IOR Level'].default_value = 0.1
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type = 'GEOMETRY'
    at.attribute_name = 'rest'
    rows = nt.nodes.new('ShaderNodeTexWave')   # the weavers round the bowl
    rows.wave_type = 'BANDS'
    rows.bands_direction = 'Z'
    rows.inputs['Scale'].default_value = 30.0
    rows.inputs['Distortion'].default_value = 1.5
    L.new(at.outputs['Vector'], rows.inputs['Vector'])
    sep = nt.nodes.new('ShaderNodeSeparateXYZ')
    L.new(at.outputs['Vector'], sep.inputs['Vector'])
    ang = nt.nodes.new('ShaderNodeMath')
    ang.operation = 'ARCTAN2'
    L.new(sep.outputs['Y'], ang.inputs[0])
    L.new(sep.outputs['X'], ang.inputs[1])
    stakes = nt.nodes.new('ShaderNodeMath')   # the stakes up it
    stakes.operation = 'SINE'
    scale = nt.nodes.new('ShaderNodeMath')
    scale.operation = 'MULTIPLY'
    scale.inputs[1].default_value = 22.0
    L.new(ang.outputs[0], scale.inputs[0])
    L.new(scale.outputs[0], stakes.inputs[0])
    mix = nt.nodes.new('ShaderNodeMath')
    mix.operation = 'MULTIPLY'
    L.new(rows.outputs['Fac'], mix.inputs[0])
    absval = nt.nodes.new('ShaderNodeMath')
    absval.operation = 'ABSOLUTE'
    L.new(stakes.outputs[0], absval.inputs[0])
    L.new(absval.outputs[0], mix.inputs[1])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.0, (0.04, 0.022, 0.01, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.45, (0.2, 0.125, 0.055, 1)
    L.new(mix.outputs[0], ramp.inputs['Fac'])
    L.new(ramp.outputs['Color'], b.inputs['Base Color'])
    bump = nt.nodes.new('ShaderNodeBump')
    bump.inputs['Strength'].default_value = 0.35
    bump.inputs['Distance'].default_value = 0.003
    L.new(mix.outputs[0], bump.inputs['Height'])
    L.new(bump.outputs['Normal'], b.inputs['Normal'])
    return m


def palette():
    """The tools' own materials beside the weapons': the rod's pale cane, the grip's dark cord, the line, the wicker.
    Their iron and their hafts' wood are the axe's (`axehead`, `haft`)."""
    import materials
    return {
        'rodwood': axes.wood('rodwood', (0.2, 0.12, 0.05), (0.42, 0.29, 0.13), scale=(160.0, 160.0, 4.0)),
        'cord': materials.plain('cord', (0.09, 0.05, 0.03), rough=0.95),
        'line': materials.plain('line', (0.1, 0.09, 0.07), rough=0.8),   # dark: it reads against the water and the sky
        'wicker': wicker(),
    }


CLASSES = {'rodwood': 1, 'cord': 1, 'line': 1, 'wicker': 1}
SHAPES = {'pickaxe': PICK, 'knife': KNIFE, 'sickle': SICKLE, 'spade': SPADE, 'basket': BASKET, 'rod': ROD}
# a rod's own joints, each frame's (name, the fit's step, its bounds, the prior's unit, its rest): its bend, and where
# its line runs from the tip, in the rod's frame
ROD_JOINTS = (('bend', 0.05, (-0.4, 1.2), 0.1, 0.0), ('line_x', 0.1, (-1.0, 1.0), 0.2, 0.0),
              ('line_y', 0.1, (-1.0, 1.0), 0.2, 0.0), ('line_z', 0.1, (-1.0, 1.0), 0.2, -1.0),
              ('line_len', 0.1, (0.05, 6.0), 0.2, 1.5), ('line_out', 0.1, (0.0, 1.5), 0.2, 1.0))


def line_in_rod(pose, S, M):
    """A pose's line given in the eye's frame (`line_cam`: x right, y ahead, z up) as the rod's own (`line_x`...):
    `M` the rod's place (fpstage.pose_matrix). So a line hangs down to the water whatever the rod's angle."""
    v = np.asarray(pose['line_cam'], dtype=np.float64)
    d = M[:3, :3].T @ (v / max(np.linalg.norm(v), 1e-9))
    return {'line_x': float(d[0]), 'line_y': float(d[1]), 'line_z': float(d[2])}


def rod_posed(v, pose, S):
    """The rod made again at a pose's bend and line (its vertices are the rest's, one for one)."""
    out = rod({**S, **{j[0]: pose.get(j[0], j[4]) for j in ROD_JOINTS}})[0]
    assert len(out) == len(v), "every pose keeps the rod's vertices"
    return out


def weapons():
    """The tools as the forge's weapons (fpmodel.WEAPONS): each one part, its materials, its shape and its reach. The
    Wood-Axe has none of its own: it is drawn in the battleaxe's place (fptools.py)."""
    return {
        'pickfit': {'parts': {'pick': hammer}, 'mats': ('axehead', 'haft'), 'shape': HAMMER,
                    'length': lambda S, part: S['haft_len'] + 2 * S['head_h'], 'girth': lambda S, part: 2 * S['head_len'],
                    'root_r': lambda S, part: S['haft_r'], 'wide_far': True},
        'pickaxe': {'parts': {'pick': pick_axe}, 'mats': ('axehead', 'haft'), 'shape': PICK,
                    'length': lambda S, part: pick_length(S), 'girth': lambda S, part: 2 * S['head_len'],
                    'root_r': lambda S, part: S['haft_r'], 'wide_far': True},
        'knife': {'parts': {'knife': knife}, 'mats': ('blade', 'staff'), 'shape': KNIFE,
                  'length': lambda S, part: S['blade_len'], 'girth': lambda S, part: S['blade_w'],
                  'root_r': lambda S, part: S['handle_r']},
        'sickle': {'parts': {'sickle': sickle}, 'mats': ('blade', 'haft'), 'shape': SICKLE,
                   'length': lambda S, part: S['shank'] + S['arc_r'] * 2, 'girth': lambda S, part: 2 * S['arc_r'],
                   'root_r': lambda S, part: S['handle_r']},
        'spade': {'parts': {'spade': spade}, 'mats': ('axehead', 'rodwood'), 'shape': SPADE,
                  'length': lambda S, part: spade_length(S), 'girth': lambda S, part: S['blade_w'],
                  'root_r': lambda S, part: S['haft_r'], 'wide_far': True},
        'basket': {'parts': {'basket': basket}, 'mats': ('wicker',), 'shape': BASKET,
                   'length': lambda S, part: basket_length(S), 'girth': lambda S, part: 2 * S['rim_r'],
                   'root_r': lambda S, part: S['base_r']},
        'rod': {'parts': {'rod': rod}, 'mats': ('axehead', 'rodwood', 'cord', 'line'), 'shape': ROD,
                'posed': rod_posed, 'joints': {'rod': ROD_JOINTS},
                'length': lambda S, part: S['rod_len'], 'girth': lambda S, part: 2 * S['grip_r'],
                'root_r': lambda S, part: S['grip_r']},
    }


# what fpfit.py --shape fits for the Pick-Axe, fitted to the warhammer's frames as its stand-in: its girth and head
SHAPE_KEYS = {'pickfit': ('focal', 'haft_r', 'head_len', 'head_r', 'head_h', 'collar_h')}
SHAPE_STEP = {'head_r': 0.002, 'head_h': 0.003}
BOUNDS = {'head_r': (0.008, 0.07), 'head_h': (0.015, 0.09)}
