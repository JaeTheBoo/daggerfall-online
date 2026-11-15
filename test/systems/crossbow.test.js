// The crossbow and its bolts, pinned as the game asks about them: the producer's mint and its six metals, the equip law
// and the pair, the machine's cadence, the art the loader cuts from the owner's frames, the pictures, the bolts a shot
// leaves, the shelf and the loot roll, the item law and the layered body.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import {
  CROSSBOW_TEMPLATE, BOLT_TEMPLATE, CROSSBOW_TEMPLATES, CROSSBOW_DAMAGE, CROSSBOW_SKILL, CROSSBOW_METALS, createCrossbow,
  createBolts, isCrossbow, isBolt, CROSSBOW_ICON_FILES, CROSSBOW_ART_JOBS, crossbowImageRecord, installCrossbowIcons,
  CROSSBOW_PAPERDOLL_OFFSET, crossbowArtRecord,
} from '../../src/systems/crossbow.js';
import { crossbowMetal, CROSSBOW_SPAN } from '../../src/characters/crossbowIds.js';
import { ammoTemplateFor, isGunTemplate } from '../../src/characters/thunderlockIds.js';
import { weaponMinDamage, weaponMaxDamage, weaponSkillUsed, equipSoundFor, WEAPONS } from '../../src/characters/weapons.js';
import { SKILLS } from '../../src/systems/skills.js';
import { SOUND } from '../../src/systems/soundClips.js';
import { getItemHands, ITEM_HANDS, equipItem } from '../../src/systems/equip.js';
import { weaponTypeForItem, WEAPON_TYPES, isGunType, isCrossbowType, isShooterType, getWeaponAnims, CROSSBOW_ANIMS, plainWeaponType } from '../../src/combat/fpsWeapon.js';
import { HANDS_MODE, DUAL_GUN_TYPES, handsModeOf } from '../../src/combat/twoHands/handsLaw.js';
import { PlayerWeapon, handDesc } from '../../src/combat/playerWeapon.js';
import { createPistolet } from '../../src/systems/pistolet.js';
import { CROSSBOW_FEEL, CROSSBOW_STRIP, CROSSBOW_SFX, crossbowStripFile } from '../../src/combat/crossbowFeel.js';
import { crossbowFrames, loadCrossbowArt } from '../../src/combat/crossbowArt.js';
import { createPistolLane } from '../../src/combat/gun/pistolLane.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { customItemsForGroup, inventoryItemImage } from '../../src/systems/item/itemTemplates.js';
import { spendAmmoFor, ammoCountFor } from '../../src/systems/inventory.js';
import { boltShot, stickArrow, STUCK_BOLT_LABEL, STUCK_ARROW_LABEL } from '../../src/combat/arrowFlight.js';
import { shopBoltStack, shopArrowStack, SHOP_BOLTS_MAX, stockShopShelf } from '../../src/systems/shopStock.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { arrowCountLabel } from '../../src/ui/hud/hud.js';
import { QUIVER_TEMPLATES } from '../../src/systems/arena/arenaQuiver.js';
import { itemFindings, templateGroups, ITEM_LAW_VERSION } from '../../src/systems/item/itemLaw.js';
import { itemMakerFilter, TAB_PAGES } from '../../src/ui/item/itemMakerWindow.js';
import { applyEnchantments } from '../../src/systems/enchanting.js';
import { enchantmentSettings } from '../../src/systems/enchantmentCatalogue.js';
import { layeredWeaponOf, isGunCode } from '../../src/player/eyeOfTheBeholder/layeredWeapon.js';
import { PSEUDO_ARCHIVES } from '../../src/world/eliteGates/pseudoArchives.js';
import { readPng } from '../../tools/pngIO.mjs';
import { contentBox } from '../../src/combat/gun/gunSheet.js';

const png = (f) => readPng(readFileSync(f));
const METALS = ['iron', 'steel', 'silver', 'elven', 'dwarven', 'mithril'];

