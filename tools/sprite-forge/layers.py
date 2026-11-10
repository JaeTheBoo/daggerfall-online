"""The forge's layers: every animation rendered once on the bare male body and once on the bare female body, and each
piece of gear and each weapon alone over the same frames, with each pixel's depth. The game stacks the layers a look
names and keeps the nearest surface at each pixel (src/systems/studioArt/forgeLayers.js), so any outfit plays any
animation.

    python -I tools/sprite-forge/layers.py --body male --out public/art/studio/forge/layers [--anims walk,death]
                                           [--layers body,helm] [--samples 64]

Writes `<out>/<body>/<layer>_<anim>.png`, the colour, and `<layer>_<anim>_z.png`, the depth, for each layer and
animation the body has. Each is a strip: a row a view (0 the front .. 4 the back), a column a keyed frame (a class
record shorter than its animation picks among them by its `keys`), every cell the
animation's own size with the ground under the body on the cell's root pixel. The depth is 16 bits in red and green,
`(depth - DEPTH_BASE) * DEPTH_SCALE` along the camera's forward, nearer smaller. The cells, the roots, the layers and
each class archive's look go to src/systems/studioArt/forgeLooks.json."""
import argparse
import hashlib
import json
import os
import sys
import tempfile
from types import SimpleNamespace

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402
import numpy as np  # noqa: E402

import anatomy  # noqa: E402
from body import coords  # noqa: E402
import armour  # noqa: E402
import clothes  # noqa: E402
import clothkit  # noqa: E402
import drape  # noqa: E402
import fit  # noqa: E402
import forge  # noqa: E402
import materials  # noqa: E402
import model  # noqa: E402
import bows  # noqa: E402
from gear import (BOW_KINDS, BOW_METAL_GRADE, CROSSBOW_METALS, build_bow, build_crossbow, build_metal_bow,  # noqa: E402
                  build_axe, build_sparks, build_staff, build_sword, crossbow_at, crossbow_fallen,  # noqa: E402
                  crossbow_frame, bow_fallen, build_weapon)
import poses  # noqa: E402
import beastfolk  # noqa: E402
import hair  # noqa: E402
import blunts3p  # noqa: E402
import daggers3p  # noqa: E402
import playing  # noqa: E402
import riding  # noqa: E402
import onehand  # noqa: E402
import shields3p  # noqa: E402
import sheaths  # noqa: E402
import shape  # noqa: E402
import stage  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, '..', '..'))
SPECS = os.path.join(HERE, 'specs')
LOOKS = os.environ.get('FORGE_LOOKS') or os.path.join(ROOT, 'src', 'systems', 'studioArt', 'forgeLooks.json')
# each strip's bare body: the body strips' hash it was drawn to fit, by body (`fitted_mark`); a strip whose body has been
# drawn again since is stale (test/systems/studioArt/forgeFitted.test.js)
FITTED = os.environ.get('FORGE_FITTED') or os.path.join(HERE, 'fitted')
# the skin of a face under a helm, drawn in its own colours and never graded: Daggerfall's helmed faces are drawn in
# a run of browns from (47, 31, 15) to (173, 127, 78) (TEXTURE.399, 478, 487, 488), far under the bare skin's
FACE_SKIN = (132, 98, 64)
# and under a hood, deep in its shade: Daggerfall's hooded mages' faces run from (35, 23, 11) to (59, 39, 19), a
# lit tip at most (109, 85, 54) (TEXTURE.486, 485)
FACE_HOOD = (54, 36, 18)
HOOD_NECK_Z = 1.49   # a hood's shade runs down the neck to its collar, as Daggerfall's throats are dark under it
# an armour piece over what is worn under it on the torso: a belt or a sash stands 4 cm off the body, and under a
# cuirass its own belt lies over it (forgeLayers.js `cover`)
ARMOUR_COVER = 0.07
DEPTH_BASE, DEPTH_SCALE = -3.0, 10000.0   # a depth from -3 m to 3.5 m in tenths of a millimetre

# Each body: the archive its proportions, poses, colours and lights are fitted to, the archives its sword's attack
# and its staff's animations are fitted to, and the outfits its gear is built from. A gear layer is a group of an
# outfit's parts by their names
BODIES = {
    'male': {'spec': 488, 'sword': 482, 'staff': 486, 'gear': {
        'medium': {'cuirass': ['cuirass'], 'coif_neck': ['coif_neck'], 'mail': ['mail'], 'bracers': ['bracers'],
                   'cuffed_boots': ['boot_L', 'boot_R', 'cuff_L', 'cuff_R', 'foot_L', 'foot_R'], 'coif': ['coif'],
                   'helm': ['helm', 'cheek_L', 'cheek_R', 'nasal'], 'collar': ['collar'],
                   'pauldrons': ['pauldron_L', 'pauldron_R'], 'war_belt': ['belt'],
                   'loin_panels': ['loin_front', 'loin_back']},
        'guard': {'arm_plate': ['arm_plate'],
                  'boots_leather': ['boot_L', 'boot_R', 'cuff_L', 'cuff_R', 'foot_L', 'foot_R']},
        'archer': {'helm_dark': ['helm', 'cheek_L', 'cheek_R', 'nasal']},
    }},
    'female': {'spec': 487, 'sword': 481, 'staff': 485, 'gear': {
        'medium_f': {'bodice': ['bodice'], 'coif_neck': ['coif_neck'], 'leggings': ['tights'],
                     'thigh_plates': ['thigh_plates'], 'bracers': ['bracers'],
                     'cuffed_boots': ['boot_L', 'boot_R', 'cuff_L', 'cuff_R', 'foot_L', 'foot_R'],
                     'helm_horned': ['helm', 'horn_L', 'horn_R'], 'pauldrons': ['pauldron_L', 'pauldron_R'],
                     'back_plate': ['back_plate']},
        'archer_f': {'top': ['top'], 'helm': ['helm', 'cheek_L', 'cheek_R', 'nasal'],
                     'loin_panels': ['loin_front', 'loin_back']},
    }},
}
# What each class archive wears: its body, its gear, its weapon (and, where it has the bow's records, its bow), and
# the dye each of its wardrobe's layers takes (DYE_COLORS)
# Daggerfall's mage's teal robe, Aquamarine, his gloves Green, his belt and shoes DarkBrown and his pouches LightBrown,
# whose ramp is the very tans Daggerfall draws them in: they are drawn grey, as every garment's leather. Her cloak is
# Aquamarine, her top and loincloth Green
MAGE_DYES = {'mage_robes': 7, 'mage_robes_drape': 7, 'mage_gloves': 9, 'mage_belt': 3, 'mage_pouches': 5, 'shoes': 3}
MAGE_F_DYES = {'mage_cloak_drape': 7, 'mage_top': 9, 'mage_loincloth': 9, 'mage_loincloth_drape': 9,
               'mage_belt': 3, 'mage_pouches': 5, 'mage_bracelet': 3}
# steps down its dye's ramp a class's dyed layer is drawn (forgeLayers.js `shade`; up, where negative): the cloth's grade
# lies between Daggerfall's mage's robe and its woman mage's cloak, so the robe is drawn a step deeper, the cloak two
# lighter; the mage's shoes five deeper, as dark as Daggerfall draws them; her top three deeper, near black in its
# shade as Daggerfall's is
SHADES_OF = {486: {'mage_robes': 1, 'mage_robes_drape': 1, 'shoes': 5, 'mage_belt': 3, 'mage_pouches': 2},
             485: {'mage_cloak_drape': -2, 'mage_top': 3, 'mage_belt': 3, 'mage_pouches': 2,
                   'mage_bracelet': 5}}
LOOKS_OF = {
    488: ('male', ['face', 'cuirass', 'coif_neck', 'mail', 'bracers', 'cuffed_boots', 'coif', 'helm', 'collar',
                   'pauldrons', 'war_belt', 'loin_panels'], 'axe'),
    399: ('male', ['face', 'cuirass', 'coif_neck', 'mail', 'arm_plate', 'boots_leather', 'coif', 'helm', 'collar',
                   'pauldrons'], 'axe'),
    482: ('male', ['face', 'bracers', 'cuffed_boots', 'helm_dark', 'war_belt', 'loin_panels'], 'sword'),
    487: ('female', ['bodice', 'coif_neck', 'leggings', 'thigh_plates', 'bracers', 'cuffed_boots', 'helm_horned',
                     'pauldrons', 'back_plate'], 'axe'),
    481: ('female', ['face', 'hood', 'top', 'thigh_plates', 'bracers', 'cuffed_boots', 'helm', 'loin_panels'], 'sword'),
    486: ('male', ['face_hooded', 'mage_robes', 'mage_robes_drape', 'mage_gloves', 'mage_belt', 'mage_pouches',
                   'shoes'], 'staff', MAGE_DYES),
    485: ('female', ['face_hooded', 'mage_cloak_drape', 'mage_top', 'mage_loincloth', 'mage_loincloth_drape',
                     'mage_belt', 'mage_pouches', 'mage_bracelet'], 'staff', MAGE_F_DYES),
}
# the animations every body plays, each with its frame count: Daggerfall's (the attack once a weapon, and the mage's
# own with the staff: its walk, idle, hurt, attack and spell) and the forge's own
STAFF_ANIMS = {'walk_staff': 4, 'attack_staff': 6, 'hurt_staff': 1, 'idle_staff': 1, 'spell': 4}
ANIMS = {'walk': 4, 'attack_axe': 6, 'attack_sword': 6, 'hurt': 1, 'idle': 1, 'bow': 4, **STAFF_ANIMS, **poses.OWN,
         **playing.PLAY, **onehand.ONEHAND, **riding.RIDE}
