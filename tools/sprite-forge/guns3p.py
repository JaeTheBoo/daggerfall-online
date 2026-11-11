"""The Dwarven Thunderlock and the Dwarven Pistolet as the forge builds them: Dwemer work in brass and dark steel, in
the Pistolet's language (tools/modelPistolet.mjs: an octagonal barrel ringed in brass, a rounded brass lock with a teal
enamel medallion on each side, a curled hammer, a brass guard and a teal grip raked back to a flared brass butt).

The Pistolet is that model's own parts, its units Morrowind's (69.99 a metre) drawn a quarter larger (`PISTOL_UNIT`), so
its barrel's flats and bands read at a sprite's size. The Thunderlock is a long gun of the same make: a long octagonal
barrel banded in brass to a stepped brass muzzle, the tonal coil the lore winds round its breech, a heavy brass lock
under a curled hammer, a raked grip and a dark steel stock to a brass butt plate. Each has a gilded twin, the
Hourlock's and the Sunken Sovereign's gold leaf (`FINISH`). Neither is dyed.

A gun's own frame is a held weapon's (gear.py): the right fist's grip at the origin, its muzzle up +Z. Its belly (the
grip, the guard) hangs toward +X, its top (the hammer) toward -X, and its right side, the lock's, is -Y. The parts are
laid out in the gun's space, x its right, y ahead, z up, and turned into that frame as they are made (`_frame`)."""
import math

import numpy as np

import metals

PISTOL_UNIT = 1.25 / 69.99125109   # a Morrowind unit of tools/modelPistolet.mjs, a quarter larger, in metres
GRIP_RAKE = 12.0     # degrees the grips are raked back from square to the barrel (modelPistolet.mjs GRIP_RAKE)
# each finish's colours (sRGB), the plain the Pistolet model's own (modelPistolet.mjs PALETTE), its steel darker so a
# barrel reads as dark steel beside the brass; the gilded every metal gold leaf, the enamel a deep gold
FINISH = {
    'plain': {'brass': (176, 128, 52), 'steel': (92, 96, 104), 'stock': (70, 72, 78), 'teal': (44, 124, 118),
              'flint': (104, 100, 94), 'bore': (22, 20, 18)},
    'gilded': {'brass': (214, 164, 62), 'steel': (218, 186, 108), 'stock': (176, 136, 60), 'teal': (150, 102, 32),
               'flint': (150, 128, 84), 'bore': (30, 24, 14)},
}
FINISHES = tuple(FINISH)
KINDS = ('thunderlock', 'pistolet')
# the layers held in the hand: each gun in each finish in the right fist, and the Pistolet in the left for a pair
HELD = tuple(f'{kind}{"" if f == "plain" else "_" + f}' for kind in KINDS for f in FINISHES)
OFF = tuple(f'pistolet{"" if f == "plain" else "_" + f}_l' for f in FINISHES)
# where a gun's muzzle is in its own frame (the bore over the grip, -X), where the left fist holds the Thunderlock's
# forestock under its barrel (`FORE_DROP` under the bore), and the middle of its butt plate, set to the shoulder aimed
MUZZLE = {'thunderlock': (-0.105, 0.0, 0.766), 'pistolet': (-6.35 * PISTOL_UNIT, 0.0, 17.66 * PISTOL_UNIT)}
FORE_DROP = 0.034
FORESTOCK = (MUZZLE['thunderlock'][0] + FORE_DROP, 0.0, 0.40)
BUTT = (-0.024, 0.0, -0.315)


def _frame(p):
    """Points in the gun's space (x its right, y ahead, z up) in its own frame: +X down, -Y its right, +Z ahead."""
    p = np.asarray(p, dtype=np.float64)
    return np.stack([-p[..., 2], -p[..., 0], p[..., 1]], axis=-1)


def _rings(name, loops, mat, caps=(True, True), smooth=True):
    return metals.rings(name, [_frame(lp) for lp in loops], mat, caps=caps, smooth=smooth)


