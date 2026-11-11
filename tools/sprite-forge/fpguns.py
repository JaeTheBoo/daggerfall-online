"""The Dwarven Thunderlock and the Dwarven Pistolet in first person: the forge's own guns (guns3p.py, brass and dark
steel) in the arm every first-person hand wears (fparm.py, closed as the torch's fist closes, fptorch.arm), drawn as
held things are (fpheldforge.py): the gun alone in each finish, and the hands alone in the bare glove or any armour
set, cut where the gun lies nearer the eye. The frames are the game's own strips' (combat/gun/thunderlockStrip.js,
pistolStrip.js): the Thunderlock's seven 160 x 98 (the rest, the shot, two of smoke, three settling) and the Pistolet's
six 88 x 113 (the rest, the shot, four settling), so the gun lanes draw them as they drew the strips before.

A gun is one part, the gun and its arms rigid. Its space is the barrel's: +Z along the bore toward the muzzle, the root
on the bore's line where the fist holds it, the gun's belly (its grip, its guard) toward +X at no roll. The
Thunderlock's left fist closes round its forestock, the bore its handle's axis, and the right holds its grip; the
Pistolet's one right fist holds its grip. The right fist is the left one mirrored. Each is laid by its own forearm:
the fist on what it holds, the forearm turned to leave behind the grip or below the forestock."""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # run as a script, the forge's modules beside it
import fparm  # noqa: E402
import fptorch  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
OWN = ('brass', 'steel', 'stock', 'teal', 'flint', 'bore')   # guns3p.FINISH's roles, in its order
EXTRA = fptorch.EXTRA
CLASSES = {n: 7 for n in OWN}
SHEETS = ()
GRADE_AS = {}
# the arm's sizes are the torch's fitted ones (specs/TORCH-shape.json): the same hand holds every held thing
ARM = {'hand': 1.2934, 'fist': 1.0, 'arm_r': 1.293, 'cuff': 1.7283, 'thumb': 1.0, 'e_bend': 18.0, 'e_swing': 180.0}
SHAPES = {
    # a fist's girth (`*_r`), its place along what it holds (`*_at`, metres), its turn about it (`*_turn`: where the
    # forearm leaves, 0 straight back under the gun) and its wrist bent toward the thumb or the little finger
    # (`*_tilt`): `grip_` the right fist on the grip, its forearm dropping back to the shoulder. `fore_` the left hand
    # open under the Thunderlock's forestock: its palm `fore_palm` under the wood, `fore_side` to the gun's left, its
    # fingers `fore_turn` degrees from forward toward the gun's right
    'thunderlock': {'focal': 200.0, 'aspect': 1.0, **ARM, 'kind': 'thunderlock', 'finish': 'plain', 'grip_r': 0.0185,
                    'grip_at': 0.0, 'grip_turn': 0.0, 'grip_tilt': -25.0, 'fore_r': 0.0175, 'fore_at': 0.0,
                    'fore_palm': 0.014, 'fore_side': 0.026, 'fore_turn': 48.0},
    'pistolet': {'focal': 200.0, 'aspect': 1.0, **ARM, 'kind': 'pistolet', 'finish': 'plain', 'grip_r': 0.0215,
                 'grip_at': 0.0, 'grip_turn': 0.0, 'grip_tilt': -20.0},   # the model's origin is the high hold
}
# the lock's moving parts, by the frame (each pose's, from its spec's `lock`): the cock let fall forward from cocked
# onto the frizzen, the frizzen flung open off the pan; degrees forward about the line across the gun
JOINTS = (('cock', 4.0, (0.0, 50.0), 10.0, 0.0), ('frizzen', 4.0, (0.0, 90.0), 10.0, 0.0))
FINISHES = ('plain', 'gilded')   # guns3p.FINISHES


def _unit(v):
    v = np.asarray(v, dtype=np.float64)
    return v / max(np.linalg.norm(v), 1e-12)


def _frame(z, x):
    """An orthonormal frame (columns x, y, z) with its z along `z` and its x as near `x` as square to it allows."""
    z = _unit(z)
    x = _unit(np.asarray(x, dtype=np.float64) - z * (np.asarray(x) @ z))
    return np.stack([x, np.cross(z, x), z], axis=1)


_GUNS = {}
_LABELS = {}   # each gun's vertices: 1 the cock's, 2 the frizzen's, 0 the rest