test('the item: one-handed, Archery, its own span and bolts, a common weapon - not a gun', () => {
  assert.deepEqual([CROSSBOW_TEMPLATE, BOLT_TEMPLATE], [564, 565]);
  const [bow, bolt] = CROSSBOW_TEMPLATES;
  assert.deepEqual([bow.name, bow.isOneHanded, bow.rarity], ['Crossbow', true, 1]);
  assert.deepEqual([bolt.name, bolt.stackable, bolt.hasNoEncumbrance], ['Crossbow Bolt', true, true]);
  const it = createCrossbow();
  assert.ok(isCrossbow(it) && !isGunTemplate(it.templateIndex), 'never a gun: no orb, no pellet');
  assert.deepEqual([weaponMinDamage(564), weaponMaxDamage(564)], [CROSSBOW_SPAN.min, CROSSBOW_SPAN.max]);
  assert.equal(CROSSBOW_DAMAGE, CROSSBOW_SPAN);
  assert.equal(weaponSkillUsed(564), SKILLS.Archery);
  assert.equal(CROSSBOW_SKILL, SKILLS.Archery);
  assert.equal(ammoTemplateFor(it), BOLT_TEMPLATE, 'it spends bolts');
  assert.equal(getItemHands(it), ITEM_HANDS.Either);
  assert.equal(equipSoundFor(it), SOUND.EquipBow, 'drawn as a bow is');
  const b = createBolts(30);
  assert.deepEqual([b.templateIndex, b.stackCount, b.material, isBolt(b)], [565, 30, 0, true]);
});

test('six metals as the owner made them: a finer one asked for is its finest, every mint clamps', () => {
  assert.deepEqual(Object.values(CROSSBOW_METALS), [0, 1, 2, 3, 4, 5]);
  for (const m of [0, 1, 2, 3, 4, 5]) assert.equal(createCrossbow({ material: m }).material, m);
  for (const m of [6, 7, 8, 9]) assert.equal(crossbowMetal(m), 5, `${m} is made as Mithril`);
  for (const m of [6, 7, 8, 9]) {
    assert.equal(crossbowStripFile(m), 'art/crossbow/crossbow-mithril.png', `${m}: first person draws the Mithril, as the icon does`);
    assert.equal(crossbowArtRecord(m, 0), crossbowArtRecord(5, 0), `${m}: the icon's record is the Mithril's`);
  }
  assert.equal(createWeapon(564, 9).material, 5, 'the loot roll’s mint');
  assert.equal(createCrossbow({ material: 7 }).material, 5);
  const finer = createCrossbow({ material: 5 }), plain = createCrossbow({ material: 0 });
  assert.ok(finer.value > plain.value, 'priced by its metal');
});

test('the bolts are minted as the arrow’s arm mints arrows: a stack, no metal, never enchanted', () => {
  const b = createWeapon(BOLT_TEMPLATE, 7, () => 0.5);
  assert.deepEqual([b.templateIndex, b.material, b.stackCount, b.currentCondition], [565, 0, 11, 0]);
  assert.ok(customItemsForGroup('Weapons').includes(564) && customItemsForGroup('Weapons').includes(565), 'on the shelves and in the random weapon roll');
});

test('the weapon type: Crossbow 21 and its enchanted 22, its own seven frames, a shooter but no gun', () => {
  const it = createCrossbow();
  assert.equal(weaponTypeForItem(it), WEAPON_TYPES.Crossbow);
  assert.deepEqual([WEAPON_TYPES.Crossbow, WEAPON_TYPES.Crossbow_Magic], [21, 22]);
  assert.equal(plainWeaponType(WEAPON_TYPES.Crossbow_Magic), WEAPON_TYPES.Crossbow);
  assert.equal(getWeaponAnims(WEAPON_TYPES.Crossbow), CROSSBOW_ANIMS);
  assert.deepEqual(CROSSBOW_ANIMS.map((a) => a.NumFrames), [1, 7, 7, 7, 7, 7, 7]);
  assert.ok(isCrossbowType(21) && isCrossbowType(22) && !isCrossbowType(19));
  assert.ok(isShooterType(21) && isShooterType(19) && isShooterType(17) && !isShooterType(14));
  assert.ok(!isGunType(21) && !isGunType(22));
});

