// The hit and damage rules (crates/dfo-combat/src/damage): the real JS cores - the stock formula (combat/formulas.js) and
// the combat overhaul (combat/pcaao.js) - driven with generated attackers, targets, weapons, armour and module switches,
// every roll drawn from a logged stream; and the small laws beside them over scripted inputs. Each case carries the
// numbers the JS readers answered (liveStat, skillValue, the equip table) as the Rust `Fighter`, the rolls the core drew,
// and what it came to. Written to fixtures/combat/damage/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as F from '../../src/combat/formulas.js';
import * as P from '../../src/combat/pcaao.js';
import * as G from '../../src/combat/enemyGroups.js';
import * as FF from '../../src/combat/friendlyFire.js';
import * as HS from '../../src/combat/healthShare.js';
import * as TRI from '../../src/combat/pvpTriangle.js';
import * as SC from '../../src/combat/pvpSpellCrit.js';
import * as BUF from '../../src/combat/pvpBuffs.js';
import * as DUEL from '../../src/combat/duelCombat.js';
import * as SIEGE from '../../src/combat/siegeCombat.js';
import * as GUARD from '../../src/combat/pvpGuard.js';
import * as EVADE from '../../src/combat/pvpEvade.js';
import * as ACAST from '../../src/combat/pvpArmourCasting.js';
import { CLAW_METAL_MAX } from '../../src/combat/clawMetal.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { weaponOfMaterial, armorOfMaterial } from '../../src/combat/enemyEquipment.js';
import { EQUIP_SLOTS, equipTableOf, slotForBodyPart, weaponProficiencyFlag, _wearScaleForTests } from '../../src/systems/equip.js';
import { liveStat } from '../../src/systems/statMods.js';
import { skillValue } from '../../src/systems/skills.js';
import { weaponMinDamage, weaponMaxDamage, weaponSkillUsed, WEAPONS } from '../../src/characters/weapons.js';
import { getItemHands, ITEM_HANDS } from '../../src/characters/equipTable.js';
import { conditionPercentage } from '../../src/systems/item/itemTemplates.js';
import { SHIELD_PARTS, isShieldTemplate } from '../../src/systems/armorMaterials.js';
import { enchantChanceToHitMod, entityImprovedAdrenalineRush } from '../../src/systems/enchantments.js';
import { entityEnchantArmorMod, entityArmorPoints, entityArmorMod, weaponDamageMods, weaponBlowMods } from '../../src/systems/entityMods.js';
import { mentorArmorValue } from '../../src/systems/mentorMode.js';
import { liveVampirism } from '../../src/systems/racialLive.js';
import { clawMetalDamage } from '../../src/combat/clawMetal.js';
import { PCAAO_BODY_PARTS } from '../../src/combat/pcaao.js';

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'combat', 'damage');
mkdirSync(out, { recursive: true });
_wearScaleForTests(1);

/** xorshift128 on 32-bit words. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}
// DAMAGE_SEED=<n> writes another draw of cases for a soak; the committed fixture is the default seed's.
const R = rng(Number(process.env.DAMAGE_SEED) || 20261120);
const pick = (a) => a[Math.floor(R() * a.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
/** A logged stream: what a core draws, kept for the Rust test to replay. */
const logged = (src) => {
  const log = [];
  const f = () => { const v = src(); log.push(v); return v; };
  f.log = log;
  return f;
};

const STATS = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
const stats = () => Object.fromEntries(STATS.map((k) => [k, int(10, 100)]));
const skills = () => Object.fromEntries(Array.from({ length: 35 }, (_, i) => [i, pick([0, 5, int(0, 100), int(20, 100), int(80, 200)])]));
const career = () => ({ ...stats(), attackModifierFlags: pick([0, 0, 0x04, 0x01, 0x10, 0x11, 0x08, 0x40, int(0, 255)]) });

function armour(e) {
  const table = equipTableOf(e);
  for (let part = 0; part < 7; part++) {
    if (R() < 0.45) continue;
    const it = armorOfMaterial(pick([102, 103, 104, 105, 106, 107, 108]), pick([0, 256, 512, 513, 514, 515, 516, 517, 518, 519, 520, 521]));
    if (it.maxCondition > 0) it.currentCondition = Math.round(it.maxCondition * pick([1, 0.95, 0.8, 0.7, 0.5, 0.2, 0.1, 0.055, 0.03]));
    table[slotForBodyPart(part)] = it;
  }
  if (R() < 0.3) {
    const sh = armorOfMaterial(pick([109, 110, 111, 112]), pick([0, 256, 512, 515, 519, 521]));
    if (sh.maxCondition > 0) sh.currentCondition = Math.round(sh.maxCondition * pick([1, 0.7, 0.3]));
    table[EQUIP_SLOTS.LeftHand] = sh;
  }
}

