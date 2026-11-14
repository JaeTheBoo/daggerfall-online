// What a character wears as the forge's layers (src/systems/studioArt/forgeWardrobe.js): each clothing template and
// variant a garment of the forge's wardrobe (tools/sprite-forge/clothes.py), each piece of armour its set's piece.
//
//   - the table: every clothing template of Daggerfall's has its garments, each a garment the wardrobe makes
//   - the variants: a variant picks its garments, past the list in turn
//   - the armour: a piece's set by its material, leather and chain and each plate metal, none past them
//   - the look: the worn layers and their dyes; a hood down under a helm, the face painted in its shade; a raised hood's
//     face in the hood's shade; drapes over armour when armour is worn;
//     a cloak clear of a skirt to the ankles; the padding under armour with nothing over the chest; only layers the
//     body has
//   - the names: no class look's gear is named as a wardrobe layer, whose strips would overwrite its own
//   - the metal: each armour layer and its padding dyed on its set's metal, leather and chain on steel's band
//   - the worn weapon: the right hand's weapon on the body, sheathed or its sheath empty while drawn, each metal's own
//     bow, staff and dagger, the bow's quiver; none for a mace; each layer drawn on both bodies
//   - the left hand's: a blade or a Pistolet at the right hip; the guns' holsters and sling in their finish
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../../tools/pngIO.mjs';
import TEMPLATES from '../../../src/characters/itemTemplates.json' with { type: 'json' };
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { ARMOR_MATERIAL } from '../../../src/systems/armorMaterials.js';
import { DYE_COLORS } from '../../../src/characters/dyes.js';
import { GARMENTS_OF_TEMPLATE, ARMOUR_PIECE, FULL_SKIRT, SHEATH_OF_TEMPLATE, garmentsOf, armourSet, wornLook, metalDye, sheathOf } from '../../../src/systems/studioArt/forgeWardrobe.js';
import { forgeBowDye } from '../../../src/systems/studioArt/forgeBows.js';
import { forgeStaffDye } from '../../../src/systems/studioArt/forgeStaffs.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const CLOTHES = readFileSync(join(root, 'tools/sprite-forge/clothes.py'), 'utf8');
/** The garments the wardrobe makes: its `add('<name>', ...)` rows, its shirts by sleeve and neck, and its sash band. */
const WARDROBE = new Set([...CLOTHES.matchAll(/\badd\('([a-z_]+)'/g)].map((m) => m[1]));
for (const s of ['short', 'long']) {
  for (const n of ['v', 'deep', 'round']) WARDROBE.add(`shirt_${s}_${n}`);
  WARDROBE.add(`shirt_${s}_long_hem`);
}
WARDROBE.add('waist_sash');
const items = Array.isArray(TEMPLATES) ? TEMPLATES : Object.values(TEMPLATES)[0];
const piece = (templateIndex, extra = {}) => ({ templateIndex, ...extra });

test('FW1: every clothing template of Daggerfall\'s has its garments, each one the wardrobe makes', () => {
  const clothing = items.filter((t) => t.index >= 141 && t.index <= 216).map((t) => t.index);
  assert.equal(clothing.length, 76);
  assert.deepEqual(Object.keys(GARMENTS_OF_TEMPLATE).map(Number).sort((a, b) => a - b), clothing);
  for (const [t, list] of Object.entries(GARMENTS_OF_TEMPLATE)) {
    for (const v of list) for (const g of v.split(' ')) assert.ok(WARDROBE.has(g), `${t}: ${g} is a garment the wardrobe makes`);
  }
});

test('FW2: a variant picks its template\'s garments, a variant past the list taking the list\'s own in turn', () => {
  assert.deepEqual(garmentsOf(piece(200, { variant: 1 })), ['plain_robes_hooded']);
  assert.deepEqual(garmentsOf(piece(200, { variant: 2 })), ['plain_robes']);
  // his robe is hooded at its first record and hers at its second, as Daggerfall's hair masks have them (47, 48)
  assert.deepEqual(garmentsOf(piece(163, { variant: 0 })), ['plain_robes_hooded']);
  assert.deepEqual(garmentsOf(piece(166, { variant: 6 })), ['shirt_short_v', 'vest', 'waist_sash']);
  // a cloak's variants start past its inside's record: hooded where Daggerfall's record masks the hair (23, 24, 27)
  for (const t of [154, 191]) {
    const hooded = [0, 1, 2, 3, 4, 5].filter((v) => garmentsOf(piece(t, { variant: v }))[0].includes('hooded'));
    assert.deepEqual(hooded, [1, 2, 5], `${t}: the hooded variants`);
  }
  assert.deepEqual(garmentsOf(piece(155, { variant: 1 })), ['formal_cloak_hooded'], 'the formal cloak hooded at 32');
  assert.deepEqual(garmentsOf(piece(999)), []);
  assert.deepEqual(garmentsOf(null), []);
});

test('FW3: a piece of armour is its set\'s piece, its set by its material; none past the forge\'s sets', () => {
  assert.deepEqual(Object.values(ARMOUR_PIECE).sort(), ['boots', 'cuirass', 'gauntlets', 'greaves', 'helm', 'pauldrons', 'pauldrons']);
  assert.equal(armourSet({ material: ARMOR_MATERIAL.Leather }), 'leather');
  assert.equal(armourSet({ material: ARMOR_MATERIAL.Chain2 }), 'chain');
  assert.equal(armourSet({ material: ARMOR_MATERIAL.Ebony }), 'ebony');
  assert.equal(armourSet({ material: ARMOR_MATERIAL.Daedric + 1 }), null);
});

test('FW4: the worn look - dyed garments, a hood down under a helm, drapes over armour, the padding under bare plate, only layers the body has', () => {
  const drawn = Object.fromEntries(['face', 'casual_pants', 'casual_cloak_drape', 'casual_cloak_plated', 'casual_cloak_hooded_drape',
    'casual_cloak_hooded_plated', 'shirt_long_v', 'helm_steel', 'face_steel', 'cuirass_steel', 'greaves_steel', 'under_steel', 'boots'].map((n) => [n, ['idle']]));
  const slots = [];
  slots[EQUIP_SLOTS.LegsClothes] = piece(151, { dye: DYE_COLORS.DarkBrown });
  slots[EQUIP_SLOTS.Cloak1] = piece(154, { variant: 2, dye: DYE_COLORS.Green });
  slots[EQUIP_SLOTS.Feet] = piece(149, { variant: 0, dye: DYE_COLORS.Blue });
  const plain = wornLook(slots, drawn);
  assert.deepEqual(plain.gear.sort(), ['boots', 'casual_cloak_hooded_drape', 'casual_pants']);
  assert.deepEqual(plain.dyes, { casual_pants: DYE_COLORS.DarkBrown, casual_cloak_hooded_drape: DYE_COLORS.Green, boots: DYE_COLORS.Blue });
  slots[EQUIP_SLOTS.Head] = piece(107, { material: ARMOR_MATERIAL.Steel });
  slots[EQUIP_SLOTS.ChestArmor] = piece(102, { material: ARMOR_MATERIAL.Steel });
  const armoured = wornLook(slots, drawn);
  assert.ok(armoured.gear.includes('helm_steel') && armoured.gear.includes('face_steel') && !armoured.gear.includes('face'),
    'the helm, the face painted in its shade');
  assert.ok(armoured.gear.includes('casual_cloak_plated') && !armoured.gear.some((g) => g.includes('hooded')),
    'the cloak over the armour, its hood down under the helm');
  assert.ok(armoured.gear.includes('under_steel'), 'nothing over the chest: the padding under the plate');
  slots[EQUIP_SLOTS.ChestClothes] = piece(167, { variant: 4, dye: DYE_COLORS.White });
  const shirted = wornLook(slots, drawn);
  assert.ok(shirted.gear.includes('shirt_long_v') && !shirted.gear.includes('under_steel'), 'a shirt under the plate instead');
  assert.equal(wornLook([], drawn).gear.length, 0);
});

test('FW4b: a raised hood paints the face deep in its shade, as Daggerfall\'s hooded faces; a helm lays it down and paints the helm\'s', () => {
  const drawn = Object.fromEntries(['face_hooded', 'face_steel', 'helm_steel', 'casual_cloak_drape', 'casual_cloak_hooded_drape',
    'plain_robes_hooded', 'plain_robes_hooded_drape', 'plain_robes', 'formal_cloak_hooded_drape'].map((n) => [n, ['idle']]));
  const slots = [];
  slots[EQUIP_SLOTS.Cloak1] = piece(154, { variant: 2, dye: DYE_COLORS.Green });
  assert.deepEqual(wornLook(slots, drawn).gear.sort(), ['casual_cloak_hooded_drape', 'face_hooded']);
  assert.ok(!('face_hooded' in wornLook(slots, drawn).dyes), 'the face keeps its own colours');
  slots[EQUIP_SLOTS.Cloak1] = piece(155, { variant: 1 });
  assert.ok(wornLook(slots, drawn).gear.includes('face_hooded'), 'a hood of fur too');
  slots[EQUIP_SLOTS.Cloak1] = piece(154, { variant: 0 });
  assert.deepEqual(wornLook(slots, drawn).gear, ['casual_cloak_drape'], 'no hood: no shade');
  delete slots[EQUIP_SLOTS.Cloak1];
  slots[EQUIP_SLOTS.ChestClothes] = piece(163, { variant: 0, dye: DYE_COLORS.Aquamarine });
  assert.deepEqual(wornLook(slots, drawn).gear.sort(), ['face_hooded', 'plain_robes_hooded', 'plain_robes_hooded_drape']);
  slots[EQUIP_SLOTS.Head] = piece(107, { material: ARMOR_MATERIAL.Steel });
  const helmed = wornLook(slots, drawn).gear;
  assert.ok(helmed.includes('face_steel') && !helmed.includes('face_hooded') && helmed.includes('plain_robes'), 'under a helm: its hood down');
  assert.ok(!wornLook(slots, { plain_robes_hooded: ['idle'] }).gear.includes('face_hooded'), 'only a layer the body has');
});

test('FW5: a cloak over a skirt to the ankles hangs clear of it where the body has that layer, and over armour clear of both', () => {
  const worn = new Set(Object.values(GARMENTS_OF_TEMPLATE).flat().flatMap((v) => v.split(' ')));
  for (const g of FULL_SKIRT) assert.ok(worn.has(g), `${g} is a garment a template wears`);
  const drawn = Object.fromEntries(['day_gown', 'day_gown_drape', 'casual_cloak_drape', 'casual_cloak_skirted',
    'casual_cloak_plated', 'cuirass_steel'].map((n) => [n, ['idle']]));
  const slots = [];
  slots[EQUIP_SLOTS.ChestClothes] = piece(196, { dye: DYE_COLORS.Blue });
  slots[EQUIP_SLOTS.Cloak1] = piece(191, { variant: 0, dye: DYE_COLORS.DarkBrown });
  const gowned = wornLook(slots, drawn);
  assert.deepEqual(gowned.gear.sort(), ['casual_cloak_skirted', 'day_gown', 'day_gown_drape']);
  assert.equal(gowned.dyes.casual_cloak_skirted, DYE_COLORS.DarkBrown);
  delete drawn.casual_cloak_skirted;
  assert.ok(wornLook(slots, drawn).gear.includes('casual_cloak_drape'), 'no such layer drawn: its plain drape');
  slots[EQUIP_SLOTS.ChestArmor] = piece(102, { material: ARMOR_MATERIAL.Steel });
  assert.ok(wornLook(slots, drawn).gear.includes('casual_cloak_plated'), 'over armour: hung over the armour');
  drawn.casual_cloak_plated_skirted = ['idle'];
  assert.ok(wornLook(slots, drawn).gear.includes('casual_cloak_plated_skirted'), 'over armour and a gown: clear of both');
});

test('FW5b: a skirt to the ankles keeps its own fitted drape over armour, not the boxy one hung clear of every set; the greaves under it are not drawn, nor their padding', () => {
  const drawn = Object.fromEntries(['long_skirt', 'long_skirt_drape', 'long_skirt_plated', 'casual_pants', 'casual_pants_plated',
    'cuirass_chain', 'greaves_chain', 'boots_leather', 'under_chain', 'shirt_long_v'].map((n) => [n, ['idle']]));
  const slots = [];
  slots[EQUIP_SLOTS.LegsClothes] = piece(212, { variant: 0, dye: DYE_COLORS.Blue });   // a long skirt
  slots[EQUIP_SLOTS.ChestArmor] = piece(102, { material: ARMOR_MATERIAL.Chain });
  slots[EQUIP_SLOTS.LegsArmor] = piece(104, { material: ARMOR_MATERIAL.Chain });
  slots[EQUIP_SLOTS.Feet] = piece(108, { material: ARMOR_MATERIAL.Leather });
  const skirted = wornLook(slots, drawn);
  assert.ok(skirted.gear.includes('long_skirt_drape') && !skirted.gear.includes('long_skirt_plated'), 'its own drape');
  assert.ok(!skirted.gear.includes('greaves_chain'), 'the greaves hidden under it');
  assert.ok(skirted.gear.includes('cuirass_chain') && skirted.gear.includes('boots_leather'), 'the rest of the armour worn');
  delete slots[EQUIP_SLOTS.ChestArmor];
  assert.ok(!wornLook(slots, drawn).gear.includes('under_chain'), 'no padding for greaves it hides');
  slots[EQUIP_SLOTS.LegsClothes] = piece(151, { dye: DYE_COLORS.Blue });
  const trousered = wornLook(slots, drawn);
  assert.ok(trousered.gear.includes('greaves_chain'), 'trousers: the greaves over them');
});

test('FW6: no class gear is named as a wardrobe layer, so neither set\'s strips overwrite the other\'s; a class look wears garments and sets\' pieces, never Daggerfall\'s outfit', () => {
  const wardrobe = new Set([...WARDROBE].flatMap((g) => [g, `${g}_drape`, `${g}_plated`, `${g}_skirted`]));
  const layersPy = readFileSync(join(root, 'tools/sprite-forge/layers.py'), 'utf8');
  const bodies = layersPy.slice(layersPy.indexOf('BODIES = {'), layersPy.indexOf('\n}\n', layersPy.indexOf('BODIES = {')));
  const classGear = new Set([...bodies.matchAll(/'([a-z_]+)': \[/g)].map((m) => m[1]));
  assert.ok(classGear.has('cuirass') && classGear.has('top'), 'the outfits\' gear groups read');
  for (const g of classGear) assert.ok(!wardrobe.has(g), `${g} is a class layer, not a garment's`);
  const shells = new Set(['face', 'hood', 'face_hooded', 'spark']);   // the bare body's own, and the spell's light
  const armour = /^(face|helm|cuirass|pauldrons|gauntlets|greaves|boots|under)_[a-z]+$/;   // a set's piece (armour.py)
  for (const [num, look] of Object.entries(LOOKS.looks)) {
    for (const g of look.gear) {
      assert.ok(shells.has(g) || wardrobe.has(g) || armour.test(g), `${num}: ${g} is a garment or a set's piece`);
      assert.ok(!classGear.has(g), `${num}: ${g} is Daggerfall's outfit, which no class look wears`);
    }
  }
  assert.ok(LOOKS.looks['486'].gear.includes('plain_robes_hooded'), 'the mage wears the wardrobe\'s hooded robe');
});

test('FW7: each armour layer and its padding take its set\'s metal dye; leather\'s and chain\'s steel\'s band', () => {
  assert.equal(metalDye('daedric'), DYE_COLORS.Daedric);
  assert.equal(metalDye('elven'), DYE_COLORS.Elven);
  assert.equal(metalDye('silver'), DYE_COLORS.Silver);
  assert.equal(metalDye('leather'), DYE_COLORS.Steel);
  assert.equal(metalDye('chain'), DYE_COLORS.Steel);
  const drawn = Object.fromEntries(['cuirass_ebony', 'helm_dwarven', 'under_ebony', 'greaves_chain'].map((n) => [n, ['idle']]));
  const slots = [];
  slots[EQUIP_SLOTS.ChestArmor] = piece(102, { material: ARMOR_MATERIAL.Ebony });
  slots[EQUIP_SLOTS.Head] = piece(107, { material: ARMOR_MATERIAL.Dwarven });
  slots[EQUIP_SLOTS.LegsArmor] = piece(104, { material: ARMOR_MATERIAL.Chain });
  const { dyes } = wornLook(slots, drawn);
  assert.deepEqual(dyes, { cuirass_ebony: DYE_COLORS.Ebony, helm_dwarven: DYE_COLORS.Dwarven, under_ebony: DYE_COLORS.Ebony,
    greaves_chain: DYE_COLORS.Steel });
});

test('FW8: the right hand\'s weapon worn on the body - a sword or a dagger sheathed, its sheath empty while drawn (each metal\'s own dagger); an axe or the metal\'s own staff while sheathed; the metal\'s own bow and its quiver; none for a mace - each layer drawn on both bodies', () => {
  const weapons = items.filter((t) => t.index >= 113 && t.index <= 130).map((t) => t.index);
  assert.equal(weapons.length, 18);
  for (const t of [124, 125, 126]) assert.equal(SHEATH_OF_TEMPLATE[t], undefined, `${t}: no worn layer`);
  const want = { sword: [1, 1], greatsword: [1, 1], dagger: [1, 1], axe: [1, 0], staff: [1, 0], bow: [2, 1] };
  for (const body of ['male', 'female']) {
    const drawn = LOOKS.bodies[body].layers;
    for (const t of weapons) {
      const kind = SHEATH_OF_TEMPLATE[t];
      for (let material = 0; material < 10; material++) {
        for (const out of [false, true]) {
          const got = sheathOf(piece(t, { material }), out, drawn);
          assert.equal(got.length, kind ? want[kind][out ? 1 : 0] : 0, `${body} ${t} ${material} ${out}: ${got}`);
        }
      }
    }
  }
  const drawn = LOOKS.bodies.male.layers;
  assert.deepEqual(sheathOf(piece(113, { material: 1 }), false, drawn), ['sheath_dagger_steel']);
  assert.deepEqual(sheathOf(piece(113, { material: 1 }), true, drawn), ['scabbard_dagger_steel']);
  assert.deepEqual(sheathOf(piece(114, { material: 2 }), false, drawn), ['sheath_dagger_silver'], 'a tanto too');
  assert.deepEqual(sheathOf(piece(115, { material: 9 }), false, drawn), ['sheath_staff_daedric']);
  assert.deepEqual(sheathOf(piece(129, { material: 7 }), false, drawn), ['sheath_bow_short_ebony', 'quiver']);
  assert.deepEqual(sheathOf(piece(129, { material: 7 }), true, drawn), ['quiver'], 'the bow in the hand: its quiver stays');
  const slots = [];
  slots[EQUIP_SLOTS.LegsClothes] = piece(151, { dye: DYE_COLORS.DarkBrown });
  slots[EQUIP_SLOTS.RightHand] = piece(130, { material: 9 });
  const look = wornLook(slots, drawn);
  assert.deepEqual(look.gear.sort(), ['casual_pants', 'quiver', 'sheath_bow_long_daedric']);
  assert.equal(look.dyes.sheath_bow_long_daedric, forgeBowDye('bow_long_daedric'), 'dyed as the bow in the hand');
  assert.ok(!('quiver' in look.dyes), 'the quiver keeps its own colours');
  slots[EQUIP_SLOTS.RightHand] = piece(115, { material: 4 });
  assert.equal(wornLook(slots, drawn).dyes.sheath_staff_dwarven, forgeStaffDye('staff_dwarven'));
  slots[EQUIP_SLOTS.RightHand] = piece(120, { material: 0 });
  assert.deepEqual(wornLook(slots, drawn, true).gear.sort(), ['casual_pants', 'scabbard_sword']);
  assert.deepEqual(wornLook(slots, { casual_pants: ['idle'] }).gear, ['casual_pants'], 'only a layer the body has');
});

test('FW9: the left hand\'s blade or Pistolet worn at the right hip, sheathed or its sheath empty; a gun\'s holster and the Thunderlock\'s sling in its finish; nothing else in the left', () => {
  const names = ['sheath_sword_l', 'scabbard_sword_l', 'sheath_dagger_iron_l', 'scabbard_dagger_iron_l', 'sheath_pistolet',
    'sheath_pistolet_gilded', 'scabbard_pistolet', 'sheath_pistolet_l', 'sheath_pistolet_gilded_l', 'scabbard_pistolet_l',
    'sheath_thunderlock', 'sheath_thunderlock_gilded', 'scabbard_sword', 'sheath_sword', 'sheath_axe', 'sheath_greatsword'];
  const drawn = Object.fromEntries(names.map((n) => [n, ['idle']]));
  const gilded = { rarity: 'gilded' };
  assert.equal(SHEATH_OF_TEMPLATE[560], 'thunderlock');
  assert.equal(SHEATH_OF_TEMPLATE[562], 'pistolet');
  assert.deepEqual(sheathOf(piece(120, { material: 1 }), false, drawn, true), ['sheath_sword_l']);
  assert.deepEqual(sheathOf(piece(120, { material: 1 }), true, drawn, true), ['scabbard_sword_l']);
  assert.deepEqual(sheathOf(piece(113, { material: 0 }), false, drawn, true), ['sheath_dagger_iron_l']);
  assert.deepEqual(sheathOf(piece(113, { material: 0 }), true, drawn, true), ['scabbard_dagger_iron_l']);
  for (const t of [127, 124, 115, 129, 560]) assert.deepEqual(sheathOf(piece(t, { material: 1 }), false, drawn, true), [], `${t}: none in the left`);
  assert.deepEqual(sheathOf(piece(562), false, drawn), ['sheath_pistolet']);
  assert.deepEqual(sheathOf(piece(562, gilded), false, drawn), ['sheath_pistolet_gilded'], 'the Sovereign\'s gold');
  assert.deepEqual(sheathOf(piece(562, gilded), true, drawn), ['scabbard_pistolet'], 'drawn: its holster, one for either finish');
  assert.deepEqual(sheathOf(piece(562, gilded), false, drawn, true), ['sheath_pistolet_gilded_l']);
  assert.deepEqual(sheathOf(piece(562), true, drawn, true), ['scabbard_pistolet_l']);
  assert.deepEqual(sheathOf(piece(560, gilded), false, drawn), ['sheath_thunderlock_gilded'], 'the Hourlock slung');
  assert.deepEqual(sheathOf(piece(560), true, drawn), [], 'drawn: nothing on the back');
  const slots = [];
  slots[EQUIP_SLOTS.RightHand] = piece(120, { material: 1 });
  slots[EQUIP_SLOTS.LeftHand] = piece(562);
  assert.deepEqual(wornLook(slots, drawn, true).gear, ['scabbard_sword', 'scabbard_pistolet_l'], 'both drawn: both empty');
  assert.deepEqual(wornLook(slots, drawn, true, false).gear, ['scabbard_sword', 'sheath_pistolet_l'], 'the left kept holstered');
  assert.deepEqual(wornLook(slots, drawn).gear, ['sheath_sword', 'sheath_pistolet_l'], 'each at the other hip');
  assert.deepEqual(wornLook(slots, { scabbard_sword: ['idle'] }, true).gear, ['scabbard_sword'], 'only a layer the body has');
  slots[EQUIP_SLOTS.LeftHand] = piece(109);
  assert.deepEqual(wornLook(slots, drawn, true).gear, ['scabbard_sword'], 'a shield is worn as a shield');
});

// A strip rendered before every garment took its dye keeps fixed colours the dye never reaches: in the game a boot or
// a vest changes colour as its wearer swings. So a cloth layer is about as grey in every animation as in its walk,
// which every layer is drawn in. A garment of gilt and cloth (an eodoric's apron and its lining) shows more or less
// of each as it turns, so only a layer whose walk is mostly grey is held to it.
test('FW10: a cloth layer is drawn in the dye\'s grey in every animation as in its walk, on each body (mutant: one strip in fixed colours)', () => {
  const metal = new Set(LOOKS.metal);
  /** The share of a strip's drawn texels that are grey, which the game dyes; null where it draws none. */
  const greyShare = (body, layer, anim) => {
    const { data } = readPng(readFileSync(join(root, 'public/art/studio/forge/layers', body, `${layer}_${anim}.png`)));
    let drawn = 0, grey = 0;
    for (let i = 0; i < data.length; i += 4) {
      if (!data[i + 3]) continue;
      drawn++;
      if (data[i] === data[i + 1] && data[i + 1] === data[i + 2]) grey++;
    }
    return drawn ? grey / drawn : null;
  };
  let layers = 0;
  for (const [body, { layers: drawn }] of Object.entries(LOOKS.bodies)) {
    for (const layer of LOOKS.dye) {
      if (metal.has(layer) || !drawn[layer]?.includes('walk')) continue;
      const walk = greyShare(body, layer, 'walk');
      if (walk == null || walk < 0.5) continue;   // mostly in its own colours: gilt armbands, an eodoric's collar
      layers++;
      for (const anim of drawn[layer]) {
        const s = greyShare(body, layer, anim);
        if (s == null) continue;
        assert.ok(s >= walk / 2, `${body} ${layer} ${anim}: ${Math.round(s * 100)}% grey, its walk ${Math.round(walk * 100)}%`);
      }
    }
  }
  assert.ok(layers > 200, `every body's cloth layers read (${layers})`);
});