def _along_y(name, profile, mat, sec='round', at=(0.0, 0.0), sides=16, caps=(True, True), smooth=True):
    """A part turned along the barrel's line: `profile` its (radius, y) in order, its section `sec`, its axis through
    (x, z) `at`. A flat of an octagon lies on top."""
    s = metals.section(sec, 1.0, 1.0, sides)
    if sec == 'octagon':
        a = math.pi / 8
        s = s @ np.array([[math.cos(a), math.sin(a)], [-math.sin(a), math.cos(a)]])
    loops = [np.stack([at[0] + r * s[:, 0], np.full(len(s), y), at[1] + r * s[:, 1]], 1) for r, y in profile]
    return _rings(name, loops, mat, caps=caps, smooth=smooth)


def _swept(name, path, half, mat, sec='square'):
    """A section swept along `path` (gun-space points), `half(t)` its half-sizes (across x, along the bend) at share
    `t` of the way."""
    path = np.asarray(path, dtype=np.float64)
    s = metals.section(sec, 1.0, 1.0, 12)
    loops = []
    for i, c in enumerate(path):
        t = path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]
        t /= np.linalg.norm(t)
        x = np.array([1.0, 0.0, 0.0])
        v = np.cross(x, t)
        v /= np.linalg.norm(v)
        hu, hv = half(i / (len(path) - 1))
        loops.append(c + np.outer(s[:, 0] * hu, x) + np.outer(s[:, 1] * hv, v))
    return _rings(name, loops, mat)


def _box(name, y0, y1, half, mat, p=4.5):
    """A rounded box along the barrel's line from `y0` to `y1`: `half(t)` its (x, z centre, z half) at share `t`."""
    s = metals.section('round', 1.0, 1.0, 16)
    s = np.sign(s) * np.abs(s) ** (2 / p)
    loops = []
    for t in np.linspace(0.0, 1.0, 6) if y1 > y0 else np.linspace(1.0, 0.0, 6):   # rising along y, faces out
        hx, cz, hz = half(t)
        loops.append(np.stack([hx * s[:, 0], np.full(len(s), y0 + (y1 - y0) * t), cz + hz * s[:, 1]], 1))
    return _rings(name, loops, mat)


def _grip(name, s0, s1, size, mat, rake=GRIP_RAKE):
    """A grip raked `rake` back, from `s0` to `s1` up it (its middle the origin): `size(s)` its (depth, width, bulge
    toward its front)."""
    r = math.radians(rake)
    g = np.array([0.0, math.sin(r), math.cos(r)])   # up the grip
    f = np.array([0.0, math.cos(r), -math.sin(r)])  # its front
    sec = metals.section('round', 1.0, 1.0, 16)
    sec = np.sign(sec) * np.abs(sec) ** (2 / 2.6)
    loops = []
    for s in np.linspace(s0, s1, 7):
        depth, width, bulge = size(s)
        c = g * s + f * bulge
        loops.append(c + np.outer(sec[:, 0] * width, [1.0, 0.0, 0.0]) + np.outer(sec[:, 1] * depth, f))
    return _rings(name, loops, mat)


def materials_of(finish):
    """A finish's materials by role, each named for the palette's own class (`blade.` a fitting, `steel.` a metal,
    `edge.` the enamel), so the layers keep their render as the swords' do."""
    import materials
    C = FINISH[finish]
    lin = metals._linear
    return {'brass': materials.plain(f'blade.Gun.{finish}.brass', lin(C['brass']), metal=0.6, rough=0.35, spec=0.6),
            'steel': materials.plain(f'steel.Gun.{finish}.steel', lin(C['steel']), metal=0.45, rough=0.4, spec=0.6),
            'stock': materials.plain(f'steel.Gun.{finish}.stock', lin(C['stock']), metal=0.2, rough=0.65, spec=0.4),
            'teal': materials.plain(f'edge.Gun.{finish}.teal', lin(C['teal']), metal=0.2, rough=0.3, spec=0.6),
            'flint': materials.plain(f'steel.Gun.{finish}.flint', lin(C['flint']), rough=0.8),
            'bore': materials.plain(f'haft.Gun.{finish}.bore', lin(C['bore']), rough=0.9, spec=0.1)}