test('the pair’s law: two crossbows are a pair; a crossbow and a Pistolet are not', () => {
  assert.deepEqual([...DUAL_GUN_TYPES], [19, 20, 21, 22]);
  const c = () => handDesc(createCrossbow());
  assert.equal(handsModeOf({ right: c(), left: c() }), HANDS_MODE.Dual);
  assert.equal(handsModeOf({ right: c(), left: handDesc(createPistolet()) }), HANDS_MODE.Single, 'two shooters of two kinds');
  const e = { isPlayer: true, items: [], stats: { strength: 50, agility: 50 } };
  const a = createCrossbow(), b = createCrossbow();
  e.items.push(a, b, createBolts(10));
  equipItem(e, a); equipItem(e, b);
  const worn = Object.values(e.equip?.slots ?? {}).filter((v) => v && isCrossbow(v));
  assert.equal(new Set(worn.map((v) => v.equipSlot)).size, 2, 'one in each hand');
});

/** A rig-less player weapon holding `right` and `left`, its machine stepped at 60fps. */
function pairWeapon(right, left) {
  const pw = new PlayerWeapon();
  pw.currentRightHandWeapon = right; pw.currentLeftHandWeapon = left; pw.usingRightHand = true;
  pw.applyWeapon();
  return pw;
}
const runFor = (pw, s, each = null) => { for (let t = 0; t < s; t += 1 / 60) { each?.(); pw.update(1 / 60); } };
const shotsOf = (pw, s) => { const out = []; runFor(pw, s, () => { if (pw.machine.state === 'Idle' && pw._attack('StrikeDown')) out.push([pw.machine.now, pw.strike.hand]); }); return out; };

test('the machine: a second from the loose to the bolt laid, the rest held, then the next - a pair takes turns, hand by hand', () => {
  const one = pairWeapon(createCrossbow(), null);
  const cycle = CROSSBOW_FEEL.frames / CROSSBOW_FEEL.fps + CROSSBOW_FEEL.reloadMs / 1000;
  const solo = shotsOf(one, 6);
  assert.equal(one.pistols?.kind, 'crossbow', 'on the pistol lane, its own kind');
  assert.equal(one.machine.ranged, true);
  assert.ok(Math.abs(solo[1][0] - solo[0][0] - cycle) < 0.05, `one crossbow: a shot every ${cycle}s`);
  const pair = pairWeapon(createCrossbow(), createCrossbow());
  assert.ok(pair.gunPair);
  const shots = shotsOf(pair, 6);
  assert.deepEqual(shots.slice(0, 4).map((s) => s[1]), ['R', 'L', 'R', 'L']);
  assert.ok(shots.length > solo.length * 1.5, `a pair looses more (${shots.length} against ${solo.length})`);
});

test('its feel: no flash, no light, Daggerfall’s own clips, its frames lower it themselves', () => {
  assert.deepEqual([CROSSBOW_FEEL.flashLight, CROSSBOW_FEEL.flashGain, CROSSBOW_FEEL.flashRange], [0, 0, 0]);
  assert.deepEqual([...CROSSBOW_FEEL.hiddenTarget], [0, 0]);
  assert.deepEqual({ ...CROSSBOW_SFX }, { fire: SOUND.ArrowShoot, open: SOUND.EquipBow, close: SOUND.EquipShortBlade });
  assert.equal(CROSSBOW_FEEL.frames, CROSSBOW_STRIP.frames);
});

test('the first-person art: every metal’s strip, the owner’s frame unchanged in each cell, the stock carried past its edges', () => {
  const pack = { x: 0, y: 0 };
  for (const [i, m] of METALS.entries()) {
    const file = `public/${crossbowStripFile(i)}`;
    assert.ok(file.endsWith(`crossbow-${m}.png`) && existsSync(file), file);
    const strip = png(file);
    assert.deepEqual([strip.width, strip.height], [CROSSBOW_STRIP.cellW * CROSSBOW_STRIP.frames, CROSSBOW_STRIP.cellH]);
    const r = crossbowFrames(strip);
    assert.equal(r.frames.length, 7);
    // the anchor is the rest frame's own box, inside the owner's frame; the union reaches past it (the overscan)
    assert.ok(r.anchor.x + r.anchor.w <= CROSSBOW_STRIP.frameW && r.anchor.y + r.anchor.h <= CROSSBOW_STRIP.frameH, m);
    assert.ok(r.union.x + r.union.w > CROSSBOW_STRIP.frameW && r.union.y + r.union.h > CROSSBOW_STRIP.frameH, `${m}: the stock runs on`);
    assert.ok(r.muzzle.x > 0 && r.muzzle.x < 1 && r.muzzle.y > 0 && r.muzzle.y < 1, `${m}: the bolt's head on the picture`);
    // 1-bit: what is drawn is opaque or nothing
    for (const f of r.frames) for (let p = 3; p < f.data.length; p += 4) assert.ok(f.data[p] === 0 || f.data[p] === 255);
    pack.x = Math.max(pack.x, r.union.w); pack.y = Math.max(pack.y, r.union.h);
  }
  assert.ok(pack.x <= CROSSBOW_STRIP.cellW && pack.y <= CROSSBOW_STRIP.cellH);
});

