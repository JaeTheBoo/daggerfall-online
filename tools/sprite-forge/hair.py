"""Hair on the forge's bodies (src/systems/studioArt/forgeHair.js). Daggerfall draws a player's hair as part of the head
(FACE<gender><race>I0.CIF): cropped, to the shoulders or tied back on a man; long, short, in a braid or in two tails on
a woman. Each style is a layer, `hair_<style>`, drawn over the bare body in every animation it plays, in a grey the
game lays the race's hair colour on as a frame is composed.

- the cap: the head's own surface above the hairline, pushed out, fuller at the crown; it moves with the head and
  the nape with the neck, as the skin under it does
- what hangs (`Fall`, `Tail`): made again each frame from the head as it stands, falling down the world and laid
  clear of what it hangs over, as a skirt is (drape.py); below the jaw it falls behind the shoulders, within CHANNEL
  of the neck, and lies down the back, never out over the shoulders; carried through the animation's keys, it
  trails the head's way a little and blows back on a walk
- each style that hangs is drawn several ways (`WAYS`): over the body, or over armour (`_plated`); one long enough
  to reach a cloak also lies over a cloak's own surface (`_cloaked`, a formal cloak's fur `_furred`, either over
  armour too), the cloak hung each frame as the wardrobe hangs it (`Worn`) and never drawn
- the Khajiit's own (`_khajiit`), its cap cut on the cat's head round its ears, for the styles its faces show
- the grey: graded so its light falls evenly on SHARES steps, each step the share of Daggerfall's hair at that light

    python -I tools/sprite-forge/layers.py --body female --set hair --out public/art/studio/forge/layers"""
import json
import math
import os

import bpy
import numpy as np

import anatomy
import armour
import beastfolk
import clothes
import drape
import materials
import riding
import shape
from body import coords
from drape import Drape, Frame, blur
from rig import rest

HERE = os.path.dirname(os.path.abspath(__file__))
FACES = os.path.join(HERE, '..', '..', 'src', 'systems', 'studioArt', 'forgeHairFaces.json')
STYLES = {'male': ('crop', 'shoulder', 'tied'), 'female': ('long', 'short', 'braid', 'tails')}
MATERIAL = 'hair'
SHARES = 16
BAND = tuple(k * 16 + 8 for k in range(SHARES))   # a step's grey, which the game reads its share off
# the hair's light share for share onto even steps, so step k is Daggerfall's hair at share k (forgeHairColours.json).
# Measured on the styles rendered `--ungraded` over walk, idle and attack_axe, every view
GRADE = {'lum': [[0.0, 28.0, 49.0, 85.0, 108.0, 122.0, 131.0, 138.0, 145.0, 150.0, 156.0, 161.0, 167.0, 173.0, 180.0,
                  190.0, 255.0],
                 [0.0, 16.0, 32.0, 48.0, 64.0, 80.0, 96.0, 112.0, 128.0, 144.0, 160.0, 176.0, 192.0, 208.0, 224.0,
                  240.0, 255.0]]}
# drawn over a drape it lies on by this much where they meet (forgeLooks.json `order`), just over a cloak's; a part of
# its own (fit.py HAIR_PIECE), so against the body and the armour depth alone decides
ORDER = 0.07
CRANIUM = (0.0, -0.03, 1.69)   # the bald head's cranium at rest (anatomy.HEAD): its middle
# the hairline: its height at rest round the head, from the brow (0) past the temple and over the ear to the nape (pi)
HAIRLINE = ([0.0, 0.55, 0.95, 1.35, 1.7, 2.1, 2.6, math.pi], [1.706, 1.7, 1.68, 1.668, 1.655, 1.63, 1.596, 1.586])
# each style: the cap's push at the crown and at its edge; what falls loose (its length below the root at the back
# and beside the face, how far round from the back it hangs, its flare); a tail's (its root's height and way round
# from the back, its length, its girth at the root and the tip, how braided, how far it stands out from its root)
STYLE = {
    'crop': {'cap': (0.009, 0.003)},
    'shoulder': {'cap': (0.011, 0.004), 'fall': {'back': 0.19, 'side': 0.115, 'span': 2.1, 'flare': 0.012}},
    'tied': {'cap': (0.006, 0.0025), 'tails': [{'z': 1.678, 'at': 0.0, 'length': 0.21, 'girth': (0.017, 0.011),
                                                'braid': 0.0, 'kick': 0.025}]},
    'long': {'cap': (0.01, 0.004), 'fall': {'back': 0.37, 'side': 0.14, 'span': 1.95, 'flare': 0.02}},
    'short': {'cap': (0.012, 0.0045), 'fall': {'back': 0.095, 'side': 0.075, 'span': 2.0, 'flare': 0.008}},
    'braid': {'cap': (0.006, 0.0025), 'tails': [{'z': 1.655, 'at': 0.0, 'length': 0.36, 'girth': (0.017, 0.008),
                                                 'braid': 1.0, 'kick': 0.025}]},
    'tails': {'cap': (0.007, 0.003), 'tails': [{'z': 1.63, 'at': a, 'length': 0.1, 'girth': (0.028, 0.022),
                                                'braid': 0.0, 'kick': 0.004} for a in (1.4, -1.4)]},
}
EASE = 0.014   # what hangs lies this far clear of what it hangs over
# below the jaw what hangs lies within CHANNEL of the neck either side, across the chest, drawn in softly from SOFT
# inside it; it turns from hanging round the head to lying down the back between the heights JAW and FOOT over the
# foot of the neck, where it is laid on from behind
CHANNEL, SOFT, JAW, FOOT = 0.115, 0.03, 0.07, 0.03
BEAM = 0.015   # how far either side of its way a hang's point clears what lies on the body under it
# the farthest out over a point a shell (an arm, armour, a cloak's fold) still lies under it: down the back, a fold's
# depth; round the head, a collar's or a pauldron's rim, and a pauldron farther along the shoulder lies over it
DEEP, TOUCH = 0.08, 0.04
# round the neck, from the shoulders up to the ears, armour stands beside the hair as well as under it (a collar, a
# pauldron's crest): there it keeps KEEP clear of what lies beside it or ahead of it, seen from any side
KEEP, SHOULDERS = 0.036, -0.1
SETTLE = 4   # the most times a point is cleared of the shells again from where the last clearing left it
LIES = 0.5   # the body's lean (its up's height) from which what hangs swings past the head, all the way lying flat
NAPE = 0.08   # lying, the neck it lies by: the trunk this near the neck's foot
# each way a hanging style is drawn (forgeHair.js `hairHung`): its suffix, over armour, the cloaks it lies over
WAYS = (('', False, ()), ('_plated', True, ()), ('_cloaked', False, ('casual_cloak', 'casual_cloak_short')),
        ('_plated_cloaked', True, ('casual_cloak', 'casual_cloak_short')), ('_furred', False, ('formal_cloak',)),
        ('_plated_furred', True, ('formal_cloak',)))