def _medallions(name, at, r, mats, x):
    """A teal medallion in a brass bezel on each side at `at` (y, z), the sides `x` out from the middle."""
    obs = []
    for side, tag in ((1.0, 'R'), (-1.0, 'L')):
        def disc(nm, rad, x0, x1, mat):
            s = metals.section('round', rad, rad, 16)
            loops = [np.stack([np.full(16, side * xx), at[0] + s[:, 0], at[1] + s[:, 1]], 1) for xx in (x0, x1)]
            return _rings(nm, loops, mat)
        obs += [disc(f'{name}.bezel{tag}', r * 1.3, x - 0.2 * r, x + 0.15 * r, mats['brass']),
                disc(f'{name}.medallion{tag}', r, x, x + 0.25 * r, mats['teal'])]
    return obs


def build_pistolet(finish='plain', name='pistolet'):
    """The Dwarven Pistolet, part by part as tools/modelPistolet.mjs builds it, in its own frame."""
    u = PISTOL_UNIT
    M = materials_of(finish)
    bz = 6.35 * u   # the bore's height over the grip's middle

    def barrel_r(y):
        return (1.0 - 0.1 * min(1.0, max(0.0, (y - 4.0) / 12.4))) * u
    obs = [_along_y(f'{name}.barrel', [(barrel_r(y), y * u) for y in (4.0, 16.4)], M['steel'], 'octagon', (0, bz),
                    caps=(False, False), smooth=False),
           _along_y(f'{name}.muzzle', [(0.92 * u, 16.2 * u), (1.14 * u, 16.5 * u), (1.14 * u, 17.45 * u),
                                       (1.04 * u, 17.65 * u)], M['steel'], 'octagon', (0, bz), smooth=False),
           _along_y(f'{name}.bore', [(0.62 * u, 17.6 * u), (0.62 * u, 17.68 * u)], M['bore'], at=(0, bz)),
           _along_y(f'{name}.reinforce', [(1.16 * u, 3.6 * u), (1.16 * u, 6.0 * u), (1.06 * u, 6.4 * u)], M['brass'],
                    'octagon', (0, bz), smooth=False)]
    for k, y in enumerate((8.0, 11.3, 14.6)):
        r = barrel_r(y) + 0.13 * u
        obs.append(_along_y(f'{name}.band{k}', [(r, y * u), (r, (y + 0.6) * u)], M['brass'], 'octagon', (0, bz),
                            smooth=False))
    obs.append(_along_y(f'{name}.ramrod', [(0.22 * u, 4.6 * u), (0.22 * u, 16.2 * u)], M['brass'],
                        at=(0, bz - 1.27 * u), sides=8))
    # the lock: a rounded brass block under the breech, its tang running back over the grip
    lock = [(0.0, 0.58, 0.85), (0.08, 0.9, 1.3), (0.16, 0.98, 1.45), (0.77, 0.98, 1.45), (0.94, 0.9, 1.2),
            (1.0, 0.72, 0.98)]
    ts = [r[0] for r in lock]
    obs.append(_box(f'{name}.lock', -1.9 * u, 4.3 * u, lambda t: (np.interp(t, ts, [r[1] for r in lock]) * u, 5.65 * u,
                                                                  np.interp(t, ts, [r[2] for r in lock]) * u),
                    M['brass']))
    obs.append(_box(f'{name}.belly', 4.0 * u, 7.1 * u, lambda t: (0.56 * u * (1 - 0.6 * t ** 3), 4.65 * u,
                                                                    0.46 * u * (1 - 0.5 * t ** 3)), M['brass']))
    obs += _medallions(name, (1.25 * u, 5.7 * u), 0.96 * u, M, 1.0 * u)
    # the frizzen over the pan, and the hammer's curl rising behind the breech to hold its flint
    obs.append(_swept(f'{name}.frizzen', [(0.7 * u, 3.35 * u, 7.1 * u), (0.7 * u, 3.3 * u, 7.8 * u),
                                          (0.7 * u, 3.05 * u, 8.5 * u)], lambda t: (0.32 * u, 0.15 * u), M['brass']))
    curl = [(0.6, 6.9), (0.15, 7.8), (-0.5, 8.65), (-1.05, 9.45), (-0.95, 10.15), (-0.35, 10.5), (0.3, 10.4)]
    obs.append(_swept(f'{name}.hammer', [(0.7 * u, y * u, z * u) for y, z in curl],
                      lambda t: (0.3 * u, (0.56 - 0.28 * t) * u), M['brass']))
    obs.append(_swept(f'{name}.flint', [(0.7 * u, 0.25 * u, 9.95 * u), (0.7 * u, 1.2 * u, 9.95 * u)],
                      lambda t: (0.22 * u, 0.3 * u), M['flint']))
    # the guard and the trigger, under the lock in front of the grip
    guard = [(6.6, 4.35), (6.45, 3.4), (5.75, 2.4), (4.5, 1.9), (3.3, 2.05), (2.55, 2.75), (2.35, 3.5)]
    obs.append(_swept(f'{name}.guard', [(0.0, y * u, z * u) for y, z in guard], lambda t: (0.24 * u, 0.26 * u),
                      M['brass']))
    obs.append(_swept(f'{name}.trigger', [(0.0, 4.4 * u, 4.3 * u), (0.0, 4.1 * u, 3.3 * u), (0.0, 3.45 * u, 2.8 * u)],
                      lambda t: (0.14 * u, (0.2 - 0.08 * t) * u), M['steel']))
    # the teal grip raked back, its wrist banded in brass, to a flared brass butt
    grip = [(5.2, 1.3, 0.84, 0.0), (1.8, 1.38, 0.9, -0.08), (-1.8, 1.5, 0.97, -0.12), (-4.0, 1.64, 1.04, -0.11)]

    def at(rows, s):
        return tuple(np.interp(s, [r[0] for r in rows][::-1], [r[k] for r in rows][::-1]) * u for k in (1, 2, 3))
    obs.append(_grip(f'{name}.grip', -4.0 * u, 5.2 * u, lambda s: at(grip, s / u), M['teal']))
    obs.append(_grip(f'{name}.wrist', 3.25 * u, 3.8 * u, lambda s: (1.46 * u, 0.98 * u, -0.03 * u), M['brass']))
    butt = [(-3.9, 1.65, 1.05, -0.11), (-4.35, 1.84, 1.17, -0.12), (-4.95, 1.8, 1.14, -0.12), (-5.45, 1.38, 0.9, -0.1),
            (-5.75, 0.72, 0.48, -0.08)]
    obs.append(_grip(f'{name}.butt', -5.75 * u, -3.9 * u, lambda s: at(butt, s / u), M['brass']))
    return obs


