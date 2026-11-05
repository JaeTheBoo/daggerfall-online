"""The armour sets: helm, cuirass, pauldrons, gauntlets, greaves and boots in each of Daggerfall's twelve armour
materials, leather, chain and plate in its ten metals, after the lines Skyrim's sets made familiar. Each culture builds
its own way: iron banded and riveted under fur; steel keeled and strapped; elven lined bright, its lames toothed like
leaves and its pauldrons swept back in blades; dwarven squared and riveted round a gear-boss under a grille-visored
helm; ebony keen and ribbed; orcish faceted, toothed and spiked under a tusked helm; daedric ribbed, toothed, spiked and
horned, its seams aglow. Silver, mithril and adamantium, which Skyrim has no armour of, are drawn in the same hand.

Every plate is a solid with hard edges (armourkit.py), fitted to the shaped body's own outline where it sits, and hangs
rigid on the joint under it, as plate does. Built after the body is shaped (`dress`), on either body. Its metal is grey,
which the game dyes on the set's own Daggerfall ramp, and the lighter sets leave arms and thighs bare (`COVERAGE`)."""
import math

import numpy as np

import anatomy
import materials
import metals
import model
import shape
from armourkit import (TAU, Mesh, Outline, angles, box, cap_band, dome, faceted, fur, keel, rot, sleeve, solid, spike,
                       squared, strap, teeth, tube)
from gear import hang
from rig import arm_z, rest

MATERIALS = ('Leather', 'Chain', 'Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony',
             'Orcish', 'Daedric')
PIECES = ('helm', 'cuirass', 'pauldrons', 'gauntlets', 'greaves', 'boots')
SLOTS = ('plate', 'trim', 'strap', 'fur', 'glow', 'mail', 'leather', 'dark')
S_PLATE, S_TRIM, S_STRAP, S_FUR, S_GLOW, S_MAIL, S_LEATHER, S_DARK = range(len(SLOTS))

# each culture's hand: its plates' section (round, squared to a power, cut into facets), the keel down their middle,
# their gap off the body and thickness, how many lames hang under the breastplate, their foot's teeth (depth, count),
# rolled edges, rivets a row, raised ribs, and what it lays on - straps, fur, a gorget, a boss, trim lines, spikes,
# glowing seams, a plackart, a muscled breast, Gothic fluting, a mail skirt, riveted strips, flutes, leather strips;
# what it wears under (mail, leather, or a padded cloth of a colour); its sabatons' toes and its gauntlets' knuckles;
# its helm; its pauldrons. Every plate sits close, a centimetre or so off the body, as Daggerfall's own armour does.
# The padding's cloth is in the greens, teals and browns Daggerfall dresses its armoured folk in
STYLE = {
    'Leather': {'kind': 'leather', 'under': ('cloth', (65, 98, 37)), 'gap': 0.006, 'thick': 0.004, 'lames': 2,
                'edge': 0.0025, 'rivets': 14, 'straps': True, 'fur': 'collar', 'muscle': True, 'helm': 'cap',
                'toe': 'round', 'knuckles': 'studs', 'paul': {'make': 'round', 'size': 0.9, 'lames': 1}},
    'Chain': {'kind': 'chain', 'under': ('cloth', (46, 103, 103)), 'gap': 0.006, 'thick': 0.004, 'lames': 0,
              'edge': 0.0, 'helm': 'coif', 'toe': 'round', 'paul': {'make': 'mail', 'size': 0.9, 'lames': 0}},
    'Iron': {'under': ('cloth', (92, 60, 34)), 'bands': 5, 'gap': 0.011, 'thick': 0.005, 'lames': 2, 'edge': 0.0035, 'rivets': 12,
             'fur': 'collar', 'pteruges': True, 'helm': 'horned', 'toe': 'round', 'knuckles': 'studs',
             'paul': {'make': 'round', 'size': 0.95, 'lames': 2, 'fur': True}},
    'Steel': {'under': ('cloth', (45, 72, 72)), 'keel': 0.006, 'gap': 0.01, 'thick': 0.0045, 'lames': 3, 'edge': 0.0035, 'rivets': 8,
              'straps': True, 'muscle': True, 'gorget': True, 'plackart': True, 'mailskirt': True, 'helm': 'winged',
              'toe': 'round', 'paul': {'make': 'round', 'size': 1.0, 'lames': 3, 'ridge': True}},
    'Silver': {'under': ('cloth', (39, 91, 91)), 'keel': 0.005, 'gap': 0.01, 'thick': 0.004, 'lames': 3, 'edge': 0.004,
               'gorget': True, 'trimlines': True, 'flute': 30, 'flutes': 5, 'mailskirt': True, 'helm': 'sallet',
               'toe': 'point', 'paul': {'make': 'round', 'size': 1.0, 'lames': 3, 'ridge': True}},
    'Elven': {'under': ('cloth', (92, 127, 54)), 'keel': 0.006, 'gap': 0.009, 'thick': 0.004, 'lames': 5,
              'teeth': (0.016, 20), 'edge': 0.003, 'gorget': True, 'trimlines': True, 'flutes': 7, 'muscle': True,
              'helm': 'elven', 'toe': 'point', 'paul': {'make': 'swept', 'size': 0.95, 'lames': 3, 'point': True,
                                                       'ridge': True}},
    'Dwarven': {'under': 'mail', 'section': ('square', 4), 'gap': 0.013, 'thick': 0.006, 'lames': 3, 'edge': 0.005,
                'rivets': 14, 'boss': True, 'strips': True, 'gorget': True, 'helm': 'dwarven', 'toe': 'square',
                'knuckles': 'studs', 'paul': {'make': 'square', 'size': 1.08, 'lames': 3}},
    'Mithril': {'under': 'mail', 'keel': 0.004, 'gap': 0.009, 'thick': 0.0035, 'lames': 6, 'teeth': (0.008, 30),
                'edge': 0.0025, 'flute': 40, 'flutes': 9, 'plackart': True, 'helm': 'winged_tall', 'toe': 'point',
                'paul': {'make': 'swept', 'size': 0.92, 'lames': 4, 'point': True, 'ridge': True}},
    'Adamantium': {'under': ('cloth', (46, 48, 46)), 'section': ('facet', 20), 'keel': 0.012, 'gap': 0.011,
                   'thick': 0.005, 'lames': 3, 'edge': 0.0, 'gorget': True, 'plackart': True, 'helm': 'faceted',
                   'toe': 'point', 'knuckles': 'ridge',
                   'paul': {'make': 'facet', 'size': 1.0, 'lames': 2, 'spikes': 1, 'ridge': True}},
    'Ebony': {'under': ('cloth', (30, 26, 32)), 'keel': 0.012, 'gap': 0.011, 'thick': 0.005, 'lames': 3,
              'teeth': (0.014, 10), 'ribs': 2, 'edge': 0.003, 'trimlines': True, 'gorget': True, 'muscle': True,
              'plackart': True, 'helm': 'ebony', 'toe': 'point', 'knuckles': 'ridge',
              'paul': {'make': 'swept', 'size': 1.05, 'lames': 3, 'point': True, 'ridge': True}},
    'Orcish': {'under': ('cloth', (50, 38, 28)), 'section': ('facet', 18), 'gap': 0.013, 'thick': 0.006, 'lames': 2,
               'teeth': (0.018, 12), 'edge': 0.004, 'rivets': 10, 'gorget': True, 'straps': True, 'helm': 'orcish',
               'toe': 'square', 'knuckles': 'spikes', 'paul': {'make': 'round', 'size': 1.1, 'lames': 2, 'spikes': 2}},
    'Daedric': {'under': ('cloth', (40, 18, 16)), 'section': ('facet', 20), 'keel': 0.014, 'gap': 0.012,
                'thick': 0.006, 'lames': 3, 'teeth': (0.02, 14), 'ribs': 3, 'edge': 0.0, 'gorget': True, 'glow': True,
                'spikes': True, 'muscle': True, 'helm': 'daedric', 'toe': 'claw', 'knuckles': 'spikes',
                'claws': True, 'paul': {'make': 'swept', 'size': 1.12, 'lames': 3, 'point': True, 'spikes': 2,
                                        'ridge': True}},
}
# how much of the body each culture covers, past its breastplate: its arms ('full' rerebraces and couters, 'couter'
# the elbow's cop alone, 'short' mail to above the elbow, None bare), its tassets and its cuisses, and whether its
# padding leaves the arms bare. Daggerfall's own armoured folk show bare arms and cloth thighs between their plates;
# only the heaviest sets close up
FULL = {'arms': 'full', 'tassets': True, 'cuisse': True, 'bare_arms': False}
COVERAGE = {'Leather': {'arms': None, 'tassets': False, 'cuisse': False, 'bare_arms': True},
         'Chain': {'arms': 'short', 'cuisse': False, 'bare_arms': True},
         'Iron': {'arms': 'couter', 'cuisse': False, 'bare_arms': True},
         'Silver': {'arms': 'couter'},
         'Elven': {'arms': None, 'tassets': False, 'cuisse': False},
         'Mithril': {'arms': 'couter', 'tassets': False, 'cuisse': False},
         'Orcish': {'arms': None, 'cuisse': False, 'bare_arms': True}}
for _m in STYLE:
    STYLE[_m] = {**FULL, **COVERAGE.get(_m, {}), **STYLE[_m]}

# The metal is drawn grey and the game lays the set's own Daggerfall ramp on it (forgeLayers.js; the armour dye
# tables, src/characters/dyes.js), as Daggerfall dyes a sprite's metal band: a set's colour is its ramp's. Each
# culture's finish is its plate's grey, its roughness and its trim's grey against its plate's: iron and orcish
# matte, their trim dark; silver, elven and ebony keen, their trim bright; dwarven and daedric trim darker than their
# plate. Mithril's, adamantium's, ebony's and orcish's ramps end in a run of blacks, so their plate is lit higher up
# its ramp, its colour showing past its shadows
FINISH = {'Leather': (0.4, 0.4, 1.0), 'Chain': (0.4, 0.4, 1.0), 'Iron': (0.4, 0.45, 0.7),
          'Steel': (0.4, 0.22, 1.3), 'Silver': (0.4, 0.16, 1.45), 'Elven': (0.4, 0.18, 1.4),
          'Dwarven': (0.4, 0.26, 0.6), 'Mithril': (0.8, 0.18, 1.2), 'Adamantium': (0.8, 0.22, 0.65),
          'Ebony': (0.75, 0.12, 1.2), 'Orcish': (0.75, 0.42, 0.6), 'Daedric': (0.4, 0.22, 0.45)}