CLOAKED = ('braid', 'long', 'shoulder', 'tails', 'tied')   # the styles long enough to reach a cloak's collar
BEAST = 'khajiit'   # the beast race with hair: its own layers, `<layer>_khajiit`
HELD = 'hairclear_'   # armour hair clears beside a cloak's own envelope's: the guilds' cuirasses, the pauldrons
STREAK = 0.04   # a streak of the hair's shading across, about three pixels: finer only speckles at a sprite's size
# how far a hang's tip trails the head's way between keys, the most it trails, and how far it blows back by animation
LAG, LAG_MAX = 0.45, 0.05
WIND = {'walk': 0.03, 'walk_staff': 0.03, 'walk_bow': 0.03, 'horsewalk': 0.03, 'horsegallop': 0.07}


def beast_styles(body):
    """The styles a Khajiit's faces show on `body` (forgeHairFaces.json): those drawn on its own head."""
    faces = json.load(open(FACES))[body][BEAST]
    return tuple(s for s in STYLES[body] if any(f.split(' ')[0] == s for f in faces))


def ways_of(style):
    """A style's ways: every one for a style that reaches a cloak, over the body or armour for one that hangs short of
    it, its cap alone for a crop."""
    return WAYS if style in CLOAKED else WAYS[:2] if 'fall' in STYLE[style] or 'tails' in STYLE[style] else WAYS[:1]


def layer_names(body):
    """Every hair layer on `body`: each style's ways, and the Khajiit's own for its styles."""
    return tuple(sorted(f'hair_{s}{w}{race}' for race, styles in (('', STYLES[body]), (f'_{BEAST}', beast_styles(body)))
                        for s in styles for w, _, _ in ways_of(s)))


HANGING = tuple(sorted(s for s, v in STYLE.items() if 'fall' in v or 'tails' in v))
LAYERS = tuple(sorted({n for body in STYLES for n in layer_names(body)}))


def materials_():
    """The hair's material name, which the grade and the raster read."""
    return (MATERIAL,)


def hair_material():
    """The hair: a matte grey, streaked along its strands, so its light is never one flat tone."""
    m, b = materials._principled(MATERIAL, (0.5, 0.5, 0.5), 0.0, 0.55, 0.35)
    nt = m.node_tree
    wave = nt.nodes.new('ShaderNodeTexWave')
    wave.wave_type, wave.bands_direction, wave.wave_profile = 'BANDS', 'X', 'SIN'
    wave.inputs['Scale'].default_value = 2 * math.pi / (20.0 * STREAK)   # a wave's bands are 20 to a unit
    wave.inputs['Distortion'].default_value = 1.0
    nt.links.new(materials._coords(m, (1.0, 1.0, 1.0)), wave.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].color = (0.16, 0.16, 0.16, 1)
    ramp.color_ramp.elements[1].color = (0.28, 0.28, 0.28, 1)
    nt.links.new(wave.outputs['Fac'], ramp.inputs['Fac'])
    nt.links.new(ramp.outputs['Color'], b.inputs['Base Color'])
    return m