test('the loader answers the Pistolet’s shape: idle and cycle records at the anchor’s size, a metal apiece', async () => {
  const uploads = [];
  const renderer = { uploadTexture: (_k, key) => (uploads.push(key), key) };
  const art = await loadCrossbowArt(renderer, { material: 4, fetch: async (f) => readFileSync(`public/${f}`), decode: async (b) => readPng(b) });
  assert.equal(art.weaponType, WEAPON_TYPES.Crossbow);
  assert.equal(art.records[0].frames.length, 1);
  assert.equal(art.records[1].frames.length, 7);
  assert.ok(uploads.every((k) => k.includes('crossbow-dwarven')), 'the Dwarven strip');
  assert.equal(art.pose.widthPct, art.anchor.w / 320);
  const magic = await loadCrossbowArt(renderer, { material: 4, magic: true, fetch: async (f) => readFileSync(`public/${f}`), decode: async (b) => readPng(b) });
  assert.equal(magic.weaponType, WEAPON_TYPES.Crossbow_Magic);
});

test('the pictures: a metal’s icon in a list, a fist-gapped picture on each hand of the doll, the bolt’s own', async () => {
  for (const { file } of CROSSBOW_ICON_FILES) assert.ok(existsSync(`public/art/${file}`), file);
  assert.equal(CROSSBOW_ICON_FILES.length, METALS.length * 3 + 1);
  const dwarven = createCrossbow({ material: 4 });
  assert.equal(crossbowImageRecord(dwarven, false), 4 * 3 + CROSSBOW_ART_JOBS.icon);
  assert.equal(crossbowImageRecord(dwarven, true), 4 * 3 + CROSSBOW_ART_JOBS.doll);
  assert.equal(crossbowImageRecord({ ...dwarven, equipSlot: 21 }, true), 4 * 3 + CROSSBOW_ART_JOBS.dollLeft, 'the left hand’s');
  // a stand-in answers every dye with itself (systems/textureReplacement.js standInDye): its own colours, undyed
  const at = (img) => [img.archive, img.record];
  assert.deepEqual(at(inventoryItemImage(dwarven)), [564, 12]);
  assert.deepEqual(at(inventoryItemImage(createBolts(5))), [565, 0]);
  // each doll picture's left half and right half mirror the other hand's
  for (const m of METALS) {
    const r = png(`public/art/crossbow/crossbow-doll-${m}.png`), l = png(`public/art/crossbow/crossbow-doll-left-${m}.png`);
    assert.deepEqual([r.width, r.height], [l.width, l.height]);
    const w = r.width;
    for (let y = 0; y < r.height; y++) for (let x = 0; x < w; x++) assert.equal(r.data[(y * w + x) * 4 + 3], l.data[(y * w + (w - 1 - x)) * 4 + 3]);
  }
  assert.ok(CROSSBOW_PAPERDOLL_OFFSET.right.x < CROSSBOW_PAPERDOLL_OFFSET.left.x, 'the right hand on the picture’s left');
  const fetched = [];
  const n = await installCrossbowIcons({ fetchBytes: async (f) => (fetched.push(f), new Uint8Array()) });
  assert.ok(n >= 0);
  for (const id of [564, 565]) assert.ok(PSEUDO_ARCHIVES.some((r) => r.from <= id && id <= r.to), `${id} registered`);
});