# the bow at rest in the left fist (poses.py `AT_REST`): each animation a carried weapon shows in, the right hand empty
BOW_REST = {anim: ANIMS[base] for anim, base in poses.AT_REST.items()}
ANIMS.update(BOW_REST)
WEAPONS = ('axe', 'sword', 'bow', 'staff')
# each bow type in each metal, a layer of its own drawn where the bow is (gear.py `build_metal_bow`): the bow a look
# carries is the one in hand (forgeLayers.js)
BOW_LAYERS = tuple(f'bow_{kind}_{metal.lower()}' for kind in BOW_KINDS for metal in bows.METALS)
# each metal's staff, a layer of its own (gear.py `build_staff`), drawn where the class staff is
STAFF_LAYERS = tuple(f'staff_{metal.lower()}' for metal in bows.METALS)
# each metal's crossbow, the owner's (gear.py `build_crossbow`), held in the bow's frames: the shot a look takes in hand
CROSSBOW_LAYERS = tuple(f'crossbow_{metal}' for metal in CROSSBOW_METALS)
# each metal's long sword and battleaxe (gear.py `build_sword`, `build_axe`), a layer of its own held as the class sword
# or axe is, in the metal's own colours: the one a look carries is the one in hand
SWORD_LAYERS = tuple(f'sword_{metal.lower()}' for metal in bows.METALS)
AXE_LAYERS = tuple(f'axe_{metal.lower()}' for metal in bows.METALS)
# every layer held where a class weapon is, by that weapon: each metal's sword and axe, its dagger (daggers3p.py),
# and its mace, flail and warhammer (blunts3p.py)
HELD = {**dict.fromkeys(SWORD_LAYERS, 'sword'), **dict.fromkeys(AXE_LAYERS, 'axe'),
        **dict.fromkeys(daggers3p.LAYERS, 'sword'), **blunts3p.HELD}
# the bard's instruments (playing.py), each drawn in its own playing alone
INSTRUMENT_LAYERS = tuple(playing.KIND_OF.values())
# each kind of shield in each metal on the left arm (shields3p.py), drawn in the shield's animations alone (onehand.py),
# and a second sword in the left fist, drawn in the twin animations alone
SHIELD_METALS = (None, 'Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish',
                 'Daedric')
SHIELD_LAYERS = tuple(f'shield_{kind}_{(m or "plain").lower()}' for kind in ('buckler', 'round', 'kite', 'tower')
                      for m in SHIELD_METALS)
OFFHAND_LAYERS = (*SHIELD_LAYERS, 'sword_l')
# the weapons worn on the body (sheaths.py): sheathed, and the empty sheath or the quiver worn while one is drawn
SHEATH_LAYERS = sheaths.LAYERS
WORK = (360, 240)   # the work frame: room for a body fallen its length and a weapon raised overhead
# rows under the ground in the work frame, by animation: a weapon a fallen body drops lies nearer the eye than the body
# and lower on the screen, seen from behind most of all
BELOW = {'death': 60, 'fallen': 60}
RAW = {'cloth': False, 'all': False}   # the wardrobe's cloth left in its own light, off the band (--ungraded), or
# every layer ungraded (--raw), to measure a grade against
# a body's animations posed as keyed in every view, never by its archive's fit: the woman's fitted walk turned each
# view its own way, an arm flung out in one and a knee buckled in the next, so the walk did not hold together
KEYED = {('female', 'walk')}


def held_as(weapon):
    """The class weapon a layer is held as (`HELD`), or the layer's own name."""
    return HELD.get(weapon, weapon)


def weapon_anims(weapon):
    """The animations a weapon's layer is drawn in: the bow in its own, the spark in the spell, a staff in the staff's
    and the forge's own, an axe or a sword (and what is held as either, `HELD`) in all the rest but the other's attack.
    The spell is cast with the left hand, so whatever the right holds is drawn in it, the staff or a weapon held
    one-handed, upright where the staff would stand; the spark is a layer of its own for any look. An instrument is
    drawn in its own playing, and no weapon is. A weapon worn on the body is drawn in the frames it is cleared in."""
    if weapon in riding.LAYERS:   # the horse, under the rider alone
        return list(riding.RIDE)
    if weapon in SHEATH_LAYERS:   # a weapon worn on the body, in the frames it is cleared in
        return sheaths.anims_of(weapon)
    if weapon in INSTRUMENT_LAYERS:
        return [f'play_{weapon}']
    if weapon in SHIELD_LAYERS:
        return list(onehand.SHIELDED)
    if weapon == 'sword_l':
        return list(onehand.TWIN)
    if weapon in BOW_LAYERS or weapon in CROSSBOW_LAYERS:   # in hand at rest too, and let fall as any weapon is
        return ['bow', *BOW_REST, 'death', 'fallen']
    if weapon == 'bow':
        return ['bow']
    if weapon == 'spark':
        return ['spell']
    if weapon == 'staff' or weapon in STAFF_LAYERS:
        return [*STAFF_ANIMS, *poses.OWN]
    held = held_as(weapon)
    return [a for a in ANIMS if a != 'bow' and a not in playing.PLAY and (a == 'spell' or a not in STAFF_ANIMS)
            and a != f"attack_{'sword' if held == 'axe' else 'axe'}"
            and (a not in onehand.ONEHAND or held == 'sword')   # one-handed, the sword alone
            and a not in riding.RIDE and a not in BOW_REST]   # a rider's fists are on the reins; at rest, the bow's


def anim_of(rec_anim, weapon):
    """The body's animation a class record plays: its attack is its weapon's, and a staff's walk, idle and hurt are its
    own, the staff upright in the fist."""
    if weapon == 'staff' and rec_anim in ('walk', 'idle', 'hurt', 'attack'):
        return f'{rec_anim}_staff'
    return f'attack_{weapon}' if rec_anim == 'attack' else rec_anim


def load_body(body):
    """The body's fitted tables: its archive's proportions, colours, lights and grade, and its poses (the sword's
    attack from the archive whose sword it was fitted to). Gives (spec, fit by animation, keys by animation)."""
    b = BODIES[body]
    poses.BODY[0] = body
    path = os.path.join(SPECS, f"{b['spec']}.json")
    spec = json.load(open(path))
    shape.load_shape(path.replace('.json', '-shape.json'))
    materials.load_tint(path.replace('.json', '-colour.json'))
    stage.load_light(path.replace('.json', '-light.json'))
    forge.GRADE.clear()
    grade = path.replace('.json', '-grade.json')
    if os.path.exists(grade):
        forge.GRADE.update(json.load(open(grade)))
    forge.GRADE.setdefault('metal', armour.METAL_GRADE)   # the armour's metal onto Daggerfall's metal band
    forge.GRADE.setdefault('mail', armour.MAIL_GRADE)     # and its mail, on a body whose own outfit has none
    forge.GRADE.setdefault('bowmetal', BOW_METAL_GRADE)   # and a bow's, its shade kept on the band
    # the bare body's own proportions and skin, fitted to Daggerfall's bare archers (482, 481): its archive's were
    # fitted with its armour and clothes over it, which hid the body's own shape and most of its skin
    own = json.load(open(os.path.join(SPECS, f'mannequin-{body}.json')))
    shape.SHAPE.update(own['shape'])
    forge.GRADE.update(own.get('grade', {}))
    fits = json.load(open(path.replace('.json', '-fit.json')))
    sword_spec = json.load(open(os.path.join(SPECS, f"{b['sword']}.json")))
    sword_fit = json.load(open(os.path.join(SPECS, f"{b['sword']}-fit.json")))
    keys = {(r['anim'], r['view']): list(r['keys']) for r in spec['records'] if r.get('keys')}
    sword_keys = {(r['anim'], r['view']): list(r['keys']) for r in sword_spec['records'] if r.get('keys')}
    staff_spec = json.load(open(os.path.join(SPECS, f"{b['staff']}.json")))
    staff_fit = os.path.join(SPECS, f"{b['staff']}-fit.json")
    staff_fit = legs_as(json.load(open(staff_fit)) if os.path.exists(staff_fit) else {}, fits)
    staff_keys = {(r['anim'], r['view']): list(r['keys']) for r in staff_spec['records'] if r.get('keys')}
    per = {}
    for anim in ANIMS:
        if anim in STAFF_ANIMS:   # the mage's: its fit and keys alone
            per[anim] = (staff_fit, staff_keys)
        elif anim == 'attack_sword':
            per[anim] = ({k: v for k, v in fits.items() if not k.startswith('attack:')}
                         | {k: v for k, v in sword_fit.items() if k.startswith('attack:')},
                         {k: v for k, v in keys.items() if k[0] != 'attack'} | {k: v for k, v in sword_keys.items()
                                                                                if k[0] == 'attack'})
        else:
            per[anim] = (fits, keys)
    return spec, per


# the animations whose legs a mage takes from the fighter on its body: its fit scores its outline above the hips alone,
# since a robe hides its legs, and in the hurt it threw them wide where Daggerfall's mage's stay as its fighter's
LEGS_AS = ('hurt',)


def legs_as(own, theirs, anims=LEGS_AS):
    """Fit `own` with the legs of fit `theirs` in `anims`: each thigh turned so it lies on screen as theirs does,
    whatever the hips' own turn, and each shin and foot bent as theirs."""
    import math
    from mathutils import Euler, Matrix
    from rig import euler
    out = dict(own)
    for k, mine in own.items():
        anim, view, frame = k.split(':')
        if anim not in anims or k not in theirs:
            continue
        poses.KEYS.clear()
        a, b = (poses.pose_for(anim, int(frame), int(view), forge.VIEW_YAW[int(view)], adj=f)[0] for f in (mine, theirs[k]))
        hips = lambda p: Matrix.Rotation(math.radians(p.yaw), 3, 'Z') @ euler(p.rot.get('pelvis', (0, 0, 0))).to_matrix()   # noqa: E731
        rot = dict(mine.get('rot', {}))
        for j in ('thigh_L', 'thigh_R', 'shin_L', 'shin_R', 'foot_L', 'foot_R'):
            keyed = [x - d for x, d in zip(a.rot.get(j, (0, 0, 0)), rot.get(j, (0, 0, 0)))]
            want = Euler([math.radians(x) for x in b.rot.get(j, (0, 0, 0))], 'XYZ')
            if j.startswith('thigh'):
                want = (hips(a).inverted() @ hips(b) @ want.to_matrix()).to_euler('XYZ', euler(keyed))
            rot[j] = [round(math.degrees(x) - y, 3) for x, y in zip(want, keyed)]
        out[k] = {**mine, 'rot': rot}
    return out