def round_head(p, c):
    """Each point's way round the head from the brow (0) to the nape (pi), either side."""
    return np.arctan2(np.abs(p[:, 0] - c[0]), -(p[:, 1] - c[1]))


def hairline(p, c=CRANIUM):
    """Whether each point at rest (as built) lies above the hairline, round the cranium's middle `c`."""
    return p[:, 2] > np.interp(round_head(p, c), *HAIRLINE)


def cap_push(p, crown, edge, c=CRANIUM):
    """The cap's push at each point: `edge` at the hairline, rising to `crown` over the first 5 cm above it."""
    over = p[:, 2] - np.interp(round_head(p, c), *HAIRLINE)
    t = np.clip(over / 0.05, 0.0, 1.0)
    return edge + (crown - edge) * t * t * (3 - 2 * t)


def on_blobs(p, blobs, grow=1.3):
    """Whether each point at rest lies within any of `blobs` (body.py `blob`, `seg`), each grown by `grow`: a cat's
    ears, which no hair covers."""
    out = np.zeros(len(p), bool)
    for b in blobs:
        c, r = np.array(b['c']), np.array(b['r']) * grow
        a = np.array(b['along'] if b['along'] is not None else (0.0, 0.0, 1.0), float)
        a /= np.linalg.norm(a)
        q = p - c
        z = q @ a
        side = np.linalg.norm(q - np.outer(z, a), axis=1)
        out |= (side / max(r[0], r[1])) ** 2 + (z / r[2]) ** 2 <= 1.0
    return out


def head_reach(points, c, z, way, band=0.014, cone=0.3):
    """How far from `c` along each of `way` (radians round from the back, toward the body's left) the head reaches at
    height `z`: the farthest of `points` within `band` of that height and `cone` of that way."""
    q = points[np.abs(points[:, 2] - z) < band] - c
    ang = np.arctan2(q[:, 0], q[:, 1])
    out = []
    for a in np.atleast_1d(way):
        u = np.array([math.sin(a), math.cos(a), 0.0])
        d = np.abs((ang - a + math.pi) % (2 * math.pi) - math.pi)
        near = q[d < cone]
        out.append(float((near @ u).max()) if len(near) else 0.08)
    return np.array(out)


def lies(W):
    """How far the body lies down (0 upright or leant over, 1 flat), and the way up its body runs."""
    body_up = drape._unit(np.array(W['chest'])[:3, 3] - np.array(W['pelvis'])[:3, 3])
    return float(np.clip((LIES - body_up[2]) / LIES, 0.0, 1.0)), body_up


def falls(W, F):
    """The way what hangs falls from the head: down the world, the body upright or leant over; lying, along the
    ground past the head, away from the shoulders, as hair flung back as the body goes down lies."""
    lying, body_up = lies(W)
    return drape._unit((1 - lying) * np.array([0.0, 0.0, -1.0]) + lying * body_up)


def squeeze(s, limit):
    """Each of `s` (across, either side) kept within `limit`, drawn in softly from SOFT inside it."""
    knee = limit - SOFT
    a = np.abs(s)
    return np.sign(s) * np.where(a > knee, knee + SOFT * np.tanh((a - knee) / SOFT), a)


def held(E, body, sets, pieces):
    """`sets`' armour `pieces` dressed on fighter `E` under names of their own (HELD), hidden: armour hair clears that
    a cloak's own envelope leaves out (its surfaces read `armour_` alone)."""
    for m in sets:
        before = {id(ob) for ob, _ in E.parts}
        _, skins = armour.dress(E.M, E.skins[0], E.parts, m, pieces=pieces(m), woman=body == 'female')
        for sk in skins:   # the under-suit, inside the plate
            bpy.data.objects.remove(sk.ob, do_unlink=True)
        for ob, _ in E.parts:
            if id(ob) not in before:
                ob.name = HELD + ob.name.removeprefix('armour_')
                ob.hide_render = True
    return E


def armour_envelope(body):
    """layers.py `envelope` (every set's cuirass, greaves and boots, which a cloak over armour hangs over) and, beside
    it (HELD), every guild's cuirass and every set's pauldrons: what hair over armour clears."""
    import layers
    return held(layers.envelope(body), body, armour.SETS,
                lambda m: ('pauldrons',) if m in armour.MATERIALS else ('cuirass', 'pauldrons'))


def cloak_fighter(body):
    """The bare body as the wardrobe dresses it (layers.py `wardrobe_layers`), what a cloak over the body hangs over,
    and every set's pauldrons beside it (HELD), which hair over a cloak clears where they stand through it. Hidden."""
    import layers
    C = layers.Dressed(body)
    C.skins[0].woman = body == 'female'
    for ob, _ in C.parts:
        ob.hide_render = True
    return held(C, body, armour.SETS, lambda m: ('pauldrons',))


