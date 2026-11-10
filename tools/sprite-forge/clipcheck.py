"""Where one forge layer pokes through another in the composed frame: a leg through a skirt, a shirt through a
cuirass, a pauldron through hair, a blade sunk into a thigh. Strips only, no render.

    python -I tools/sprite-forge/clipcheck.py --body male [--anims walk,idle] [--strips <layers dir>] \\
        [--looks <index>] [--json out.json] [--sheet worst.png --worst 40] [--write] [--lower]

Each pair of layers a look can wear together is laid on one canvas by its roots (forgeLayers.js `layerCellOf`) and
weighed as the composer weighs them: each drawn nearer by its order where their parts meet, and armour over what is
worn under it by its cover (forgeLayers.js `composeFrame`, `ordersMeet`, `coverWeighs`). A texel of the layer meant to
lie outside that loses to the inner one, with the outer's surface under `GAP` behind the inner's, is the inner poking
through: a surface behind by more is the far side of a form, which the inner rightly hides. So is the inner's own
edge where it passes in front of more of itself (`JUMP`), as an arm's in front of the torso: what lies on the torso
lies behind the arm. And a part of the body lies under the outer only where the outer lies on that part or one it
meets at a seam (`UNDER`): a hand resting on a mail skirt over the thigh lies on it. A held or worn weapon's surface
within `TOUCH` of the body's, inside the body's outline, is a blade passing through it.

`--write` keeps what it measured in `clipped/<body>.json`: by animation, the mark of the strips it read and each pair
whose worst frame pokes through over `tools/clipBaseline.json`'s threshold. `forge_clips.test.js` holds that record
to the strips as they stand, and to the baseline, which only goes down: `--lower` lowers it to the record."""
import argparse
import ast
import hashlib
import json
import os
import re

import numpy as np
from PIL import Image
from scipy import ndimage

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, '..', '..'))
LOOKS = os.path.join(ROOT, 'src', 'systems', 'studioArt', 'forgeLooks.json')
STRIPS = os.path.join(ROOT, 'public', 'art', 'studio', 'forge', 'layers')
CLIPPED = os.path.join(HERE, 'clipped')   # what --write measured, by body
BASELINE = os.path.join(ROOT, 'tools', 'clipBaseline.json')
WARDROBE_JS = os.path.join(ROOT, 'src', 'systems', 'studioArt', 'forgeWardrobe.js')
PART = {'none': 0, 'torso': 1, 'armL': 2, 'armR': 3, 'legL': 4, 'legR': 5, 'head': 6, 'footL': 7, 'footR': 8,
        'weapon': 9, 'drape': 10, 'horse': 11, 'hair': 12}
NO_HANG = {PART['armL'], PART['armR'], PART['footL'], PART['footR'], PART['weapon']}
GAP = 0.03     # metres: an outer surface this near behind an inner one is the inner poking through it
TOUCH = 0.015  # metres: a weapon's surface this near the body's, inside its outline, passes through it
EDGE = 1       # texels: an outer layer's own edge is left out, where the render softens it
JUMP = 0.035   # metres: within two texels of one of its own layer this far behind it, a texel is its form's edge
# (forgeLayers.js `FORM_EDGE`)
EDGED = ('body', 'armour', 'class')   # the kinds where a form's edge passes in front of what the outer lies on
NO_BODY = 1 << 30   # the bare body's depth where it draws nothing
TAIL_UNDER = 0.05   # metres: a beast's tail stands this far out of what is worn and lies under it (forgeLayers.js)
SEAM_REACH = 0.02   # metres: what is worn lies at least this far over the bare body across a seam (forgeLayers.js)
ARMOUR = re.compile(r'^(cuirass|greaves|gauntlets|boots|pauldrons|helm|under)_')
WEAPON = re.compile(r'^(sword|axe|mace|flail|warhammer|dagger|bow|crossbow|staff|sheath|scabbard|quiver)(_|$)')
SKIP = re.compile(r'^(horse|spark|lute|flute|recorder|tambourine|shield)(_|$)')
# the armour pieces what is worn under them may poke through, by name; the helm's is the face painted under it
COVERS = ('cuirass_', 'greaves_', 'pauldrons_', 'boots_', 'gauntlets_')