def gun_mesh(kind, finish):
    """The gun in its own frame (guns3p.py: the grip at the origin, the bore up +Z, the belly toward +X): (vertices,
    triangles, material index among OWN), read off its Blender model once and its objects let go."""
    import guns3p
    key = (kind, finish)
    if key in _GUNS:
        return _GUNS[key]
    import bpy
    build = guns3p.build_thunderlock if kind == 'thunderlock' else guns3p.build_pistolet
    obs = build(finish, name=f'fp.{kind}.{finish}')
    dg = bpy.context.evaluated_depsgraph_get()
    vs, qs, ms, ls, at = [], [], [], [], 0
    for ob in obs:
        ev = ob.evaluated_get(dg)
        me = ev.to_mesh()
        me.calc_loop_triangles()
        mw = np.array(ob.matrix_world)
        co = np.array([v.co[:] for v in me.vertices], dtype=np.float64)
        co = co @ mw[:3, :3].T + mw[:3, 3]
        tris = np.array([t.vertices[:] for t in me.loop_triangles], dtype=np.int64).reshape(-1, 3)
        # a material's role is its name's fourth part (guns3p.materials_of: class.Gun.finish.role), whatever Blender
        # numbers a second build's copy
        names = [ob.material_slots[t.material_index].material.name.split('.')[3] for t in me.loop_triangles]
        vs.append(co)
        qs.append(tris + at)
        ms.append(np.array([OWN.index(n) for n in names], dtype=np.int64))
        part_of = ob.name.rsplit('.', 1)[-1]
        ls.append(np.full(len(co), 1 if part_of in guns3p.COCK_PARTS else 2 if part_of == 'frizzen' else 0))
        at += len(co)
        ev.to_mesh_clear()
    for ob in obs:
        bpy.data.objects.remove(ob, do_unlink=True)
    _GUNS[key] = (np.concatenate(vs), np.concatenate(qs), np.concatenate(ms))
    _LABELS[key] = np.concatenate(ls)
    return _GUNS[key]


def root(kind):
    """The part's root in the gun's own frame: on the bore's line, where the fist holding the barrel side is."""
    import guns3p
    if kind == 'thunderlock':
        return np.array(guns3p.FORESTOCK) - np.array([guns3p.FORE_DROP, 0.0, 0.0])   # the forestock's fist, on the bore
    return np.array([guns3p.MUZZLE['pistolet'][0], 0.0, 0.0])   # over the grip, on the bore


def muzzle(kind):
    """The muzzle in the part's space."""
    import guns3p
    return np.array(guns3p.MUZZLE[kind]) - root(kind)


def length(S, part=None):
    """How far the muzzle reaches up the part's axis: what a pose aims along."""
    return float(muzzle(S['kind'])[2])


def _grip_axis(kind):
    """Up a grip toward its barrel, in the gun's own frame: its line raked back from square (guns3p.RAKE)."""
    import guns3p
    r = math.radians(guns3p.rake(kind))
    return _unit([-math.cos(r), 0.0, math.sin(r)])


def _arm(S, radius, tilt):
    """The left arm closed on a handle of `radius` along +Z through the origin (fptorch.arm, the torch's fist), its
    wrist bent `tilt` degrees, and the way its forearm runs from the wrist to the elbow."""
    v, q, m = fptorch.arm(S, {'l_tilt': tilt}, radius, OWN)
    elbow, wrist = fptorch._marks_of(fptorch.grip_shape(S, radius), v)
    return v, q, m, _unit(v[elbow].mean(axis=0) - v[wrist].mean(axis=0))


def _turned(v, axis, deg):
    """`v` turned `deg` degrees about the unit `axis`."""
    a = math.radians(deg)
    k = np.asarray(axis, dtype=np.float64)
    return v * math.cos(a) + np.cross(k, v) * math.sin(a) + k * (k @ v) * (1 - math.cos(a))


def _laid(arm, at, axis, side, turn, mirror=False):
    """`arm` laid with its handle along `axis` through `at`, its forearm leaving toward `side` (square to the axis, in
    the gun's own frame) turned `turn` degrees about the axis; `mirror` makes the left arm a right one."""
    v, q, m, fore = arm
    v = v.copy()
    if mirror:
        v[:, 0] = -v[:, 0]
        q = q[:, ::-1]
        fore = fore * np.array([-1.0, 1.0, 1.0])
    A = _frame([0.0, 0.0, 1.0], fore)
    B = _frame(axis, _turned(_unit(side), _unit(axis), turn))
    return (v @ (B @ A.T).T) + np.asarray(at, dtype=np.float64), q, m