def build_thunderlock(finish='plain', name='thunderlock'):
    """The Dwarven Thunderlock, a long gun of the Pistolet's make, in its own frame: 1.08 m from its butt plate to its
    muzzle, the grip 0.32 m ahead of the butt."""
    M = materials_of(finish)
    bz = -MUZZLE['thunderlock'][0]   # the bore's height over the grip's middle
    obs = [_along_y(f'{name}.barrel', [(0.0175, 0.15), (0.0155, 0.69)], M['steel'], 'octagon', (0, bz),
                    caps=(False, False), smooth=False),
           # the stepped brass muzzle, its bore dark
           _along_y(f'{name}.muzzle', [(0.0165, 0.684), (0.024, 0.69), (0.024, 0.714), (0.0205, 0.72),
                                       (0.0205, 0.735), (0.027, 0.741), (0.027, 0.762), (0.019, 0.766)], M['brass'],
                    'octagon', (0, bz), smooth=False),
           _along_y(f'{name}.bore', [(0.011, 0.76), (0.011, 0.767)], M['bore'], at=(0, bz)),
           _along_y(f'{name}.sight', [(0.004, 0.70), (0.004, 0.716)], M['brass'], 'square', (0, bz + 0.02), sides=8)]
    for k, y in enumerate((0.42, 0.57)):
        obs.append(_along_y(f'{name}.band{k}', [(0.0205, y), (0.0205, y + 0.016)], M['brass'], 'octagon', (0, bz),
                            smooth=False))
    # the tonal coil round the breech: brass turns between dark steel caps
    coil = [(0.031, 0.15), (0.031, 0.158)]
    for k in range(6):
        y = 0.162 + 0.024 * k
        coil += [(0.026, y), (0.0295, y + 0.006), (0.0295, y + 0.016), (0.026, y + 0.022)]
    obs.append(_along_y(f'{name}.coil', coil, M['brass'], at=(0, bz), sides=16))
    obs.append(_along_y(f'{name}.coilcap', [(0.033, 0.300), (0.033, 0.312), (0.022, 0.318)], M['steel'], 'octagon',
                        (0, bz), smooth=False))
    # the forestock under the barrel, where the left fist holds it
    obs.append(_box(f'{name}.forestock', 0.31, 0.52, lambda t: (0.016 * (1 - 0.25 * t ** 2), bz - FORE_DROP,
                                                                0.016 * (1 - 0.3 * t ** 2)), M['brass']))
    # the heavy lock: a brass block with a dark steel plate stood on each side, a medallion on each plate
    lock = [(0.0, 0.020, 0.072, 0.036), (0.1, 0.026, 0.084, 0.046), (0.8, 0.026, 0.086, 0.048),
            (1.0, 0.021, 0.094, 0.030)]

    def rows(t, table):
        return tuple(np.interp(t, [r[0] for r in table], [r[k] for r in table]) for k in (1, 2, 3))
    obs.append(_box(f'{name}.lock', -0.075, 0.152, lambda t: rows(t, lock), M['brass']))
    obs.append(_box(f'{name}.plate', -0.045, 0.125, lambda t: (0.0285, 0.085, 0.030 * (1 - 0.3 * abs(2 * t - 1) ** 4)),
                    M['steel']))
    obs += _medallions(name, (0.040, 0.085), 0.017, M, 0.0285)
    curl = [(-0.02, 0.122), (-0.045, 0.15), (-0.06, 0.172), (-0.05, 0.19), (-0.025, 0.196), (0.0, 0.188)]
    obs.append(_swept(f'{name}.hammer', [(0.0, y, z) for y, z in curl], lambda t: (0.009, 0.014 - 0.006 * t),
                      M['brass']))
    guard = [(0.105, 0.042), (0.10, 0.012), (0.075, -0.012), (0.045, -0.018), (0.02, -0.004), (0.008, 0.024)]
    obs.append(_swept(f'{name}.guard', [(0.0, y, z) for y, z in guard], lambda t: (0.0045, 0.005), M['brass']))
    obs.append(_swept(f'{name}.trigger', [(0.0, 0.06, 0.04), (0.0, 0.055, 0.015), (0.0, 0.045, 0.004)],
                      lambda t: (0.003, 0.004), M['steel']))
    # the raked grip, dark steel to a brass cap
    obs.append(_grip(f'{name}.grip', -0.055, 0.05, lambda s: (0.022 + 0.04 * max(0.0, -s), 0.016, -0.004), M['stock']))
    obs.append(_grip(f'{name}.gripcap', -0.068, -0.052, lambda s: (0.026, 0.0185, -0.004), M['brass']))
    # the stock back from the lock, deepening to the butt plate, banded twice in brass
    def stock(t):
        top, bot = 0.118 - 0.026 * t, 0.048 - 0.092 * t
        return 0.0195 + 0.004 * t, (top + bot) / 2, (top - bot) / 2
    obs.append(_box(f'{name}.stock', -0.075, -0.31, stock, M['stock'], p=3.5))
    for k, y in enumerate((-0.12, -0.255)):
        t0, t1 = (-0.075 - y) / 0.235, (-0.075 - y - 0.012) / 0.235
        obs.append(_box(f'{name}.stockband{k}', y, y - 0.012,
                        lambda t, a=t0, b=t1: tuple(v * (1.06 if i != 1 else 1.0) for i, v in
                                                    enumerate(stock(a + (b - a) * t))), M['brass'], p=3.5))
    obs.append(_box(f'{name}.buttplate', -0.308, -0.322, lambda t: tuple(v * (1.08 if i != 1 else 1.0) for i, v in
                                                                         enumerate(stock(1.0))), M['brass'], p=3.5))
    return obs