def meets(a, b):
    """forgeLayers.js `ordersMeet`, per texel."""
    out = (a == b) | (a == PART['none']) | (b == PART['none'])
    out |= (a == PART['drape']) & ~np.isin(b, list(NO_HANG))
    out |= (b == PART['drape']) & ~np.isin(a, list(NO_HANG))
    out &= (a != PART['horse']) & (b != PART['horse']) & (a != PART['weapon']) & (b != PART['weapon'])
    out |= ((a == PART['none']) | (b == PART['none'])) & (a != PART['horse']) & (b != PART['horse'])
    return out


_A, _B = np.meshgrid(np.arange(256), np.arange(256), indexing='ij')
MEET = meets(_A, _B)   # by (part, part)
SEAMS = {(PART['torso'], p) for p in ('armL', 'armR', 'legL', 'legR', 'head')} | {('legL', 'footL'), ('legR', 'footR')}
SEAMS = {(PART[a] if isinstance(a, str) else a, PART[b]) for a, b in SEAMS}
_OWN = lambda p: (p >= PART['torso']) & (p <= PART['footR'])   # noqa: E731
SEAM = np.zeros((256, 256), bool)   # forgeLayers.js `SEAM`: the parts that meet at a seam
for _a, _b in SEAMS:
    SEAM[_a, _b] = SEAM[_b, _a] = True
# by (inner's part, outer's part): whether the inner may lie under the outer there - one part, two met at a seam, or
# either not one of the body's own
UNDER = ~(_OWN(_A) & _OWN(_B)) | (_A == _B)
for _a, _b in SEAMS:
    UNDER[_a, _b] = UNDER[_b, _a] = True


def own_part(p):
    """forgeLayers.js `ownPart`: one of the body's own parts, the torso to the feet."""
    return (p >= PART['torso']) & (p <= PART['footR'])


def cover_weighs(pa, po, armour, bare):
    """forgeLayers.js `coverWeighs`: an armour texel drawn by its cover over a lower layer's, on the torso always and
    on any of the body's own parts where it lies over the bare body (`bare`, its depth there; NO_BODY where none)."""
    torso = (pa == PART['torso']) & (po == PART['torso'])
    return torso | (own_part(pa) & own_part(po) & (armour < bare))


def outer_wins(s, inner, outer, fi, fo, bare, view, edge):
    """Where the outer layer's texel stands over the inner's as the composer weighs them (the outer drawn after), over
    the bare body's depth `bare` and its form edges `edge`, in `view`. Where the inner is the bare body, the orders
    weigh across a seam away from a form's edge, the outer's by SEAM_REACH at the least (`seamMeets`). A beast's tail (its body's texels hanging free) lies
    under what is worn on the body within TAIL_UNDER, and under a drape from the side round to the back."""
    ai, li, pi = fi[:3]
    ao, lo, po = fo[:3]
    meet = MEET[po, pi]
    seam = (SEAM[po, pi] & ~edge & ~meet) if inner.startswith('body') else np.zeros_like(meet)
    meet = meet | seam
    bo, bi = s.order.get(outer, 0), s.order.get(inner, 0)
    mine = np.where(meet, bo, 0)
    theirs = np.where(meet, bi, 0)
    mine = np.where(seam, np.maximum(mine, round(SEAM_REACH * s.scale)), mine)
    if s.cover.get(outer) and bi < bo:
        on = cover_weighs(po, pi, lo, bare)
        mine, theirs = np.where(on, s.cover[outer], mine), np.where(on, bi, theirs)
    elif s.cover.get(inner) and bo < bi:
        on = cover_weighs(pi, po, li, bare)
        mine, theirs = np.where(on, bo, mine), np.where(on, s.cover[inner], theirs)
    tail = (pi == PART['drape']) & inner.startswith('body') & (bo > 0)
    mine = np.where(tail & (po != PART['drape']) & meet, np.maximum(mine, round(TAIL_UNDER * s.scale)), mine)
    return ((lo - mine) < (li - theirs)) | (tail & (po == PART['drape']) & (view >= 2))