def _grip_front(kind):
    """The grip's front, toward the muzzle, square to its axis, in the gun's own frame."""
    import guns3p
    r = math.radians(guns3p.rake(kind))
    return np.array([math.sin(r), 0.0, math.cos(r)])


def hold_pose(S, hold):
    """A hold as the eye sees it, made a pose (fpstage.pose_matrix's base, depth, tip and roll): `grip` the screen point
    the grip's middle lies on, `depth` how far before the eye it is (metres), the bore turned `yaw` degrees left of
    straight ahead and `pitch` up, the gun canted `cant` degrees from its belly hung straight down the screen."""
    import fpstage
    kind = S['kind']
    y, p = math.radians(hold['yaw']), math.radians(hold['pitch'])
    d = np.array([-math.sin(y) * math.cos(p), math.cos(y) * math.cos(p), math.sin(p)])
    down = _unit(np.array([0.0, 0.0, -1.0]) - d * -d[2])
    belly = _turned(down, d, hold.get('cant', 0.0))
    g = fpstage.unproject(hold['grip'][0], hold['grip'][1], hold['depth'], S)
    at = g - root(kind)[2] * -d - (-root(kind)[0]) * belly   # the grip lies below the bore and behind the root
    tip = at + d * length(S)
    (bu, tu), (bv, tv), (bd, _) = fpstage.project(np.stack([at, tip]), S)
    pose = {'base': [float(bu), float(bv)], 'depth': float(bd), 'tip': [float(tu), float(tv)], 'roll': 0.0}
    M, _ = fpstage.pose_matrix(pose, S, length(S))
    w0, dd = M[:3, 0], M[:3, 2]
    pose['roll'] = math.degrees(math.atan2(float(belly @ np.cross(dd, w0)), float(belly @ w0)))
    return pose


# the support hand under the Thunderlock's forestock: open, not a fist. Its palm up under the wood, the fingers curled
# up its far side, the thumb along the near one, the wrist bent so the forearm drops away (fphand.JOINTS)
CRADLE = {'knuckle': 55.0, 'fold': 65.0, 'spread': 4.0, 'thumb_in': 20.0, 'thumb_bend': 15.0, 'wrist': -50.0,
          'tilt': 0.0}
# the palm as the rest arm holds it (fparm.arm, the left): its thumb's side, the way it faces, the fingers' way
PALM_REST = np.array([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]]).T


def _kabsch(a, b):
    """The rotation that best turns points `a` onto `b`, both about their middles."""
    H = (a - a.mean(axis=0)).T @ (b - b.mean(axis=0))
    U, _, Vt = np.linalg.svd(H)
    d = np.sign(np.linalg.det(Vt.T @ U.T))
    return Vt.T @ np.diag([1.0, 1.0, d]) @ U.T


def _cradle(S, at, fingers, own):
    """The left arm, its hand open (CRADLE), its palm's middle at `at` facing up the gun's own -X, its fingers' way
    `fingers` (square to that), dressed as fptorch.arm dresses a fist, its upper arm leading off past the screen:
    (vertices, triangles, material a triangle among fptorch.mats(armour, own))."""
    import fpbow
    import fphand
    G = fptorch.grip_shape(S, S['fore_r'])
    v, q, m = fpbow._rest_arm(G, 'L')
    k = fpbow.hand_k(G, 'L')
    R = fparm._RIGS[(k, G.get('cuff') or k, len(v))]
    vp = fphand.pose(v, R, {**{j[0]: j[4] for j in fphand.JOINTS}, **CRADLE})
    palm = R['piece'] == 0
    turned = _kabsch(v[palm], vp[palm]) @ PALM_REST   # the palm's frame as the pose leaves it
    up = np.array([-1.0, 0.0, 0.0])
    f = _unit(np.asarray(fingers, dtype=np.float64) - up * (up @ np.asarray(fingers)))
    target = np.stack([np.cross(up, f), up, f], axis=1)
    Q = target @ turned.T
    out = (vp - vp[palm].mean(axis=0)) @ Q.T + np.asarray(at, dtype=np.float64)
    elbow, wrist = fptorch._marks_of(G, v)
    uv, uq = fptorch.upper_arm(S, out[elbow].mean(axis=0), out[wrist].mean(axis=0), Q @ turned[:, 1] * -1.0)
    v2, q2, m2 = fpbow._join([(out, q, m), (uv, uq, 0)])
    m2 = np.asarray(m2).copy()
    past = m2 >= len(fpbow.MATS)   # an armour set's pieces, counted past the bow's own materials (fptorch.arm)
    m2[past] = m2[past] - len(fpbow.MATS) + len(fparm.mats()) + len(own)
    return v2, q2, m2


