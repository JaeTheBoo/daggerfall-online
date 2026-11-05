"""The battleaxe (WEAPON08.CIF), made from numbers: a wooden haft, a bulbous iron socket, a band of the haft's wood
showing between it and a collar, a long spike over that, a broad bearded bit on one side and a smaller notched bit on
the other, a spur rising from the back bit's top.

The axe lies in its own frame, in metres: its root at the origin where the hand holds the haft, the haft up +Z, the
bits along X (the broad one +X) and their faces toward -Y and +Y. Each face of a bit is its own strip, the flat and
its edge's bevel apart, so each takes the lamp's light as one face, as Daggerfall's faces do. The haft is wood, the
rest is the metal the dye recolours."""
import numpy as np

AXE = {
    'haft_len': 0.62,    # metres from the hand to the socket's foot
    'haft_r': 0.017,     # the haft's radius at the hand
    'sock_len': 0.15,    # the socket's height, from its lip on the haft to the band
    'sock_r': 0.026,     # the socket's radius at its widest
    'band_h': 0.012,     # the band of wood between the socket and the spike's collar
    'spike_len': 0.08,   # the spike over the socket
    'spike_r': 0.016,    # the spike's radius at its foot
    'bit_h': 0.1,        # a bit's height where it leaves the socket
    'bit_reach': 0.17,   # how far the broad bit reaches from the socket to its edge
    'edge_h': 0.3,       # the broad bit's edge, horn to horn
    'drop': 0.03,        # how far the broad edge's middle hangs below the socket's: its beard
    'arc': 0.25,         # how far the edge bows out at its middle, over the reach
    'neck': 1.8,         # how a bit flares from the socket to its edge: 1 straight, more a narrow neck
    'back_reach': 0.11,  # the back bit's reach
    'back_h': 0.16,      # its edge's height
    'back_neck': 1.0,    # how the back bit flares to its edge: 1 straight, as a squared blade's
    'back_drop': 0.0,    # how far its edge's middle hangs below the socket's (below 0, rises): where its point is
    'notch': 0.3,        # the notch in the back bit's top, over its edge's height
    'spur': 0.15,        # the spur rising from the back bit's top, over the bit's height by the socket
    'spur_at': 0.3,      # where along the back bit's reach it rises
    'bit_t': 0.012,      # a bit's half-thickness by the socket
    'bevel': 0.25,       # the share of a bit's reach its edge's bevel takes
    'prong': 0.0,        # the prong standing from the socket under the back bit, its length (m): 0 none
    'ridge': 0.0,        # how far each face falls from a ridge out to its top and foot, over its thickness: 0 flat
    'ridge_at': 0.5,     # where the ridge runs across the bit, from its foot (0) to its top (1)
}
S_ROWS, W_ROWS = 24, 32   # a bit's grid: out from the socket, and along its edge
RING = 28                 # points round the haft and the socket


def length(S):
    """The hand to the spike's point: the length a pose aims along."""
    return S['haft_len'] + S['sock_len'] + S.get('band_h', 0.0) + S['spike_len']


def _grid(P):
    """A grid of points (rows, cols, 3) as quads' triangles: (vertices, triangles)."""
    r, c = P.shape[:2]
    idx = np.arange(r * c).reshape(r, c)
    a, b, d, e = idx[:-1, :-1], idx[1:, :-1], idx[1:, 1:], idx[:-1, 1:]
    t = np.concatenate([np.stack([a, b, d], -1).reshape(-1, 3), np.stack([a, d, e], -1).reshape(-1, 3)])
    return P.reshape(-1, 3), t


def _strip(A, B):
    """A strip between two rows of points, its own vertices."""
    return _grid(np.stack([A, B], axis=1))