def bare_layer(inner):
    """The bare body a pair is worn on: a body's own (a beast's), else the bare one."""
    return inner if inner.startswith('body') else 'body'


class Strips:
    def __init__(self, looks, body, folder):
        self.own, self.folder, self.cache = looks['bodies'][body], os.path.join(folder, body), {}
        self.looks, self.body = looks, body
        self.scale = looks['depth']['scale']
        self.order = {k: round(v * self.scale) for k, v in looks.get('order', {}).items()}
        self.cover = {k: round(v * self.scale) for k, v in looks.get('cover', {}).items()}

    def cell(self, layer, anim):
        own = self.own.get('cells', {}).get(layer, {}).get(anim) or self.own['anims'][anim]
        return own['cell'], own['root']

    def paths(self, layer, anim):
        return (os.path.join(self.folder, f'{layer}_{anim}.png'), os.path.join(self.folder, f'{layer}_{anim}_z.png'))

    def strip(self, layer, anim):
        key = (layer, anim)
        if key not in self.cache:
            c, z = self.paths(layer, anim)
            got = (np.asarray(Image.open(c).convert('RGBA')), np.asarray(Image.open(z).convert('RGBA')))\
                if os.path.exists(c) and os.path.exists(z) else None
            (cw, ch), _ = self.cell(layer, anim)
            want = (5 * ch, self.own['anims'][anim]['frames'] * cw)
            if got is not None and got[0].shape[:2] != want:   # a cell the index does not hold yet
                raise SystemExit(f'{self.body} {layer}_{anim}: a strip of {got[0].shape[:2]}, its cell {want}')
            self.cache[key] = got
        return self.cache[key]

    def frame(self, layer, anim, view, key, canvas, place):
        """A layer's frame on the canvas: alpha, depth (its units), part, colour."""
        got = self.strip(layer, anim)
        w, h = canvas
        alpha = np.zeros((h, w), bool)
        lies = np.zeros((h, w), np.int32)
        part = np.zeros((h, w), np.uint8)
        rgb = np.zeros((h, w, 3), np.uint8)
        if got is None:
            return alpha, lies, part, rgb
        colour, depth = got
        (cw, ch), (rx, ry) = self.cell(layer, anim)
        ox, oy = place[0] - rx, place[1] - ry
        c = colour[view * ch:(view + 1) * ch, key * cw:(key + 1) * cw]
        d = depth[view * ch:(view + 1) * ch, key * cw:(key + 1) * cw]
        if c.shape[:2] != (ch, cw):
            return alpha, lies, part, rgb
        ys, xs = slice(oy, oy + ch), slice(ox, ox + cw)
        alpha[ys, xs] = c[..., 3] > 0
        lies[ys, xs] = d[..., 0].astype(np.int32) * 256 + d[..., 1]
        part[ys, xs] = d[..., 2]
        rgb[ys, xs] = c[..., :3]
        return alpha, lies, part, rgb

    def canvas(self, layers, anim):
        left = top = right = low = 0
        for n in layers:
            (cw, ch), (rx, ry) = self.cell(n, anim)
            left, top, right, low = max(left, rx), max(top, ry), max(right, cw - rx), max(low, ch - ry)
        return (left + right, top + low), (left, top)

    def drawn(self, anim):
        """The layers the index draws in `anim` whose strips stand in the folder, by name."""
        return sorted(n for n, a in self.own['layers'].items() if anim in a
                      and all(os.path.exists(p) for p in self.paths(n, anim)))

    def mark(self, anim):
        """The strips of `anim` as they stand, each layer's name, order and cover and its strips' bytes, a short
        hash: what a record was measured on (forge_clips.test.js `markOf` hashes alike)."""
        h = hashlib.sha256()
        orders, covers = self.looks.get('order', {}), self.looks.get('cover', {})
        for n in self.drawn(anim):
            h.update(f'{n} {orders.get(n, 0):.6f} {covers.get(n, 0):.6f}\n'.encode())
            for p in self.paths(n, anim):
                with open(p, 'rb') as f:
                    h.update(f.read())
        return h.hexdigest()[:12]