function player() {
  const e = {
    isPlayer: true, level: int(1, 60), raceId: int(1, 8), stats: stats(), skills: skills(),
    career: {
      weaponArmorShieldsBitfield: pick([0, 0, (int(0, 63) << 16) >>> 0, 0x3f0000]),
      abilityFlagsAndSpellPointsBitfield: pick([0, 4, 4, 0]),
      attackModifierFlags: pick([undefined, 0, 0x04, 0x02, int(0, 255)]),
    },
    health: int(1, 200), maxHealth: int(100, 400), items: [], armorValues: new Array(7).fill(100),
    reflexes: int(0, 4), biographyAvoidHitMod: pick([0, 0, -5, 5]),
  };
  if (R() < 0.15) { e.isInBeastForm = true; e.clawMetal = int(0, 6); }
  if (R() < 0.5) armour(e);
  return e;
}
const monster = () => {
  const id = int(0, 42);
  const e = makeEnemyEntity(id, ENEMY_BASICS[id], career(), int(1, 30), R);
  if (R() < 0.3) armour(e);
  return e;
};
const classEnemy = () => {
  const id = int(0, 17);
  const e = makeEnemyEntity(128 + id, ENEMY_BASICS[128 + id], career(), int(1, 30), R);
  if (R() < 0.5) armour(e);
  return e;
};
const anyone = () => pick([player, player, monster, classEnemy])();

const WEAPON_TEMPLATES = Array.from({ length: 18 }, (_, i) => 113 + i);
function weapon() {
  const w = weaponOfMaterial(pick(WEAPON_TEMPLATES), int(0, 9));
  if (R() < 0.15) w.flags = 0x10;
  if (w.maxCondition > 0) w.currentCondition = Math.round(w.maxCondition * pick([1, 0.93, 0.8, 0.65, 0.45, 0.2, 0.08, 0.055, 0.02]));
  if (R() < 0.1) w.poisonType = 3;
  return w;
}

const piece = (it) => (it ? { material_id: P.pcaaoArmorMaterialIdentifier(it), condition_pct: conditionPercentage(it) } : null);
/** The Rust Fighter: every number the JS readers answer for `e`. */
function fighter(e) {
  const table = e.equip ? equipTableOf(e) : {};
  const left = table[EQUIP_SLOTS.LeftHand] ?? null;
  const shield = left?.group === 'Armor' && isShieldTemplate(left.templateIndex) ? left : null;
  const av = e.armorValues ?? [];
  const b = e.basics;
  return {
    is_player: !!e.isPlayer,
    is_class: e.isPlayer ? null : e.isClass === true ? true : e.isClass === false ? false : null,
    level: e.level ?? 1,
    race_id: e.raceId ?? 0,
    stats: Object.fromEntries(STATS.map((k) => [k, liveStat(e, k)])),
    skills: Array.from({ length: 35 }, (_, i) => skillValue(e, i)),
    attack_modifier_flags: e.attackModifierFlags ?? e.career?.attackModifierFlags ?? null,
    weapon_armor_shields_bitfield: e.career?.weaponArmorShieldsBitfield ?? 0,
    ability_bitfield: e.career?.abilityFlagsAndSpellPointsBitfield ?? 0,
    health: e.health ?? 0,
    max_health: e.maxHealth ?? 0,
    improved_adrenaline_rush: !!entityImprovedAdrenalineRush(e),
    enchant_to_hit: enchantChanceToHitMod(e),
    biography_avoid_hit_mod: e.biographyAvoidHitMod ?? 0,
    career_index: e.careerIndex ?? null,
    affinity_human: e.affinity === 'Human',
    vampire: !!liveVampirism(e),
    armor_values: av,
    stock_armor_mod: Array.from({ length: 7 }, (_, p) => mentorArmorValue(e, av[p] ?? 0) - (av[p] ?? 0) + entityArmorMod(e, p)),
    pcaao_armor_mod: Array.from({ length: 7 }, (_, p) => entityEnchantArmorMod(e) + entityArmorPoints(e, p)),
    min_metal_to_hit: e.minMetalToHit ?? -1,
    in_beast_form: !!e.isInBeastForm,
    claw_metal: clawMetalDamage(e),
    basics: b ? [[b.minDamage ?? 0, b.maxDamage ?? 0], [b.minDamage2 ?? 0, b.maxDamage2 ?? 0], [b.minDamage3 ?? 0, b.maxDamage3 ?? 0]] : null,
    reflexes: e.reflexes ?? null,
    armor: Array.from({ length: 7 }, (_, p) => { const s = slotForBodyPart(p); return piece(s !== EQUIP_SLOTS.None ? table[s] ?? null : null); }),
    shield: shield ? { template_index: shield.templateIndex, piece: piece(shield), covers: SHIELD_PARTS.get(shield.templateIndex) ?? [] } : null,
  };
}
const weaponOf = (w) => w && {
  template_index: w.templateIndex, material: w.material, flags: w.flags ?? 0,
  min_damage: weaponMinDamage(w.templateIndex), max_damage: weaponMaxDamage(w.templateIndex),
  skill: weaponSkillUsed(w.templateIndex) ?? 30, proficiency_flag: weaponProficiencyFlag(w),
  two_handed: getItemHands(w) === ITEM_HANDS.Both,
  is_bow: w.templateIndex === WEAPONS.Short_Bow || w.templateIndex === WEAPONS.Long_Bow,
  condition_pct: conditionPercentage(w), poison_type: w.poisonType ?? -1,
};