# the grey's light, share for share, onto the steps of the metal ramp Daggerfall's armoured sprites draw their plate
# in (a step each 16 of grey): a tenth in shadow past the ramp's foot, half in its darkest three steps, a tenth
# climbing to its top. A plate is dark, its rounded tops caught bright
METAL_GRADE = {'lum': [[18.3, 49.0, 77.7, 131.3, 166.3, 193.3, 255.0], [0.0, 8.0, 22.0, 46.0, 100.0, 176.0, 248.0]]}
METAL_SHADOW = 9   # graded darker than this, the metal is shadow: Daggerfall's blacks, which no dye touches
SHADOW = (18, 17, 21)
FUR = (96, 78, 58)
LEATHER = (84, 50, 28)
STRAP = (56, 36, 22)
DARK = (18, 16, 18)
UNDER_PUSH = 0.0025   # the under-suit off the skin
SKIRT_PUSH = 0.007    # the mail skirt off the under-suit at the waist, hanging looser down the thighs


def palette(material, M):
    """The materials a set wears by role, each named for the palette's own so the fitter and the grade read it as
    what it stands for: plate, trim, strap, fur, glow (daedric's; else the trim), mail, leather, the dark of a
    visor's slit and a sole, and what the set wears under it. Its metal (`metal.*`: plate, trim, mail) is grey."""
    lin = metals._linear
    plate, rough, trim = FINISH[material]

    def grey(role, g):
        return materials.plain(f'metal.{material}.{role}', (g, g, g), metal=0.5, rough=rough, spec=0.6)
    out = {'leather': materials.plain(f'leather.{material}', lin(LEATHER), rough=0.72, spec=0.3),
           'strap': materials.plain(f'leather.{material}.strap', lin(STRAP), rough=0.65, spec=0.35),
           'fur': materials.plain(f'leather.{material}.fur', lin(FUR), rough=0.98, spec=0.05),
           'dark': materials.plain(f'leather.{material}.dark', lin(DARK), rough=0.9, spec=0.1),
           'mail': materials.chain(f'metal.{material}.mail', (0.02, 0.02, 0.02), (0.5, 0.5, 0.5))}
    if material == 'Leather':
        out['plate'], out['trim'] = out['leather'], out['strap']
    elif material == 'Chain':
        out['plate'], out['trim'] = out['mail'], out['strap']
    else:
        out['plate'], out['trim'] = grey('plate', plate), grey('trim', min(plate * trim, 0.9))
        glow = metals.LOOK[material].get('glow')
        if glow:   # past any lamp's light, and never grey, so no dye touches it
            out['glow'] = materials.plain(f'edge.{material}.glow', lin(glow), rough=0.5)
            b = out['glow'].node_tree.nodes['Principled BSDF']
            b.inputs['Emission Color'].default_value = (*lin(glow), 1)
            b.inputs['Emission Strength'].default_value = 6.0
    out.setdefault('glow', out['trim'])
    under = STYLE[material].get('under', 'mail')
    out['under'] = (out[under] if isinstance(under, str) else
                    materials.plain(f'leather.{material}.under', lin(under[1]), rough=0.88, spec=0.15))
    out['facets'] = STYLE[material].get('section', ('round',))[0] == 'facet'
    return out


def _mats(mat):
    return [mat[k] for k in SLOTS]


class Fit:
    """What a set is fitted to: the shaped body's outline by region, and the set's hand."""

    def __init__(self, body, style):
        self.body = body
        self.piece = np.array(anatomy.PIECES)[np.argmax(body.alpha, axis=1)]
        self.O = Outline(body.rest, self.piece)
        self.s = style
        self.kind = style.get('kind', 'plate')
        self._seen = {}

    def outline(self, region, z, axis=2, dz=0.014):
        key = (tuple(region), round(float(z), 3), axis, dz)
        if key not in self._seen:
            self._seen[key] = self.O.at(region, z, dz, axis=axis)
        return self._seen[key]

    def shoulder(self, side):
        """The shoulder's bounds at rest: the arm's top and the torso's flank over it, (low corner, high corner)."""
        x = 1.0 if side == 'L' else -1.0
        p = self.body.rest
        sel = (((self.piece == f'arm_{side}') & (p[:, 2] > 1.30)) |
               ((self.piece == 'torso') & (p[:, 0] * x > 0.15) & (p[:, 2] > 1.34)))
        return p[sel].min(axis=0), p[sel].max(axis=0)

    def shape(self, th, r, keel_h=None, facing=-math.pi / 2):
        sec = self.s.get('section', ('round',))
        if sec[0] == 'square':
            r = squared(th, r, sec[1])
        elif sec[0] == 'facet':
            r = faceted(th, r, sec[1])
        k = self.s.get('keel', 0.0) if keel_h is None else keel_h
        return r + keel(th, k, 0.45, facing)

    def rings(self, region, ats, gap, th=None, keel_h=None, facing=-math.pi / 2, axis=2, bulge=None, top=None,
              foot=None, dz=0.014):
        """A plate's outer surface over `region`, a row a station `ats` along `axis` (heights, top first, or places
        along Y), a column a direction `th`: the body's outline pushed out by `gap` (a number, or one a station) and
        by `bulge(at, th)`, shaped by the culture's hand. `top(th)` raises its first row's line and `foot(th)` lowers
        its last's, each fading across the rows, and the outline is read where each point lands."""
        full = angles(self.O.n)
        t = full if th is None else np.asarray(th, float)
        n = len(ats)
        rows = []
        for i, z in enumerate(ats):
            w = np.full(len(t), float(z))
            if top is not None:
                w = w + top(t) * (1 - i / max(n - 1, 1))
            if foot is not None:
                w = w - foot(t) * (i / max(n - 1, 1))
            g = gap(z) if callable(gap) else gap
            cu, cv, rr = np.zeros(len(t)), np.zeros(len(t)), np.zeros(len(t))
            for level in np.unique(np.round(w, 3)):
                at = np.round(w, 3) == level
                c, r = self.outline(region, level, axis, dz)
                cu[at], cv[at] = c[0], c[1]
                rr[at] = np.interp(np.mod(t[at], TAU), full, r, period=TAU)
            rr = self.shape(t, rr + g + (bulge(z, t) if bulge else 0.0), keel_h, facing)
            u, v = cu + rr * np.cos(t), cv + rr * np.sin(t)
            rows.append(np.stack([u, v, w], axis=1) if axis == 2 else np.stack([u, w, v], axis=1))
        return np.array(rows)

    def band(self, region, zs, gap, th=None, keel_h=None, facing=-math.pi / 2, toothed=False, bulge=None, top=None):
        """`rings` round heights `zs`, its foot toothed by the culture's teeth if `toothed`."""
        foot = (lambda t: teeth(t, *self.s['teeth'])) if toothed and self.s.get('teeth') else None
        return self.rings(region, zs, gap, th, keel_h, facing, bulge=bulge, top=top, foot=foot)


def _out(grid, row, by=0.0, axis=2):
    """A row of a plate's surface, and each point's way out of it (from the row's middle, across `axis`)."""
    pts = np.asarray(grid[row], float)
    o = pts - pts.mean(axis=0)
    o[:, axis] = 0
    o /= np.maximum(np.linalg.norm(o, axis=1, keepdims=True), 1e-9)
    return pts + o * by, o


def _edge(mesh, grid, row, radius, slot=S_TRIM, closed=True):
    pts, _ = _out(grid, row, radius * 0.6)
    tube(mesh, pts, radius, slot, n=6, closed=closed)


def _rim(mesh, grid, radius, slot=S_TRIM):
    """A rolled edge all round an open plate: its top row, its far side, its foot, its near side."""
    g = np.asarray(grid, float)
    loop = np.concatenate([g[0], g[1:, -1], g[-1, -2::-1], g[-2:0:-1, 0]])
    tube(mesh, loop, radius, slot, n=5, closed=True)


def _rivets(mesh, grid, row, count, radius=0.0055, slot=S_TRIM, inset=0.6):
    pts, o = _out(grid, row)
    nxt, _ = _out(grid, min(row + 1, len(grid) - 1))
    for k in np.linspace(0, len(pts) - 1, count, endpoint=False).astype(int):
        dome(mesh, pts[k] * inset + nxt[k] * (1 - inset), radius, o[k], slot)


def _flutes(mesh, grid, count, radius=0.0022, slot=S_TRIM, rows=None):
    """Raised flutes down an open plate: `count` of its columns, from its top row to its foot."""
    g = np.asarray(grid, float)
    rows = rows or (0, len(g))
    for k in np.linspace(1, g.shape[1] - 2, count).astype(int):
        line = g[rows[0]:rows[1], k]
        o = line - g[rows[0]:rows[1]].mean(axis=1)
        o[:, 2] = 0
        o /= np.maximum(np.linalg.norm(o, axis=1, keepdims=True), 1e-9)
        tube(mesh, line + o * radius * 0.5, radius, slot, n=5)


def _lames(fit, mesh, region, top, bottom, count, gap, th=None, step=0.002, facing=-math.pi / 2):
    """`count` lames from `top` down to `bottom`, each a little wider than the one above and over its foot, each its
    own solid, its foot rolled (or toothed)."""
    h = (top - bottom) / max(count, 1)
    for k in range(count):
        g = fit.band(region, np.linspace(top - k * h + 0.012, top - (k + 1) * h, 3), gap + step * (k + 1), th=th,
                     toothed=True, facing=facing)
        solid(mesh, g, fit.s.get('thick', 0.007), S_PLATE, closed=th is None)
        if fit.s.get('edge'):
            _edge(mesh, g, len(g) - 1, fit.s['edge'] * 0.8, closed=th is None)
    return h


def _hang_all(parts, mat, items):
    """Each (name, mesh, joint) one object hung on its joint, its edges split sharp where the culture's plate turns:
    the faceted cultures' at every facet."""
    split = 0.3 if mat.get('facets') else 0.55
    for name, mesh, joint in items:
        if mesh:
            hang(parts, mesh.object(name, _mats(mat), split), joint)