def pose(anim, key, view, per, weapon=None):
    """The body's pose and gear for keyed frame `key` of `anim`: a body's animation is its keyed frames in order, the
    same in every view. It takes the fit of the fitted archive's record frame `key` where that frame takes that key,
    and is posed as keyed elsewhere: a record's `keys` matched Daggerfall's outlines, not a body's motion. The sword's
    attack is the sword's, and the sword's reach keeps a carried point off the floor whichever weapon is carried. A
    staff's layer (`weapon`) is held as a staff in the forge's own animations, head up and standing on its foot."""
    fits, keys = per[anim]
    # the classic record's animation: 'attack' for 'attack_axe', 'walk' for 'walk_staff'; a playing is its own, and
    # the bow at rest is posed by its own (poses.py `AT_REST`) on the fit of the one it rests in
    name = anim if anim in playing.PLAY or anim in BOW_REST else anim.split('_')[0]
    poses.FIT.clear()
    poses.FIT.update(fits)
    poses.KEYS.clear()
    poses.WEAPON[0] = (weapon if anim == 'spell' and weapon in ('axe', 'sword') else 'staff' if anim in STAFF_ANIMS
                       or weapon == 'staff' else 'axe' if anim == 'attack_axe' else 'sword')
    base = poses.AT_REST.get(name, name)
    order = keys.get((base, view))
    fitted = (order is None or (key < len(order) and order[key] == key)) and (poses.BODY[0], base) not in KEYED
    return poses.pose_for(name, key, view, forge.VIEW_YAW[view], adj=None if fitted else {})


class Bare(forge.Fighter):
    """The bare body, and the shells that paint its head as an outfit paints it (model.py `face_materials`): the
    face's shadow under a helm ('face'), the woman archer's helm closed round the back of her head ('hood'), and a
    face painted in a hood's shade ('face_hooded'). They are cut on the body as built, before its proportions are laid
    on, as the paint is."""

    def __init__(self, body, weapon):
        anatomy.use(body)
        self.M = materials.palette()
        self.parts, self.skins, self.hands = model.build_body(self.M, 'naked')
        b = self.skins[0]
        y, z = b.rest[:, 1], b.rest[:, 2]
        self.skins.append(b.shell('face', self.M['face'], z > model.FACE_Z, 0.002))
        self.skins.append(b.shell('hood', self.M['plate'], (z > model.HOOD_Z) & (y > model.FACE_Y), 0.003))
        # a face in a hood's shade, painted as Daggerfall paints its hooded and helmed faces (`painted_face`)
        self.skins.append(b.shell('paint.face_hooded', painted_face(b, 'hooded', body == 'female', FACE_HOOD),
                                  z > HOOD_NECK_Z, 0.0015))
        self.axe = build_weapon(self.M, weapon)
        self.off = []   # what the left hand holds besides (onehand.py): a shield or a second sword, set by a layer
        self.bow = build_bow(self.M)
        self.bow_kind = 'long'
        self.sparks = build_sparks()
        self.extra = []
        self.shaped()

    def arm_staffs(self, obs):
        """Hold `obs` (each metal's staff, gear.py `build_staff`) in place of the weapon, all at once: a layer shows
        its own."""
        for ob in self.axe:
            bpy.data.objects.remove(ob, do_unlink=True)
        self.axe = list(obs)

    def arm_held(self, obs):
        """Hold `obs` (each metal's weapons, `HELD`) in place of the weapon, all at once: a metal's sword or axe sized
        as the class weapon is (shape.py `transform`), a first-person make (a dagger, a mace) at its own size. A
        layer shows its own."""
        self.arm_staffs(obs)
        for ob in self.axe:
            ob.data.vertices.foreach_set('co', shape.transform(ob.name, coords(ob.data)).ravel())
            ob.data.update()


class Dressed(Bare):
    """The bare body wearing the wardrobe or an armour set: each garment's shells posed with the body, the gauntlets'
    covers moved with the hands, and its drapes made again each frame (`hang`) over the body as posed, or over the
    `envelope`: every armour set at once, for the drapes worn over armour."""

    def __init__(self, body, weapon='axe'):
        super().__init__(body, weapon)
        self.covers = []
        self.active = None   # the skins a frame poses (the layer's own and the body's), or every one

    def place(self, pose, gear):
        every = self.skins
        if self.active is not None:
            self.skins = [sk for sk in every if sk.ob.name in self.active]
        try:
            super().place(pose, gear)
            clothkit.keep_out(every[0], self.skins[1:])   # the cloth never inside the skin, however the body bends
        finally:
            self.skins = every
        for name, cover in self.covers:
            ob = bpy.data.objects[name]
            cover.matrix_world = ob.matrix_world
            cover.hide_render = ob.hide_render
        self.W = {j: np.array(m) for j, m in pose.world().items()}


def envelope(body):
    """A fighter wearing every armour set at once over the body, hidden: what a drape worn over armour hangs clear of.
    Each set's cuirass with its mail skirt, its greaves, its boots and its pauldrons, named by their class
    (`armour_pauldrons_<class>`, armour.py `PAULDRON_CLASS`), so a cloak lies on one class's alone (`plates`). Its
    drapes hang over its mail skirts too (`over`); the under-suits lie inside the plate."""
    E = Dressed(body)
    E.envelope, E.over = True, ('armour_skirt',)
    for m in armour.SETS:
        n = len(E.parts)
        _, skins = armour.dress(E.M, E.skins[0], E.parts, m, pieces=('cuirass', 'pauldrons', 'greaves', 'boots'),
                                woman=body == 'female')
        bpy.data.objects.remove(skins[0].ob, do_unlink=True)
        E.skins += skins[1:]
        for ob, _ in E.parts[n:]:
            if ob.name.startswith('armour_pauldrons'):
                ob.name = f'armour_pauldrons_{armour.pauldron_class(m)}{ob.name[len("armour_pauldrons"):]}'
    for ob in [ob for ob in bpy.data.objects if ob.type == 'MESH' and ob.name.startswith('armour_')]:
        ob.hide_render = True
    return E


def plates(cls='slim'):
    """The plates a drape over armour hangs clear of: every set's cuirass, greaves and boots, and the pauldrons of
    class `cls` alone."""
    return ('armour_cuirass', 'armour_greaves', 'armour_boots', f'armour_pauldrons_{cls}')


def every_set(body):
    """The body wearing every piece of every armour set at once, hidden: what a worn weapon lies clear of
    (sheaths.py `Envelope`)."""
    E = Dressed(body)
    for m in armour.SETS:
        _, skins = armour.dress(E.M, E.skins[0], E.parts, m, pieces=armour.PIECES, woman=body == 'female')
        E.skins += skins
    for ob in [ob for ob in bpy.data.objects if ob.type == 'MESH']:
        if any(ob is x.ob for x in E.skins) or any(ob is x for x, _ in E.parts):
            ob.hide_render = True
    return E


PER = {}   # the body's fits and keys by animation (`load_body`), for what is posed outside a layer's own frames


class Layer:
    """One layer: the fighter its objects belong to and the objects it shows, and its raster of them alone. Its
    `drapes` are made again each frame over `over` (its own fighter, or the armour's envelope); its free objects (the
    drapes, the gauntlets' covers) are rastered as they stand."""

    def __init__(self, name, fighter, obs, classify, drapes=(), over=None, dye=False, order=0.0, cover=0.0, casters=(),
                 under=0.0, rigid=('armour_',)):
        self.name, self.fighter, self.obs = name, fighter, set(obs) | {d.ob for d in drapes}
        for d in drapes:   # the plates its drapes hang clear of over armour (`plates`)
            d.rigid = rigid
            if getattr(d, 'clear', None) is not None:
                d.clear.rigid = rigid
        # the weapon its frames hold: a staff in the forge's own moves, an axe or a sword in the spell
        held = held_as(name)
        self.weapon = ('staff' if name == 'staff' or name in STAFF_LAYERS else held if held in ('axe', 'sword')
                       else 'crossbow' if name in CROSSBOW_LAYERS else None)
        self.drapes, self.over, self.dye, self.order, self.cover = list(drapes), over, dye, order, cover
        self.under = under   # how far behind it a drape may lie and still be drawn over it (a worn weapon's)
        self.casters = list(casters)   # unseen, but casting their shadow on it (a helm's on the face under it)
        names = {ob.name for ob in obs}
        sub = SimpleNamespace(
            skins=[sk for sk in fighter.skins if sk.ob.name in names],
            parts=[(ob, j) for ob, j in fighter.parts if ob.name in names],
            hands={s: k for s, k in fighter.hands.items() if any(ob.name in names for ob in k.values())},
            axe=[ob for ob in fighter.axe if ob.name in names],
            bow=[ob for ob in fighter.bow if ob.name in names])
        self.cloud = fit.Cloud(sub, classify=classify, live=True)
        held = {o.name for o in [*(sk.ob for sk in sub.skins), *(ob for ob, _ in sub.parts), *sub.axe, *sub.bow,
                                 *(ob for k in sub.hands.values() for ob in k.values())]}
        self.free = [ob for ob in self.obs if ob.name not in held]
        self.classify = classify
        self.extras = name == 'bow' or name in BOW_LAYERS   # the string and the arrow, made each frame

    def shows(self, ob):
        return ob in self.obs or (self.extras and ob in self.fighter.extra)