def scene(S, pose=None):
    """The gun and its arms in the part's space: (vertices, triangles, material a triangle among
    fptorch.mats(armour, OWN)). The right fist on the grip, its forearm leaving behind it; on the Thunderlock the
    left hand open under the forestock, cradling it."""
    import guns3p
    kind = S['kind']
    gv, gq, gm = gun_mesh(kind, S.get('finish', 'plain'))
    g = _grip_axis(kind)
    pieces = [(gv, gq, gm + len(fparm.mats())),
              _laid(_arm(S, S['grip_r'], S['grip_tilt']), g * S['grip_at'], g, -_grip_front(kind), S['grip_turn'],
                    mirror=True)]
    if kind == 'thunderlock':   # the support hand cradling the forestock from under it (_cradle)
        bottom = -guns3p.BORE['thunderlock'] + guns3p.FORE_BOTTOM
        at = (bottom + S['fore_palm'], S['fore_side'], guns3p.FORESTOCK[2] + S['fore_at'])
        pieces.append(_cradle(S, at, (0.0, -math.cos(math.radians(S['fore_turn'])),
                                      math.sin(math.radians(S['fore_turn']))), OWN))
    v, q, m = fptorch._join(pieces)
    return v - root(kind), q, m


def part(S):
    return scene(S)


def posed(v, pose, S):
    """The part at a pose: the gun's cock and frizzen turned as the frame's `cock` and `frizzen` turn them (degrees
    forward, about the lines across the gun through their pivots, guns3p.lock_pivots); the rest as it stands."""
    import guns3p
    kind = S['kind']
    labels = _LABELS.get((kind, S.get('finish', 'plain')))
    if labels is None:
        return v
    out = np.array(v, dtype=np.float64, copy=True)
    for label, joint, pivot in zip((1, 2), ('cock', 'frizzen'), guns3p.lock_pivots(kind)):
        deg = pose.get(joint, 0.0)
        if not deg:
            continue
        sel = np.zeros(len(out), dtype=bool)
        sel[:len(labels)] = labels == label   # the gun leads the part's vertices (scene)
        pv = pivot - root(kind)
        a = math.radians(deg)
        dz, dx = out[sel, 2] - pv[2], out[sel, 0] - pv[0]   # forward is +Z, up is -X
        out[sel, 2] = pv[2] + dz * math.cos(a) - dx * math.sin(a)
        out[sel, 0] = pv[0] + dz * math.sin(a) + dx * math.cos(a)
    return out


def palette():
    """The gun's own materials in the finish the shape names (guns3p.materials_of), by their names in OWN: its metals
    as they shine, its wood matte, as the fitter lights wood (fpmodel._diffuse), so the lamp by the eye never glares
    off the stock nearest it."""
    import guns3p
    import fpmodel
    finish = fpmodel.SHAPE.get('finish', 'plain')
    own = guns3p.materials_of(finish)
    own['stock'] = fpmodel._diffuse(own['stock'])
    for n, lift in (('brass', 1.0), ('steel', 2.2)):   # a mirror of a dark room is black: the metals take the lamp's
        for node in own[n].node_tree.nodes:           # light as well, the dark steel lifted to read as steel, not soot
            if node.type == 'BSDF_PRINCIPLED':
                node.inputs['Metallic'].default_value = 0.35
                c = node.inputs['Base Color'].default_value
                node.inputs['Base Color'].default_value = (c[0] * lift, c[1] * lift, c[2] * lift, 1.0)
                node.inputs['Roughness'].default_value = max(node.inputs['Roughness'].default_value, 0.38)
    return {n: own[n] for n in OWN}


def variants(rec):
    return FINISHES


