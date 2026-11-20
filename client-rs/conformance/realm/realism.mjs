// Roleplay & Realism and its Items mod (src/systems/roleplayRealism/, src/systems/roleplayRealismItems/): the rules,
// the riding contacts, the quest line, the NPC variants, the loot and shop rules, the spells and the kits.
// crates/dfo-realm/tests/realism.rs replays every case.
//
// The mods' switches are set with setModSetting/_resetModSettings; each case that reads them carries the effective
// values (modSetting of every declared key) as its first argument, which the Rust side takes as a ModSwitches.
import { rng, PAST_BAY } from './common.mjs';
import * as RR from '../../../src/systems/roleplayRealism/rrRealism.js';
import { createRrRidingContacts } from '../../../src/systems/roleplayRealism/rrRidingHost.js';
import * as QL from '../../../src/systems/roleplayRealism/rrQuestLine.js';
import * as V from '../../../src/systems/roleplayRealism/rrVariants.js';
import * as RI from '../../../src/systems/roleplayRealismItems/rriRealism.js';
import * as SP from '../../../src/systems/roleplayRealismItems/rriSpells.js';
import * as K from '../../../src/systems/roleplayRealismItems/rriKits.js';
import { MOD_SETTINGS, modSetting, setModSetting, _resetModSettings } from '../../../src/systems/modSettings.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { liveStat } from '../../../src/systems/statMods.js';
import { SOUND } from '../../../src/systems/soundClips.js';
import { CRIMES } from '../../../src/systems/court.js';
import { GENDERS } from '../../../src/characters/nameHelper.js';
import { handToHandMinDamage, handToHandMaxDamage } from '../../../src/combat/formulas.js';
import { skillValue } from '../../../src/systems/skills.js';
import { getWorldClimateSettings } from '../../../src/formats/mapsFile.js';
import { redguardRegion } from '../../../src/characters/mobile/mobilePerson.js';
import { flatFaceOverride, _resetFlatFaceOverrides } from '../../../src/characters/staticNpc.js';
import { groupTemplates, customItemsForGroup } from '../../../src/systems/item/itemTemplates.js';
import { installRoleplayRealism, setRrHostSeams } from '../../../src/systems/roleplayRealism/rrInstall.js';
import { canRunUnlessRiding } from '../../../src/systems/transport.js';
import { runMagicRoundsFor } from '../../../src/systems/worldTick.js';
import { carriedWeight } from '../../../src/systems/inventory.js';
import { entityMaxEncumbrance } from '../../../src/combat/formulas.js';

const RRV = 'roleplay-realism';
const RRI = 'roleplay-realism-items';
const keysOf = (v) => Object.keys(MOD_SETTINGS[v].keys);
const snap = (v) => Object.fromEntries(keysOf(v).map((k) => [k, modSetting(v, k)]));
/** A random set of switches for `vendor` (every boolean key a coin, `Enabled` on three times in four). */
function roll(vendor, r) {
  _resetModSettings();
  for (const k of keysOf(vendor)) {
    const d = MOD_SETTINGS[vendor].keys[k].default;
    if (typeof d === 'boolean') setModSetting(vendor, k, k === 'Enabled' ? r() < 0.75 : r() < 0.5);
  }
  if (vendor === RRV) setModSetting(vendor, 'loanAmountPerLevel', Math.floor(r() * 9));
  return snap(vendor);
}
const pick = (r, list) => list[Math.floor(r() * list.length)];
const nums = (r, lo, hi) => lo + Math.floor(r() * (hi - lo + 1));