def class_names():
    """Every class layer's name: the bare body's shells, the weapons and each outfit's gear groups. A layer's name is
    its strips' and its index entry's, so no wardrobe layer may take one."""
    gear = {g for b in BODIES.values() for groups in b['gear'].values() for g in groups}
    return {'body', 'face', 'hood', 'face_hooded', 'spark', *WEAPONS, *BOW_LAYERS, *STAFF_LAYERS, *CROSSBOW_LAYERS,
            *HELD, *INSTRUMENT_LAYERS, *OFFHAND_LAYERS, *SHEATH_LAYERS, *beastfolk.LAYERS, *riding.LAYERS,
            *hair.LAYERS} | gear


def hangs_of(name):
    """Every layer garment `name` is drawn as: its shells, its drapes over the body and over armour, and a cloak's
    clear of a full skirt, each over armour by its pauldrons' class (`wardrobe_layers`)."""
    out = [name, f'{name}_drape', f'{name}_plated', f'{name}_skirted', f'{name}_plated_skirted']
    if 'cloak' in name:
        out += [f'{name}_{c}_{h}' for c in armour.PAULDRON_CLASSES[1:] for h in ('plated', 'plated_skirted')]
    return out


def wardrobe_layers(body, classify, want=None):
    """The wardrobe's layers over `body`, each garment in a dye's grey: its shells (`<garment>`), its drapes over the
    body (`<garment>_drape`) and over armour (`<garment>_plated`), and a cloak's clear of a full skirt
    (`<garment>_skirted`) and of a full skirt over armour (`<garment>_plated_skirted`). A cloak over armour lies on
    the pauldrons: over the slim (`_plated`), the broad (`_broad_plated`) or Daedric's (`_daedric_plated`)."""
    clash = {v for n in clothes.LAYERS for v in hangs_of(n)} & class_names()
    if clash:
        raise ValueError(f'wardrobe layers named as class layers: {sorted(clash)}')
    W = Dressed(body)
    W.skins[0].woman = body == 'female'   # her garments where they differ from his (clothes.py WOMAN)
    E = None   # the armour's envelope, made once
    out = []
    for name in clothes.LAYERS:
        if want and not any(w in hangs_of(name) for w in want):
            continue
        made = clothes.wear(name, W.skins[0], grey=True)
        shells = [m for m in made if not isinstance(m, drape.Drape)]
        hangs = [m for m in made if isinstance(m, drape.Drape)]
        under = hang_over(W, name, hangs) if hangs else None
        if hangs and name in clothes.HUNG_OVER:
            hang_on(W, name, hangs, under)
        W.skins += shells
        gloves = []
        if name in clothes.GLOVED:   # the hands' covers, shown and moved with each hand as it is drawn (`Dressed`)
            covers = clothes.glove_covers(W.hands, clothes.garment_mats(name, W.skins[0].woman, grey=True))
            W.covers += covers
            gloves = [c for _, c in covers]
        if shells:
            out.append(Layer(name, W, [s.ob for s in shells] + gloves, classify, dye=True,
                             order=clothes.order_of(name)))
        if hangs:
            out.append(Layer(f'{name}_drape', W, [], classify, hangs, dye=True, order=clothes.drape_order(name)))
            if 'cloak' in name:   # and a cloak hung clear of a full skirt (a gown's, a robe's)
                skirted = [m for m in clothes.wear(name, W.skins[0], grey=True) if isinstance(m, drape.Drape)]
                clear = drape.Skirt(f'{name}_clear', [mat for mat in W.M.values()][:1], clothes.WAIST_Z - 0.02, 0.1,
                                    ease=0.016, flare=0.13, folds=18, fold_depth=0.2, rows=22, cols=48)
                clear.ob.hide_render = True
                hang_over(W, name, skirted + [clear], under)
                for d in skirted:
                    if isinstance(d, drape.Cloak):
                        d.clear = clear
                out.append(Layer(f'{name}_skirted', W, [], classify, skirted, dye=True,
                                 order=clothes.drape_order(name)))
            # over armour: a cloak's over each class of pauldrons, as many as are wanted; any other's over the slim
            for cls in armour.PAULDRON_CLASSES if 'cloak' in name else ('slim',):
                tag = '' if cls == 'slim' else f'_{cls}'
                if want and not any(w in (f'{name}{tag}_plated', f'{name}{tag}_plated_skirted') for w in want):
                    continue
                if E is None:
                    E = envelope(body)
                out += plated_layers(name, classify, W, E, cls, tag)
    return out


def plated_layers(name, classify, W, E, cls, tag):
    """Garment `name`'s drapes over the armour's envelope `E` with pauldrons of class `cls` (`plates`):
    `<garment><tag>_plated`, and a cloak's clear of a full skirt hung over the armour as well
    (`<garment><tag>_plated_skirted`)."""
    plated = [m for m in clothes.wear(name, W.skins[0], grey=True)]
    W.skins += [m for m in plated if not isinstance(m, drape.Drape)]   # posed for its drapes, never drawn
    plated = [m for m in plated if isinstance(m, drape.Drape)]
    over_e = hang_over(E, name, plated)
    out = [Layer(f'{name}{tag}_plated', W, [], classify, plated, over=E, dye=True, order=clothes.drape_order(name),
                 rigid=plates(cls))]
    if 'cloak' in name:
        both = [m for m in clothes.wear(name, W.skins[0], grey=True) if isinstance(m, drape.Drape)]
        clear_e = drape.Skirt(f'{name}{tag}_clear_plated', [mat for mat in W.M.values()][:1], clothes.WAIST_Z - 0.02,
                              0.1, ease=0.016, flare=0.13, folds=18, fold_depth=0.2, rows=22, cols=48)
        clear_e.ob.hide_render = True
        hang_over(E, name, both + [clear_e], over_e)
        for d in both:
            if isinstance(d, drape.Cloak):
                d.clear = clear_e
        out.append(Layer(f'{name}{tag}_plated_skirted', W, [], classify, both, over=E, dye=True,
                         order=clothes.drape_order(name), rigid=plates(cls)))
    return out


def hang_on(fighter, name, drapes, under=None):
    """A class's own cloak (clothes.py `HUNG_OVER`) hung over the pieces it is always worn with: copies of their shells
    posed with it and lain on, and a skirt round the hips a hand's breadth out, to their hem, hung clear of
    (`drape.Cloak.clear`): seen from the front past the body, the inside of a cloak lying on them would read as
    them poking through it. Never drawn."""
    names, hem = [], 0.3
    for g in clothes.HUNG_OVER[name]:
        for m in clothes.wear(g, fighter.skins[0], grey=True):
            if isinstance(m, drape.Drape):   # a loincloth's panels: under the skirt it hangs clear of, to their hem
                hem = min(hem, getattr(m, 'hem', hem))
                bpy.data.objects.remove(m.ob, do_unlink=True)
                continue
            m.ob.name = f'{name}_on_{m.ob.name.split(".")[0]}'   # never taken for the piece's own layer
            m.ob.hide_render = True
            fighter.skins.append(m)
            names.append(m.ob.name)
    clear = drape.Skirt(f'{name}_clear_own', [mat for mat in fighter.M.values()][:1], clothes.WAIST_Z + 0.03, hem,
                        ease=0.03, flare=0.02, folds=6, fold_depth=0.0, rows=18, cols=48)
    clear.ob.hide_render = True
    hang_over(fighter, name, [clear], under)
    names += list(getattr(clear, 'needs', []))
    for d in drapes:
        d.over = tuple(d.over) + tuple(n.split('.')[0] for n in names)
        d.needs = list(getattr(d, 'needs', [])) + names
        if isinstance(d, drape.Cloak):
            d.clear = clear


def hang_over(fighter, name, drapes, under=None):
    """Garment `name`'s drapes hung over `fighter`'s body and what the game lets be worn under them
    (clothes.py `envelope`, made once a fighter and garment, or `under`), each posed with them. Gives the envelope."""
    if under is None:
        under = clothes.envelope(name, fighter.skins[0])
        if under is not None:
            fighter.skins.append(under)
    for d in drapes:
        d.over = ('body',) + getattr(fighter, 'over', ()) + ((under.ob.name,) if under is not None else ())
        if under is not None:
            d.needs = list(getattr(d, 'needs', [])) + [under.ob.name]
    return under


def set_graded(ly, *args):
    """`render` a layer in its armour set's own grades (armour.SET_GRADE) over the run's, by the layer's name
    (`<piece>_<set>`), and the run's put back after."""
    m = {k.lower(): k for k in armour.SETS}.get(ly.name.rsplit('_', 1)[-1])
    own = armour.SET_GRADE.get(m, {})
    was = {k: forge.GRADE.get(k) for k in own}
    forge.GRADE.update(own)
    try:
        return render(ly, *args)
    finally:
        for k, g in was.items():
            if g is None:
                forge.GRADE.pop(k, None)
            else:
                forge.GRADE[k] = g