class Worn:
    """Cloak `name` as the wardrobe hangs it over `fighter` (the body, or the armour's envelope): its layer `as_`
    (`<cloak>_drape`, `<cloak>_plated`), never drawn, what hair over a cloak lies on. Shared by every style's layers;
    its carry through each animation and view kept, or read where the cloak's own run kept it (layers.py CARRIED)."""

    def __init__(self, name, fighter, as_):
        import layers
        made = [d for d in clothes.wear(name, fighter.skins[0], grey=True) if isinstance(d, Drape)]
        layers.hang_over(fighter, name, made)
        self.cloak = next(d for d in made if isinstance(d, drape.Cloak))
        self.fur = [d for d in made if isinstance(d, drape.Fur)]
        for d in made:
            d.ob.hide_render = True
        self.as_, self.kept = as_, {}

    def snap(self, W, fighter, key):
        """Its snapshot at a key of `key` (animation, view), unless that carry is kept."""
        import layers
        if key in self.kept or self.read(key, layers):
            return None
        return self.cloak.snapshot(W, fighter)

    def read(self, key, layers):
        path = layers.carried_path(self.as_, *key)
        if path and os.path.exists(path):
            self.kept[key] = list(np.load(path).astype(float))
        return key in self.kept

    def carry(self, shots, anim, Ws, key):
        """Its states at each key of `key`, carried from `shots` where not kept."""
        import layers
        if key not in self.kept and not self.read(key, layers):
            self.cloak.carry(shots, anim, Ws)
            self.kept[key] = self.cloak.states
            path = layers.carried_path(self.as_, *key)
            if path:
                os.makedirs(os.path.dirname(path), exist_ok=True)
                np.save(path, np.asarray(self.cloak.states, np.float32))
        return self.kept[key]

    def place(self, states, frame, W, fighter):
        """Its surface at `frame` of a carry (`states`): both faces of its cloth and of its fur."""
        self.cloak.states, self.cloak.frame = states, frame
        self.cloak.update(W, fighter)
        for f in self.fur:
            f.update(W, fighter)
        return np.concatenate([self.cloak.verts] + [f.verts for f in self.fur])


def hull_exits(poly, o, d):
    """Where each ray from `o` along `d` (unit, across a slice's plane) leaves the convex polygon `poly`: how far along
    it, -inf where it never meets it."""
    a, e = poly, np.roll(poly, -1, axis=0) - poly
    rel = a[None] - o[:, None]
    den = -d[:, None, 0] * e[None, :, 1] + d[:, None, 1] * e[None, :, 0]
    with np.errstate(divide='ignore', invalid='ignore'):
        t = (-rel[..., 0] * e[None, :, 1] + rel[..., 1] * e[None, :, 0]) / den
        s = (d[:, None, 0] * rel[..., 1] - d[:, None, 1] * rel[..., 0]) / den
    return np.where((s >= -1e-6) & (s <= 1 + 1e-6) & np.isfinite(t), t, -np.inf).max(axis=1)


class Clear:
    """What a hang clears this frame, in slices a cm apart up its height, each what lies within 2.2 cm of it (its own
    and its neighbours'), across the frame's plane about the head's middle: the body's trunk and head as a solid (each
    slice's convex hull), and what lies on or beside them as shells (the arms, armour, a cloak), each cleared where it
    lies under a point or a little over it (DEEP, TOUCH), so an arm or a pauldron out past the hair lies over it."""

    REACH = 1.0   # a ray's start behind the point it clears, past anything a slice holds

    def __init__(self, solid, shells, trunk, F, mid, lo, hi):
        from scipy.spatial import ConvexHull
        self.top = hi + 0.02
        self.levels = np.arange(self.top, lo - 0.03, -0.01)
        s2, sh = F.to2(solid, mid)
        q2, qh = F.to2(shells, mid) if len(shells) else (np.zeros((0, 2)), np.zeros(0))
        t2, th = F.to2(trunk, mid)
        self.hulls, self.shells, self.solids = [], [], []
        for z in self.levels:
            sl = s2[np.abs(sh - z) < 0.022]
            try:
                self.hulls.append(sl[ConvexHull(sl).vertices] if len(sl) >= 3 else None)
            except Exception:   # a slice too thin to span an area
                self.hulls.append(None)
            self.solids.append(t2[np.abs(th - z) < 0.022])   # the trunk and face: never the back of the head
            self.shells.append(q2[np.abs(qh - z) < 0.022])

    def ats(self, h):
        k = np.clip((self.top - h) / 0.01, 0, len(self.levels) - 1)
        return np.floor(k).astype(int), np.ceil(k).astype(int)

    def behind(self, h, at):
        """How far back (along the plane's y) the trunk or neck reaches at each height `h`, on the line from front to
        back through `at` (the neck): -inf where nothing is."""
        out = np.full(len(h), -np.inf)
        o, d = np.array([[at[0], -self.REACH]]), np.array([[0.0, 1.0]])
        for at_ in self.ats(h):
            for j in np.unique(at_):
                if self.hulls[j] is not None:
                    m = at_ == j
                    out[m] = np.maximum(out[m], hull_exits(self.hulls[j], o, d)[0] - self.REACH)
        return out

    def push(self, p, h, d, margin, band, deep, ds, keep, stay):
        """Points `p` (across the plane, `h` their heights) each moved along `d` until it lies `margin` out of the
        trunk and head, then along `ds` until `margin` past the shells within `band` of that way and `deep` over it,
        and `keep` from those (and from the trunk where `stay`) beside or ahead of it, in the slices either side of it.
        Cleared again from where it then lies, where it keeps clear; elsewhere only of what lies under it, so it
        climbs nothing lying along its way."""
        ats = self.ats(h)
        need = np.zeros(len(p))
        for at in ats:
            for j in np.unique(at):
                m = at == j
                if self.hulls[j] is not None:
                    got = hull_exits(self.hulls[j], p[m] - d[m] * self.REACH, d[m]) - self.REACH + margin[m]
                    need[m] = np.maximum(need[m], got)
        p = p + d * need[:, None]
        for k in range(SETTLE):   # moved past one shell, it may come on another: where it keeps clear, again
            reach = deep if k == 0 else np.where(keep > 0, deep, -np.inf)
            need = np.zeros(len(p))
            for at in ats:
                for j in np.unique(at):
                    m = at == j
                    for pts, kept in ((self.shells[j], keep[m]), (self.solids[j], np.where(stay[m], keep[m], 0.0))):
                        if not len(pts) or (pts is self.solids[j] and not kept.any()):
                            continue
                        rel = pts[None] - p[m][:, None]
                        along = rel[..., 0] * ds[m][:, None, 0] + rel[..., 1] * ds[m][:, None, 1]
                        side = np.abs(rel[..., 0] * ds[m][:, None, 1] - rel[..., 1] * ds[m][:, None, 0])
                        within = along < reach[m][:, None]
                        if pts is self.shells[j]:
                            got = np.where((side < band[m][:, None]) & within, along, -np.inf)
                            need[m] = np.maximum(need[m], got.max(axis=1, initial=-np.inf) + margin[m])
                        q = kept[:, None]
                        by = (side < q) & within   # beside it, or ahead: on till KEEP clear
                        got = np.where(by, along + np.sqrt(np.maximum(q * q - side * side, 0.0)), -np.inf)
                        need[m] = np.maximum(need[m], got.max(axis=1, initial=-np.inf))
            if need.max() < 1e-4:
                break
            p = p + ds * need[:, None]
        return p