def set_variant(S, variant):
    S['finish'] = variant


def object_name(rec, variant):
    return 'Gun' if variant == 'plain' else 'GunGilded'


def record_name(rec, r, variant):
    return r


# the shot: a Pellet's aetherium unbound as lightning at the muzzle. Sizes in metres at the muzzle, so the blast is the
# gun's own size however far it lies. The flash: a white-hot core (the game finds the muzzle by its brightest body,
# gunFlash.js), a blue bloom, a flame tongue thrown ahead along the barrel, spikes round it, lightning arcs and sparks.
# A frame's `flash` (its pose's, from the spec) scales it: the shot's frame whole, the next a dying flicker.
BLAST = {'core': 0.026, 'bloom': 0.068, 'halo': 0.12, 'tongue': 0.22, 'spikes': 11, 'spike': (0.07, 0.16), 'arcs': 6,
         'arc': (0.12, 0.26), 'sparks': 22, 'spark': (0.06, 0.32)}
WHITE, PALE, BLUE = (255, 255, 250), (196, 230, 255), (92, 170, 255)
# the flicker's own: its heat a step down, under the white-hot the game reads the shot's frame by (gunFlash.js)
FLICKER_WHITE, FLICKER_PALE = (176, 212, 246), (140, 190, 240)
# the smoke after it, each frame's puffs: (radius, alpha, rise, drift along the barrel), metres; it billows, rises and
# thins over the frames that follow the shot
SMOKE = {1: [(0.045, 0.70, 0.000, 0.06), (0.035, 0.60, 0.010, 0.12)],
         2: [(0.070, 0.92, 0.006, 0.07), (0.055, 0.85, 0.028, 0.03), (0.050, 0.80, 0.004, 0.14), (0.040, 0.70, 0.030,
                                                                                               0.19)],
         3: [(0.090, 0.82, 0.028, 0.09), (0.072, 0.74, 0.060, 0.04), (0.066, 0.66, 0.036, 0.17), (0.052, 0.56, 0.066,
                                                                                               0.21)],
         4: [(0.104, 0.60, 0.058, 0.11), (0.084, 0.52, 0.095, 0.06), (0.076, 0.46, 0.074, 0.20)],
         5: [(0.114, 0.34, 0.088, 0.13), (0.094, 0.28, 0.126, 0.08)],
         6: [(0.122, 0.16, 0.118, 0.15)]}
SMOKE_TONES = ((122, 120, 116), (172, 170, 164), (206, 204, 198))   # its foot, its body, its lit crown: never white-hot
GLINT_TOP = 208.0   # the brightest the gun's own metal may be: under the game's white-hot (gunFlash.js FLASH_LUMA)
GLOW_POWER = 160.0   # watts of the flash's light on the gun and the hands, at a frame's whole flash
GLOW_COLOUR = (0.62, 0.8, 1.0)


def glow_point(S):
    """Where the flash lights the gun from: a little ahead of the muzzle (fpheldforge.py `_flame_light`)."""
    return muzzle(S['kind']) + np.array([0.0, 0.0, 0.04])


def glow_power(pose):
    """The flash's light at this frame: its whole power on the shot, a flicker after, none at rest."""
    return GLOW_POWER * pose.get('flash', 0.0)