def armour_layers(body, classify, materials_=None):
    """Each armour set's layers over `body`: its pieces (`<piece>_<material>`) and its under-suit
    (`under_<material>`), worn where no clothing covers the body."""
    out = []
    for m in materials_ or armour.MATERIALS:
        A = Dressed(body)
        mat, skins = armour.dress(A.M, A.skins[0], A.parts, m, woman=body == 'female')
        A.skins += skins
        A.covers = armour.gauntlet_hands(A.hands, mat, armour.STYLE[m])
        by = {}
        for ob in [ob for ob, _ in A.parts] + [c for _, c in A.covers]:
            if ob.name.startswith('armour_'):
                piece = ob.name.split('.')[0][len('armour_'):]
                by.setdefault(piece, []).append(ob)
        by.setdefault('cuirass', []).extend(sk.ob for sk in skins[1:])   # its mail skirt, worn with the cuirass
        for piece in armour.PIECES:   # its metal grey, which the game lays the set's ramp on; none where the set has
            if not by.get(piece):     # no such piece (chain's pauldrons are its hauberk's)
                continue
            out.append(Layer(f'{piece}_{m.lower()}', A, by.get(piece, []), classify, dye='metal',
                             order=clothes.ORDER['armour'], cover=ARMOUR_COVER))
        # a leather outfit's suit drawn over the skin wherever it lies within its own order of it (`under_order`): its
        # sleeves show under small caps, and the shoulder's skin swells past it as the arm swings
        out.append(Layer(f'under_{m.lower()}', A, [skins[0].ob], classify, dye='metal',
                         order=armour.STYLE[m].get('under_order', clothes.ORDER['skin'])))
        if by.get('helm'):   # the face under the helm, painted as Daggerfall paints it: the brow and eyes in its shade
            b = A.skins[0]
            face = b.shell(f'paint.face_{m.lower()}', painted_face(b, m, body == 'female'), b.rest[:, 2] > model.FACE_Z,
                           0.0015)
            attrs = face.me.attributes   # its paint read off the shaped head it was placed on, not the body as built
            if 'rest.001' in attrs:
                attrs.remove(attrs['rest'])
                attrs['rest.001'].name = 'rest'
            A.skins.append(face)
            out.append(Layer(f'face_{m.lower()}', A, [face.ob], classify, order=clothes.ORDER['skin']))
    return out


def painted_face(b, name, woman, skin=FACE_SKIN, front=None):
    """The skin of a face under a helm (or a hood: `skin`) painted as Daggerfall's faces read at a sprite's size,
    placed off this head's own nose: the brim's shade across the brow, the eyes dark under it, the cheeks hollowed,
    the mouth a line below the nose, the jaw's shadow under it (a man's darker, as a beard's). Painted, not cast: a
    cast shadow lays the whole face in one flat brown at the skin grade's floor. Painted ahead of `front` (rest Y),
    or of the nose's tip's back: a beast's long muzzle takes its marks back to the brow."""
    piece = np.array(anatomy.PIECES)[np.argmax(b.alpha, axis=1)]
    p = b.rest[piece == 'skull']
    ridge = p[(np.abs(p[:, 0]) < 0.006) & (p[:, 2] > 1.58) & (p[:, 2] < 1.72)]
    tip = ridge[np.argmin(ridge[:, 1])]   # the nose's tip, the face's foremost point
    nz, ny = float(tip[2]), float(tip[1])
    eye, mouth = nz + 0.034, nz - 0.033
    # Daggerfall's guard's face (TEXTURE.399): its skin's red at 47 (a tenth), 79 (half) and 134 (nine tenths); eyes
    # near black under the brim, the cheeks and the nose's tip lit, the mouth and the chin dark
    marks = [(0.0, nz, 0.2, 0.2, 0.42),                                                  # under the helm, all of it
             (0.0, nz - 0.004, 0.012, 0.016, -0.4),                                      # the nose's tip, lit
             (0.0, eye + 0.016, 0.07, 0.022, 0.5),                                       # the brim's shade
             (0.03, eye, 0.016, 0.01, 0.5), (-0.03, eye, 0.016, 0.01, 0.5),              # the eyes
             (0.046, nz - 0.012, 0.014, 0.024, 0.15), (-0.046, nz - 0.012, 0.014, 0.024, 0.15),   # the cheeks
             (0.0, mouth, 0.021, 0.006, 0.4),                                             # the mouth
             (0.0, mouth - 0.03, 0.042, 0.026, 0.1 if woman else 0.35)]                   # the jaw
    return materials.painted_face(skin, f'paint.face.{name.lower()}', marks, ny + 0.045 if front is None else front)


def build_layers(body, classify, want=None):
    """Every layer of `body`: the bare body (its hands too), each gear group of each outfit, and the weapons; of the
    shields and the worn weapons, only when `want` (the layers asked for) names one, as they take long to make."""
    naked = {w: Bare(body, w) for w in ('axe', 'sword', 'staff')}   # the others lend their weapons alone
    skins = {sk.ob.name: sk.ob for sk in naked['axe'].skins}
    out = [Layer('body', naked['axe'], [skins['body']]
                 + [ob for kinds in naked['axe'].hands.values() for ob in kinds.values()], classify),
           Layer('face', naked['axe'], [skins['face']], classify),
           Layer('hood', naked['axe'], [skins['hood']], classify),
           Layer('face_hooded', naked['axe'], [skins['paint.face_hooded']], classify, order=clothes.ORDER['skin']),
           Layer('axe', naked['axe'], naked['axe'].axe, classify),
           Layer('sword', naked['sword'], naked['sword'].axe, classify),
           Layer('bow', naked['axe'], naked['axe'].bow, classify),
           Layer('staff', naked['staff'], naked['staff'].axe, classify),
           Layer('spark', naked['axe'], naked['axe'].sparks, classify)]
    holder = Bare(body, 'axe')   # a body holding every metal's staff, each a layer, its metal grey
    made = {metal: build_staff(holder.M, metal) for metal in bows.METALS}
    holder.arm_staffs([ob for obs in made.values() for ob in obs])
    out += [Layer(f'staff_{metal.lower()}', holder, obs, classify, dye='metal') for metal, obs in made.items()]
    holder = Bare(body, 'axe')   # a body holding every metal's crossbow, each a layer in its own colours
    made = {metal: build_crossbow(metal) for metal in CROSSBOW_METALS}
    holder.arm_staffs([ob for obs in made.values() for ob in obs])
    out += [Layer(f'crossbow_{metal}', holder, obs, classify) for metal, obs in made.items()]
    for kind, build in (('sword', build_sword), ('axe', build_axe)):   # a body holding every metal's, each a layer
        holder = Bare(body, kind)
        made = {metal: build(holder.M, metal) for metal in bows.METALS}
        holder.arm_held([ob for obs in made.values() for ob in obs])
        out += [Layer(f'{kind}_{metal.lower()}', holder, obs, classify) for metal, obs in made.items()]
    # a body holding every metal's dagger, mace, flail and warhammer, each a layer in its own colours
    holder = Bare(body, 'sword')
    made = {f'dagger_{metal.lower()}': daggers3p.build(metal) for metal in daggers3p.METALS} | blunts3p.build_all()
    holder.arm_held([ob for obs in made.values() for ob in obs])
    out += [Layer(name, holder, obs, classify) for name, obs in made.items()]
    if not want or set(want) & set(SHEATH_LAYERS):   # the weapons worn on the body, clear of every armour set
        holder = Bare(body, 'axe')
        made = sheaths.build(holder.M, sheaths.materials_for(holder.M))
        poser = lambda anim, key: pose(anim, key, 0, PER, None)[0]   # noqa: E731
        worn = sheaths.hang_all(holder, made, sheaths.Envelope(every_set(body), poser))
        out += [Layer(name, holder, obs, classify, order=sheaths.order_of(name), under=sheaths.UNDER,
                      dye='metal' if name.startswith(sheaths.DYED) else False) for name, obs in worn.items()]
    holder = Bare(body, 'sword')   # a body holding every shield on its left arm, each a layer, its metal its set's
    for m in SHIELD_METALS if not want or set(want) & set(OFFHAND_LAYERS) else ():
        A = armour.palette(m or 'Iron', holder.M)
        for kind in ('buckler', 'round', 'kite', 'tower'):
            obs = shields3p.build(kind, m, holder.M, A)
            holder.off += obs
            out.append(Layer(f'shield_{kind}_{(m or "plain").lower()}', holder, obs, classify, dye='metal'))
    holder = Bare(body, 'sword')   # a second sword in the left fist
    holder.off = build_weapon(holder.M, 'sword')
    out.append(Layer('sword_l', holder, holder.off, classify))
    # the horse under the rider (riding.py), the Morrowind lane's Courser whole: posed by the frame, held by no hand
    out.append(Layer('horse', naked['axe'], riding.mount().objects, classify))
    holder = Bare(body, 'axe')   # a body holding every instrument, each a layer in its own colours
    made = playing.build_instruments()
    holder.arm_staffs([ob for obs in made.values() for ob in obs])
    out += [Layer(kind, holder, obs, classify) for kind, obs in made.items()]
    for kind in BOW_KINDS:   # a body holding every metal's bow of a type, each bow a layer, its metal grey
        archer = Bare(body, 'axe')
        made = {metal: build_metal_bow(archer.M, metal, kind) for metal in bows.METALS}
        archer.arm_bows([ob for obs in made.values() for ob in obs], kind)
        out += [Layer(f'bow_{kind}_{metal.lower()}', archer, obs, classify, dye='metal') for metal, obs in made.items()]
    for outfit, groups in BODIES[body]['gear'].items():
        f = forge.Fighter(outfit, body, 'axe')
        by_name = {}
        for ob in [sk.ob for sk in f.skins] + [ob for ob, _ in f.parts]:
            by_name.setdefault(ob.name.split('.')[0], []).append(ob)
        for layer, names in groups.items():
            out.append(Layer(layer, f, [ob for n in names for ob in by_name.get(n, [])], classify))
    return out