/** The port's gear doors must stand at identity for these bodies, or the Rust's identity hooks prove nothing. */
function identityHooks(a, t, w) {
  for (const d of [0, 1, 7, 33]) {
    if (w && weaponDamageMods(w, d) !== d) throw new Error('weaponDamageMods is not identity');
    if (weaponBlowMods(w, d, a, t, { unaware: false }) !== d) throw new Error('weaponBlowMods is not identity');
  }
}

let notes = null;
F.registerAttackResolutionListener('fixture', (r) => { notes = { hit: r.hit, critical: r.critical, backstab: r.backstab, ineffective: r.ineffective }; });

function blowCases(n, core) {
  const cases = [];
  for (let k = 0; k < n; k++) {
    const a = anyone(), t = anyone();
    const w = (a.isPlayer || a.isClass) && R() < 0.75 ? weapon() : null;
    const opts = { damageMod: pick([0, -4, 4, 2, -2, 10, -10]), toHitMod: pick([0, 10, -5, 5, -10]), backstabChance: pick([0, 0, int(0, 120)]) };
    const reflexes = R() < 0.2 ? int(0, 4) : null;
    identityHooks(a, t, w);
    const A = fighter(a), T = fighter(t), W = weaponOf(w);
    const rolls = logged(R), df = logged(() => Math.floor(R() * 32768));
    let poisoned = false;
    notes = null;
    const damage = F.calculateAttackDamage(a, t, {
      weapon: w, ...opts, rolls, dfRand: df, playerReflexes: reflexes,
      onInflictPoison: () => { poisoned = true; },
    });
    cases.push({ core, attacker: A, target: T, weapon: W, opts: { damage_mod: opts.damageMod, to_hit_mod: opts.toHitMod, backstab_chance: opts.backstabChance, player_reflexes: reflexes }, rolls: rolls.log, df: df.log, damage, notes, poisoned });
  }
  return cases;
}

// ---- the stock core -------------------------------------------------------------------------------------------------
// run-all.mjs runs every fixture in one process: the overhaul as it was on arrival is put back at the end
const pcaaoWasOn = F.formulaOverride('calculateAttackDamage') != null;
P.uninstallPcaao();
const stock = blowCases(160, 'stock');