def _wardrobe():
    """The garments' bands (clothes.py `BAND_OF`), the skirts to the ankles, under which no greaves are drawn
    (forgeWardrobe.js `FULL_SKIRT`), and the garments whose hood is raised (`HOOD_DOWN`)."""
    tree = ast.parse(open(os.path.join(HERE, 'clothes.py')).read())
    band = next(ast.literal_eval(n.value) for n in tree.body if isinstance(n, ast.Assign)
                and getattr(n.targets[0], 'id', '') == 'BAND_OF')
    js = open(WARDROBE_JS).read()
    full = re.search(r'FULL_SKIRT = new Set\(\[([^\]]*)\]\)', js).group(1)
    hooded = re.search(r'HOOD_DOWN = Object\.freeze\(\{([^}]*)\}', js).group(1)
    return band, set(re.findall(r"'(\w+)'", full)), tuple(re.findall(r'(\w+):', hooded))


def pairs_of(names, looks):
    """The pairs a look can wear together that should never cross: (inner, outer, kind). A class look's own gear
    (forgeLooks.json `looks`) is worn only in its class look, on the bare body, each piece over those of lower order;
    a dressed look wears the sets' armour, the wardrobe and hair, on any race's body: a beast's under a helm or a
    raised hood is its body helmed, with its own face, and in what reaches its ankles shod. What is worn under armour
    lies
    under each piece but the helm: footwear never under an armour boot, which takes its slot, nor a skirt to the
    ankles over greaves, which it hides. A set's padding lies under its own pieces and its painted face under its
    own helm."""
    band, full_skirt, hooded = _wardrobe()
    classic = {g for lk in looks.get('looks', {}).values() for g in lk.get('gear', [])}
    order = looks.get('order', {})
    body = [n for n in names if n == 'body']
    beasts = [n for n in names if n.startswith('body_')]
    covers = [n for n in names if not n.startswith('body') and not WEAPON.match(n) and not SKIP.match(n)]
    weapons = [n for n in names if WEAPON.match(n)]
    dressed = [n for n in covers if n not in classic]
    armour = [n for n in dressed if ARMOUR.match(n)]
    hair = [n for n in dressed if n.startswith('hair_')]
    clothes = [n for n in dressed if n not in armour and n not in hair and not n.startswith('face')]
    hangs = [n for n in clothes if re.search(r'_(drape|plated|skirted|plated_skirted)$', n)]
    under = [n for n in clothes if n not in hangs]

    def worn_under(u, a):
        if a.startswith('boots_') and band.get(u) == 'feet':
            return False
        return not (a.startswith('greaves_') and u in full_skirt)
    set_of = lambda n: n.split('_', 1)[1]   # noqa: E731
    races = {b.split('_')[1] for b in beasts}
    beast_face = re.compile(rf"^face_(hooded_)?({'|'.join(races) or '-'})$")

    shod_in = set(looks.get('shod', []))

    def on_beast(b, c):
        """forgeLayers.js `beastOf`: its own face, its body helmed under a helm or a raised hood and shod in what
        reaches its ankles, each where drawn. The variants share all else, so each pair is weighed on one."""
        race = b.split('_')[1]
        own = lambda v: f'body_{race}{v}' if f'body_{race}{v}' in names else f'body_{race}'   # noqa: E731
        if c.startswith('face_'):
            return b == own('_helmed') and c in (f'face_{race}', f'face_hooded_{race}')
        return b == (own('_helmed') if c.startswith(('helm_', *hooded)) else own('_shod') if c in shod_in
                     else f'body_{race}')
    out = [(b, c, 'body') for b in body for c in covers if not beast_face.match(c)]
    out += [(b, c, 'body') for b in beasts for c in dressed if on_beast(b, c)]
    out += [(b, w, 'weapon') for b in body + beasts if not b.endswith(('_helmed', '_shod')) for w in weapons]
    out += [(a, h, 'hang') for h in hangs if h.endswith(('_plated', '_plated_skirted')) for a in armour
            if not a.startswith(('helm_', 'gauntlets_', 'face_'))]
    out += [(u, a, 'armour') for a in armour if a.startswith(COVERS) for u in under if worn_under(u, a)]
    out += [(f'under_{set_of(a)}', a, 'armour') for a in armour if a.startswith(COVERS)
            if f'under_{set_of(a)}' in names]
    out += [(f'face_{set_of(a)}', a, 'armour') for a in armour if a.startswith('helm_') if f'face_{set_of(a)}' in names]
    out += [(a, h, 'hair') for h in hair if '_plated' in h for a in armour if a.startswith(('cuirass_', 'pauldrons_'))]
    out += [(c, h, 'hair') for h in hair if '_cloaked' in h for c in hangs if 'cloak' in c]
    for lk in looks.get('looks', {}).values():   # a class look's own pieces, each over those of lower order
        gear = [g for g in lk.get('gear', []) if g in names and not WEAPON.match(g) and not SKIP.match(g)]
        out += [(a, b, 'class') for a in gear for b in gear if order.get(a, 0) < order.get(b, 0)]
    return list(dict.fromkeys(out))