def swing(layer, anim, view, per):
    """A layer's drapes that swing (drape.Cloak): each carried through `anim`'s keys in this view, from the body as
    posed at each key, before any frame of it is drawn."""
    swung = [d for d in layer.drapes if hasattr(d, 'carry')]
    if not swung or all(getattr(d, 'carried', None) == (anim, view) for d in swung):
        return
    over = layer.over or layer.fighter
    shots, Ws = {id(d): [] for d in swung}, []
    for k in range(ANIMS[anim]):
        p, gear = pose(anim, k, view, per, layer.weapon)
        layer.fighter.place(p, gear)
        if layer.over is not None:
            over.place(p, gear)
        Ws.append(layer.fighter.W)
        for d in swung:
            shots[id(d)].append(d.snapshot(layer.fighter.W, over))
    for d in swung:
        d.carry(shots[id(d)], anim, Ws)
        d.carried = (anim, view)


def render(layer, anim, frame, view, per, tmp, names):
    """A layer's frame: its colour (graded as the forge grades) and its depth, cut to the box it fills, with that
    box's corner on the work frame; None where the layer draws nothing."""
    p, gear = pose(anim, frame, view, per, layer.weapon)
    if layer.weapon == 'crossbow':   # held where the bow is held, in the bow's place; at rest, by its stock
        W = p.world()
        held = (crossbow_frame(*gear['xbow']) if 'xbow' in gear else crossbow_fallen(gear['axe']) if 'axe' in gear
                else crossbow_at(gear['bow'], W['farm_L'].translation, W['hand_L'].translation))
        gear = {k: v for k, v in gear.items() if k not in ('bow', 'nock', 'draw', 'arrow', 'xbow')} | {'axe': held}
    elif layer.extras and 'axe' in gear:   # a bow let fall as any weapon is, its grip at the fist
        lying = anim == 'fallen' or frame >= poses.DEATH_DROP
        gear = {k: v for k, v in gear.items() if k != 'axe'} | {'bow': bow_fallen(gear['axe'], lying)}
    for ob in layer.obs:
        ob.hide_render = False
    if isinstance(layer.fighter, Dressed):   # a frame poses the layer's own skins and the body under them alone
        layer.fighter.active = ({ob.name for ob in layer.obs} | {'body'}
                                | {n for d in layer.drapes for n in getattr(d, 'needs', ())})
    swing(layer, anim, view, per)   # a cloak carried through the whole animation in this view first
    layer.fighter.place(p, gear)   # its hands' fists, its weapon shown or not, the bow's string made
    if layer.drapes:   # its drapes hung again over the body as it stands, or over the armour's envelope
        over = layer.over or layer.fighter
        if layer.over is not None:
            over.place(p, gear)
        for d in layer.drapes:
            d.frame = frame
            d.update(layer.fighter.W, over)
    for ob in bpy.data.objects:
        if ob.type in ('MESH', 'CURVES') and not layer.shows(ob):   # the horse's strands are hair curves
            ob.hide_render = True
    for ob in layer.casters:
        ob.hide_render, ob.visible_camera = False, False
    work = stage.render_rgba(tmp)
    for ob in layer.casters:
        ob.hide_render, ob.visible_camera = True, True
    v, t, c, pc = layer.cloud.mesh(p, gear, pieces=True)
    if layer.free:   # what the cloud does not hold, as it stands
        dg = bpy.context.evaluated_depsgraph_get()
        vs, ts, cs, ps = [v], [t], [c], [pc]
        base = len(v)
        for ob in layer.free:
            if ob.hide_render or ob.type != 'MESH':   # the strands: the cards under them hold the mane's depth
                continue
            co, tr, cl, _ = fit.triangles(ob.evaluated_get(dg).to_mesh(), layer.classify)
            M = np.array(ob.matrix_world)
            vs.append(co @ M[:3, :3].T + M[:3, 3])
            ts.append(tr + base)
            cs.append(cl)
            ps.append(np.full(len(tr), fit.HORSE_PIECE if layer.name in riding.LAYERS else fit.FREE_PIECE))
            base += len(co)
        v, t, c, pc = np.concatenate(vs), np.concatenate(ts), np.concatenate(cs), np.concatenate(ps)
    px, py, depth = fit.project(v, layer.cloud.scale)
    ids, zs = fit.rasterize(px, py, depth, t, c, stage.WORK_W, stage.WORK_H, with_depth=True)
    part = fit.rasterize(px, py, depth, t, pc, stage.WORK_W, stage.WORK_H)   # the part of the body each pixel shows
    if forge.GRADE and not RAW['all']:
        work = forge.grade_frame(work, ids, names, view)
    if layer.dye == 'hair':   # its grey on its steps, each a share of the hair's light the game colours
        work = dyeable(work, ids, names, hair.materials_(), band=None if RAW['cloth'] else (hair.BAND, 0))
    elif layer.dye:   # its cloth (or metal) exactly grey, which the game dyes; every other colour of it not quite grey
        dyed = ('metal', 'mail', 'armourmail', 'bowmetal') if layer.dye == 'metal' else ('garb',)
        # a class graded in its set's own colours (armour.SET_GRADE `ramp`: elven gold, daedric black) is never laid
        # grey for the dye, however near grey it runs
        own = tuple(c for c in dyed if 'ramp' in (forge.GRADE.get(c) or {}))
        dyed = tuple(c for c in dyed if c not in own)
        work = dyeable(work, ids, names, dyed, banded=not RAW['cloth'])
        if own:   # and its lone glints taken out as the dyed metal's are
            work = despeck(work, ids, names, own)
    on = work[..., 3] > 0
    if not on.any():
        return None
    hole = on & np.isinf(zs)
    if hole.any() and not layer.extras:   # an edge the render softens past the raster: the depth beside it
        from scipy import ndimage
        dist, (iy, ix) = ndimage.distance_transform_edt(np.isinf(zs), return_indices=True)
        # the horse's strands lie along its cards, unrastered: each takes the depth of the card nearest it, however far
        near = hole & (dist <= (np.inf if layer.name in riding.LAYERS else 3))
        zs, part = np.where(near, zs[iy, ix], zs), np.where(near, part[iy, ix], part)
    part = np.where(on & np.isinf(zs), fit.WEAPON_PIECE, part)
    if layer.dye == 'hair':   # a part of its own: no order weighs between it and the head or the armour it lies on
        part = np.where(on, fit.HAIR_PIECE, part)
    zs = np.where(on & np.isinf(zs), DEPTH_BASE, zs)   # a string or an arrow the raster has not: drawn over all
    ys, xs = np.nonzero(on)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    cut = (slice(y0, y1), slice(x0, x1))
    if RAW['all']:   # each texel's material in the depth strip's blue, in place of its part: what a grade is measured on
        part = ids
    return work[cut], np.where(on, zs, np.inf)[cut], int(x0), int(y0), part[cut].astype(np.uint8)


def dyeable(work, ids, names, cls=('garb',), banded=True, band=None):
    """A garment's frame with its cloth (the `cls` materials, where unsaturated: 'garb', or an armour's 'metal' and
    'mail') laid exactly grey on its band's nearest step (`banded`, else at its own brightness; `band` its own steps
    and shadow, the hair's), and every other texel nudged off grey: the game dyes grey and only grey
    (forgeLayers.js)."""
    out = work.copy()
    rgb = work[..., :3].astype(np.int16)
    on = work[..., 3] > 0
    hi, lo = rgb.max(axis=2), rgb.min(axis=2)
    cloth = on & np.isin(ids, [names.index(c) + 1 for c in cls if c in names]) & ((hi - lo) <= np.maximum(hi * 0.14, 6))
    lum = np.round(rgb.mean(axis=2)).astype(np.uint8)
    out[cloth, 0] = out[cloth, 1] = out[cloth, 2] = lum[cloth]
    # a metal on the steel band, a garment's cloth on Daggerfall's clothing band, each with its shadow under the foot
    band = band or ((armour.STEEL_BAND, armour.METAL_SHADOW) if 'metal' in cls else
                    (clothes.CLOTH_BAND, clothes.CLOTH_SHADOW) if 'garb' in cls and banded else None)
    if RAW['all']:   # measured in its own light: no step of a band
        band = None
    if band:
        from scipy import ndimage
        # a lone texel brighter (or darker) than all eight round it takes their nearest light: a rim's glint or a
        # seam finer than a pixel reads as a sparkle, never as an edge
        ring = np.ones((3, 3), bool)
        ring[1, 1] = False
        g = np.where(cloth, lum.astype(np.int16), -1)
        hi_n = ndimage.maximum_filter(g, footprint=ring, mode='constant', cval=-1)
        lo_n = -ndimage.maximum_filter(np.where(cloth, -lum.astype(np.int16), -999), footprint=ring, mode='constant',
                                       cval=-999)
        whole = ndimage.minimum_filter(cloth.astype(np.uint8), size=3, mode='constant') > 0   # metal all round
        lum = np.where(whole & (g > hi_n + armour.SPECK), hi_n, np.where(whole & (g < lo_n - armour.SPECK), lo_n, lum))
        lum = lum.astype(np.uint8)
        # each texel onto its nearest step of the band, grey at that step for the dye; darker than the band's foot,
        # shadow in the palette's blacks at its own light (a speck stays on the band's foot, where a black dot on a
        # bright ramp is noise; so does a metal's hairline, where cloth's crease folds into black as Daggerfall's do)
        steps, shadow = np.asarray(band[0], float), band[1]
        step = np.abs(lum[..., None].astype(float) - steps).argmin(axis=-1)
        g = (step * 16 + 8).astype(np.uint8)
        out[cloth, 0] = out[cloth, 1] = out[cloth, 2] = g[cloth]
        dark = cloth & (lum < shadow)
        if 'garb' in cls:
            parts, _ = ndimage.label(dark, np.ones((3, 3), bool))
            deep = dark & (np.bincount(parts.ravel())[parts] >= clothes.CREASE)
        else:
            deep = ndimage.binary_opening(dark, np.ones((2, 2), bool))
        out[deep, 0] = out[deep, 1] = lum[deep]
        out[deep, 2] = np.minimum(lum[deep].astype(np.int16) + 2, 255).astype(np.uint8)   # never quite grey: undyed
    other = on & ~cloth
    px = out[other, :3].astype(np.int16)
    grey = (px[:, 0] == px[:, 1]) & (px[:, 1] == px[:, 2])
    px[grey, 0] = np.where(px[grey, 0] < 255, px[grey, 0] + 1, 254)
    out[other, :3] = px.astype(np.uint8)
    return out