class Hang:
    """What a hang shares: its root's place on the head, carried through the animation's keys (`carry`); what it
    lies over each frame (`clear_of`: the body, the armour, a cloak as it hangs) and how it is laid there (`lay`); its
    streaks laid along it (`strands`)."""

    def setup(self, c, own, plated=False, worn=()):
        self.c = np.asarray(c, float)   # the head's middle at rest, shaped
        self.head = np.array(rest('head'))
        self.own, self.plated, self.worn = own, plated, list(worn)   # its body, over armour, the cloaks it lies on
        self.lags, self.frame, self.states, self.carrying = None, 0, None, None
        self.ease, self.fall = EASE, 0.97

    @property
    def cloaks(self):
        """The cloaks it lies on, cut before they are carried (layers.py `swing`)."""
        return [w.cloak for w in self.worn]

    def wears(self):
        """The cloaks it lies on in the animation it is carried through: none on a horse, where no cloak is drawn."""
        return [] if self.carrying is None or self.carrying[0] in riding.RIDE else self.worn

    def strands(self, across, down):
        """Its pattern's place (the `rest` the material reads): `across` metres round it, `down` along it, so its
        streaks run its length at their own width."""
        n = self.rows * self.cols
        rr, kk = np.divmod(np.arange(n), self.cols)
        uv = np.zeros((2 * n, 3), np.float32)
        uv[:n, 0], uv[:n, 2] = kk / self.cols * across, -rr / self.rows * down
        uv[n:] = uv[:n]
        self.me.attributes['rest'].data.foreach_set('vector', uv.ravel())

    def world(self, H, p):
        return (np.asarray(p) - self.head) @ H[:3, :3].T + H[:3, 3]

    def snapshot(self, W, fighter):
        H = np.array(W['head'])
        return (self.world(H, self.c[None])[0], Frame(W).y,
                [w.snap(W, fighter, self.carrying) for w in self.wears()])

    def carry(self, shots, anim, Ws):
        """Each key's trail: against the head's way from the key before to the key after (round, where the animation
        loops), at most LAG_MAX, and blown back on a walk. The cloaks it lies on carried through the keys too."""
        _, loop, _ = drape.PACE.get(anim, drape.PACE_ELSE)
        loop = loop or anim.startswith(('walk', 'horse', 'breathe', 'play_'))
        P = np.array([s[0] for s in shots])
        n = len(P)
        out = []
        for k in range(n):
            if n < 2:
                v = np.zeros(3)
            elif loop:
                v = (P[(k + 1) % n] - P[(k - 1) % n]) / 2
            else:
                v = P[min(k + 1, n - 1)] - P[max(k - 1, 0)]
                v = v / max(1, min(k + 1, n - 1) - max(k - 1, 0))
            trail = -v * LAG
            size = np.linalg.norm(trail)
            if size > LAG_MAX:
                trail *= LAG_MAX / size
            out.append(trail + shots[k][1] * WIND.get(anim, 0.0))
        self.lags = out
        self.states = [w.carry([s[2][i] for s in shots], anim, Ws, self.carrying) for i, w in enumerate(self.wears())]

    def trail(self):
        return self.lags[self.frame] if self.lags and self.frame < len(self.lags) else np.zeros(3)

    def clear_of(self, fighter, W):
        """What it clears, posed: its body's trunk and head (a solid); its arms and hands, over armour (`plated`)
        every piece on what it hangs over (`fighter`) and over a cloak the pauldrons that stand through it, and the
        cloaks it lies on as they hang this frame (shells); its trunk and face. Each thinned to a point a 3 mm cell."""
        body = next(sk for sk in self.own.skins if sk.ob.name.split('.')[0] == 'body')
        piece = np.argmax(body.alpha, axis=1)
        co = coords(body.me)
        head, trunk = co[piece == anatomy.PIECES.index('skull')], co[piece == anatomy.PIECES.index('torso')]
        neck, flat = np.array(W['neck'])[:3, 3], lies(W)[0] >= 0.5
        # never an arm, however near the head it is raised or flung; lying, the head and neck alone, which it lies by
        solid = np.concatenate([head, trunk[np.linalg.norm(trunk - neck, axis=1) < NAPE] if flat else trunk])
        # the trunk, and the face: the head ahead of the neck, the cheek a turned head brings beside hair hung by it
        trunk = np.concatenate([trunk, head[(head - neck) @ Frame(W).y < 0.0]])
        # lying, it lies on the ground past the head, clear of the shoulders, and nothing else lies under it
        shells = [np.zeros((0, 3))] if flat else [drape.arm_points(self.own, side, ('body',)) for side in 'LR']
        armour_ = () if flat else ('armour_', HELD) if self.plated else (HELD,) if self.wears() else ()
        if armour_:
            for ob, _ in fighter.parts:
                if ob.name.startswith(armour_):
                    M = np.array(ob.matrix_world)
                    shells.append(coords(ob.data) @ M[:3, :3].T + M[:3, 3])
        for w, states in zip(self.wears(), self.states or []):
            got = w.place(states, self.frame, W, fighter)
            shells += [] if flat else [got]

        def thin(pts):
            _, keep = np.unique(np.floor(pts / 0.003).astype(np.int64), axis=0, return_index=True)
            return pts[keep]
        return thin(solid), thin(np.concatenate(shells)), thin(trunk)

    def lay(self, W, F, mid, fighter, p, h, grid, girth=0.0):
        """A hang's points (`p` across the frame's plane about the head's middle, `h` their heights; `grid` its rows
        down it by its columns round it) laid clear of what it lies over: out from the head above the jaw; below it
        within CHANNEL of the neck and laid on from behind, so it lies down the back; never drawn in under the row
        above faster than hair falls, and smoothed round. Gives the points and each one's way out."""
        n = len(p)
        girth = np.broadcast_to(girth, n)
        neck = np.array(W['neck'])[:3, 3]
        over = h + float((mid - neck) @ F.up)   # its height over the foot of the neck
        t = np.clip((JAW - over) / (JAW - FOOT), 0.0, 1.0)
        v = t * t * (3 - 2 * t) * F.stand   # 0 round the head, 1 down the back; lying, round the head
        x = np.array(W['chest'])[:3, :3] @ np.array([1.0, 0.0, 0.0])
        across = np.array([x @ F.x, x @ F.y])
        across /= np.linalg.norm(across)
        n2 = F.to2(neck[None], mid)[0][0]
        s = (p - n2) @ across
        p = p + np.outer(v * (squeeze(s, CHANNEL - girth) - s), across)
        clear = Clear(*self.clear_of(fighter, W), F, mid, float(h.min()), float(h.max()))
        out = p / np.maximum(np.linalg.norm(p, axis=1, keepdims=True), 1e-9)
        back = np.array([0.0, 1.0])
        neckband = (F.stand > 0.5) & (h < 0) & (over > SHOULDERS)
        # below the ears cleared from behind, never out along the shoulders
        d = ds = np.where(((v > 0) | neckband)[:, None], back, out)
        margin, band, deep = self.ease + girth, np.maximum(BEAM, girth), np.where(v > 0, DEEP, TOUCH)
        keep = np.where(neckband, KEEP + girth + self.thick, 0.0)   # from its lining, which faces ahead
        stay = keep > 0   # and clear of the body beside it: a shoulder raised to it, a cheek turned to it
        floor = clear.behind(h, n2) + margin   # below the jaw, behind the neck: never beside it, by a collar

        def behind(q):
            q[:, 1] += v * np.maximum(floor - q[:, 1], 0.0)
            return q
        P = behind(clear.push(p, h, d, margin, band, deep, ds, keep, stay)).reshape(*grid, 2)
        D = d.reshape(*grid, 2)
        cleared = (P * D).sum(axis=2)
        for i in range(1, grid[0]):   # it hangs: below a row, never drawn in faster than hair falls
            here, above = (P[i] * D[i]).sum(axis=1), (P[i - 1] * D[i]).sum(axis=1)
            P[i] += D[i] * np.maximum(above - (1 - self.fall) * np.abs(above) - here, 0.0)[:, None]
        o = (P * D).sum(axis=2)
        P += D * (np.maximum(blur(o, 2, 1, 'edge'), cleared) - o)[..., None]   # smoothed over its hollows alone
        again = np.where(keep > 0, deep, 0.0)   # clear again: elsewhere only of what lies under it
        return behind(clear.push(P.reshape(n, 2), h, d, margin, band, again, ds, keep, stay)), d