// ---- the overhaul, under its switches -------------------------------------------------------------------------------
const SWITCHES = [
  { Enabled: true, equipmentDamageEnhanced: false, fadingEnchantedItems: false, fixedStrengthDamageModifier: true, armorHitFormulaRedone: true, criticalStrikesIncreaseDamage: true, conditionBasedEffectiveness: true, softMaterialRequirements: true },
  { Enabled: true, armorHitFormulaRedone: true, criticalStrikesIncreaseDamage: false, conditionBasedEffectiveness: true, softMaterialRequirements: false },
  { Enabled: true, armorHitFormulaRedone: true, criticalStrikesIncreaseDamage: true, conditionBasedEffectiveness: false, softMaterialRequirements: true },
];
const pcaao = [];
const modulesOf = (s) => P.pcaaoModules((k) => s[k], () => undefined);
for (const s of SWITCHES) {
  P.installPcaao({ read: (k) => s[k], other: () => undefined });
  for (const c of blowCases(110, 'pcaao')) {
    c.modules = { ...modulesOf(s) };
    c.special = !c.attacker.is_player && c.attacker.is_class === false && !c.weapon && P.SPECIAL_WEAPON_MONSTERS.includes(c.attacker.career_index);
    pcaao.push(c);
  }
  P.uninstallPcaao();
}
const toSnake = (m) => ({
  enabled: m.enabled, equipment_damage_enhanced: m.equipmentDamageEnhanced, fading_enchanted_items: m.fadingEnchantedItems,
  fixed_strength_damage_modifier: m.fixedStrengthDamageModifier, armor_hit_formula_redone: m.armorHitFormulaRedone,
  critical_strikes_increase_damage: m.criticalStrikesIncreaseDamage, condition_based_effectiveness: m.conditionBasedEffectiveness,
  soft_material_requirements: m.softMaterialRequirements, role_play_realism_archery: m.rolePlayRealismArchery, meaner_monsters: m.meanerMonsters,
});
for (const c of pcaao) c.modules = toSnake(c.modules);

// ---- the overhaul's ladder ------------------------------------------------------------------------------------------
const KEYS = ['Enabled', 'equipmentDamageEnhanced', 'fadingEnchantedItems', 'fixedStrengthDamageModifier', 'armorHitFormulaRedone', 'criticalStrikesIncreaseDamage', 'conditionBasedEffectiveness', 'softMaterialRequirements'];
const ladder = [];
for (let mask = 0; mask < 256; mask += 7) {
  const s = Object.fromEntries(KEYS.map((k, i) => [k, !!(mask & (1 << i))]));
  ladder.push({ mask, modules: toSnake(modulesOf(s)) });
}