export default async (rec) => {
  const r = rng(11);
  // ---- rrRealism: the bow, climbing, to-hit, condition, strength
  const times = [-5, 0, 1, 150, 199, 200, 499, 500, 799, 800, 999, 1000, 1999, 2000, 4999, 5000, 5001, 5999, 6000, 7999, 8000, 8999, 9000, 20000, NaN];
  for (const t of times)
    for (const w of [null, 129, 130, 120]) {
      const h = nums(r, -20, 60);
      rec.call('hitChance', (a, b, c) => RR.rrAdjustWeaponHitChanceMod(a, b, c == null ? null : { templateIndex: c }), h, t, w);
      const d = r() * 40;
      rec.call('attackDamage', (a, b, c) => RR.rrAdjustWeaponAttackDamage(a, b, c == null ? null : { templateIndex: c }), d, t, w);
    }
  for (const a of [false, true]) for (const b of [false, true]) rec.call('parkour', (x, y) => RR.rrParkourRefusal({ weaponDrawn: x, weaponMelee: y }), a, b);
  for (let i = 0; i < 300; i++) {
    const o = { climbing: nums(r, -10, 110), luck: nums(r, -20, 120), khajiit: r() < 0.3, enhanced: r() < 0.3, weaponDrawn: r() < 0.3, weaponMelee: r() < 0.7 };
    rec.call('climb', (base, opts) => {
      let said = null;
      const c = RR.rrClimbingChance(base, { ...opts, say: (l) => (said = l) });
      return [c, said];
    }, nums(r, -10, 100), o);
  }
  for (const m of [null, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) rec.call('toHit', (x) => RR.rrWeaponToHit(x == null ? null : { material: x }), m);
  for (const g of ['Armor', 'Weapons', null]) for (const d of [0, 3, 7.5]) {
    rec.call('condDamage', (grp, dmg) => {
      let amount = null;
      const ok = RR.rrConditionDamageThroughPhysicalHit(grp == null ? null : { group: grp }, dmg, (_, a) => (amount = a));
      return [ok, amount];
    }, g, d);
  }
  for (let s = -5; s <= 110; s += 3) rec.call('dmgMod', RR.rrDamageModifierClassic, s);
  // ---- the switches' rules
  for (let i = 0; i < 60; i++) {
    const sw = roll(RRV, r);
    const lvl = pick(r, [1, 7, 12.7, -3, 30, 0]);
    rec.call('loan', (_, l) => [RR.rrLoanMaxPerLevel(), RR.rrMaxBankLoan(l)], sw, lvl);
    const q = [r() < 0.3, r() < 0.5, pick(r, [null, true, false]), r() < 0.5];
    rec.call('ship', (_, a, b, c, d) => RR.rrShipAvailable({ onShip: a, locationLoaded: b, portTown: c, ownsShip: d }), sw, ...q);
    rec.call('douse', (_, light, day) => RR.rrDouseOnDungeonExit({ lightSource: light ? { id: 1 } : null }, { isDay: day }) != null, sw, r() < 0.6, r() < 0.6);
    for (const g of ['ThievesGuild', 'DarkBrotherhood', 'FightersGuild']) rec.call('underworld', (_, n) => RR.rrUnderworldRule(n)?.expulsion ?? null, sw, g);
    rec.call('switches', () => [RR.bedSleepingOn(), RR.rrRidingOn(), RR.rrRidingSetting('TrampleCivilians'), RR.rrRefinedTrainingOn()], sw);
  }
  _resetModSettings();
  for (let i = 0; i < 300; i++) {
    const a = { carried: r() * 300, max: pick(r, [0, -1, 100, 150.5, r() * 300]), live: nums(r, 0, 100), perm: nums(r, 0, 100), fat: nums(r, 0, 400) };
    rec.call('enc', (c, m, l, p, f) => RR.rrEncumbranceEffect({ carriedWeight: c, maxEncumbrance: m, liveSpeed: l, permanentSpeed: p, currentFatigue: f }), a.carried, a.max, a.live, a.perm, a.fat);
  }
  for (let i = 0; i < 60; i++) rec.call('rrBandage', RR.rrBandageHeal, nums(r, 0, 100), nums(r, 1, 300));
  rec.note('potionRecipes', [], RR.RR_POTION_RECIPES);
  rec.note('appearanceTable', [], RR.RR_ENEMY_APPEARANCE);
  const basics = {};
  for (let id = 125; id <= 150; id++) basics[id] = { id, maleTexture: id * 2, chanceForAttack2: nums(r, 0, 9), name: `m${id}` };
  const before = JSON.parse(JSON.stringify(basics));
  RR.applyEnemyAppearance(basics);
  for (let id = 125; id <= 150; id++) rec.note('appearanceRow', [id, before[id]], basics[id]);
  RR.revertEnemyAppearance(basics);
  for (const g of ['ThievesGuild', 'DarkBrotherhood'])
    for (const l of [1, 2, 3, 4.5, 10, 31]) rec.call('squad', (n, x) => ({ floor: RR.RR_UNDERWORLD[n].joinReputationFloor, squad: RR.RR_UNDERWORLD[n].squad(x) }), g, l);
  for (const m of [41000, 41001, 41002, 41003, 0, 40999]) rec.call('bed', RR.isBedModel, m);
  for (const mode of ['Foot', 'Horse', 'Cart'])
    for (const a of [false, true]) for (const b of [false, true]) for (const c of [false, true]) {
      rec.call('canRun', (m, x, y, z) => RR.rrCanRunRiding({ mode: m, riding: x, inTown: y, gallopingInTowns: z }), mode, a, b, c);
      if (!b && !c) rec.call('inputLimits', (x, m) => RR.rrRidingInputLimits({ riding: x, mode: m }), a, mode);
    }
  for (const y of [0, 12.5, -40, 260, r() * 100]) rec.call('neck', RR.rrRidingNeckBand, y);
  for (let i = 0; i < 100; i++) rec.call('chargeDamage', (a, b, c, d, e) => RR.rrChargeDamage({ minBase: a, maxBase: b, agility: c, willpower: d, roll: e }), nums(r, 1, 10), nums(r, 1, 25), nums(r, 0, 100), nums(r, 0, 100), r());
  for (const g of [false, true]) for (const f of [false, true])
    rec.call('trample', (x, y) => {
      const o = RR.rrTrampleOutcome({ isGuard: x, female: y });
      return { ...o, clip: o.clip == null ? null : SOUND[o.clip], crime: CRIMES[o.crime] };
    }, g, f);
  for (let i = 0; i < 200; i++) {
    const max = pick(r, [0, -5, 50, 77, 100, NaN]);
    rec.call('trainingCost', RR.rrTrainingCost, nums(r, 1, 900), nums(r, 0, 100), max, r() < 0.8);
    rec.call('intensiveCost', RR.rrIntensiveCost, nums(r, 1, 900), nums(r, 1, 30));
    rec.call('intensiveOffered', RR.rrIntensiveOffered, r() < 0.7, nums(r, 0, 100), nums(r, 0, 100));
  }
  rec.note('trainingLines', [], RR.RR_TRAINING_LINES);

  // ---- the riding contacts: a ride through walkers, foes and guards; the spawned guard stands no record
  for (let s = 0; s < 40; s++) {
    const seed = Math.imul(0x9e3779b9, s + 1);
    const sr = rng(seed);
    const trample = sr() < 0.7;
    _resetModSettings();
    setModSetting(RRV, 'EnhancedRiding.TrampleCivilians', trample);
    const pe = { skillOverrides: { [SKILLS.HandToHand]: nums(sr, 0, 100) }, stats: { agility: nums(sr, 10, 100), willpower: nums(sr, 10, 100) }, fatigue: nums(sr, 0, 400) };
    const walkers = Array.from({ length: nums(sr, 0, 6) }, () => ({ pos: sr() < 0.1 ? null : [sr() * 3 - 1.5, 0, sr() * 3 - 1.5], guard: sr() < 0.3, female: sr() < 0.5, facingYaw: sr() < 0.5 ? null : sr() * 6 }));
    const foes = Array.from({ length: nums(sr, 0, 6) }, () => ({ feet: sr() < 0.1 ? null : [sr() * 3 - 1.5, 0, sr() * 3 - 1.5], dead: sr() < 0.15, puppet: sr() < 0.1, charged: sr() < 0.1, guard: sr() < 0.3 }));
    const frames = Array.from({ length: nums(sr, 1, 8) }, (_, i) => ({ feet: sr() < 0.1 ? null : [sr() - 0.5 + i * 0.2, 0, sr() - 0.5], yaw: sr() * 6 - 3 }));
    const rider = { fatigue: pe.fatigue, h2hMin: handToHandMinDamage(skillValue(pe, SKILLS.HandToHand)), h2hMax: handToHandMaxDamage(skillValue(pe, SKILLS.HandToHand)), agility: liveStat(pe, 'agility'), willpower: liveStat(pe, 'willpower') };
    const args = [trample, rider, walkers, foes, frames, seed ^ 1];
    const log = [];
    const persons = walkers.map((w) => ({ person: { guard: w.guard, gender: w.female ? GENDERS.Female : GENDERS.Male, facingYaw: w.facingYaw ?? undefined }, pos: w.pos }));
    const recs = foes.map((f, i) => ({ i, dead: f.dead, puppet: f.puppet, pickpocketAttempted: f.charged, guard: f.guard, ai: f.feet ? { feet: f.feet } : null }));
    let frame = null;
    const rolls = rng(seed ^ 1);
    const c = createRrRidingContacts({
      playerEntity: pe,
      feet: () => frame.feet,
      yaw: () => frame.yaw,
      livePersons: () => persons,
      foes: () => recs.filter((f) => !f.guard),
      guards: () => recs.filter((f) => f.guard),
      isGuardRecord: (f) => f.guard,
      splashBlood: (pos, fwd) => log.push(['blood', pos, fwd]),
      playClip: (clip, volume) => log.push(['clip', clip, volume]),
      spawnGuards: () => log.push(['spawnGuards']),
      spawnCityGuard: (pos, yaw, feet) => { log.push(['spawnCityGuard', persons.findIndex((p) => p.pos && p.pos[0] === pos[0] && p.pos[2] === pos[2]), pos, yaw, feet]); return null; },
      setCrime: (crime) => log.push(['crime', crime]),
      retire: (person) => log.push(['retire', persons.findIndex((p) => p.person === person)]),
      hurtGuard: (f, damage) => log.push(['charge', f.i, f.ai.knockbackDir ?? null, damage, true, pe.fatigue]),
      damageFoe: (f, damage) => log.push(['charge', f.i, f.ai.knockbackDir ?? null, damage, false, pe.fatigue]),
      rolls,
    });
    const out = [];
    for (const fr of frames) {
      frame = fr;
      log.length = 0;
      c.contacts();
      await Promise.resolve();
      out.push([...log]);
    }
    rec.note('riding', args, out);
  }
  _resetModSettings();

  // ---- the quest line
  for (let x = 934; x <= 942; x++) for (let y = 47; y <= 55; y++) rec.call('fort', QL.rrFortProximityLines, x, y);
  for (const [x, y] of PAST_BAY) rec.call('fort', QL.rrFortProximityLines, x, y);
  for (let g = -2; g <= 80; g++) rec.call('armKey', QL.rrMasterArmBuildingKey, g);
  for (let i = 0; i < 200; i++) {
    const w = pick(r, [0, -1, 2, 3, 4, 5, 6]);
    const n = nums(r, 0, 36);
    const blockNames = Array.from({ length: n }, () => (r() < 0.15 ? QL.RR_ARMORER_BLOCK : pick(r, ['TVRNAS01.RMB', 'ARMRAM02.RMB', 'GEMSAM01.RMB'])));
    const loc = r() < 0.05 ? null : { regionIndex: pick(r, [52, 18, 48, 1, 17, 60]), locationIndex: nums(r, 0, 50), exterior: r() < 0.1 ? {} : { exteriorData: { blockNames: r() < 0.1 ? null : blockNames, width: w } } };
    rec.call('armKeyIn', QL.rrMasterArmBuildingKeyIn, loc);
    rec.call('discovery', (l, has) => QL.rrMasterArmorerDiscovery(l, () => (has ? {} : null)), loc, r() < 0.5);
  }
  for (let l = -1; l <= 25; l++) rec.call('armorMaterials', QL.rrCustomArmorMaterials, l);
  for (let t = 98; t <= 112; t++) for (const v of [0, 1, 4, 7]) rec.call('armorVariants', QL.rrCustomArmorVariants, t, v);
  const armorTemplates = groupTemplates('Armor').map((t) => [t.index, t.variants ?? 0]);
  const customTemplates = customItemsForGroup('Armor');
  for (const l of [1, 9, 11, 12, 15, 18, 30])
    rec.call('armorStock', (lv, at, ct) => QL.rrCustomArmorStock(lv, { mint: (f) => [f.templateIndex, f.material, f.variant], armorTemplates: at.map(([index, variants]) => ({ index, variants })), customTemplates: ct }), l, armorTemplates, customTemplates);
  rec.note('questTables', [], { text: QL.RR_TEXT, places: QL.RR_PLACES_TABLE, factions: QL.RR_FACTIONS_TABLE, list: QL.RR_QUEST_LIST, custom: QL.RR_CUSTOM_FACTIONS });

  // ---- the NPC variants
  for (let q = -1; q <= 22; q++) rec.call('record182', V.rrRecord182_0, q);
  for (let t = -1; t <= 25; t++) rec.call('buildingKinds', (x) => [V.rrShopTavernRecord(182, 0, x, 10) > -1, x >= 17 && x <= 20], t);
  for (let i = 0; i < 400; i++) rec.call('shopTavern', V.rrShopTavernRecord, pick(r, [182, 184, 197]), nums(r, 0, 3), pick(r, [15, 0, 2, 5, 12, 13, 17, 1]), nums(r, 0, 22));
  for (const a of [182, 184, 190]) for (let rr = 0; rr <= 47; rr++) rec.call('residentGender', V.rrResidentGender, a, rr);
  for (let i = 0; i < 300; i++) rec.call('residentVariant', (a, rc, f, s, race) => V.rrResidentVariant({ archive: a, record: rc, factionID: f, nameSeed: s }, race), pick(r, [182, 184]), nums(r, 0, 46), pick(r, [0, 0, 0, 5]), nums(r, 0, 5000), pick(r, ['Breton', 'Nord', 'Redguard']));
  for (let i = 0; i < 400; i++) {
    roll(RRV, r);
    for (const k of ['Enabled', 'variantNpcs', 'variantResidents']) setModSetting(RRV, k, r() < 0.85);
    const sw = snap(RRV);
    const pn = { textureArchive: pick(r, [182, 184]), textureRecord: r() < 0.4 ? nums(r, 0, 2) : nums(r, 0, 46), factionID: pick(r, [0, 0, 0, 3]) };
    const climate = pick(r, [223, 224, 225, 226, 227, 228, 229, 230, 231, 232, null]);
    const region = pick(r, [0, 1, 5, 17, 43, 60, 75, null]);
    const people = getWorldClimateSettings(climate)?.people;
    const rg = redguardRegion(region);
    const bt = pick(r, [15, 0, 5, 17, 18, 19, 20, 21, 2]);
    rec.call('variantPerson', (_, p, b, q, seed) => {
      _resetFlatFaceOverrides();
      const v = V.rrVariantPerson(p, { buildingType: b, quality: q, nameSeed: seed, worldClimate: climate, region });
      return [v, flatFaceOverride(p.textureArchive, p.textureRecord)];
    }, sw, pn, bt, nums(r, 0, 21), nums(r, 0, 5000), people ?? null, rg);
  }
  _resetModSettings();

  // ---- Items: loot, bandages, condition, shelves
  rec.note('lootTables', [], { matrices: RI.RRI_LOOT_MATRICES, keys: RI.RRI_MOB_LOOT_KEYS });
  for (let i = 0; i < 60; i++) {
    const sw = roll(RRI, r);
    rec.call('lootMatrix', (_, k) => RI.rriLootMatrix(k), sw, pick(r, ['A', 'LR1', 'LR3', 'Q', 'zz', '-', 'U']));
    rec.call('lootKey', (_, m, k) => RI.rriEnemyLootTableKey(m, k), sw, pick(r, [128, 130, 140, 143, 0, 7, 145]), pick(r, ['A', 'K']));
    rec.call('rriOn', () => [RI.conditionBasedPricesOn(), RI.storeQualityOn(), RI.alchemistPotionsOn(), RI.lootRebalanceOn()], sw);
  }
  _resetModSettings();
  for (let i = 0; i < 80; i++) rec.call('bandageHeal', RI.bandageHeal, nums(r, 0, 100), nums(r, 1, 300));
  for (let q = -1; q <= 22; q++) rec.call('shelfStack', (x, s) => RI.shelfBandageStack(x, rng(s)), q, q + 3);
  const item = (rr) => ({ group: pick(rr, ['Armor', 'Weapons', 'Books', 'Gems', 'MensClothing']), artifact: rr() < 0.1, maxCondition: rr() < 0.1 ? undefined : nums(rr, 0, 3000) });
  const condOut = (items) => items.map((it) => [it.currentCondition ?? null, it.foundCondition ?? null]);
  for (let i = 0; i < 60; i++) {
    const items = Array.from({ length: nums(r, 0, 8) }, () => item(r));
    rec.call('condLoot', (its, s) => condOut(RI.randomConditionLootItems(structuredClone(its), rng(s))), items, i);
    rec.call('storeCond', (its, q, s) => condOut(RI.storeQualityItemCondition(structuredClone(its), q, rng(s))), items, nums(r, 0, 21), i);
  }
  for (let i = 0; i < 200; i++) {
    rec.call('condCost', RI.conditionCostBase, nums(r, 0, 900) + pick(r, [0, 0.5]), pick(r, [-1, 0, 10, 50, 100, 150, -5]));
    rec.call('repairCost', RI.conditionRepairCostBase, nums(r, 0, 900), nums(r, 0, 3000), pick(r, [0, -1, 1000, 3000]), r() < 0.5);
  }
  for (let q = -1; q <= 21; q++) {
    rec.call('storeLow', RI.storeQualityLow, q);
    rec.call('potionCount', (x, s) => RI.alchemistPotionCount(x, rng(s)), q, q + 50);
  }

  // ---- the spells
  for (const k of [...Object.keys(SP.RRI_SPELLS), 'nope']) rec.call('spell', (x) => SP.RRI_SPELLS[x] ?? null, k);
  const keyOf = new Map(Object.entries(SP.RRI_SPELLS).map(([k, v]) => [v, k]));
  const allSkills = Object.values(SKILLS);
  for (let i = 0; i < 120; i++) {
    const primary = Array.from({ length: 3 }, () => pick(r, allSkills));
    const major = Array.from({ length: 3 }, () => pick(r, allSkills));
    const have = [1, 2, 38, 44, 94, 97].filter(() => r() < 0.6);
    rec.call('spellbook', (p, m, h) => {
      const byIndex = new Map(h.map((id) => [id, { index: id }]));
      return SP.assignSkillSpellbook({ primarySkills: p, majorSkills: m }, byIndex).map((s) => keyOf.get(s) ?? s.index);
    }, primary, major, have);
  }

  // ---- the kits: constant rolls (the mint's own draws interleave), the orders' fixed fields
  // a kit's random picks (a book, a gem, an ingredient, a potion) answer their group alone
  const RANDOM = new Set(['Books', 'Gems', 'CreatureIngredients1', 'PlantIngredients1', 'UselessItems1']);
  const kitOut = (entity, before, added) => {
    const items = [];
    for (let i = 0; i < added.length; i++) {
      const it = added[i];
      items.push(RANDOM.has(it.group) ? [it.group, null, null, null] : [it.group, it.templateIndex ?? null, it.group === 'Weapons' || it.group === 'Armor' ? it.material : null, (it.stackCount ?? 1) > 1 ? it.stackCount : null]);
    }
    return { items, gold: (entity.goldPieces ?? 0) - before };
  };
  /** The entity's pack: no stack merges (its iterator is empty, so addItem finds no stack-mate). */
  class Pack extends Array { *[Symbol.iterator]() {} }
  const career = (cr) => ({ luck: cr() < 0.1 ? undefined : nums(cr, 0, 100), forbiddenMaterialsFlags: pick(cr, [0, 0, 1, 2, 3]), weaponArmorShieldsBitfield: pick(cr, [0, 0, 64, 128, 192, 0x1ff]), primarySkills: [pick(cr, allSkills), pick(cr, allSkills), pick(cr, allSkills)], majorSkills: [pick(cr, allSkills), pick(cr, allSkills), pick(cr, allSkills)] });
  for (let i = 0; i < 160; i++) {
    const sw = roll(RRI, r);
    const cr = career(r);
    const female = r() < 0.5;
    const c = pick(r, [0, 0.3, 0.55, 0.999]);
    const sk = i < allSkills.length ? allSkills[i] : pick(r, allSkills);
    rec.call('skillItems', (_, ca, fe, s, k) => {
      const e = { career: ca, gender: fe ? 'female' : 'male', items: new Pack(), goldPieces: 0 };
      K.assignSkillItems(e, s, () => k);
      return kitOut(e, 0, e.items);
    }, sw, cr, female, sk, c);
    if (i % 4 === 0) {
      const torches = r() < 0.5;
      rec.call('skillEquipment', (_, ca, fe, t, k) => {
        const e = { career: ca, gender: fe ? 'female' : 'male', items: new Pack(), goldPieces: 0 };
        const added = K.assignSkillEquipment(e, { rolls: () => k, torchesFromItems: t });
        const book = added.findLastIndex((it) => it.group === 'MiscItems' && it.templateIndex === K.KIT.Spellbook);
        return kitOut(e, 0, added.slice(0, book + 2 + (t ? 10 : 0)));
      }, sw, cr, female, torches, c);
    }
  }
  for (let i = 0; i < 120; i++) {
    const sw = roll(RRI, r);
    const items = Array.from({ length: nums(r, 0, 6) }, () => (r() < 0.3 ? { group: 'UselessItems2', templateIndex: pick(r, [249, 247]), stackCount: pick(r, [undefined, 1, 3]) } : item(r)));
    rec.call('shelf', (_, its, bt, q, ct, s) => {
      const list = structuredClone(its);
      const n = list.length;
      K.onShopShelfStocked(list, { buildingType: bt, quality: q, containerType: ct }, { rolls: rng(s), randomPotion: () => ({ group: 'UselessItems1', templateIndex: 0, value: 1 }) });
      return { items: list.slice(0, n).map((it) => [it.stackCount ?? null, it.currentCondition ?? null, it.foundCondition ?? null]), potions: list.length - n };
    }, sw, items, pick(r, [0, 0, 2, 15]), nums(r, 0, 21), pick(r, [4, 4, 4, 1]), i);
    const st = pick(r, [undefined, 1, 2, 5]);
    rec.call('bandage', (_, held, inColl, stack, med, mh, hp) => {
      const it = { group: 'UselessItems2', templateIndex: 249, stackCount: stack };
      const coll = held ? (inColl ? [it] : [{}]) : null;
      const e = held ? { skillOverrides: { [SKILLS.Medical]: med }, maxHealth: mh, health: hp, skillUses: {} } : null;
      const out = K.useBandage(it, coll, { entity: e });
      if (!out) return null;
      const removed = held && inColl && !coll.includes(it);
      return [out.healed, removed ? 0 : (it.stackCount ?? 1), e ? e.health : null];
    }, sw, r() < 0.85, r() < 0.8, st ?? null, nums(r, 0, 100), pick(r, [undefined, 50, 120]) ?? null, pick(r, [undefined, 10, 60, 119]) ?? null);
  }
  _resetModSettings();

  // ---- rrInstall's registered arms: the can-run override and the encumbrance round's drain
  installRoleplayRealism();
  for (let i = 0; i < 60; i++) {
    const sw = roll(RRV, r);
    const q = [pick(r, ['Foot', 'Horse', 'Cart']), r() < 0.6, r() < 0.5];
    setRrHostSeams({ riding: () => q[1], inTown: () => q[2] });
    rec.call('canRunOverride', (_, m) => canRunUnlessRiding(m), sw, ...q);
  }
  for (let i = 0; i < 40; i++) {
    _resetModSettings();
    setModSetting(RRV, 'encumbranceEffects', true);
    const e = { isPlayer: true, stats: { speed: nums(r, 10, 90), strength: nums(r, 10, 90) }, health: 10, fatigue: nums(r, 0, 400),
      items: [{ group: 'Armor', templateIndex: 102, weightInKg: r() * 300, stackCount: 1 }] };
    const fx = RR.rrEncumbranceEffect({ carriedWeight: carriedWeight(e), maxEncumbrance: entityMaxEncumbrance(e), liveSpeed: liveStat(e, 'speed'), permanentSpeed: e.stats.speed, currentFatigue: e.fatigue });
    const drained = [];
    const rounds = nums(r, 1, 6);
    runMagicRoundsFor(e, 0, rounds, { sinks: { drainFatigue: (c) => drained.push(c) } });
    rec.note('encumbranceDrain', [fx?.fatigueEffect ?? null, rounds], [drained, e._rrFatigueCarry ?? null]);
  }
  setRrHostSeams({ riding: null, inTown: null });
  _resetModSettings();
};