class Fall(Hang, Drape):
    """Hair hanging loose from round the head, from one temple round the back to the other: a sheet from the head's
    widest girth, falling down the world to its length (longer behind, shorter beside the face), flared a little,
    and laid clear of what it hangs over (`lay`)."""

    def __init__(self, name, mat, skull, c, back, side, span, flare, crown, own, plated=False, worn=(), rows=16,
                 cols=29, thick=0.008):
        self.setup(c, own, plated, worn)
        self.span = span
        self.phi = np.linspace(-span, span, cols)
        reach = head_reach(skull, self.c, self.c[2], self.phi)
        u = np.stack([np.sin(self.phi), np.cos(self.phi), np.zeros(cols)], axis=1)
        self.ring = self.c + u * (reach + crown + 0.002)[:, None]   # just outside the cap at the head's widest
        w = 0.5 + 0.5 * np.cos(math.pi * self.phi / span)   # 1 behind, 0 at its ends
        self.length = side + (back - side) * np.minimum(1.0, 1.6 * w)   # its hem even across the back
        self.spread = flare * (0.25 + 0.75 * w)   # it flares behind, and beside the face hangs straight
        super().__init__(name, [mat, mat], rows, cols, False, thick, slots=(0, 0))
        self.strands(2 * span * float(reach.mean()), back)

    def update(self, W, fighter):
        F = Frame(W)
        H = np.array(W['head'])
        mid = self.world(H, self.c[None])[0]
        rows, cols = self.rows, self.cols
        T = np.linspace(0.0, 1.0, rows)
        free = (self.world(H, self.ring)[None] + falls(W, F) * (T[:, None, None] * self.length[None, :, None])
                + self.trail() * T[:, None, None] ** 1.5)
        q2, qh = F.to2(free.reshape(-1, 3), mid)
        way = np.arctan2(q2[:, 1], q2[:, 0])
        rad = np.linalg.norm(q2, axis=1) + (self.spread[None, :] * T[:, None] ** 1.3).ravel()
        p, d = self.lay(W, F, mid, fighter, np.stack([np.cos(way), np.sin(way)], axis=1) * rad[:, None], qh,
                        (rows, cols))
        grid = mid + np.outer(p[:, 0], F.x) + np.outer(p[:, 1], F.y) + np.outer(qh, F.up)
        grid[:, 2] = np.maximum(grid[:, 2], 0.004)   # lying, it lies on the ground, never through it
        self.set(grid.reshape(rows, cols, 3), (np.outer(d[:, 0], F.x) + np.outer(d[:, 1], F.y)).reshape(rows, cols, 3))