// ---- the small laws -------------------------------------------------------------------------------------------------
const NUMS = [-100, -51, -50, -7.5, -1, -0.5, 0, 0.25, 0.5, 1, 2.5, 3.5, 9, 10, 25, 49, 50, 51, 55, 74.9, 75, 99, 100, 101, 150, 333, 1000, 1100];
const UNITY = [2.5, 3.5, -2.5, 0.5, 1.5, 2.4999, 2.5001, -0.5, -1.5, 0, 7.49999, 1e6 + 0.5, -3.7, 12.5];
const scalar = {
  nums: NUMS,
  damageModifier: NUMS.map(F.damageModifier),
  maxEncumbrance: NUMS.map(F.maxEncumbrance),
  spellPointsFor: NUMS.map((n) => F.spellPointsFor(n, 1.75)),
  magicResist: NUMS.map(F.magicResist),
  toHitModifier: NUMS.map(F.toHitModifier),
  hitPointsModifier: NUMS.map(F.hitPointsModifier),
  healingRateModifier: NUMS.map(F.healingRateModifier),
  h2hMin: NUMS.map(F.handToHandMinDamage),
  h2hMax: NUMS.map(F.handToHandMaxDamage),
  pcaaoDamageModifier: NUMS.map(P.pcaaoDamageModifier),
  unity: UNITY,
  unityRound: UNITY.map(P.unityRound),
  rolls: Array.from({ length: 40 }, (_, i) => i / 40 + 0.0123),
  struck: Array.from({ length: 40 }, (_, i) => F.calculateStruckBodyPart(i / 40 + 0.0123)),
  pcaaoStruck: Array.from({ length: 40 }, (_, i) => P.pcaaoStruckBodyPart(i / 40 + 0.0123)),
  dice: Array.from({ length: 60 }, () => { const c = int(-5, 110), r = R(); return [c, r, F.dice100(c, r)]; }),
  career: Array.from({ length: 256 }, (_, f) => [-1, 0, 1, 2, 3, 4].map((g) => F.careerAttackModifier(f, g))),
  groups: Array.from({ length: 50 }, (_, c) => G.enemyEntityGroup(c)),
  language: Array.from({ length: 50 }, (_, c) => [F.enemyLanguageSkill({ isClass: true, careerIndex: c }), F.enemyLanguageSkill({ isClass: false, careerIndex: c })]),
  pacify: Array.from({ length: 80 }, () => {
    const lang = pick([1, 2, 4, 9, 22]), sv = int(0, 100), pers = int(0, 100), sheathed = R() < 0.5, roll = R(), bonus = pick([0, 0, 20]);
    const p = { skills: { [lang]: sv }, stats: { personality: pers } };
    return { lang, sv: skillValue(p, lang), pers: liveStat(p, 'personality'), sheathed, roll, bonus, out: F.calculateEnemyPacification(p, lang, sheathed, roll, bonus) };
  }),
  melee: Array.from({ length: 60 }, () => { const d = pick([0, 0.2, 0.25, 0.3, 1, 2.25, 2.26, 3]), s = R() < 0.8, y = R() < 0.5; return [d, s, y, F.meleeHitConnects(d, s, y)]; }),
  weightUnits: Array.from({ length: 30 }, () => { const c = R() < 0.5, fem = R() < 0.5, mw = int(0, 1000); return [c, fem, mw, F.enemyWeightClassicUnits(c, fem ? 'female' : 'male', mw)]; }),
  shoplift: Array.from({ length: 30 }, () => { const a = int(0, 120), b = int(0, 30), c = int(0, 40); return [a, b, c, F.calculateShopliftingChance(a, b, c)]; }),
  pickpocket: Array.from({ length: 30 }, () => { const a = int(0, 120), b = int(1, 40), c = R() < 0.3 ? null : int(1, 40); return [a, b, c, F.calculatePickpocketingChance(a, b, c)]; }),
  knockApplies: Array.from({ length: 40 }, () => { const s = pick([0, 0.5, 1, 1.26, 2, 5]), c = R() < 0.5, w = pick([0, 0, 100, 500]); return [s, c, w, F.weaponKnockbackApplies(s, c, w), F.enemyKnockbackApplies(s, c, w)]; }),
  knockSpeed: Array.from({ length: 40 }, () => { const d = int(1, 200), w = int(1, 1500); return [d, w, F.weaponKnockbackSpeed(d, w)]; }),
  condition: Array.from({ length: 120 }, () => {
    const d = int(0, 300), blunt = R() < 0.5, sharp = R() < 0.5, pct = pick([100, 92, 91, 80, 76, 75, 61, 60, 41, 40, 16, 15, 6, 5.5, 5, 0]);
    const w = { currentCondition: pct, maxCondition: 100 };
    return [d, blunt, conditionPercentage(w), sharp, P.pcaaoAlterDamageBasedOnWepCondition(d, blunt, w, sharp)];
  }),
  armorReduc: [100, 92, 91, 80, 76, 75, 61, 60, 41, 40, 16, 15, 6, 5.5, 5, 0].flatMap((pct) => [true, false].map((s) => [conditionPercentage({ currentCondition: pct, maxCondition: 100 }), s, P.pcaaoAlterArmorReducBasedOnItemCondition({ currentCondition: pct, maxCondition: 100 }, s)])),
  friendly: Array.from({ length: 60 }, () => {
    const mk = () => ({ deckBoat: R() < 0.3 ? 1 : null, shipmate: R() < 0.3, refugee: R() < 0.3, defender: R() < 0.2, dead: R() < 0.2, entity: { team: R() < 0.7 ? 'PlayerAlly' : 'Enemy', bout: R() < 0.5 ? { id: pick([1, '1', 2]), side: pick([0, 1]) } : undefined } });
    const a = mk(), b = R() < 0.1 ? a : mk();
    const ally = (t) => ({ on_deck: t.deckBoat != null, shipmate: t.shipmate === true, refugee: t.refugee === true, defender: t.defender === true, dead: !!t.dead, player_ally: t.entity?.team === 'PlayerAlly', bout: t.entity?.bout ? [String(t.entity.bout.id), t.entity.bout.side] : null });
    return { a: ally(a), b: ally(b), same: a === b, out: [FF.isShipmate(a), FF.isRefugee(a), FF.sparedBySwing(a), FF.sparedByPlayer(a), FF.boutTeammates(a, b)] };
  }),
  share: [[50, 100], [0, 100], [100, 0], [NaN, 100], [10, -1], [150, 100]].map(([h, m]) => [h, m, HS.healthShare({ health: h, maxHealth: m }), HS.wordShare(h, m)]),
  relayShare: [0.5, -1, 2, NaN, null].map((v) => [v, HS.healthShare({ relayHealth: true, relayShare: () => v })]),
  foeScaled: Array.from({ length: 30 }, () => { const p = R() < 0.2, s = pick([undefined, 1, 0.5, 1.5, 2.25, 0.01]), d = pick([0, 1, 7, 33]); return [p, s ?? null, d, F.foeDamageScaled({ isPlayer: p, damageScale: s }, d)]; }),
  natural: Array.from({ length: 30 }, () => { const s = { endurance: int(0, 100), strength: int(0, 100), willpower: int(0, 100) }; return [s.endurance, s.strength, s.willpower, P.pcaaoNaturalDamageResistance({ stats: s })]; }),
  monsterHide: Array.from({ length: 50 }, (_, c) => [c, int(1, 200), R() < 0.5, P.pcaaoNaturalDamageResistance({ stats: { endurance: int(30, 90), strength: 50, willpower: 50 } })]).map(([c, d, b, n]) => [c, d, b, n, P.pcaaoPercentageReductionCalculationForMonsters(null, { careerIndex: c }, d, b, n)]),
  rows: Object.fromEntries(Object.entries(P.PCAAO_REDUCTION_ROWS).map(([k, v]) => [k, Array.from({ length: 10 }, (_, i) => v[i + 1])])),
  clawMetalMax: CLAW_METAL_MAX,
};