test('a crossbow’s shot spends a bolt and leaves one - in a foe’s pack or stuck where it struck; a bow’s still leaves arrows', () => {
  const xb = createCrossbow();
  const pack = [createBolts(3)];
  assert.ok(spendAmmoFor(pack, xb));
  assert.equal(ammoCountFor(pack, xb), 2);
  assert.ok(boltShot(xb) && !boltShot(createWeapon(WEAPONS.Long_Bow, 0)));
  const piles = [];
  const loot = { seedPile: (items) => { const p = { items, owner: null }; piles.push(p); return p; }, removePile() {}, _piles: piles };
  const bolt = stickArrow(loot, [0, 1, 0], [0, 0, 1], { weapon: xb });
  assert.deepEqual(bolt.items.map((it) => it.templateIndex), [565]);
  assert.equal(bolt.label, STUCK_BOLT_LABEL);
  const arrow = stickArrow(loot, [0, 1, 0], [0, 0, 1]);
  assert.deepEqual([arrow.items[0].templateIndex, arrow.label], [131, STUCK_ARROW_LABEL]);
});

test('the counter carries bolts as it carries arrows, at half the stack; the bout’s quiver counts them', () => {
  assert.equal(SHOP_BOLTS_MAX, 50);
  assert.equal(shopBoltStack(BUILDING_TYPES.WeaponSmith, 20), 50);
  assert.equal(shopBoltStack(BUILDING_TYPES.WeaponSmith, 1), 25);
  assert.ok(shopBoltStack(BUILDING_TYPES.PawnShop, 20) > 0 && shopBoltStack(BUILDING_TYPES.PawnShop, 20) < shopArrowStack(BUILDING_TYPES.PawnShop, 20));
  assert.ok(QUIVER_TEMPLATES.includes(BOLT_TEMPLATE));
});

test('a shelf’s custom-items roll that draws the bolts mints a stack, as the arrow’s arm does', () => {
  for (const r of [0.3, 0.5]) {
    const shelf = stockShopShelf({ buildingType: BUILDING_TYPES.WeaponSmith, quality: 21 }, { level: 1 }, { rolls: () => r, shelfIndex: 1 });
    const stack = (t) => shelf.find((it) => it.templateIndex === t)?.stackCount;
    assert.equal(stack(BOLT_TEMPLATE), 1 + Math.floor(r * 20), `the roll's stack at ${r}, never a single bolt`);
    assert.equal(stack(BOLT_TEMPLATE), stack(131), 'the arrows’ stack by the same roll');
  }
});

test('the HUD’s counter shows the bolts while a crossbow is drawn, in either hand', () => {
  const xb = { ...createCrossbow(), equipSlot: 21 };
  const e = { equip: { slots: { 21: xb } }, items: [xb, createBolts(17)] };
  assert.deepEqual(arrowCountLabel(e, false, { enabled: true, leftHand: false })?.text, '17');
  assert.equal(arrowCountLabel(e, true, { enabled: true, leftHand: false }), null, 'sheathed, nothing');
});

test('the item law knows both, in the Weapons group', () => {
  assert.deepEqual(templateGroups(564), ['Weapons']);
  assert.deepEqual(templateGroups(565), ['Weapons']);
  assert.deepEqual(itemFindings(createCrossbow({ material: 3 })), []);
  assert.deepEqual(itemFindings(createBolts(40)), []);
});

test('the item maker refuses the bolts as it does the Arrow, in its window and in the law (law 17); the crossbow it takes', () => {
  const listed = (item) => TAB_PAGES.filter((tab) => itemMakerFilter(item, tab));
  assert.deepEqual(listed(createBolts(5)), [], 'never on the list');
  assert.deepEqual(listed(createWeapon(131, 0, () => 0)), [], 'nor the Arrow');
  assert.deepEqual(listed(createCrossbow({ material: 2 })), ['WeaponsAndArmor'], 'the crossbow is a weapon the maker takes');
  assert.deepEqual(listed({ ...createBolts(5), name: 'Renamed' }), [], 'by its template, not its name');
  const feather = enchantmentSettings('FeatherWeight', -1);
  assert.equal(ITEM_LAW_VERSION, 17);
  assert.deepEqual(itemFindings(applyEnchantments(createBolts(5), [feather])), ['enchantments'], 'a maker\'s row on a bolt is a finding');
  assert.deepEqual(itemFindings(applyEnchantments(createCrossbow({ material: 2 }), [feather])), [], 'on the crossbow it is lawful');
});