def despeck(work, ids, names, cls):
    """A metal graded in its own colours (`cls`) with each texel brighter or darker than all eight round it, and metal
    all round, taking their middle colour: a glint finer than a pixel reads as a sparkle, never as an edge."""
    from scipy import ndimage
    out = work.copy()
    on = (work[..., 3] > 0) & np.isin(ids, [names.index(c) + 1 for c in cls if c in names])
    if not on.any():
        return out
    lum = work[..., :3].astype(np.int16).mean(axis=2)
    ring = np.ones((3, 3), bool)
    ring[1, 1] = False
    g = np.where(on, lum, -1.0)
    hi_n = ndimage.maximum_filter(g, footprint=ring, mode='constant', cval=-1)
    lo_n = -ndimage.maximum_filter(np.where(on, -lum, -999.0), footprint=ring, mode='constant', cval=-999)
    whole = ndimage.minimum_filter(on.astype(np.uint8), size=3, mode='constant') > 0
    speck = whole & ((g > hi_n + armour.SPECK) | (g < lo_n - armour.SPECK))
    for c in range(3):
        mid = ndimage.median_filter(work[..., c], footprint=ring, mode='nearest')
        out[speck, c] = mid[speck]
    return out


def strip(frames, cell, root):
    """Each view's frames, laid a row a view, a cell a frame: the colour (RGBA) and the depth (16 bits in R and G,
    the part of the body in B (fit.py `PIECE_OF`, which the clipping check reads and the game does not), alpha where
    the layer draws)."""
    cw, ch = cell
    rx, ry = stage.ROOT_PX
    cols = max(len(r) for r in frames)
    rgba = np.zeros((ch * len(frames), cw * cols, 4), np.uint8)
    zimg = np.zeros_like(rgba)
    for v, row in enumerate(frames):
        for f, got in enumerate(row):
            if got is None:
                continue
            work, zs, x0, y0, part = got
            cx, cy = x0 - (rx - root[0]), y0 - (ry - root[1])   # the box's corner in the cell
            h, w = work.shape[:2]
            sx0, sy0 = max(0, -cx), max(0, -cy)
            sx1, sy1 = min(w, cw - cx), min(h, ch - cy)
            if sx1 <= sx0 or sy1 <= sy0:
                continue
            at = (slice(v * ch + cy + sy0, v * ch + cy + sy1), slice(f * cw + cx + sx0, f * cw + cx + sx1))
            cut, zcut = work[sy0:sy1, sx0:sx1], zs[sy0:sy1, sx0:sx1]
            mine = cut[..., 3] > 0
            d = np.where(mine, np.clip(np.round((zcut - DEPTH_BASE) * DEPTH_SCALE), 0, 65535), 0).astype(np.uint32)
            rgba[at] = np.where(mine[..., None], cut, rgba[at])
            z = zimg[at]
            z[..., 0] = np.where(mine, d >> 8, z[..., 0])
            z[..., 1] = np.where(mine, d & 255, z[..., 1])
            z[..., 2] = np.where(mine, part[sy0:sy1, sx0:sx1], z[..., 2])
            z[..., 3] = np.where(mine, 255, z[..., 3])
    return rgba, zimg


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--body', required=True, choices=tuple(BODIES))
    ap.add_argument('--out', required=True)
    ap.add_argument('--anims', default='')
    ap.add_argument('--layers', default='')
    ap.add_argument('--samples', type=int, default=64)
    ap.add_argument('--set', default='classic', choices=('classic', 'wardrobe', 'armour', 'beast', 'hair'),
                    help="the classic outfits' gear, the wardrobe's garments, the armour sets, the beast races or hair")
    ap.add_argument('--materials', default='', help='the armour sets (--set armour), all by default')
    ap.add_argument('--views', default='',
                    help='only these views (0 the front .. 4 the back); the others are kept from the strips as they stand')
    ap.add_argument('--raw', action='store_true',
                    help="every layer in its render's own light, ungraded and off any band, each texel's material in its"
                         " depth strip's blue, and the index left alone: what skingrade.py and modulegrade.py measure")
    ap.add_argument('--ungraded', action='store_true',
                    help="the wardrobe's cloth or the hair in its own light, as its grade (clothes.py "
                         "CLOTH_GRADE, hair.py GRADE) is measured")
    args = ap.parse_args()
    RAW['all'] = args.raw
    spec, per = load_body(args.body)
    PER.update(per)
    poses.CARRY[0] = True   # the forge's own carry in the walk and the idle (poses.py)
    stage.PX_PER_M *= shape.SHAPE['scale']
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stage.setup(args.samples)
    stage.resize(*WORK)
    probe = forge.Fighter('naked', args.body, 'axe')   # the grade's material map: every palette name
    # the wardrobe's cloth, the armour's metal and a bow's, which the game dyes; a helmed face's paint, in its own colours;
    # the brotherhood's crimson leather, graded on its own
    names = sorted({*probe.M, 'garb', 'accent', 'metal', 'armourmail', 'bowmetal', 'paint', 'spark', 'staffwood',
                    'crimson', *playing.materials(), *beastfolk.materials_(), *hair.materials_(),
                    *riding.horse.MATERIAL_OF.values()})
    for ob in bpy.data.objects:
        if ob.type == 'MESH':
            bpy.data.objects.remove(ob, do_unlink=True)
    ids_of = {n: i + 1 for i, n in enumerate(names)}
    classify = lambda m: ids_of.get(m.name.split('.')[0], 0) if m else 0   # noqa: E731
    want_layers = {n for n in args.layers.split(',') if n}
    if args.set == 'wardrobe':
        layers = wardrobe_layers(args.body, classify, want_layers)
        RAW['cloth'] = args.ungraded
        if not args.ungraded:
            forge.GRADE.setdefault('garb', clothes.CLOTH_GRADE)     # its cloth onto Daggerfall's, shadow and all
            forge.GRADE.setdefault('accent', clothes.CLOTH_GRADE)   # an accent's light as the cloth's, in its own hue
            forge.GRADE.setdefault('leather', armour.LEATHER_GRADE)   # its belts, shoes and boots as the armour's
    elif args.set == 'armour':
        layers = armour_layers(args.body, classify, [m for m in args.materials.split(',') if m] or None)
        forge.GRADE.setdefault('leather', armour.LEATHER_GRADE)   # the armour's own leather, not the outfits'
        forge.GRADE.setdefault('armourmail', armour.MAIL_GRADE)   # its mail on either body, not the outfit's own
    elif args.set == 'beast':
        layers = beastfolk.beast_layers(args.body, classify)
        forge.GRADE.update(beastfolk.grades(args.body))   # each hide onto its race's own colours
    elif args.set == 'hair':
        layers = hair.hair_layers(args.body, classify, want_layers)
        RAW['cloth'] = args.ungraded
        if not args.ungraded:
            forge.GRADE[hair.MATERIAL] = hair.GRADE   # its light evenly on its steps
    else:
        layers = build_layers(args.body, classify, want_layers)
        forge.GRADE.setdefault('leather', armour.LEATHER_GRADE)   # a worn weapon's sheath, as the armour's leather
        if os.path.exists(riding.HORSE_GRADE):   # the horse's coat and mane onto Daggerfall's town horse
            forge.GRADE.update(json.load(open(riding.HORSE_GRADE)))
    # the one-handed animations (onehand.py) only when named: a run of every animation draws them for no layer yet
    want_anims = args.anims.split(',') if args.anims else [a for a in ANIMS if a not in onehand.ONEHAND]
    out = os.path.join(args.out, args.body)
    os.makedirs(out, exist_ok=True)
    tmp = os.path.join(tempfile.mkdtemp(), 'l.png')
    index = json.load(open(LOOKS)) if os.path.exists(LOOKS) else {}
    cells = index.setdefault('bodies', {}).setdefault(args.body, {}).setdefault('anims', {})
    drawn = index['bodies'][args.body].setdefault('layers', {})
    fitted = {}   # the layers drawn this run, by animation (`fitted_mark`)
    for anim in want_anims:
        stage.resize(*WORK, below=BELOW.get(anim, 12))
        mine = [ly for ly in layers if (ly.name not in (*WEAPONS, *BOW_LAYERS, *STAFF_LAYERS, *CROSSBOW_LAYERS,
                                                        *HELD, *INSTRUMENT_LAYERS, *OFFHAND_LAYERS,
                                                        *SHEATH_LAYERS, *riding.LAYERS, 'spark')
                                        or anim in weapon_anims(ly.name))
                and (not want_layers or ly.name in want_layers)
                # what hangs is not yet hung clear of the horse; hair hangs from the head, clear of it
                and not (anim in riding.RIDE and ly.drapes and not getattr(ly, 'rides', False))]
        views = {int(v) for v in args.views.split(',') if v} or set(range(5))
        works = {ly.name: [[set_graded(ly, anim, f, v, per, tmp, names) for f in range(ANIMS[anim])]
                           if v in views else kept_view(out, ly.name, anim, v, index['bodies'][args.body])
                           for v in range(5)] for ly in mine}
        boxes = [(x0, y0, x0 + w.shape[1], y0 + w.shape[0]) for rows in works.values() for row in rows
                 for got in row if got for w, _, x0, y0, _ in [got]]
        rx, ry = stage.ROOT_PX
        half = max(max(rx - b[0], b[2] - 1 - rx) for b in boxes) + 1
        top, low = min(b[1] for b in boxes), max(b[3] for b in boxes) - 1
        cell, root = [2 * half + 1, low - top + 1], [half, ry - top]   # the body's spot on the middle column
        if (want_layers or args.set != 'classic') and anim in cells:   # a layer drawn later keeps its animation's cell
            cell, root = cells[anim]['cell'], cells[anim]['root']
        cells[anim] = {'frames': ANIMS[anim], 'cell': cell, 'root': root}
        own = beastfolk.own_cells(works, cell, root) if args.set == 'beast' else {}
        # a layer drawn past the animation's cell has a cell of its own, round it, so nothing of it is cut: a worn
        # staff's head over the body's, a warhammer's head carried out past it, a helm's crest over a cell an earlier
        # run set, a weapon dropped nearer the eye than the fallen body
        past = beastfolk.own_cells({n: rows for n, rows in works.items() if n not in own}, cell, root)
        own.update({n: got for n, got in past.items() if list(got) != [cell, root]})
        for name, rows in works.items():
            rgba, zimg = strip(rows, *own.get(name, (cell, root)))
            mine_cells = index['bodies'][args.body].setdefault('cells', {})
            if name in own:   # drawn past the animation's cell: a cell of its own, round it (forgeLayers.js `layerCellOf`)
                mine_cells.setdefault(name, {})[anim] = {'frames': ANIMS[anim], 'cell': own[name][0],
                                                         'root': own[name][1]}
            elif anim in mine_cells.get(name, {}):   # within it now: its strip is in the animation's cell
                del mine_cells[name][anim]
                if not mine_cells[name]:
                    del mine_cells[name]
            stage.write_png(os.path.join(out, f'{name}_{anim}.png'), rgba)
            stage.write_png(os.path.join(out, f'{name}_{anim}_z.png'), zimg)
            drawn.setdefault(name, [])
            if anim not in drawn[name]:
                drawn[name].append(anim)
            ly = next(ly for ly in mine if ly.name == name)
            if ly.order:   # drawn nearer than it lies by this much where layers meet (forgeLayers.js)
                index.setdefault('order', {})[name] = ly.order
            if ly.cover:   # and over what is worn under it on the torso, by this much
                index.setdefault('cover', {})[name] = ly.cover
            if ly.under:   # and under a drape this far behind it (a worn weapon under a cloak)
                index.setdefault('under', {})[name] = ly.under
            # its grey is cloth, which a look dyes; an armour's is metal, dyed on a metal's ramp; hair's, its own
            if ly.dye:
                for key in ('dye', 'metal') if ly.dye == 'metal' else () if ly.dye == 'hair' else ('dye',):
                    index.setdefault(key, [])
                    if name not in index[key]:
                        index[key].append(name)
        fitted[anim] = (fitted_mark(out, anim), [n for n in works if not n.startswith('body')], list(works))
        print(f'{args.body} {anim}: {len(works)} layers, cell {cell}, root {root}', flush=True)
    index['depth'] = {'base': DEPTH_BASE, 'scale': DEPTH_SCALE}
    looks = index.setdefault('looks', {})
    for archive, (body, gear, weapon, *dyes) in LOOKS_OF.items():
        if body != args.body:
            continue
        s = json.load(open(os.path.join(SPECS, f'{archive}.json')))
        looks[str(archive)] = {
            'body': body, 'gear': gear + (['spark'] if weapon == 'staff' else []), 'weapon': weapon,
            **({'dyes': dyes[0]} if dyes else {}), **({'shade': SHADES_OF[archive]} if archive in SHADES_OF else {}),
            # a record shorter or longer than its animation (the guard's attack, the woman mage's spell) plays the keyed
            # frames its keys name
            'records': [{'anim': anim_of(r['anim'], weapon), 'view': r['view'], 'frames': r['frames'],
                         'canvas': r['canvas'], 'place': r['place'],
                         **({'keys': r['keys']} if r.get('keys') and r['frames'] != ANIMS[anim_of(r['anim'], weapon)]
                            else {})}
                        for r in s['records']],
            'own': [{'anim': a, 'view': v, 'frames': n} for a, n in poses.OWN.items() for v in range(5)]}
    for d in index['bodies'].values():
        for n in d['layers']:
            d['layers'][n] = [a for a in ANIMS if a in d['layers'][n]]
    if RAW['all']:   # the materials a raw run's depth strips name, by number (`render`), and nothing written to the index
        with open(os.path.join(out, '_materials.json'), 'w') as f:
            json.dump(names, f)
        print(f'{args.body}: raw, the index left as it stands')
        return
    write_index(index, args.body, {(n, a) for a, (_, _, names) in fitted.items() for n in names})
    write_fitted(fitted, args.body)
    print(f'{args.body}: the index -> {LOOKS}')