def _bump(z, z0, half):
    """1 at `z0`, falling smoothly to 0 `half` either side."""
    return np.cos(np.clip((np.asarray(z, float) - z0) / half, -1, 1) * math.pi / 2) ** 2


def _toward(t, at, width):
    """1 facing `at`, falling smoothly to 0 `width` radians off it."""
    d = np.abs((np.asarray(t, float) - at + math.pi) % TAU - math.pi)
    return np.cos(np.clip(d / width, 0, 1) * math.pi / 2) ** 2


def _relief(s, front):
    """The breastplate's relief by the culture: a muscled breast, the chest's two masses over the belly's rows, and
    Gothic fluting all round, fading out toward its top and foot. None for a plain plate."""
    parts = []
    if s.get('muscle'):
        def muscle(z, t):
            pecs = 0.008 * _bump(z, 1.37, 0.07) * (_toward(t, front - 0.42, 0.45) + _toward(t, front + 0.42, 0.45))
            belly = sum(0.004 * _bump(z, zz, 0.03) * (_toward(t, front - 0.17, 0.16) + _toward(t, front + 0.17, 0.16))
                        for zz in (1.26, 1.205, 1.15))
            return pecs + belly
        parts.append(muscle)
    if s.get('flute'):
        n = s['flute']
        parts.append(lambda z, t: 0.002 * (0.5 - 0.5 * np.cos(n * np.asarray(t))) * _bump(z, 1.3, 0.17))
    return (lambda z, t: sum(p(z, t) for p in parts)) if parts else None


# -- under it all

def undersuit(fit, mat):
    """What the set wears under its plate, the body's own surface a few millimetres out from the neck to the toes:
    mail, leather, or a padded cloth; where the culture goes bare-armed, over the shoulders' tops alone, under the
    pauldrons."""
    body = fit.body
    mask = fit.piece != 'skull'
    if fit.s['bare_arms']:
        arm = np.char.startswith(fit.piece.astype(str), 'arm_')
        mask &= ~(arm & (body.rest[:, 2] < arm_z(1.36)))
    sub = body.alpha[mask]

    def axis(p):   # the limb's own axis under the mail's lattice, blended where pieces meet
        return sum((sub[:, k:k + 1] * ax(p) for k, ax in enumerate(body.axes) if ax is not None), 0.0 * p)
    return body.shell('armour_under', mat['under'], mask, UNDER_PUSH, axis=axis)


def mailskirt(fit, mat):
    """A skirt of mail under the plate from the waist to mid-thigh, hanging looser as it falls: the body's own
    surface over the hips and the thighs' tops, out past the under-suit, so it moves with the legs."""
    body = fit.body
    z = body.rest[:, 2]
    leg = np.char.startswith(fit.piece.astype(str), 'leg_')
    mask = ((fit.piece == 'torso') & (z < 1.06)) | (leg & (z > 0.74))
    push = SKIRT_PUSH + 0.05 * np.clip(1.02 - z, 0.0, None)
    sub = body.alpha[mask]

    def axis(p):
        return sum((sub[:, k:k + 1] * ax(p) for k, ax in enumerate(body.axes) if ax is not None), 0.0 * p)
    return body.shell('armour_skirt', mat['mail'], mask, push, axis=axis)


# -- the cuirass

def cuirass(parts, fit, mat):
    """The cuirass: the breastplate and backplate one shell on the chest, a plackart over its foot, the lames under
    it on the spine, the fauld on the pelvis, tassets on the thighs, rerebraces and couters on the arms; and what the
    culture lays on them. Chain is a hauberk to mid-thigh with its sleeves; leather is studded, belted and strapped."""
    s, kind = fit.s, fit.kind
    gap, thick = s.get('gap', 0.02), s.get('thick', 0.007)
    chest, spine, pelvis = Mesh(), Mesh(), Mesh()
    torso = ['torso']
    front = -math.pi / 2
    if kind == 'chain':
        g = fit.band(torso, np.linspace(1.48, 1.18, 8), gap)
        solid(chest, g, thick, S_MAIL)
        _edge(chest, g, 0, 0.006, S_LEATHER)
        solid(spine, fit.band(torso, np.linspace(1.20, 0.98, 6), gap + 0.002), thick, S_MAIL)
        hem = fit.band(torso, np.linspace(1.0, 0.86, 4), lambda z: gap + 0.004 + 0.25 * (1.0 - z))
        solid(pelvis, hem, thick, S_MAIL)
        _edge(pelvis, hem, len(hem) - 1, 0.005, S_LEATHER)
        _belt(pelvis, fit, 1.06)
        _hang_all(parts, mat, [('armour_cuirass.chest', chest, 'chest'), ('armour_cuirass.spine', spine, 'spine'),
                               ('armour_cuirass.pelvis', pelvis, 'pelvis')])
        _sleeves(parts, fit, mat, S_MAIL, 0.012, short=fit.s['arms'] == 'short')
        return
    top, bottom = 1.47, 1.17
    sculpt = _relief(s, front)
    armhole = lambda t: -0.08 * np.abs(np.cos(t)) ** 4   # noqa: E731  (its top cut down toward the armpits at the sides)
    if s.get('bands'):   # iron's: the breastplate in bands, leather showing between them, rivets along each
        solid(chest, fit.band(torso, np.linspace(top + 0.01, bottom - 0.01, 6), gap - 0.006, top=armhole), 0.004,
              S_STRAP)
        zs = np.linspace(top, bottom, s['bands'] + 1)
        for k, (a, b) in enumerate(zip(zs, zs[1:])):
            g = fit.band(torso, np.linspace(a - 0.004, b + 0.008, 3), gap, top=armhole if k == 0 else None)
            solid(chest, g, thick, S_PLATE)
            _edge(chest, g, 0, s['edge'])
            _rivets(chest, g, 1, s.get('rivets', 10))
    else:
        spine_ridge = lambda z, t: keel(t, 0.005, 0.3, math.pi / 2) + (sculpt(z, t) if sculpt else 0.0)   # noqa: E731
        g = fit.band(torso, np.linspace(top, bottom, 15), gap, th=angles(s['flute'] * 6) if s.get('flute') else None,
                     bulge=spine_ridge, top=armhole)
        solid(chest, g, thick, S_PLATE)
        if s.get('edge'):
            _edge(chest, g, 0, s['edge'] * 1.3)
            _edge(chest, g, len(g) - 1, s['edge'])
        if s.get('flute'):   # Gothic flutes: a crisp rib in each, from under the collar to the foot
            k = np.arange(s['flute']) * 6
            for col in k:
                line = g[2:-2, col]
                o = line - np.array([0.0, 0.0, 1.0]) * line[:, 2:3]
                o[:, 2] = 0
                o /= np.maximum(np.linalg.norm(o, axis=1, keepdims=True), 1e-9)
                tube(chest, line + o * 0.001, 0.0024, S_PLATE, n=5)
        if s.get('rivets'):
            _rivets(chest, g, len(g) - 2, s['rivets'])
        if s.get('ribs'):   # raised ribs across the breast, daedric's seams aglow between them
            for z in np.linspace(1.36, 1.22, s['ribs']):
                rg = fit.band(torso, [z + 0.01, z - 0.01], gap + thick + 0.001, th=np.linspace(-2.6, -0.54, 25),
                              bulge=sculpt)
                solid(chest, rg, 0.004, S_TRIM, closed=False)
                if s.get('glow'):
                    seam = fit.band(torso, [z - 0.024], gap + 0.003, th=np.linspace(-2.4, -0.74, 18), bulge=sculpt)
                    tube(chest, _out(seam, 0, 0.002)[0], 0.003, S_GLOW, n=5)
        if s.get('trimlines'):   # a raised border in a V down the breastplate
            for side in (-1, 1):
                pts = [fit.band(torso, [1.41 - 0.2 * t], gap + 0.004,
                                th=[front + side * (0.9 - 0.85 * t)])[0, 0] for t in np.linspace(0, 1, 10)]
                tube(chest, pts, 0.003, S_TRIM, n=6)
        if s.get('strips'):   # the dwarves' riveted strips down the breast
            for side in (-1, 1):
                at = front + side * 0.62
                sg = fit.band(torso, np.linspace(1.46, 1.19, 8), gap + thick + 0.001, th=np.linspace(at - 0.1, at + 0.1, 4))
                solid(chest, sg, 0.005, S_TRIM, closed=False)
                for row in range(1, 8, 2):
                    dome(chest, sg[row, 1:3].mean(axis=0), 0.006, sg[row, 1] - np.array([0, 0, sg[row, 1, 2]]), S_PLATE)
        if s.get('boss'):   # the dwarves' gear-boss on the breast
            _boss(chest, fit.band(torso, [1.33], gap + 0.004, th=[front])[0, 0], 0.06)
    if s.get('plackart'):   # a plate over the breastplate's foot, its top drawn up to a point
        span = np.linspace(front - 1.55, front + 1.55, 33)
        pk = fit.band(torso, np.linspace(1.25, 1.135, 6), gap + thick + 0.002, th=span, bulge=sculpt,
                      top=lambda t: 0.075 * _toward(t, front, 1.55) ** 0.8)
        solid(chest, pk, thick, S_PLATE, closed=False)
        if s.get('edge'):
            _rim(chest, pk, s['edge'] * 0.9)
        else:   # the plackart's top as a sharp ridge
            tube(chest, _out(pk, 0, 0.002)[0], 0.0035, S_TRIM, n=5)
        if s.get('flutes'):
            _flutes(chest, pk, 4)
    if s.get('gorget'):   # a gorget standing round the neck, in two lames
        for k, (a, b) in enumerate(((1.545, 1.5), (1.505, 1.465))):
            g = fit.band(torso, np.linspace(a, b, 3), gap * 0.7 + 0.004 * k)
            solid(chest, g, thick * 0.8, S_TRIM if k == 0 else S_PLATE)
            if s.get('edge'):
                _edge(chest, g, 0, s['edge'])
            else:
                _edge(chest, g, len(g) - 1, 0.003)
    if s.get('straps'):
        _cross_straps(chest, fit, gap + thick + 0.002)
    if s.get('fur'):   # a fur collar all round, or a mantle over the left shoulder
        th = angles(36) if s['fur'] == 'collar' else np.linspace(-0.4, 1.9, 18)
        pts, o = _out(fit.band(torso, [1.47], gap + 0.006, th=th), 0)
        fur(chest, pts + np.array([0, 0, 0.004]), o, 0.036, S_FUR, rows=2, seed=3)
    if s.get('spikes'):   # spikes along the flanks
        for side in (-1, 1):
            for z in (1.40, 1.30):
                p = fit.band(torso, [z], gap + thick, th=[front + side * 1.2])[0, 0]
                spike(chest, p, p + np.array([side * 0.7, -0.6, 0.35]) * 0.04, 0.008, S_TRIM)
    if s.get('mailskirt'):   # the mail skirt hangs from under one lame at the waist, belted
        _lames(fit, spine, torso, 1.19, 1.1, 1, gap + 0.002)
        _belt(pelvis, fit, 1.085)
    else:
        _lames(fit, spine, torso, 1.19, 1.03, s.get('lames', 2), gap + 0.002)
        _lames(fit, pelvis, torso, 1.05, 0.95, 1, gap + 0.006)
    if kind == 'leather':
        _belt(pelvis, fit, 1.06)
        g = fit.band(torso, np.linspace(1.42, 1.22, 3), gap + 0.003)
        for row in range(3):   # studs
            _rivets(chest, g, row, s['rivets'], 0.004)
    _hang_all(parts, mat, [('armour_cuirass.chest', chest, 'chest'), ('armour_cuirass.spine', spine, 'spine'),
                           ('armour_cuirass.pelvis', pelvis, 'pelvis')])
    for side in 'LR' if s['tassets'] else '':   # tassets: lames over each thigh's front; iron's over leather strips
        tm = Mesh()
        x = 1.0 if side == 'L' else -1.0
        span = np.linspace(-2.7, -0.45, 19)
        if s.get('pteruges'):
            for a in np.linspace(-2.6, -0.55, 6):
                line = fit.band([f'leg_{side}'], np.linspace(0.95, 0.74, 8), gap + 0.003, th=[a, a + 0.001])[:, 0]
                nrm = line - np.array([rest(f'thigh_{side}')[0], rest(f'thigh_{side}')[1], 0.0])
                nrm[:, 2] = 0
                strap(tm, line, nrm, 0.034, 0.004, S_LEATHER)
                dome(tm, line[-2], 0.005, nrm[-2], S_TRIM)
        _lames(fit, tm, [f'leg_{side}'], 0.94, 0.80 if s.get('pteruges') else 0.76, 2 if kind != 'leather' else 1,
               gap + 0.006, th=span, facing=-math.pi / 2 + 0.25 * x)
        _hang_all(parts, mat, [(f'armour_cuirass.tasset_{side}', tm, f'thigh_{side}')])
    if s['arms']:
        _sleeves(parts, fit, mat, S_PLATE if kind != 'leather' else S_LEATHER, gap * 0.7, upper=s['arms'] == 'full')