// ---- the PvP laws ---------------------------------------------------------------------------------------------------
const pvp = {
  arrowScale: [0, 1, 39, 40, 41, 100, NaN].map((l) => [l, TRI.pvpArrowScale(l), TRI.pvpSpellScale(l)]),
  spellCrit: Array.from({ length: 40 }, () => {
    const crit = pick([0, 5, int(0, 100), int(100, 1000)]), luck = pick([0, 25, 50, 74, 75, 100, int(0, 100)]);
    const c = { skills: { 34: crit, 22: int(0, 900) }, stats: { luck } };
    const { chance, mult } = SC.pvpSpellCrit(c);
    const roll = R(), harm = pick([0, 10, 33.5, 120]);
    return { crit: skillValue(c, 34), luck: liveStat(c, 'luck'), destruction: skillValue(c, 22), chance, mult, hold: SC.pvpCastHold(c), roll, harm, harmed: SC.pvpCritHarm(harm, c, () => roll) };
  }),
  buffs: (() => {
    const fx = Array.from({ length: 20 }, () => ({ kind: pick(['fortifyAttribute', 'damageHealth', 'shield', 'paralyze', 'chameleon']), ended: R() < 0.2, heldItem: R() < 0.2, roundsRemaining: pick([1, 12, 13, 50, 300]) }));
    const before = fx.map((a) => ({ kind: a.kind, ended: a.ended, held_item: a.heldItem, rounds_remaining: a.roundsRemaining }));
    const cut = BUF.capPvpBuffs({ activeEffects: fx });
    return { before, cut, after: fx.map((a) => a.roundsRemaining) };
  })(),
  siege: {
    clamp: [-5, 0, 0.4, 0.5, 1.5, 9999.4, 10000, 10001, NaN, 1e9].map((n) => [n, SIEGE.siegeCastClamp(n)]),
    kinds: ['arrow', 'melee', 'spell'].map((b) => [b, SIEGE.siegeBlowKind(b)]),
    barred: [[43], [14], [4, 43], [4], []].map((t) => [t, SIEGE.siegeSpellBarred({ effects: t.map((type) => ({ type })) })]),
    element: [0, 2, 4, 5, -1, 1.5, null].map((e) => [e, SIEGE.pvpSpellElement({ element: e })]),
    first: [[4, null, 0, false], [4, null, 2, false], [4, null, 2, true], [10, 8, 4, false], [10, 7, 4, false], [1, null, 4, false], [null, null, 4, false]].map(([type, subType, element, kit]) =>
      [type, subType, element, kit, SIEGE.pvpFirstEffect({ element, pvpKit: kit, effects: type == null ? [] : [{ type, subType }] }) ? 0 : null]),
  },
  duel: {
    swings: ['StrikeUp', 'StrikeLeft', 'Idle', 'x'].map((s) => [s, DUEL.duelSwingOf(s) ?? null]),
    condition: [[100, 100], [50, 100], [0, 100], [33, 70], [1, 0], [NaN, 100]].map(([c, m]) => [c, m, DUEL.duelWeaponOf({ templateIndex: 113, material: 0, currentCondition: c, maxCondition: m })?.c ?? null]),
    plausible: Array.from({ length: 80 }, () => {
      const melee = R() < 0.6;
      const p = [int(-400, 400), int(-5, 5), int(-400, 400)];
      const seen = [p[0] + int(-200, 200), p[1] + int(-5, 5), p[2] + int(-200, 200)];
      const mine = Array.from({ length: int(1, 3) }, () => [p[0] + int(-250, 250), p[1] + int(-4, 4), p[2] + int(-250, 250)]);
      const ring = int(5, 40);
      return { melee, p, seen, mine, ring, out: DUEL.duelBlowPlausible({ k: 'strike', by: melee ? 'melee' : 'arrow', p }, mine, seen, ring) };
    }),
    wear: Array.from({ length: 40 }, () => {
      const w = weaponOfMaterial(pick(WEAPON_TEMPLATES), int(0, 9)), a = { stats: { strength: int(10, 100) } }, d = pick([0, -3, 5, 50, 99999, 12.7]);
      return { dmg: d, top: weaponMaxDamage(w.templateIndex), str: F.damageModifier(liveStat(a, 'strength')), material: w.material, out: DUEL.duelWearDamage(d, w, a) };
    }),
  },
  guard: Array.from({ length: 30 }, () => {
    const e = player();
    const s = { Enabled: true, armorHitFormulaRedone: true, conditionBasedEffectiveness: R() < 0.7, equipmentDamageEnhanced: R() < 0.3 };
    const m = modulesOf(s);
    return { armor: fighter(e).armor, nat: P.pcaaoNaturalDamageResistance(e), modules: toSnake(m), out: GUARD.pvpArmorKept(e, m) };
  }),
  shieldShare: Array.from({ length: 20 }, () => {
    const fx = Array.from({ length: int(0, 3) }, () => ({ kind: pick(['shield', 'shield', 'chameleon']), ended: R() < 0.2, shieldRemaining: pick([0, 10, 50, 200]), ...(R() < 0.5 ? { startingShield: pick([20, 80, 400]) } : {}) }));
    const e = { activeEffects: fx, maxHealth: pick([0, 100, 400, 1000]) };
    const live = fx.filter((a) => a.kind === 'shield' && !a.ended);
    return { shielded: GUARD.pvpShielded(e), pools: live.map((a) => a.startingShield ?? a.shieldRemaining ?? 0), max_health: e.maxHealth, out: GUARD.pvpShieldShare(e) };
  }),
  dodge: [-5, 0, 3.4, 3.5, 500, 1000, 1500, NaN].map((d) => [d, EVADE.pvpDodging({ skills: { 20: d } }), skillValue({ skills: { 20: d } }, 20)]),
  armourCast: Array.from({ length: 20 }, () => {
    const mats = Array.from({ length: 7 }, () => (R() < 0.4 ? null : pick([0, 256, 512, 513, 521, 768])));
    return [mats, ACAST.PVP_ARMOUR_CAST.cost.length, mats];
  }).map(([mats]) => {
    const e = {};
    const slots = ['Head', 'RightArm', 'LeftArm', 'ChestArmor', 'Gloves', 'LegsArmor', 'Feet'];
    mats.forEach((m, i) => { if (m != null) equipTableOf(e)[EQUIP_SLOTS[slots[i]]] = { group: 'Armor', templateIndex: 102, material: m }; });
    return { mats, out: ACAST.pvpArmourCast(e) };
  }),
};

const exact = (_k, v) => (typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? (Object.is(v, -0) ? '-0' : String(v)) : v);
const write = (name, v) => writeFileSync(join(out, name), JSON.stringify(v, exact));
write('stock.json', stock);
write('pcaao.json', pcaao);
write('ladder.json', ladder);
write('scalar.json', scalar);
write('pvp.json', pvp);

// leave the process as it came: the next fixture in run-all.mjs reads the same formulas
if (pcaaoWasOn) P.installPcaao();
F.registerAttackResolutionListener('fixture', null);