def kept_view(out, name, anim, view, drawn):
    """View `view` of a layer's strip as it stands in `out`, each frame as `render` gives it (colour, depth, the box's
    corner on the work frame, parts), placed by the strip's own cell and root: a run of a few views keeps the rest."""
    from PIL import Image
    cell = drawn.get('cells', {}).get(name, {}).get(anim) or drawn['anims'][anim]
    (cw, ch), (rx0, ry0) = cell['cell'], cell['root']
    rgba = np.asarray(Image.open(os.path.join(out, f'{name}_{anim}.png')).convert('RGBA'))
    zimg = np.asarray(Image.open(os.path.join(out, f'{name}_{anim}_z.png')).convert('RGBA')).astype(np.int64)
    rx, ry = stage.ROOT_PX
    row = []
    for f in range(ANIMS[anim]):
        at = (slice(view * ch, (view + 1) * ch), slice(f * cw, (f + 1) * cw))
        work, z = rgba[at], zimg[at]
        on = work[..., 3] > 0
        if not on.any():
            row.append(None)
            continue
        ys, xs = np.nonzero(on)
        cut = (slice(ys.min(), ys.max() + 1), slice(xs.min(), xs.max() + 1))
        zs = np.where(on, (z[..., 0] * 256 + z[..., 1]) / DEPTH_SCALE + DEPTH_BASE, np.inf)
        row.append((work[cut].copy(), zs[cut], int(rx - rx0 + xs.min()), int(ry - ry0 + ys.min()),
                    z[..., 2][cut].astype(np.uint8)))
    return row


def fitted_mark(out, anim):
    """The bare body's strips in `anim` as they stand in `out` (colour and depth), a short hash of their bytes: the
    body a layer drawn now is drawn to fit. None where the body has no strip there."""
    h = hashlib.sha256()
    for depth in ('', '_z'):
        path = os.path.join(out, f'body_{anim}{depth}.png')
        if not os.path.exists(path):
            return None
        with open(path, 'rb') as f:
            h.update(f.read())
    return h.hexdigest()[:12]


def write_fitted(fitted, body):
    """Each layer drawn this run listed under the body it was drawn to fit, in `FITTED/<body>.json`: by animation, the
    body's mark and the layers drawn to fit it. A layer leaves the mark it was listed under before."""
    import fcntl
    os.makedirs(FITTED, exist_ok=True)
    path = os.path.join(FITTED, f'{body}.json')
    with open(LOOKS + '.lock', 'w') as lock:   # the index's lock: a run on the other body writes its own list
        fcntl.flock(lock, fcntl.LOCK_EX)
        now = json.load(open(path)) if os.path.exists(path) else {}
        for anim, (mark, names, _) in fitted.items():
            if mark is None:
                continue
            marks = now.setdefault(anim, {})
            for m in list(marks):
                marks[m] = [n for n in marks[m] if n not in names]
                if not marks[m]:
                    del marks[m]
            marks[mark] = sorted(set(marks.get(mark, [])) | set(names))
        tmp = path + '.tmp'
        with open(tmp, 'w') as f:
            json.dump(now, f, indent=1, sort_keys=True)
            f.write('\n')
        os.replace(tmp, path)


def write_index(index, body, drew):
    """The index written with what this run drew (`drew`, layer and animation) laid over the index as it stands now,
    under a lock, so another run at the same time, on either body, keeps its own: the animations' cells, each layer's
    animations and own cells, the body's archives' looks, the order and dye."""
    import fcntl
    with open(LOOKS + '.lock', 'w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        now = json.load(open(LOOKS)) if os.path.exists(LOOKS) else {}
        mine, theirs = index['bodies'][body], now.setdefault('bodies', {}).setdefault(body, {})
        for anim in {a for _, a in drew}:
            theirs.setdefault('anims', {})[anim] = mine['anims'][anim]
        for name, anim in sorted(drew):
            got = theirs.setdefault('layers', {}).setdefault(name, [])
            if anim not in got:
                theirs['layers'][name] = [a for a in ANIMS if a in got or a == anim]
            own = mine.get('cells', {}).get(name, {}).get(anim)
            cells = theirs.setdefault('cells', {})
            if own:
                cells.setdefault(name, {})[anim] = own
            elif anim in cells.get(name, {}):
                del cells[name][anim]
                if not cells[name]:
                    del cells[name]
        now['depth'] = index['depth']
        looks = now.setdefault('looks', {})
        for num, look in index.get('looks', {}).items():
            if look['body'] == body:
                looks[num] = look
        for key in ('order', 'cover', 'under'):
            if index.get(key):
                now.setdefault(key, {}).update(index[key])
        for key in ('dye', 'metal'):
            if index.get(key):
                now[key] = sorted(set(now.get(key, [])) | set(index[key]))
        tmp = LOOKS + '.tmp'
        with open(tmp, 'w') as f:
            json.dump(now, f, indent=1, sort_keys=True)
            f.write('\n')
        os.replace(tmp, LOOKS)


if __name__ == '__main__':
    main()