def _cop(fit, mesh, region, at, facing, gap, half, height, span=1.3, wing=None, slot=S_PLATE):
    """A cop over a joint: a cup fitted to the limb `half` above and below `at` on the side `facing`, swelling
    `height` at its heart, keeled and rolled; with `wing` (the direction it faces), a fan flaring off its side,
    fluted."""
    s = fit.s
    thick = s.get('thick', 0.007)
    th = np.linspace(facing - span, facing + span, 23)
    g = fit.band(region, np.linspace(at + half, at - half, 9), gap, th=th, facing=facing,
                 keel_h=max(s.get('keel', 0.0) * 0.4, 0.003),
                 bulge=lambda z, t: height * _bump(z, at, half) ** 0.75 * _toward(t, facing, span) ** 0.6)
    solid(mesh, g, thick, slot, closed=False)
    _rim(mesh, g, max(s.get('edge', 0.0), 0.003) * 0.9)
    if s.get('flutes'):
        _flutes(mesh, g, 3, rows=(1, len(g) - 1))
    if wing is not None:
        w = fit.band(region, np.linspace(at + half * 0.8, at - half * 0.7, 7), gap + height * 0.45,
                     th=np.linspace(wing - 0.6, wing + 0.6, 13), facing=wing, keel_h=0.0,
                     bulge=lambda z, t: height * 0.6 * _bump(z, at, half * 0.9) * _toward(t, wing, 0.7))
        solid(mesh, w, thick * 0.8, S_TRIM, closed=False)
        _rim(mesh, w, max(s.get('edge', 0.0), 0.0025) * 0.8)
        _flutes(mesh, w, 3, radius=0.002, rows=(1, len(w) - 1))
    if s.get('spikes'):
        p = g[len(g) // 2, len(th) // 2]
        o = p - np.array([*fit.outline(region, at)[0], at])
        o[2] = 0
        spike(mesh, p, p + o / np.linalg.norm(o) * 0.06 + np.array([0, 0, 0.02]), 0.012, S_TRIM)
    return g


def _sleeves(parts, fit, mat, slot, gap, upper=True, short=False):
    """Rerebraces: the upper arms' lames (or leather, or mail) from under the pauldron to the elbow (`short`, mail to
    a hand above it, hemmed in leather), and a couter over its point, winged on its outer side; without the `upper`
    arm's lames, the couter alone, strapped on above and below the elbow."""
    for side in 'LR':
        rere, lower = Mesh(), Mesh()
        x = 1.0 if side == 'L' else -1.0
        ez = rest(f'farm_{side}')[2]
        zs = np.linspace(arm_z(1.43), ez + (0.09 if short else 0.03), 4)   # from well up under the pauldron
        for k, (a, b) in enumerate(zip(zs, zs[1:]) if upper else ()):
            g = fit.band([f'arm_{side}'], np.linspace(a + 0.008, b, 3), gap + 0.0015 * k, keel_h=0.0,
                         facing=0.0 if side == 'L' else math.pi)
            solid(rere, g, fit.s.get('thick', 0.006) * 0.8, slot)
            if fit.s.get('edge') and slot == S_PLATE:
                _edge(rere, g, len(g) - 1, fit.s['edge'] * 0.7)
            elif short and k == len(zs) - 2:
                _edge(rere, g, len(g) - 1, 0.004, S_LEATHER)
        if slot == S_PLATE and not upper:   # each strap on the bone it binds, so it bends with the elbow
            for z, on in ((ez + 0.06, rere), (ez - 0.06, lower)):
                solid(on, fit.band([f'arm_{side}'], [z + 0.007, z - 0.007], gap + 0.001, keel_h=0.0), 0.003, S_STRAP)
        if slot == S_PLATE:
            out = 0.0 if side == 'L' else math.pi
            _cop(fit, lower, [f'arm_{side}'], ez, math.pi / 2, gap + 0.005, 0.05, 0.01, span=2.9,   # round the crook too
                 wing=out + 0.5 * x)
        elif slot == S_LEATHER:
            solid(lower, fit.band([f'arm_{side}'], np.linspace(ez + 0.04, ez - 0.04, 4), gap + 0.006,
                                  th=np.linspace(math.pi / 2 - 1.2, math.pi / 2 + 1.2, 13), keel_h=0.0,
                                  bulge=lambda z, t: 0.008 * _bump(z, ez, 0.04)), 0.005, S_STRAP, closed=False)
        _hang_all(parts, mat, [(f'armour_cuirass.rere_{side}', rere, f'uarm_{side}'),
                               (f'armour_cuirass.couter_{side}', lower, f'farm_{side}')])


def _cross_straps(mesh, fit, gap):
    for side in (-1, 1):
        pts, nrm = [], []
        for t in np.linspace(0, 1, 14):
            z = 1.46 - 0.26 * t
            p = fit.band(['torso'], [z], gap, th=[-math.pi / 2 + side * (1.15 - 2.3 * t)])[0, 0]
            n = p - np.array([0.0, 0.0, z])
            n[2] = 0
            pts.append(p)
            nrm.append(n)
        strap(mesh, pts, nrm, 0.03, 0.004, S_STRAP)
        n = nrm[7] / np.linalg.norm(nrm[7])
        box(mesh, pts[7] + n * 0.004, (0.026, 0.022, 0.006), n, (0, 0, 1), S_TRIM)


def _belt(mesh, fit, z):
    g = fit.band(['torso'], [z + 0.015, z - 0.015], fit.s.get('gap', 0.01) + 0.008)
    solid(mesh, g, 0.005, S_STRAP)
    p, o = _out(g, 1)
    k = int(np.argmin(p[:, 1]))
    box(mesh, (g[0, k] + g[1, k]) / 2 + o[k] * 0.004, (0.04, 0.034, 0.008), o[k], (0, 0, 1), S_TRIM)


def _boss(mesh, p, r):
    """A boss: a thick disc notched round like a gear, riveted, a dome at its heart."""
    n = np.array([0.0, -1.0, 0.25])
    n /= np.linalg.norm(n)
    side = np.cross([0.0, 0.0, 1.0], n)
    side /= np.linalg.norm(side)
    up = np.cross(n, side)
    th = angles(48)
    rr = r * (1 - 0.12 * (np.sin(th * 12) > 0.3))
    face = np.array([[p + n * 0.016 + (side * math.cos(t) + up * math.sin(t)) * k * rr[i] for i, t in enumerate(th)]
                     for k in (1.0, 0.98)])
    solid(mesh, face, 0.016, S_TRIM, inward=lambda g: -np.broadcast_to(n, g.shape))
    for t in angles(8):
        dome(mesh, p + n * 0.017 + (side * math.cos(t) + up * math.sin(t)) * r * 0.62, 0.006, n, S_PLATE)
    dome(mesh, p + n * 0.017, r * 0.35, n, S_PLATE, height=0.014)


# -- the pauldrons

def _on_shell(c, radii, R, lat, lon, out=0.0):
    """Points on a pauldron's shell (an ellipsoid about `c`, turned by `R`) at latitudes `lat` along longitude `lon`,
    `out` metres proud of it."""
    lat = np.asarray(lat, float)
    p = np.stack([np.cos(lat) * math.cos(lon), np.cos(lat) * math.sin(lon), np.sin(lat)], axis=1)
    n = p / np.asarray(radii, float)
    n /= np.linalg.norm(n, axis=1, keepdims=True)
    return c + (p * radii + n * out) @ np.asarray(R).T


def _crest(c, radii, R, out=0.0, reach=0.22, n=17):
    """Points along a pauldron's line from front to back over its crown, `out` proud of its shell."""
    a = np.linspace(-(math.pi / 2 + reach), math.pi / 2 + reach, n)
    p = np.stack([np.zeros_like(a), np.sin(a), np.cos(a)], axis=1)
    nrm = p / np.asarray(radii, float)
    nrm /= np.linalg.norm(nrm, axis=1, keepdims=True)
    return c + (p * radii + nrm * out) @ np.asarray(R).T


def pauldrons(parts, fit, mat):
    """The pauldrons: a cap over the shoulder and lames stacked down the arm under it, each a solid stepped at its
    foot and rolled there; a crest from front to back over the cap, low on the rounded, a fin on the swept and the
    faceted; flutes down it and a border where the culture draws them. Swept, the cap is small and the lames long
    blades layered back to a point (elven, mithril, ebony, daedric); square on the dwarves, faceted where the
    culture cuts its plate in facets; spikes and fur where it wears them. Mail is the hauberk's own."""
    p = fit.s['paul']
    if p['make'] == 'mail':
        return
    s = fit.s
    size, make = p['size'], p['make']
    swept = make == 'swept'
    thick = s.get('thick', 0.007)
    facets = s.get('section', ('round',))[0] == 'facet'
    cols = {'square': 6, 'facet': 9}.get(make, 12 if facets else 30)
    rim = max(s.get('edge', 0.0), 0.0035)
    for side in 'LR':
        m = Mesh()
        x = 1.0 if side == 'L' else -1.0
        lo, hi = fit.shoulder(side)   # the cap fitted over the shoulder, its crown on the shoulder's top
        body_r = np.array([(hi[0] - lo[0]) / 2, (hi[1] - lo[1]) / 2, 0.1])
        c = np.array([(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, hi[2] - body_r[2]])
        mid = 0.0 if side == 'L' else math.pi
        lon = (mid - 2.15, mid + 2.15)
        radii = (body_r + s.get('gap', 0.01) + 0.006) * size * (np.array([1.0, 1.12, 0.95]) if swept else 1)
        sweep = rot((1, 0, 0), 14) if swept else np.eye(3)
        point = (lambda b: 0.32 * max(0.0, math.sin(b - mid + math.pi / 2)) ** 3) if p.get('point') else None
        toothed = None
        if s.get('teeth'):
            toothed = lambda b: float(teeth(np.array([b]), s['teeth'][0] * 2.4, s['teeth'][1] // 2)[0])   # noqa: E731
        edge = ((lambda b: point(b) + (toothed(b) * 0.6 if toothed else 0.0)) if point else toothed)
        R = sweep @ rot((0, 1, 0), -24 * x)
        lat = (0.15, 1.38) if swept else (-0.25, 1.35)
        cap = cap_band(m, c, radii, lat, lon, thick * 1.1, S_PLATE, tilt=R, rows=8, cols=cols, edge=edge)
        tube(m, cap[0], rim, S_TRIM, n=6)
        step = cap_band(m, c, radii * 1.022, (lat[0], lat[0] + 0.2), lon, thick * 0.6, S_PLATE, tilt=R, rows=2,
                        cols=cols, edge=edge)   # a flange stepped out over the foot
        if s.get('trimlines'):   # its border picked out
            tube(m, step[-1], 0.002, S_TRIM, n=4)
        if s.get('rivets'):
            for q in step[1][np.linspace(1, cols - 1, 7).astype(int)]:
                dome(m, q, 0.0055, q - c, S_TRIM)
        if p.get('ridge') or swept or make == 'facet':   # the crest, front to back over the crown
            side_n = R @ np.array([1.0, 0.0, 0.0])
            reach = -lat[0] + 0.05 if not swept else -0.05
            line = _crest(c, radii, R, 0.001, reach)
            if swept or make == 'facet':
                tall = 0.016 * size * np.sin(np.linspace(0.25, math.pi - 0.1, len(line))) ** 0.6
                crest = _crest(c, radii, R, 0.0, reach) + (line - c) / np.linalg.norm(line - c, axis=1)[:, None] * tall[:, None]
                solid(m, np.stack([line + side_n * 0.003, crest + side_n * 0.003], axis=1), 0.006, S_TRIM,
                      closed=False, inward=lambda g: -np.broadcast_to(side_n, g.shape))
            else:
                tube(m, _crest(c, radii, R, 0.004, reach), 0.0055, S_TRIM, n=6)
        if s.get('flutes'):   # flutes fanning down from the crown
            for lo in np.linspace(lon[0] + 0.45, lon[1] - 0.45, s['flutes']):
                tube(m, _on_shell(c, radii, R, np.linspace(lat[0] + 0.15, 1.15, 9), lo, 0.0025), 0.0025, S_TRIM, n=5)
        lames = p.get('lames', 0)
        for k in range(lames):   # lames down the arm, each out over the next; swept, long blades laid back
            if swept:
                ck = c + np.array([0.024 * x * (k + 1), 0.01 * (k + 1), -0.042 * (k + 1)])
                Rk = rot((1, 0, 0), 14 + 6 * (k + 1)) @ rot((0, 1, 0), -(30 + 9 * k) * x)
                rk = radii * (1.0 - 0.06 * k)
                lk = (-0.3, 0.42)
            else:
                ck = c + np.array([0.026 * x * (k + 1), 0.0, -0.045 * (k + 1)])
                Rk = sweep @ rot((0, 1, 0), -(30 + 8 * k) * x)
                rk = radii * (0.92 - 0.05 * k)
                lk = (-0.35, 0.25)
            g = cap_band(m, ck, rk, lk, lon, thick, S_PLATE, tilt=Rk, rows=4 if swept else 3, cols=cols, edge=edge)
            tube(m, g[0], rim * 0.85, S_TRIM, n=6)
            cap_band(m, ck, rk * 1.02, (lk[0], lk[0] + 0.14), lon, thick * 0.5, S_PLATE, tilt=Rk, rows=1, cols=cols,
                     edge=edge)
            if s.get('rivets'):
                for q in g[2][::max(1, cols // 5)]:
                    dome(m, q, 0.005, q - ck, S_TRIM)
        for k in range(p.get('spikes', 0)):   # spikes off the crown of the cap, raked back
            base = c + np.array([0.45 * radii[0] * x, (-0.4 + 0.5 * k) * radii[1], 0.85 * radii[2]])
            spike(m, base, base + np.array([0.035 * x, 0.035, 0.08 * size * (1 - 0.18 * k)]), 0.014 * size, S_TRIM,
                  curve=(0.0, 0.02, 0.0))
        if p.get('fur'):   # iron's: fur over the cap
            pts = cap[len(cap) // 2][::2]
            fur(m, pts, pts - c, 0.03, S_FUR, rows=2, seed=7 if side == 'L' else 9)
        _hang_all(parts, mat, [(f'armour_pauldrons.{side}', m, f'clav_{side}')])


# -- the gauntlets

def gauntlets(parts, fit, mat):
    """The gauntlets: a vambrace up the forearm with a ridge down its outer side, a cuff flaring at the wrist; the
    hands covered after (`gauntlet_hands`). Leather is a laced bracer; mail a sleeve."""
    s, kind = fit.s, fit.kind
    for side in 'LR':
        m = Mesh()
        out = 0.0 if side == 'L' else math.pi
        region = [f'arm_{side}']
        wrist, elbow = arm_z(0.972) - 0.04, rest(f'farm_{side}')[2] - 0.025
        slot = {'leather': S_LEATHER, 'chain': S_MAIL}.get(kind, S_PLATE)
        g = fit.band(region, np.linspace(elbow, wrist + 0.05, 6), 0.005,
                     keel_h=0.005 if kind == 'plate' else 0.0, facing=out)
        solid(m, g, s.get('thick', 0.006) * 0.8, slot)
        if kind == 'leather':   # laced: bands round the bracer
            for t in np.linspace(0.15, 0.85, 4):
                z = elbow - (elbow - wrist - 0.05) * t
                solid(m, fit.band(region, [z + 0.004, z - 0.004], 0.008, keel_h=0.0), 0.003, S_STRAP)
        else:   # the cuff: flaring from the wrist, rolled at its lip; the vambrace's top rolled
            _edge(m, g, 0, max(s.get('edge', 0.0), 0.003) * 0.8, S_TRIM if kind == 'plate' else S_LEATHER)
            cuff = fit.band(region, np.linspace(wrist + 0.07, wrist - 0.005, 4),
                            lambda z: 0.008 + (0.16 * max(0.0, z - wrist) if kind == 'plate' else 0.0),
                            facing=out, toothed=True)
            solid(m, cuff, s.get('thick', 0.006), slot)
            tube(m, _out(cuff, 0, 0.004)[0], max(s.get('edge', 0.0), 0.003), S_TRIM if kind == 'plate' else S_LEATHER,
                 n=6, closed=True)
            if kind == 'plate' and s.get('rivets'):
                _rivets(m, g, 1, 6, 0.0045)
            if kind == 'plate' and s.get('flutes'):
                ridge = fit.band(region, np.linspace(elbow - 0.01, wrist + 0.06, 6), 0.008,
                                 th=np.linspace(out - 0.5, out + 0.5, 7), keel_h=0.0, facing=out)
                _flutes(m, ridge, 3, radius=0.0018)
        _hang_all(parts, mat, [(f'armour_gauntlets.{side}', m, f'farm_{side}')])


def _hand_plates(m, x, closed, style, kind):
    """A gauntlet's plates over a hand, open or closed: a lame over each bone of each finger and of the thumb, its
    head flared over the one before, the tips rounded (a daedra's drawn to claws); three lames over the back of the
    hand and a plate over the knuckles, studded, ridged or spiked. In rest space. Leather is a padded back and a
    knuckle pad."""
    s = style
    P0 = model.hand_frame(x)
    P = lambda o, f, d: np.array(P0(o, f, d))   # noqa: E731
    fingers, thumb = model.hand_bones(x, closed)
    slot = S_PLATE if kind == 'plate' else S_LEATHER
    th = 0.0016
    back = P(1, 0, 0) - P(0, 0, 0)
    down = P(0, 0, 1) - P(0, 0, 0)
    if kind == 'plate':
        for i, bones in enumerate(fingers):
            f = model.FINGERS[i][0]
            for k, (a, b, r) in enumerate(bones):
                a, b = np.array(a), np.array(b)
                d = b - a
                dorsal = ((a + b) / 2 - P(0, f, model.GRIP_AT)) if closed else back
                claw = s.get('claws') and k == 2
                g = sleeve(m, a - d * 0.1, b + d * (0.7 if claw else 0.0), r * 1.3 + 0.0022, dorsal,
                           1.25 if claw else 1.65, th, slot, rows=4 if k == 2 else 3, cols=9, flare=0.12,
                           tip=k == 2)
                if s.get('edge'):
                    tube(m, g[0], 0.0011, S_TRIM, n=4)
        for k, (a, b, r) in enumerate(thumb):
            a, b = np.array(a), np.array(b)
            dorsal = (a + b) / 2 - (P(0.0, 0.012, 0.065) if closed else P(0.0, 0.0, 0.055))
            d = b - a
            sleeve(m, a - d * 0.1, b, r * 1.3 + 0.0022, dorsal, 1.6, th, slot, rows=4 if k == 2 else 3, cols=9,
                   flare=0.12, tip=k == 2)
    knots = [0.0, 0.04, 0.07, 0.095]
    o_back = np.interp(knots, knots, [0.022, 0.026, 0.039, 0.041] if closed else [0.023, 0.0225, 0.0195, 0.0175])
    fs = np.linspace(-0.034, 0.036, 11)
    spans = ((0.004, 0.032), (0.028, 0.056), (0.052, 0.078)) if kind == 'plate' else ((0.006, 0.074),)
    for k, (d0, d1) in enumerate(spans):   # over the back of the hand, each lame over the next
        grid = [[P(np.interp(d, knots, o_back) + 0.0045 + 0.0012 * (len(spans) - k) - 0.011 * (f / 0.036) ** 2, f, d)
                 for f in fs] for d in np.linspace(d0, d1, 4)]
        solid(m, grid, th * 1.3, slot, closed=False, inward=lambda g: -np.broadcast_to(back, g.shape))
        tube(m, grid[-1], 0.0013, S_TRIM if kind == 'plate' else S_STRAP, n=4)
    # the knuckles' plate, across the hand
    if closed:
        kc = lambda f: P(0.021, f, model.knuckle_at(0.093) - 0.003)   # noqa: E731
        dorsal = back * 0.6 + down * 0.8
    else:
        kc = lambda f: P(0.002, f, 0.084)   # noqa: E731
        dorsal = back
    g = sleeve(m, kc(-0.037), kc(0.041), 0.019, dorsal, 1.2, th * 1.4, S_PLATE if kind == 'plate' else S_STRAP,
               rows=3, cols=9)
    tube(m, g[:, 0], 0.0013, S_TRIM, n=4)
    tube(m, g[:, -1], 0.0013, S_TRIM, n=4)
    dn = dorsal / np.linalg.norm(dorsal)
    for f, *_ in model.FINGERS:   # over each knuckle
        q = kc(f) + dn * 0.0205
        if s.get('knuckles') == 'spikes':
            spike(m, q, q + dn * 0.02, 0.006, S_TRIM, n=5)
        elif s.get('knuckles') == 'studs':
            dome(m, q, 0.0048, dn, S_TRIM)
        elif s.get('knuckles') == 'ridge':
            box(m, q, (0.012, 0.004, 0.003), dn, np.cross(dn, P(0, 1, 0) - P(0, 0, 0)), S_TRIM)


def gauntlet_hands(hands, mat, style):
    """The gauntlets over the hands: each hand's open and closed mesh again a few millimetres out, a glove of leather
    (or mail), and over it its plates (`_hand_plates`), shaped as the hand is. Gives (the hand's object's name, a
    cover), each to be shown and moved with that hand."""
    import bpy
    kind = style.get('kind', 'plate')
    glove = {'leather': 'leather', 'chain': 'mail'}.get(kind, 'strap')
    out = []
    for side, kinds in hands.items():
        x = 1.0 if side == 'L' else -1.0
        J = np.array(rest(f'hand_{side}'))
        for kname, ob in kinds.items():
            me = ob.data.copy()
            co = np.array([v.co[:] for v in me.vertices])
            n = np.array([v.normal[:] for v in me.vertices])
            me.vertices.foreach_set('co', (co + n * 0.0025).ravel())
            me.materials.clear()
            me.materials.append(mat[glove])
            me.update()
            cover = bpy.data.objects.new(f'armour_gauntlets.{ob.name}', me)
            bpy.context.scene.collection.objects.link(cover)
            for mod in ob.modifiers:
                if mod.type == 'SUBSURF':
                    sub = cover.modifiers.new('subsurf', 'SUBSURF')
                    sub.levels = sub.render_levels = mod.render_levels
            out.append((ob.name, cover))
            if kind == 'chain':
                continue
            m = Mesh()
            _hand_plates(m, x, kname == 'fist', style, kind)
            m.v = [shape.transform(f'hand_{side}', v - J) for v in m.v]
            out.append((ob.name, m.object(f'armour_gauntlets.{ob.name}.plates', _mats(mat))))
    return out


# -- the greaves and boots

def greaves(parts, fit, mat):
    """The greaves: a cuisse over the front and sides of the thigh with a ridge, a lame over the knee, a poleyn's
    cop over it winged on its outer side, a lame under, and a greave round the shin keeled down its front. Leather is
    a quilted legging with a knee guard; mail chausses. Where the culture wears no cuisses the thigh is bare of them
    (the padding, or what is worn there, shows): leather from the knee down, mail from just above it, gartered."""
    s, kind = fit.s, fit.kind
    thick = s.get('thick', 0.007)
    gap = max(0.007, s.get('gap', 0.01) * 0.75)
    for side in 'LR':
        thigh, shin = Mesh(), Mesh()
        x = 1.0 if side == 'L' else -1.0
        region = [f'leg_{side}']
        kz = rest(f'shin_{side}')[2] + 0.005
        front = -math.pi / 2
        if kind != 'plate':
            slot = S_MAIL if kind == 'chain' else S_LEATHER
            if s['cuisse']:
                solid(thigh, fit.band(region, np.linspace(0.96, 0.6, 6), 0.006, keel_h=0.0), 0.004, slot)
                solid(shin, fit.band(region, np.linspace(0.6, 0.2, 5), 0.006, keel_h=0.0), 0.004, slot)
            else:
                top = kz + (0.08 if kind == 'chain' else 0.03)
                solid(shin, fit.band(region, np.linspace(top, 0.2, 6), 0.006, keel_h=0.0), 0.004, slot)
                if kind == 'chain':
                    solid(shin, fit.band(region, [top + 0.004, top - 0.012], 0.009, keel_h=0.0), 0.003, S_STRAP)
            if kind == 'leather':   # quilted rings down the thigh, a knee guard
                for z in np.linspace(0.92, 0.64, 5) if s['cuisse'] else ():
                    solid(thigh, fit.band(region, [z + 0.006, z - 0.006], 0.009, keel_h=0.0), 0.003, S_STRAP)
                _cop(fit, shin, region, kz, front, 0.01, 0.05, 0.008, span=1.2, slot=S_STRAP)
        else:
            span = np.linspace(front - 1.5, front + 1.5, 25)
            if s['cuisse']:
                g = fit.band(region, np.linspace(0.9, kz + 0.07, 6), gap, th=span, keel_h=s.get('keel', 0.006) * 0.6)
                solid(thigh, g, thick, S_PLATE, closed=False)
                _rim(thigh, g, max(s.get('edge', 0.0), 0.003))
                if s.get('rivets'):
                    _rivets(thigh, g, 0, max(4, s['rivets'] // 2), inset=0.5)
                if s.get('flutes'):
                    _flutes(thigh, g, 3)
            lg = fit.band(region, np.linspace(kz + 0.085, kz + 0.035, 3), gap + 0.002, th=span, toothed=True)
            solid(thigh, lg, thick * 0.9, S_PLATE, closed=False)
            _edge(thigh, lg, len(lg) - 1, max(s.get('edge', 0.0), 0.003) * 0.8, closed=False)
            _cop(fit, shin, region, kz + 0.01, front, gap + 0.004, 0.085, 0.015, span=1.45,   # up over the lame
                 wing=front + 1.2 * x)
            lw = fit.band(region, np.linspace(kz - 0.055, kz - 0.1, 3), gap + 0.002, th=span)
            solid(shin, lw, thick * 0.9, S_PLATE, closed=False)
            _edge(shin, lw, len(lw) - 1, max(s.get('edge', 0.0), 0.003) * 0.8, closed=False)
            g2 = fit.band(region, np.linspace(kz - 0.085, 0.15, 8), gap, keel_h=s.get('keel', 0.006) * 0.6 + 0.004,
                          toothed=True)
            solid(shin, g2, thick, S_PLATE)
            _edge(shin, g2, 0, max(s.get('edge', 0.0), 0.003))
            _edge(shin, g2, len(g2) - 1, max(s.get('edge', 0.0), 0.003))
            if s.get('rivets'):
                _rivets(shin, g2, 1, max(6, s['rivets'] // 2), inset=0.5)
            if s.get('trimlines'):   # a raised line down either side of the keel
                for k in (-1, 1):
                    line = fit.band(region, np.linspace(kz - 0.1, 0.18, 8), gap + 0.003, th=[front + 0.38 * k])[:, 0]
                    tube(shin, line, 0.0025, S_TRIM, n=5)
        _hang_all(parts, mat, [(f'armour_greaves.thigh_{side}', thigh, f'thigh_{side}'),
                               (f'armour_greaves.shin_{side}', shin, f'shin_{side}')])


def _foot_rows(fit, side, ys, gap, th, keel_h=0.0):
    return fit.rings([f'barefoot_{side}'], ys, gap, th=th, keel_h=keel_h, facing=math.pi / 2, axis=1, dz=0.008)


def _shut(grid, ys, scales, drop=0.0):
    """Rows past a plate's end that draw its last row in to a point: each the last scaled about its middle by
    `scales`, at `ys` along Y, lowered `drop` at the last."""
    last = np.asarray(grid[-1], float)
    c = last.mean(axis=0)
    rows = []
    for k, (y, sc) in enumerate(zip(ys, scales)):
        row = c + (last - c) * sc
        row[:, 1] = y
        row[:, 2] -= drop * (k + 1) / len(ys)
        rows.append(row)
    return np.concatenate([grid, rows])


def boots(parts, fit, mat):
    """The boots: a shaft from the shin to the ankle, rolled at its top, and sabatons over the foot fitted to it - a
    heel cup, lames from the ankle each over the next, a toe cap rounded, pointed, squared or clawed by the culture,
    on a sole of dark leather. Leather boots are one smooth shell with a fur cuff, a strap and buckle at the ankle,
    and a seam down the instep."""
    s, kind = fit.s, fit.kind
    plate = kind == 'plate'
    thick = s.get('thick', 0.006) * 0.8
    for side in 'LR':
        sh, ft = Mesh(), Mesh()
        x = 1.0 if side == 'L' else -1.0
        region = [f'leg_{side}']
        slot = S_PLATE if plate else S_LEATHER
        g = fit.band(region, np.linspace(0.36, 0.06, 8), 0.005, keel_h=s.get('keel', 0.0) * 0.3 if plate else 0.0)
        solid(sh, g, thick, slot)
        if plate:
            _edge(sh, g, 0, max(s.get('edge', 0.0), 0.003))
            for z in (0.12, 0.085):   # two lames round the ankle
                ag = fit.band(region, np.linspace(z + 0.02, z - 0.02, 3), 0.008)
                solid(sh, ag, thick, S_PLATE)
                _edge(sh, ag, len(ag) - 1, max(s.get('edge', 0.0), 0.0025) * 0.8)
        else:   # a fur cuff, a strap and buckle at the ankle
            pts, o = _out(g, 0)
            fur(sh, pts[::2], o[::2], 0.04, S_FUR, rows=1, seed=11 if side == 'L' else 13)
            sg = fit.band(region, [0.17, 0.145], 0.008, keel_h=0.0)
            solid(sh, sg, 0.004, S_STRAP)
            p, o = _out(sg, 1)
            k = int(np.argmax(p[:, 0] * x))
            box(sh, (sg[0, k] + sg[1, k]) / 2 + o[k] * 0.004, (0.026, 0.022, 0.006), o[k], (0, 0, 1), S_TRIM)
        pts = fit.body.rest[fit.piece == f'barefoot_{side}']
        heel, toe = float(pts[:, 1].max()) - 0.004, float(pts[:, 1].min()) + 0.004
        over = np.linspace(-0.4, math.pi + 0.4, 21)   # from the foot's outer side over its top to its inner
        under = np.linspace(math.pi + 0.4, TAU - 0.4, 9)
        kh = s.get('keel', 0.0) * 0.3 if plate else 0.0
        # the heel cup, shut behind the heel
        cup = _foot_rows(fit, side, np.linspace(0.02, heel, 5), 0.005, over, kh)
        cup = _shut(cup, [heel + 0.007, heel + 0.011], [0.65, 0.2])
        solid(ft, cup, thick, slot, closed=False, inward=lambda gg: _toward_axis(gg))
        # the sole, heel to toe
        sole = _foot_rows(fit, side, np.linspace(heel, toe, 12), 0.003, under)
        solid(ft, sole, 0.006, S_DARK, closed=False, inward=lambda gg: _toward_axis(gg))
        toe_y = np.linspace(toe + 0.06, toe, 5)
        if plate:
            n = 4
            ys = np.linspace(0.025, toe + 0.05, n + 1)
            for k in range(n):   # the lames, from the ankle down the foot, each over the next
                rows = _foot_rows(fit, side, np.linspace(ys[k] + 0.008, ys[k + 1], 3), 0.005 + 0.0015 * (n - k),
                                  over, kh)
                solid(ft, rows, thick, S_PLATE, closed=False, inward=lambda gg: _toward_axis(gg))
                tube(ft, _out(rows, len(rows) - 1, 0.001, axis=1)[0], max(s.get('edge', 0.0), 0.0025) * 0.8, S_TRIM,
                     n=5)
                if s.get('rivets'):
                    for q in rows[1][[2, len(over) - 3]]:
                        dome(ft, q, 0.004, q - np.array([q[0] - 0.01 * x, q[1], q[2] - 0.02]), S_TRIM)
        cap = _foot_rows(fit, side, toe_y, 0.005, over, kh)
        make = s.get('toe', 'round')
        if make == 'point' and plate:
            cap = _shut(cap, toe - np.array([0.012, 0.026, 0.042]), [0.75, 0.42, 0.06], drop=0.01)
        elif make == 'square' and plate:
            cap = _shut(cap, toe - np.array([0.006, 0.009]), [0.96, 0.3])
        elif make == 'claw' and plate:
            cap = _shut(cap, toe - np.array([0.008, 0.016]), [0.8, 0.35])
        else:
            cap = _shut(cap, toe - np.array([0.006, 0.011]), [0.7, 0.25])
        solid(ft, cap, thick, slot, closed=False, inward=lambda gg: _toward_axis(gg))
        if plate:
            tube(ft, _out(cap, 0, 0.001, axis=1)[0], max(s.get('edge', 0.0), 0.0025) * 0.8, S_TRIM, n=5)
        if make == 'claw' and plate:   # three claws off the toe
            for a in (math.pi / 2 - 0.7, math.pi / 2, math.pi / 2 + 0.7):
                k = int(np.argmin(np.abs(over - a)))
                b = cap[len(toe_y) - 1, k]
                spike(ft, b, b + np.array([0.0, -0.045, -0.012]), 0.008, S_TRIM, n=5, curve=(0, 0, -0.01))
        if not plate:   # the seam down the instep
            seam = _foot_rows(fit, side, np.linspace(0.02, toe + 0.01, 8), 0.006, [math.pi / 2])[:, 0]
            tube(ft, seam, 0.0016, S_STRAP, n=4)
        _hang_all(parts, mat, [(f'armour_boots.shaft_{side}', sh, f'shin_{side}'),
                               (f'armour_boots.foot_{side}', ft, f'foot_{side}')])


def _toward_axis(g):
    """Each point of a foot's plate toward the middle of its row, across Y."""
    c = g.mean(axis=1, keepdims=True)
    d = c - g
    d[..., 1] = 0
    return d


# -- the helm

HORNS = {   # (points from the temple, metres off the skull's centre; the root's radius)
    'horned': ([(0.07, -0.02, 0.07), (0.15, -0.04, 0.10), (0.21, -0.06, 0.18), (0.21, -0.10, 0.27),
                (0.18, -0.12, 0.31)], 0.03),
    'winged': ([(0.08, 0.0, 0.08), (0.12, 0.03, 0.13), (0.13, 0.08, 0.18)], 0.02),
    'orcish': ([(0.07, -0.10, -0.06), (0.11, -0.15, -0.02), (0.12, -0.17, 0.06), (0.09, -0.16, 0.12)], 0.022),
    'daedric': ([(0.06, 0.0, 0.11), (0.14, 0.04, 0.18), (0.21, 0.13, 0.24), (0.24, 0.25, 0.25), (0.23, 0.33, 0.21)],
                0.034),
    'ebony': ([(0.085, 0.03, 0.06), (0.13, 0.12, 0.09), (0.15, 0.22, 0.09)], 0.016),
}


def helm(parts, fit, mat):
    """The helm, by its make, fitted to the head: its skull with a comb down the crown, its brow rolled and riveted,
    cheek plates and a nasal or a closed face with a slit visor (a dwarven grille, daedric's aglow over a snarl of
    teeth), and what crowns it: iron's ridged horns, steel's wings, elven fans, dwarven ear-discs, ebony fins, orcish
    tusks, daedric horns. Leather is a cap with ear flaps and fur; chain a coif open at the face."""
    s, kind, make = fit.s, fit.kind, fit.s['helm']
    m = Mesh()
    c, r = fit.O.at(['skull'], 1.66)
    full = angles(len(r))
    hc = np.array([c[0], c[1], 1.655])
    rx = float(np.interp(0.0, full, r, period=TAU)) + 0.01
    ry = float(np.interp(-math.pi / 2, full, r, period=TAU) + np.interp(math.pi / 2, full, r, period=TAU)) / 2 + 0.012
    rz = float(fit.body.rest[fit.piece == 'skull'][:, 2].max()) - hc[2] + 0.012
    thick = s.get('thick', 0.007)
    if make == 'coif':
        cap_band(m, hc + np.array([0, 0.005, 0]), np.array([rx + 0.004, ry + 0.004, rz + 0.01]), (-0.75, 1.57),
                 (-math.pi / 2 + 0.75, 3 * math.pi / 2 - 0.75), 0.005, S_MAIL, rows=10, cols=28)
        cap_band(m, hc + np.array([0, 0.005, 0]), np.array([rx + 0.01, ry + 0.01, rz + 0.016]), (0.32, 0.42),
                 (0, TAU), 0.004, S_LEATHER, rows=1, cols=32)
        _hang_all(parts, mat, [('armour_helm', m, 'head')])
        return
    closed = make in ('dwarven', 'ebony', 'orcish', 'daedric', 'faceted')
    tall = {'elven': 1.15, 'winged_tall': 1.08, 'faceted': 1.1, 'sallet': 1.04, 'ebony': 1.04,
            'daedric': 1.04}.get(make, 1.0)
    cols = {'dwarven': 8, 'faceted': 10, 'orcish': 14, 'daedric': 16}.get(make, 32)
    low = -0.62 if closed else (-0.05 if make == 'cap' else -0.22)
    skull_r = np.array([rx, ry, rz * tall])
    # grown until the cranium's back and crown lie a few millimetres inside it: the head is no ellipsoid
    p = fit.body.rest[fit.piece == 'skull']
    cranium = p[(p[:, 2] > hc[2] - 0.05) & ((p[:, 1] > c[1] - 0.02) | (p[:, 2] > hc[2] + 0.06))]
    reach = np.sqrt((((cranium - hc) / (skull_r - 0.006)) ** 2).sum(axis=1)).max()
    skull_r = skull_r * max(1.0, reach)
    rx, ry, rz = skull_r[0], skull_r[1], skull_r[2] / tall
    tilt = rot((1, 0, 0), -8 if make == 'elven' else 0)
    sk = cap_band(m, hc, skull_r, (low, 1.5707), (0, TAU), thick, S_PLATE if kind == 'plate' else S_LEATHER,
                  tilt=tilt, rows=10, cols=cols)
    if make == 'cap':   # leather: ear flaps, fur round the brow
        for x in (1, -1):
            cap_band(m, hc, skull_r * 1.02, (-0.75, 0.0), (-0.5, 0.5) if x > 0 else (math.pi - 0.5, math.pi + 0.5),
                     0.004, S_LEATHER, rows=3, cols=6)
        pts, o = _out(sk, 1)
        fur(m, pts[::2], o[::2], 0.04, S_FUR, rows=1, seed=5)
        _hang_all(parts, mat, [('armour_helm', m, 'head')])
        return
    tube(m, _out(sk, 0, 0.003)[0], max(s.get('edge', 0.0), 0.004), S_TRIM, n=6, closed=True)
    if s.get('rivets'):
        _rivets(m, sk, 1, max(8, s['rivets'] - 2), 0.005)
    back = math.pi / 2
    # the brow: a band stepped out round the skull, its foot rolled
    brow = (0.02, 0.16) if closed else (low + 0.03, low + 0.16)
    bg = cap_band(m, hc, skull_r * 1.02, brow, (0, TAU), thick * 0.7, S_TRIM if kind == 'plate' else S_STRAP,
                  tilt=tilt, rows=1, cols=cols)
    tube(m, bg[0], 0.003, S_TRIM, n=5, closed=True)
    # the neck guard: two lames flaring out behind, each over the next
    for k in range(2):
        a0 = low - 0.02 - 0.17 * k
        cap_band(m, hc + np.array([0, 0.003 * k, 0.0]), skull_r * (1.015 + 0.02 * (k + 1)), (a0 - 0.2, a0),
                 (back - 1.35, back + 1.35), thick * 0.8, S_PLATE, tilt=tilt @ rot((1, 0, 0), -6 * (k + 1)),
                 rows=2, cols=max(8, cols // 2))
    # the comb down the crown, front (-Y) over the top to the back
    comb = {'sallet': 0.05, 'elven': 0.07, 'faceted': 0.06, 'ebony': 0.05, 'dwarven': 0.03, 'winged': 0.02,
            'winged_tall': 0.035, 'orcish': 0.03, 'daedric': 0.03, 'horned': 0.012}.get(make, 0.02)
    a = np.linspace(-1.2, 1.2, 15)
    line = hc + (tilt @ np.stack([np.zeros_like(a), -np.sin(a) * skull_r[1], np.cos(a) * skull_r[2]])).T
    up = line - hc
    up /= np.linalg.norm(up, axis=1, keepdims=True)
    h = comb * np.cos(a * 0.9) ** 0.5 * (np.linspace(0.6, 1.5, 15) if make in ('elven', 'ebony', 'daedric') else 1)
    crown = line + up * h[:, None]
    solid(m, np.stack([line + [0.005, 0, 0], crown + [0.003, 0, 0]], axis=1), 0.01, S_TRIM, closed=False,
          inward=lambda g: g - np.array([0.02, 0, 0]))
    if make in ('ebony', 'daedric', 'orcish'):   # the comb serrated
        for k in range(2, 14, 2):
            spike(m, crown[k], crown[k] + up[k] * 0.03, 0.008, S_TRIM)
    if closed:   # the face: a mask from the brow to the chin, a visor over it slit across, a bevor under it
        face = (-math.pi / 2 - 1.15, -math.pi / 2 + 1.15)
        fc = hc + np.array([0.0, -0.01, -0.03])
        fr = np.array([rx + 0.007, ry + 0.007, rz * 0.98])
        cap_band(m, fc, fr, (-0.75, 0.05), face, thick, S_PLATE, rows=6, cols=cols // 2 + 6)
        visor = cap_band(m, fc, fr * 1.03, (-0.3, 0.12), (face[0] + 0.15, face[1] - 0.15), thick, S_PLATE, rows=3,
                         cols=cols // 2 + 6)
        _rim(m, visor, 0.0028)
        ridge = [fc + np.array([0.0, -math.cos(t) * fr[1] * 1.07, math.sin(t) * fr[2]]) for t in np.linspace(0.1, -0.7, 8)]
        tube(m, ridge, 0.004, S_TRIM, n=6)   # a ridge down the face's middle
        bevor = cap_band(m, fc + np.array([0, -0.003, 0]), fr * 1.04, (-0.78, -0.42), (face[0] + 0.3, face[1] - 0.3),
                         thick, S_PLATE, rows=2, cols=cols // 2 + 4)
        _rim(m, bevor, 0.0025)
        for row in range(2 if make == 'dwarven' else 1):   # the visor's slit; the dwarves' a grille
            sz = 0.01 - row * 0.02
            pts = [hc + np.array([math.cos(t) * (rx + 0.016), math.sin(t) * (ry + 0.016), sz])
                   for t in np.linspace(-math.pi / 2 - 0.75, -math.pi / 2 + 0.75, 12)]
            tube(m, pts, 0.0065 if make != 'dwarven' else 0.005, S_GLOW if make == 'daedric' else S_DARK, n=6)
        if make in ('dwarven', 'ebony', 'faceted'):   # breaths: slots down the cheek
            for x in (1, -1):
                for k in range(4):
                    t = -math.pi / 2 + x * (0.55 + 0.11 * k)
                    p = hc + np.array([math.cos(t) * (rx + 0.015), math.sin(t) * (ry + 0.015), -0.04])
                    box(m, p, (0.004, 0.022, 0.003), np.array([math.cos(t), math.sin(t), 0.0]), (0, 0, 1), S_DARK)
        if make == 'daedric':   # a snarl of teeth along the mask's foot
            for t in np.linspace(-math.pi / 2 - 0.6, -math.pi / 2 + 0.6, 7):
                b = hc + np.array([math.cos(t) * (rx + 0.011), math.sin(t) * (ry + 0.011), -0.085])
                spike(m, b, b + np.array([0, -0.02, -0.03]), 0.007, S_TRIM)
    else:   # cheek plates, riveted, and a nasal
        for x in (1, -1):
            a0 = -math.pi / 2 + 0.55 * x
            cg = cap_band(m, hc, skull_r + 0.004, (-0.85, -0.1), (min(a0, a0 + 0.95 * x), max(a0, a0 + 0.95 * x)),
                          thick * 0.9, S_PLATE, rows=4, cols=8)
            _rim(m, cg, 0.0025)
            for q in (cg[1, 2], cg[3, 2], cg[2, 5]):
                dome(m, q, 0.004, q - hc, S_TRIM)
        tube(m, [hc + np.array([0.0, -(ry + 0.008) * math.cos(t), rz * tall * math.sin(t)])
                 for t in np.linspace(0.25, -0.38, 6)], 0.008, S_TRIM, n=6)
    if make in HORNS:
        pts, r0 = HORNS[make]
        for x in (1, -1):
            P = np.array([hc + np.array([px * x, py, pz]) for px, py, pz in pts])
            t = np.linspace(0, 1, 12)
            Q = np.array([np.interp(t, np.linspace(0, 1, len(P)), P[:, k]) for k in range(3)]).T
            rad = r0 * (1 - t) ** 0.9 + 0.003
            tube(m, Q, rad, S_TRIM, n=8)
            for k in range(2, len(t) - 3, 2):   # ridges round the horn
                d = Q[k + 1] - Q[k - 1]
                d /= np.linalg.norm(d)
                u = np.cross(d, [0, 0, 1.0])
                u /= max(np.linalg.norm(u), 1e-9)
                w = np.cross(d, u)
                tube(m, [Q[k] + rad[k] * 1.12 * (math.cos(q) * u + math.sin(q) * w) for q in angles(10)], 0.0025,
                     S_TRIM, n=4, closed=True)
    if make in ('elven', 'winged_tall'):   # fans swept back off the temples
        for x in (1, -1):
            base = hc + np.array([(rx + 0.005) * x, 0.02, 0.03])
            for k in range(3):
                spike(m, base + np.array([0, 0.01 * k, -0.01 * k]),
                      base + np.array([0.03 * x, 0.08 + 0.03 * k, 0.07 + 0.04 * k]), 0.014, S_TRIM)
    if make == 'dwarven':   # ear discs, bossed
        for x in (1, -1):
            p = hc + np.array([(rx + 0.012) * x, 0.0, -0.02])
            dome(m, p, 0.035, np.array([x, 0, 0.0]), S_TRIM, height=0.012)
            dome(m, p + np.array([0.012 * x, 0, 0]), 0.012, np.array([x, 0, 0.0]), S_PLATE)
    if make == 'faceted':   # a blade crest jutting forward
        spike(m, hc + np.array([0, -ry * 0.5, rz * tall * 0.95]), hc + np.array([0, -ry - 0.06, rz * tall * 0.6]),
              0.02, S_TRIM)
    _hang_all(parts, mat, [('armour_helm', m, 'head')])


def dress(M, body, parts, material, pieces=PIECES):
    """`material`'s pieces on the shaped body (`body` its fused Skinned), hung into `parts`, over the set's under-suit.
    Gives the set's materials, for the hands' covers (`gauntlet_hands`), and its skinned layers to pose: the
    under-suit, and the mail skirt where the culture wears one."""
    style = STYLE[material]
    mat = palette(material, M)
    fit = Fit(body, style)
    skins = [undersuit(fit, mat)]
    if style.get('mailskirt') and 'cuirass' in pieces:
        skins.append(mailskirt(fit, mat))
    for piece, build in (('cuirass', cuirass), ('pauldrons', pauldrons), ('gauntlets', gauntlets),
                         ('greaves', greaves), ('boots', boots), ('helm', helm)):
        if piece in pieces:
            build(parts, fit, mat)
    return mat, skins