def over(eye, scr, pose, part, frame):
    """The shot's blast and the smoke after it, drawn at the muzzle over the gun's own layer."""
    import fpmodel
    import fpstage
    S = fpmodel.SHAPE
    M = eye.matrix(pose, part, S)
    tip = (M @ np.array([*muzzle(S['kind']), 1.0]))[:3]
    ahead = (M @ np.array([*(muzzle(S['kind']) + np.array([0.0, 0.0, 0.05])), 1.0]))[:3]
    (u, a), (v, b) = (tuple(float(x) for x in c) for c in fpstage.project(np.stack([tip, ahead]), S)[:2])
    way = np.array([a - u, b - v])
    way = way / max(np.linalg.norm(way), 1e-6)   # the barrel's way on the screen, toward the muzzle
    ppm = S['focal'] / max(float(tip[1]), 0.05)   # pixels a metre at the muzzle
    out = np.array(scr, dtype=np.float64, copy=True)
    h, w = out.shape[:2]
    lum = out[..., 0] * 0.299 + out[..., 1] * 0.587 + out[..., 2] * 0.114
    glint = lum > GLINT_TOP   # the metal's own glints kept under white-hot: only the shot burns so (gunFlash.js)
    out[glint, :3] *= (GLINT_TOP / lum[glint])[:, None]
    yy, xx = np.mgrid[0:h, 0:w] + 0.5
    rng = np.random.default_rng(97 * frame + (1 if S['kind'] == 'thunderlock' else 2))

    def blot(cx, cy, r, rgb, alpha, soft=1.0):
        r = max(r, 0.8)
        k = np.clip(1.0 - np.hypot(xx - cx, yy - cy) / r, 0.0, 1.0) ** soft * alpha
        under = out[..., 3] / 255.0
        a_out = k + under * (1 - k)
        rgb_out = (np.array(rgb) * k[..., None] + out[..., :3] * (under * (1 - k))[..., None])
        out[..., :3] = np.where(a_out[..., None] > 0, rgb_out / np.maximum(a_out[..., None], 1e-6), out[..., :3])
        out[..., 3] = 255.0 * a_out

    def dot(x, y, rgb):
        if 0 <= int(y) < h and 0 <= int(x) < w:
            out[int(y), int(x)] = (*rgb, 255.0)

    def turned(t):   # the barrel's way turned t radians on the screen
        return np.array([way[0] * np.cos(t) - way[1] * np.sin(t), way[0] * np.sin(t) + way[1] * np.cos(t)])
    for r, alpha, rise, drift in SMOKE.get(frame, []):   # the smoke first: the fire burns in front of it
        cx, cy, rr = u + way[0] * drift * ppm, v + way[1] * drift * ppm - rise * ppm, r * ppm
        blot(cx, cy + 0.15 * rr, rr, SMOKE_TONES[0], alpha, 1.3)
        blot(cx - 0.1 * rr, cy - 0.1 * rr, 0.85 * rr, SMOKE_TONES[1], alpha, 1.4)
        blot(cx - 0.25 * rr, cy - 0.3 * rr, 0.5 * rr, SMOKE_TONES[2], alpha * 0.8, 1.6)
    k = pose.get('flash', 0.0)
    white, pale = (WHITE, PALE) if k >= 0.5 else (FLICKER_WHITE, FLICKER_PALE)   # the flicker after: never white-hot
    if k > 0:
        B = {n: (val * ppm * k if isinstance(val, float) else val) for n, val in BLAST.items()}
        blot(u, v, B['halo'], BLUE, 0.6, 1.2)   # the halo
        for t in np.linspace(0.0, 1.0, 12):   # the tongue thrown ahead, narrowing
            c = np.array(pale) * (1 - t) + np.array(BLUE) * t
            blot(u + way[0] * B['tongue'] * t, v + way[1] * B['tongue'] * t, B['bloom'] * (1.0 - 0.75 * t), c, 0.85)
        for n in range(B['spikes']):   # spikes round it, the longest ahead
            ang = rng.uniform(-2.4, 2.4) if n % 3 else rng.uniform(-0.6, 0.6)
            d = turned(ang)
            length = rng.uniform(*BLAST['spike']) * ppm * k * (1.0 if abs(ang) < 0.8 else 0.6)
            for t in np.linspace(0.0, 1.0, 10):
                blot(u + d[0] * length * t, v + d[1] * length * t, (1.0 - t) * B['bloom'] * 0.35 + 0.6,
                     np.array(white) * (1 - t) + np.array(BLUE) * t, 0.9)
        for n in range(B['arcs']):   # lightning: jagged arcs leaping ahead and out
            d = turned(rng.uniform(-1.3, 1.3))
            length = rng.uniform(*BLAST['arc']) * ppm * k
            px, py = u, v
            for step in range(8):
                kink = turned(rng.uniform(-1.3, 1.3))
                nx = px + (d[0] * 0.65 + kink[0] * 0.35) * length / 8
                ny = py + (d[1] * 0.65 + kink[1] * 0.35) * length / 8
                for t in np.linspace(0.0, 1.0, 8):
                    blot(px + (nx - px) * t, py + (ny - py) * t, 2.2, BLUE, 0.6)
                    blot(px + (nx - px) * t, py + (ny - py) * t, 1.1, white, 1.0)
                px, py = nx, ny
        for n in range(B['sparks']):   # sparks flung ahead
            d = turned(rng.normal(0.0, 0.9))
            r = rng.uniform(*BLAST['spark']) * ppm * k
            blot(u + d[0] * r, v + d[1] * r, 1.4, pale, 0.7)
            dot(u + d[0] * r, v + d[1] * r, white)
        blot(u, v, B['bloom'], pale, 1.0, 0.8)   # the fireball
        blot(u + way[0] * B['core'], v + way[1] * B['core'], max(B['core'], 3.0), white, 1.0, 0.3)   # its white heart
    out[..., 3] = np.where(out[..., 3] < 24, 0.0, out[..., 3])   # the faintest wisps dropped: the game cuts at half
    return np.clip(out, 0, 255).astype(scr.dtype)