class Tail(Hang, Drape):
    """Hair gathered into a tail (a ponytail, a braid, two tails beside the face): a tube from its root on the head,
    tied there, falling down the world to its length, its girth tapering, a braid's swelling and narrowing along it;
    laid clear of what it hangs over (`lay`)."""

    def __init__(self, name, mat, skull, c, tails, own, plated=False, worn=(), rows=18, cols=10, thick=0.002):
        self.setup(c, own, plated, worn)
        self.tails = []
        for t in tails:
            at = t['at']
            u = np.array([math.sin(at), math.cos(at), 0.0])
            root = self.c + u * (head_reach(skull, self.c, t['z'], [at])[0] + 0.004)
            root[2] = t['z']
            self.tails.append({**t, 'root': root, 'u': u})
        self.rows1 = rows
        n = len(tails)
        super().__init__(name, [mat, mat], rows * n + 2 * (n - 1), cols, True, thick, slots=(0, 0))
        self.strands(2 * math.pi * tails[0]['girth'][0], tails[0]['length'] * n)

    def update(self, W, fighter):
        F = Frame(W)
        H = np.array(W['head'])
        mid = self.world(H, self.c[None])[0]
        trail, down = self.trail(), falls(W, F)
        th = np.linspace(0, 2 * math.pi, self.cols, endpoint=False)
        per = []
        for t in self.tails:
            rows = self.rows1
            T = np.linspace(0.0, 1.0, rows)
            root = self.world(H, t['root'][None])[0]
            out0 = H[:3, :3] @ t['u']
            # out from the head where it is tied, then down the world
            kick = t['kick'] * np.sin(np.clip(T * 4.0, 0.0, 1.0) * math.pi / 2)
            line = root[None] + out0 * kick[:, None] + down * (T * t['length'])[:, None] + trail * T[:, None] ** 1.5
            girth = t['girth'][0] + (t['girth'][1] - t['girth'][0]) * T
            girth = girth * (1 + 0.22 * t['braid'] * np.cos(T * t['length'] / 0.022 * math.pi) ** 2)
            girth[1] *= 1.25   # the tie
            q2, qh = F.to2(line, mid)
            p, _ = self.lay(W, F, mid, fighter, q2, qh, (rows, 1), girth)
            centre = mid + np.outer(p[:, 0], F.x) + np.outer(p[:, 1], F.y) + np.outer(qh, F.up)
            centre[:, 2] = np.maximum(centre[:, 2], 0.004 + girth)
            along = np.gradient(centre, axis=0)
            along /= np.maximum(np.linalg.norm(along, axis=1, keepdims=True), 1e-9)
            rings = []
            for i in range(rows):
                a = np.cross(along[i], F.x)
                if np.linalg.norm(a) < 0.2:   # running across the body: round it the other way
                    a = np.cross(along[i], F.y)
                a = a / np.linalg.norm(a)
                b = np.cross(along[i], a)
                rings.append(centre[i] + girth[i] * (np.outer(np.cos(th), a) + np.outer(np.sin(th), b)))
            per.append((rings, centre))
        grid = list(per[0][0])
        for (_, before), (rings, after) in zip(per, per[1:]):   # two tails' seam: collapsed onto each one's end
            grid += [np.repeat(before[-1][None], self.cols, axis=0), np.repeat(after[0][None], self.cols, axis=0)]
            grid += rings
        grid = np.array(grid)
        outv = grid - grid.mean(axis=1, keepdims=True)
        outv /= np.maximum(np.linalg.norm(outv, axis=2, keepdims=True), 1e-9)
        self.set(grid, outv)