class Frame:
    """A layer's frame laid on the canvas, with what each pair asks of it kept: its box, its outline eroded."""

    def __init__(self, got):
        self.alpha, self.lies, self.part, self.rgb = got
        ys, xs = np.nonzero(self.alpha)
        self.box = (ys.min(), ys.max() + 1, xs.min(), xs.max() + 1) if len(ys) else None
        self._eroded = {}
        self._bare = self._front = None

    def eroded(self, n):
        if n not in self._eroded:
            self._eroded[n] = ndimage.binary_erosion(self.alpha, iterations=n)
        return self._eroded[n]

    def front_edge(self, jump):
        """Its texels within two of one with a texel of its own beside it lying more than `jump` (depth's units)
        behind: a form's edge in front of more of the layer, as an arm's in front of the torso (forgeLayers.js
        `formEdges`)."""
        if self._front is None:
            behind = ndimage.maximum_filter(np.where(self.alpha, self.lies, -1), size=3)
            step = self.alpha & (behind - self.lies > jump)
            self._front = ndimage.binary_dilation(step, structure=np.ones((3, 3), bool))
        return self._front

    def bare(self):
        """The bare body's depth on its own parts (forgeLayers.js `bareAt`), NO_BODY elsewhere."""
        if self._bare is None:
            self._bare = np.where(self.alpha & own_part(self.part), self.lies, NO_BODY)
        return self._bare


def poking(s, inner, outer, kind, fi, fo, fb, view):
    """The texels of `inner` poking through `outer` (or a weapon through the body) in one frame, on the canvas, or
    None where their boxes miss."""
    if fi.box is None or fo.box is None:
        return None
    y0, x0 = max(fi.box[0], fo.box[0]), max(fi.box[2], fo.box[2])
    y1, x1 = min(fi.box[1], fo.box[1]), min(fi.box[3], fo.box[3])
    if y0 >= y1 or x0 >= x1:
        return None
    box = (slice(y0, y1), slice(x0, x1))
    li, lo = fi.lies[box], fo.lies[box]
    both = fi.alpha[box] & fo.alpha[box]
    gap = lo - li   # how far the outer's surface lies behind the inner's, in depth's units
    if kind == 'weapon':
        bad = both & fi.eroded(2)[box] & (np.abs(gap) < TOUCH * s.scale)
    else:
        bad = both & fo.eroded(EDGE)[box] & (gap >= 0) & (gap < GAP * s.scale)
        if kind in EDGED:
            bad &= ~fi.front_edge(JUMP * s.scale)[box] & UNDER[fi.part[box], fo.part[box]]
        if bad.any():
            ci = (None, li, fi.part[box])
            co = (None, lo, fo.part[box])
            edge = fb.front_edge(JUMP * s.scale)[box]
            bad &= ~outer_wins(s, inner, outer, ci, co, fb.bare()[box], view, edge)
    return box, bad