BUILD = {'thunderlock': build_thunderlock, 'pistolet': build_pistolet}
# a shot's flash: the spell's star of light (gear.py `build_sparks`) in the blue of the orb the guns fire
FLASH_CORE, FLASH_THREAD = (214, 236, 255), (96, 160, 255)


def build_flashes():
    """The flash at each of the spark's sizes, hidden until a shot shows one (`gunner`)."""
    import gear
    return gear.build_sparks(FLASH_CORE, FLASH_THREAD, name='gunflash')


def gunner(Bare):
    """`Bare` (layers.py) holding guns: as it, and showing a shot's flash where its frame fires one (the gear's `flash`:
    where, its size), so the spell's spark never lights a gun."""
    class Gunner(Bare):
        flashes = ()

        def place(self, pose, gear):
            super().place(pose, gear)
            flash = gear.get('flash')
            for size, ob in enumerate(self.flashes, 1):
                ob.hide_render = not flash or flash[1] != size
                if flash and flash[1] == size:
                    ob.matrix_world = flash[0]
    return Gunner


def held_layers(body, classify, Bare, Layer):
    """Every gun's held layer on `body`: each gun in each finish in the right fist (`HELD`), and the Pistolet in the
    left for a pair (`OFF`), each with its flash."""
    Gunner = gunner(Bare)
    right = Gunner(body, 'axe')
    made = build_all()
    right.arm_held([ob for obs in made.values() for ob in obs])
    right.flashes = build_flashes()
    left = Gunner(body, 'sword')
    left.flashes = build_flashes()
    off = {name: build(name) for name in OFF}
    left.off = [ob for obs in off.values() for ob in obs]
    return ([Layer(name, right, obs + right.flashes, classify) for name, obs in made.items()]
            + [Layer(name, left, obs + left.flashes, classify) for name, obs in off.items()])