def hair_layers(body, classify, want=None):
    """Each style of `body` its layers (those `want` names, or every one): its cap over the head and what of it hangs,
    in the hair's grey, each of its ways (`ways_of`); and the Khajiit's own, on its head."""
    import layers

    class Haired(layers.Dressed):
        """The bare body with every style's cap cut on its head as built, before its proportions are laid on: above
        the hairline round its cranium (`cranium`), clear of any `ears`."""
        cranium, ears = CRANIUM, ()

        def shaped(self):
            if not hasattr(self, 'caps'):
                self.M[MATERIAL] = hair_material()
                b = self.skins[0]
                above = hairline(b.rest, self.cranium) & ~on_blobs(b.rest, self.ears)
                self.caps = {}
                for style in STYLES[body]:
                    crown, edge = STYLE[style]['cap']
                    cap = b.shell(f'hair_{style}', self.M[MATERIAL], above,
                                  cap_push(b.rest, crown, edge, self.cranium))
                    self.skins.append(cap)
                    self.caps[style] = cap
            super().shaped()

    woman = body == 'female'
    E = C = None
    worn = {}

    def worn_on(name, plated):
        nonlocal E, C
        if (name, plated) not in worn:
            if plated and E is None:
                E = armour_envelope(body)
            if not plated and C is None:
                C = cloak_fighter(body)
            worn[name, plated] = Worn(name, E if plated else C, f"{name}_{'plated' if plated else 'drape'}")
        return worn[name, plated]

    out = []
    for race, styles in (('', STYLES[body]), (BEAST, beast_styles(body))):
        named = [(style, suffix, plated, cloaks, f'hair_{style}{suffix}{"_" + race if race else ""}')
                 for style in styles for suffix, plated, cloaks in ways_of(style)]
        named = [n for n in named if not want or n[-1] in want]
        if not named:
            continue
        if race:   # a cat's head: the cap round its own cranium and clear of its ears
            f = 0.94 if woman else 1.0
            cls = type('Haired_khajiit', (Haired,), {'cranium': tuple(beastfolk.khajiit_head(f)[0]['c']),
                                                      'ears': beastfolk._ears(f)})
            with beastfolk.built_as(race, body):
                B = cls(body)
        else:
            B = Haired(body)
        b = B.skins[0]
        skull = b.rest[np.argmax(b.alpha, axis=1) == anatomy.PIECES.index('skull')]   # shaped
        c = shape.transform('skull', np.array([B.cranium]))[0]
        for style, suffix, plated, cloaks, name in named:
            s = STYLE[style]
            on = [worn_on(cl, plated) for cl in cloaks]
            if plated and E is None:
                E = armour_envelope(body)
            hangs = []
            if 'fall' in s:
                f = s['fall']
                hangs.append(Fall(f'{name}_fall', B.M[MATERIAL], skull, c, f['back'], f['side'], f['span'], f['flare'],
                                  s['cap'][0], B, plated, on))
            if 'tails' in s:
                hangs.append(Tail(f'{name}_tail', B.M[MATERIAL], skull, c, s['tails'], B, plated, on))
            over = E if plated else C if cloaks else None
            ly = layers.Layer(name, B, [B.caps[style].ob], classify, hangs, over=over, dye='hair', order=ORDER)
            ly.rides = True   # it hangs from the head, never near the horse
            out.append(ly)
    return out