def _bit(S, side):
    """One bit: `side` 1 the broad one (+X), -1 the back one. Answers its pieces, each (vertices, triangles)."""
    zc = S['haft_len'] + 0.55 * S['sock_len']
    broad = side > 0
    reach = S['bit_reach'] if broad else S['back_reach']
    edge_h = S['edge_h'] if broad else S['back_h']
    drop = S['drop'] if broad else S.get('back_drop', 0.0)
    arc = S['arc'] if broad else 0.08
    start = S['sock_r'] * 0.7    # the bit's root sits inside the socket
    bev = 1.0 - S['bevel']

    def rows(s):
        s = np.asarray(s)
        k = s ** max(S['neck'] if broad else S.get('back_neck', S['neck']), 0.2)
        half = 0.5 * S['bit_h'] + (0.5 * edge_h - 0.5 * S['bit_h']) * k
        mid = zc - drop * k
        lo, hi = mid - half, mid + half
        if not broad:
            # the spur rises from the top, and the notch dips it in a step between the socket and the edge
            spur = np.maximum(0.0, 1.0 - np.abs(s - S.get('spur_at', 0.3)) / 0.12) * S.get('spur', 0.0) * S['bit_h']
            dip = np.exp(-((s - 0.5) / 0.14) ** 2) * S['notch'] * edge_h
            hi = hi + spur - dip
        return lo, hi

    ra = float(np.clip(S.get('ridge_at', 0.5), 0.1, 0.9))

    def surface(s0, s1, face, w0=0.0, w1=1.0):
        s = np.linspace(s0, s1, S_ROWS + 1)[:, None]
        w = np.linspace(w0, w1, W_ROWS // 2 + 1 if (w0, w1) != (0.0, 1.0) else W_ROWS + 1)[None, :]
        lo, hi = rows(s)
        z = lo + (hi - lo) * w
        x = side * (start + reach * s + reach * arc * s ** 2 * np.sin(np.pi * w))
        t = S['bit_t'] * (1.0 - 0.45 * np.minimum(s, bev))            # thinning out toward the bevel
        t = np.where(s > bev, S['bit_t'] * (1.0 - 0.45 * bev) * (1.0 - s) / max(1.0 - bev, 1e-6), t)
        off = np.where(w < ra, (ra - w) / ra, (w - ra) / (1.0 - ra))   # 0 on the ridge, 1 at the top and foot
        t = np.maximum(t * (1.0 - S.get('ridge', 0.0) * off), 0.0004)
        return np.stack([x + 0.0 * w, face * t, z], axis=-1)
    pieces = []
    for face in (-1.0, 1.0):   # each face's flat and bevel, each split at the ridge: four planes a face
        for s0, s1 in ((0.0, bev), (bev, 1.0)):
            for w0, w1 in ((0.0, ra), (ra, 1.0)):
                v, t = _grid(surface(s0, s1, face, w0, w1))
                if (face * side) > 0:
                    t = t[:, ::-1]
                pieces.append((v, t))
    # the rims along the bit's top and foot, each its own strip, joining the two faces
    for col in (0, W_ROWS):
        F, B = surface(0.0, 1.0, -1.0)[:, col], surface(0.0, 1.0, 1.0)[:, col]
        v, t = _strip(F, B)
        if (col == 0) == (side > 0):
            t = t[:, ::-1]
        pieces.append((v, t))
    return pieces


def _lathe(z, r, caps=(False, False)):
    """A turned piece up +Z: rings at heights `z`, radius `r`."""
    th = np.linspace(0, 2 * np.pi, RING, endpoint=False)
    P = np.stack([np.outer(r, np.cos(th)), np.outer(r, np.sin(th)), np.repeat(z[:, None], RING, 1)], -1)
    P = np.concatenate([P, P[:, :1]], axis=1)
    v, t = _grid(P)
    t = t[:, ::-1]
    v, t = list(v), list(t)
    n = RING + 1
    for end, (on, i) in enumerate(zip(caps, (0, len(z) - 1))):
        if on:
            mid = len(v)
            v.append([0.0, 0.0, z[i]])
            for j in range(RING):
                p, q = i * n + j, i * n + j + 1
                t.append((mid, p, q) if end == 0 else (mid, q, p))
    return np.array(v, dtype=np.float64), np.array(t, dtype=np.int64)


def _haft(S):
    z = np.linspace(0.0, S['haft_len'] + 0.02, 30)
    r = S['haft_r'] * (1.0 + 0.12 * z / max(S['haft_len'], 1e-6))
    return _lathe(z, r, caps=(True, False))


def _socket(S):
    """The head's turned pieces, each (vertices, triangles, material): the socket, a bulb from a lip on the haft, wide
    over most of its height and narrowing to its top; the band of wood over it; the collar and the spike to its
    point."""
    h0, L, R, hr = S['haft_len'], S['sock_len'], S['sock_r'], S['haft_r'] * 1.12
    u = np.array([0.0, 0.03, 0.06, 0.1, 0.2, 0.4, 0.6, 0.75, 0.86, 0.94, 1.0])
    f = np.array([0.15, 0.25, 0.12, 0.45, 0.85, 1.0, 1.0, 0.92, 0.72, 0.55, 0.45])   # the haft's girth 0, its widest 1
    body = _lathe(h0 + u * L, hr + (R - hr) * f, caps=(True, True))
    top = h0 + L
    bh = S.get('band_h', 0.012)
    band = _lathe(np.array([top - 0.002, top + bh + 0.002]), np.full(2, 0.72 * R))
    sz = top + bh + np.array([0.0, 0.002, 0.008, 0.012, 0.016]) * (R / 0.03)
    sr = R * np.array([0.8, 0.86, 0.86, 0.74, 0.62])
    tz = sz[-1] + (S['spike_len'] - (sz[-1] - top - bh)) * np.array([0.25, 0.5, 0.75, 0.92, 1.0])
    tr = np.minimum(S['spike_r'], sr[-1]) * np.array([0.85, 0.62, 0.36, 0.13, 0.0])
    spike = _lathe(np.concatenate([sz, tz]), np.concatenate([sr, tr]), caps=(True, False))
    return [(*body, 0), (*band, 1), (*spike, 0)]


def _prong(S):
    """The prong under the back bit: a short cone out of the socket's side (-X), below the bit's root."""
    n = max(S.get('prong', 0.0), 1e-4)
    z = np.array([0.0, 0.3, 0.7, 1.0]) * n
    v, t = _lathe(z, np.array([1.0, 0.8, 0.45, 0.0]) * 0.22 * S['sock_r'], caps=(True, False))
    at = S['haft_len'] + 0.55 * S['sock_len'] - 0.5 * S['bit_h'] - 0.25 * S['sock_r']
    out = np.stack([-(S['sock_r'] * 0.8 + v[:, 2]), v[:, 1], at + v[:, 0]], axis=1)   # turned to point out along -X
    return out, t[:, ::-1]


def battleaxe(S):
    """The axe's (vertices, triangles, material a triangle): materials 0 the head's metal, 1 the haft's wood."""
    pieces = [(*_haft(S), 1), *_socket(S), (*_prong(S), 0)]
    for side in (1, -1):
        pieces += [(v, t, 0) for v, t in _bit(S, side)]
    vs, ts, ms, base = [], [], [], 0
    for v, t, m in pieces:
        vs.append(v)
        ts.append(t + base)
        ms.append(np.full(len(t), m, dtype=np.int64))
        base += len(v)
    return np.concatenate(vs), np.concatenate(ts), np.concatenate(ms)


def wood(name, dark, light):
    """A haft's wood: its grain long streaks up the haft, dark between bright, faintly mottled."""
    import bpy
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    L = nt.links
    b = nt.nodes['Principled BSDF']
    b.inputs['Roughness'].default_value = 1.0
    b.inputs['Specular IOR Level'].default_value = 0.0
    b.inputs['Metallic'].default_value = 0.0
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type = 'GEOMETRY'
    at.attribute_name = 'rest'
    mp = nt.nodes.new('ShaderNodeMapping')
    mp.inputs['Scale'].default_value = (110.0, 110.0, 5.0)   # the grain runs up the haft
    L.new(at.outputs['Vector'], mp.inputs['Vector'])
    grain = nt.nodes.new('ShaderNodeTexNoise')
    grain.inputs['Scale'].default_value = 1.0
    grain.inputs['Detail'].default_value = 2.0
    grain.inputs['Distortion'].default_value = 0.8
    L.new(mp.outputs['Vector'], grain.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.3, (*dark, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.7, (*light, 1)
    L.new(grain.outputs['Fac'], ramp.inputs['Fac'])
    L.new(ramp.outputs['Color'], b.inputs['Base Color'])
    return m