def check(s, body, anims, worst_n, only=None):
    """Every pair, every view and frame of each animation: each frame's layers laid once on the animation's canvas.
    `only`: the pairs that name one of these layers."""
    rows, worst = {}, []
    for anim in anims:
        s.cache.clear()   # an animation's strips at a time
        names = s.drawn(anim)
        print(f'{body} {anim}: {len(names)} layers', flush=True)
        frames = s.own['anims'][anim]['frames']
        pairs = [p for p in pairs_of(names, s.looks) if not only or p[0] in only or p[1] in only]
        canvas, place = s.canvas(names, anim)
        for view in range(5):
            for key in range(frames):
                got = {}

                def lay(n):
                    if n not in got:
                        got[n] = Frame(s.frame(n, anim, view, key, canvas, place))
                    return got[n]
                for inner, outer, kind in pairs:
                    hit = poking(s, inner, outer, kind, lay(inner), lay(outer), lay(bare_layer(inner)), view)
                    if hit is None:
                        continue
                    n = int(hit[1].sum())
                    if not n:
                        continue
                    r = rows.setdefault((anim, inner, outer), {'body': body, 'anim': anim, 'inner': inner, 'outer': outer,
                                                               'kind': kind, 'texels': 0, 'peak': 0, 'frames': 0})
                    r['texels'] += n
                    r['frames'] += 1
                    r['peak'] = max(r['peak'], n)
                    worst.append((n, body, anim, view, key, inner, outer, kind))
        worst = sorted(worst, key=lambda r: -r[0])[:worst_n]
    worst.sort(key=lambda r: -r[0])
    return list(rows.values()), worst[:worst_n]