test('the layered body holds it as it holds a gun - drawn as its own shape, loosed from the hip', () => {
  assert.equal(layeredWeaponOf(createCrossbow({ material: 3 })), 'xb3');
  assert.ok(isGunCode('xb3'));
});

test('a pair draws each crossbow from its own strip - smaller, and in its own half through the whole cycle; one alone draws the one crossbow at the corner', async () => {
  const renderer = { uploadTexture: (_k, key, img) => ({ key, img }) };
  const canvas = { width: 1280, height: 800 };
  for (const material of [0, 1, 2, 3, 4, 5]) {
    const art = await loadCrossbowArt(renderer, { material, fetch: async (f) => readFileSync(`public/${f}`), decode: async (b) => readPng(b) });
    assert.ok(art.pair, `metal ${material}: the pair's strip loads`);
    for (const [name, one] of [['one alone', art], ['a pair', art.pair]]) {
      // the bolt leaves from the laid bolt's head: the muzzle stands on the rest frame's crossbow, not the air beside it
      const { width: w, height: hh, colors } = one.records[0].frames[0].img;
      const mx = Math.floor(one.muzzle.x * w), my = Math.floor(one.muzzle.y * hh);
      assert.ok(colors[(my * w + mx) * 4 + 3] > 0, `metal ${material}, ${name}: the muzzle (${mx}, ${my}) is on the crossbow`);
    }
    const lane = createPistolLane();
    const pair = pairWeapon(createCrossbow({ material }), createCrossbow({ material }));
    runFor(pair, 0.1, () => pair.pistols && lane.step(1 / 60, pair.pistols, { feel: CROSSBOW_FEEL }));
    assert.equal(lane.artOf(pair.pistols, art), art.pair, 'a hand of a pair draws the pair\'s art');
    for (const h of ['R', 'L']) {
      const { rect } = lane.rect(pair.pistols, h, art.pair, canvas);
      const left = lane.flipOf(pair.pistols, h);
      for (const [i, tex] of art.pair.records[1].frames.entries()) {
        const { width: w, height: hh, colors } = tex.img;
        const box = contentBox({ width: w, height: hh, data: colors });
        const x0 = left ? w - box.x - box.w : box.x;
        const from = rect.x + (x0 * rect.w) / w, to = rect.x + ((x0 + box.w) * rect.w) / w;
        if (left) assert.ok(to <= canvas.width / 2, `metal ${material}, the left hand's frame ${i} ends at ${to.toFixed(0)}, short of the middle`);
        else assert.ok(from >= canvas.width / 2, `metal ${material}, the right hand's frame ${i} begins at ${from.toFixed(0)}, past the middle`);
      }
    }
    const one = pairWeapon(createCrossbow({ material }), null);
    runFor(one, 0.1, () => one.pistols && lane.step(1 / 60, one.pistols, { feel: CROSSBOW_FEEL }));
    assert.equal(lane.artOf(one.pistols, art), art, 'one alone draws the one crossbow\'s art');
    const alone = lane.rect(one.pistols, 'R', art, canvas);
    assert.ok(Math.abs(alone.anchorRect.x + alone.anchorRect.w - canvas.width) < 2, 'one alone sits at the corner, as drawn');
    // the screen each covers at rest: a pair's crossbow is drawn at about two thirds of one alone's size
    const covered = (rect, tex) => {
      const { width: w, height: hh, colors } = tex.img;
      let n = 0;
      for (let y = 0; y < hh; y++) for (let x = 0; x < w; x++) {
        const sx = rect.x + ((x + 0.5) * rect.w) / w, sy = rect.y + ((y + 0.5) * rect.h) / hh;
        if (colors[(y * w + x) * 4 + 3] && sx < canvas.width && sy < canvas.height) n++;
      }
      return (n * rect.w * rect.h) / (w * hh);
    };
    const ratio = covered(lane.rect(pair.pistols, 'R', art.pair, canvas).rect, art.pair.records[0].frames[0]) / covered(alone.rect, art.records[0].frames[0]);
    assert.ok(ratio > 0.3 && ratio < 0.6, `metal ${material}: a pair's crossbow covers ${(ratio * 100).toFixed(0)}% of the screen one alone covers`);
  }
});