def build(layer):
    """A held layer's gun (`HELD`, `OFF`): its kind in its finish, each part its own object named for the layer."""
    kind = 'thunderlock' if layer.startswith('thunderlock') else 'pistolet'
    return BUILD[kind]('gilded' if 'gilded' in layer else 'plain', name=layer)


def build_all():
    """Every held gun, the right fist's: {layer: [object]}."""
    return {name: build(name) for name in HELD}


# the holster a Pistolet is worn in: leather round its barrel and lock from the lock's front to past the muzzle, the
# grip and the hammer standing out of its mouth; a band of the sheath's metal at the mouth and a cap at its foot
HOLSTER = ((1.95, 2.0), (2.05, 4.2), (1.75, 12.0), (1.5, 18.4), (1.1, 19.2))   # (half its girth, y), Pistolet units


def build_holster(name, A):
    """A Pistolet's holster, in the gun's own frame: leather (`A['strap']`, a worn sheath's) round the barrel, its
    mouth and foot in the sheath's metal (`A['trim']`)."""
    u = PISTOL_UNIT
    bz = -MUZZLE['pistolet'][0]
    axis = (0, bz - 0.4 * u)   # a little under the bore, round the barrel and the ramrod
    body = _along_y(name, [(r * u, y * u) for r, y in HOLSTER], A['strap'], 'square', axis)
    mouth = _along_y(f'{name}.mouth', [(2.08 * u, 1.9 * u), (2.15 * u, 2.6 * u)], A['trim'], 'square', axis)
    foot = _along_y(f'{name}.foot', [(1.55 * u, 17.6 * u), (1.2 * u, 19.3 * u)], A['trim'], 'square', axis)
    return [body, mouth, foot]