def sheet(s_of, worst, path, scale=3):
    """The worst frames: the pair as composed, the poking texels in magenta, each with its label."""
    from PIL import ImageDraw, ImageFont
    tiles = []
    for n, body, anim, view, key, inner, outer, kind in worst:
        s = s_of[body]
        canvas, place = s.canvas([inner, outer, bare_layer(inner)], anim)
        fi = Frame(s.frame(inner, anim, view, key, canvas, place))
        fo = Frame(s.frame(outer, anim, view, key, canvas, place))
        fb = Frame(s.frame(bare_layer(inner), anim, view, key, canvas, place))
        img = np.zeros((canvas[1], canvas[0], 3), np.uint8) + 58
        img[fi.alpha] = fi.rgb[fi.alpha]
        wins = outer_wins(s, inner, outer, (fi.alpha, fi.lies, fi.part), (fo.alpha, fo.lies, fo.part), fb.bare(), view,
                          fb.front_edge(JUMP * s.scale))
        show = fo.alpha & (wins | ~fi.alpha)
        img[show] = fo.rgb[show]
        hit = poking(s, inner, outer, kind, fi, fo, fb, view)
        if hit is not None:
            img[hit[0]][hit[1]] = (255, 0, 255)
        tile = Image.fromarray(img).resize((canvas[0] * scale, canvas[1] * scale), Image.NEAREST)
        tiles.append((tile, f'{body} {anim} v{view} f{key}: {inner} through {outer} ({n})'))
    if not tiles:
        return
    cw = max(t.width for t, _ in tiles) + 8
    ch = max(t.height for t, _ in tiles) + 22
    cols = 5
    out = Image.new('RGB', (cw * cols, ch * ((len(tiles) + cols - 1) // cols)), (40, 42, 48))
    d = ImageDraw.Draw(out)
    font = ImageFont.load_default(size=12)
    for i, (t, label) in enumerate(tiles):
        x, y = (i % cols) * cw, (i // cols) * ch
        out.paste(t, (x + 4, y + 18))
        d.text((x + 4, y + 2), label[:70], fill=(250, 214, 130), font=font)
    out.save(path)


def baseline():
    return json.load(open(BASELINE)) if os.path.exists(BASELINE) else {'threshold': 4}


def write(s, body, anims, rows):
    """What was measured, kept by animation (`CLIPPED/<body>.json`): the strips' mark and each pair over the
    threshold with its worst frame's texels, `<inner> <outer>`."""
    threshold = baseline()['threshold']
    path = os.path.join(CLIPPED, f'{body}.json')
    now = json.load(open(path)) if os.path.exists(path) else {}
    for anim in anims:
        now[anim] = {'mark': s.mark(anim), 'pairs': {f"{r['inner']} {r['outer']}": r['peak'] for r in rows
                                                     if r['anim'] == anim and r['peak'] > threshold}}
    now = {a: now[a] for a in sorted(now) if a in s.own['anims']}
    os.makedirs(CLIPPED, exist_ok=True)
    with open(path, 'w') as f:
        json.dump(now, f, indent=1, sort_keys=True)
        f.write('\n')
    print(f'{body}: the record -> {path}')


def lower(bodies, seed=False):
    """The baseline lowered to the record: each pair's worst over every animation, never raised (`seed` raises it,
    and admits a new pair: the owner's call)."""
    base = baseline()
    for body in bodies:
        path = os.path.join(CLIPPED, f'{body}.json')
        rec = json.load(open(path)) if os.path.exists(path) else {}
        worst = {}
        for anim in rec.values():
            for pair, peak in anim['pairs'].items():
                worst[pair] = max(worst.get(pair, 0), peak)
        was = base.get(body, {})
        base[body] = {p: n if seed else min(n, was[p]) for p, n in sorted(worst.items()) if seed or p in was}
    with open(BASELINE, 'w') as f:
        json.dump(base, f, indent=1, sort_keys=True)
        f.write('\n')
    print(f'the baseline -> {BASELINE}')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--body', default='male,female')
    ap.add_argument('--anims', default='')
    ap.add_argument('--strips', default=STRIPS)
    ap.add_argument('--looks', default=LOOKS)
    ap.add_argument('--layers', default='', help='only the pairs that name one of these layers')
    ap.add_argument('--json', default='')
    ap.add_argument('--sheet', default='')
    ap.add_argument('--worst', type=int, default=40)
    ap.add_argument('--write', action='store_true', help="keep what was measured in clipped/<body>.json")
    ap.add_argument('--lower', action='store_true', help='lower tools/clipBaseline.json to the record, measuring nothing')
    ap.add_argument('--seed', action='store_true', help='set tools/clipBaseline.json to the record, raising it')
    args = ap.parse_args()
    bodies = args.body.split(',')
    if args.lower or args.seed:
        lower(bodies, seed=args.seed)
        return
    looks = json.load(open(args.looks))
    only = {n for n in args.layers.split(',') if n}
    if args.write and (only or os.path.abspath(args.strips) != os.path.abspath(STRIPS)):
        raise SystemExit('--write measures every pair of the repo\'s strips')
    rows, worst, s_of = [], [], {}
    for body in bodies:
        s = s_of[body] = Strips(looks, body, args.strips)
        anims = [a for a in (args.anims.split(',') if args.anims else s.own['anims']) if a in s.own['anims']]
        r, w = check(s, body, anims, args.worst, only)
        rows += r
        worst += w
        if args.write:
            write(s, body, anims, r)
    worst.sort(key=lambda r: -r[0])
    rows.sort(key=lambda r: -r['peak'])
    by_kind = {}
    for r in rows:
        k = by_kind.setdefault(r['kind'], [0, 0, 0])
        k[0] += 1
        k[1] += r['texels']
        k[2] = max(k[2], r['peak'])
    print('pairs that cross, by kind (pairs, texels, peak):', by_kind)
    for r in rows[:25]:
        print(f"{r['body']:6} {r['anim']:12} {r['inner']:28} through {r['outer']:30} peak {r['peak']:4} frames {r['frames']}")
    if args.json:
        json.dump(rows, open(args.json, 'w'), indent=1)
    if args.sheet:
        sheet(s_of, worst[:args.worst], args.sheet)


if __name__ == '__main__':
    main()