def holds(rec):
    """A record's frames as holds: its `hold` (the rest), each frame moved by its `kick` (the grip's screen move [du,
    dv], metres nearer the eye, degrees the muzzle rises, degrees more cant): the shot thrown back and up, then
    settling to the rest."""
    h = rec['hold']
    out = []
    for du, dv, back, rise, cant in rec['kick']:
        out.append({**h, 'grip': [h['grip'][0] + du, h['grip'][1] + dv], 'depth': h['depth'] - back,
                    'pitch': h['pitch'] + rise, 'cant': h.get('cant', 0.0) + cant})
    return out


def write_fit(spec_path):
    """The spec's poses (<spec>-fit.json) made from its records' holds, each frame a pose fpstage.pose_matrix places."""
    __import__('bpy')   # Blender first: the gun's model reads its mathutils
    import fpforge
    import fpmodel
    spec = fpforge.load(spec_path)
    table = {}
    for r, rec in enumerate(spec['records']):
        S = fpmodel.shape_for(r)
        flash, lock = rec.get('flash', []), rec.get('lock', [])
        for f, h in enumerate(holds(rec)):
            cock, frizzen = lock[f] if f < len(lock) else (0.0, 0.0)
            table[f'{r}:{f}'] = {**hold_pose(S, h), 'flash': flash[f] if f < len(flash) else 0.0, 'cock': cock,
                                 'frizzen': frizzen}
    fpforge.write_table(spec_path[:-len('.json')] + '-fit.json', table)
    return table


HAND_GRADE_FROM = 'WEAPON10'   # the fists, whose glove and sleeve every first-person hand wears


def write_grade(spec_path):
    """The hands' grade under the guns' own light (<spec>-grade.json): the fists' colours (HAND_GRADE_FROM) laid share
    for share over this light's spread of the glove's and the sleeve's brightness at the rest pose, so the hands shade
    as the fists do although the guns are lit to show their wood and metal."""
    __import__('bpy')
    import json
    import fpforge
    import fpheldforge
    import fpmodel
    spec = fpforge.load(spec_path)
    weapon = spec['weapon']
    fpmodel.WEAPONS[weapon] = {**fpmodel.WEAPONS[weapon], 'mats': fptorch.mats(None, OWN)}
    fpmodel.palette = fptorch.with_torch(fpmodel.palette, palette, None)
    eye = fpheldforge._eye(spec, 32, sys.modules[__name__])
    part, pose = fpforge.part_of(spec, spec['records'][0]), fpforge.FIT['0:0']
    work = eye.screen(pose, part, raw=True)
    ids = eye.id_map(pose, part)
    lum = work[..., :3].astype(np.float64).mean(axis=2)
    ref = json.load(open(os.path.join(HERE, 'specs', f'{HAND_GRADE_FROM}-grade.json')))
    table = {}
    for n in fparm.mats():
        (key, g), = ref[n].items()
        seen = (ids == eye.names.index(n) + 1) & (work[..., 3] > 0)
        if seen.sum() < 20:   # out of sight at rest (the Pistolet's sleeve): the fists' own grade
            table[n] = ref[n]
            continue
        src = np.percentile(lum[seen], np.linspace(0.0, 100.0, len(g[0])))
        table[n] = {key: [[round(float(v), 2) for v in src], *g[1:]]}
    with open(spec_path[:-len('.json')] + '-grade.json', 'w') as fh:
        json.dump(table, fh, indent=1)
        fh.write('\n')
    return table


if __name__ == '__main__':
    path = sys.argv[sys.argv.index('--spec') + 1]
    write_grade(path) if '--grade' in sys.argv else write_fit(path)
