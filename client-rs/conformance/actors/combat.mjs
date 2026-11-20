// The combat rules dfo-actors holds (src/combat/: combatStats.js's own terms, bloodMarks.js's drop arc, the Diverse
// Weapons index rules, swapPace.js, pcaaoMeanerMonsters.js, rriEnemyEquipment.js's picks, combatVoices.js), over
// scripted and seeded cases. crates/dfo-actors/tests/combat.rs replays them.
import { part, rng } from './enc.mjs';
import { computeCombatStats, criticalModel, referenceFoe, REFERENCE_FOES, signed } from '../../../src/combat/combatStats.js';
import { pcaaoModules, uninstallPcaao } from '../../../src/combat/pcaao.js';
import { SKILLS, skillValue } from '../../../src/systems/skills.js';
import { liveStat } from '../../../src/systems/statMods.js';
import { dropArc, dropAt, DROP_GRAVITY, DROP_LAUNCH, DRIP_LAUNCH } from '../../../src/combat/blood/bloodMarks.js';
import { DIVERSE_WEAPONS_STEMS } from '../../../src/combat/diverseWeapons/diverseWeaponsIndex.js';
import { hasDiverseWeaponsSprite, DIVERSE_WEAPONS_SPRITE_COUNT } from '../../../src/combat/diverseWeapons/diverseWeaponsAssets.js';
import { diverseWeaponsIconEntries } from '../../../src/combat/diverseWeapons/diverseWeaponsIcons.js';
import { swapPace } from '../../../src/combat/weapon/swapPace.js';
import { MEANER_MONSTERS, meanerMonstersRow } from '../../../src/combat/pcaaoMeanerMonsters.js';
import { getArmorTemplateIndex, convertOrcish } from '../../../src/combat/rriEnemyEquipment.js';
import { setModSetting } from '../../../src/systems/modSettings.js';
import { rollVoiceRace, raceGenderAttackSound, raceGenderPainSound, combatVoice, playerVoice, isHeavyDamage } from '../../../src/combat/combatVoices.js';

const P = part('combat');
const R = rng(23);
const NUMS = [0, -0, 1, -1, 0.5, 2, 25, 49, 50, 51, 99, 100, 101, 150, 1e-9, 1e9, NaN, Infinity, -Infinity];
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const num = (lo, hi) => (R() < 0.15 ? pick(NUMS) : lo + R() * (hi - lo));
// a replayable stream: the case writes the draws it handed out
const tape = () => { const t = []; const f = () => { const v = R(); t.push(v); return v; }; f.t = t; return f; };

// ---- combatStats.js -------------------------------------------------------------------------------------------
for (let i = 0; i < 60; i++) {
  const crit = R() < 0.2 ? pick([0, 1, 3, 9, 10, 100, 150, -5, NaN]) : Math.floor(R() * 100);
  const luck = R() < 0.2 ? pick([0, 50, 100, 149, 150, 151, 200, NaN]) : Math.floor(R() * 100);
  for (const [overhaul, dmg] of [[false, false], [true, false], [true, true]]) {
    const e = { skills: { [SKILLS.CriticalStrike]: crit }, stats: { luck } };
    // the law reads the live values; the case carries them as read
    P.put('crit', [skillValue(e, SKILLS.CriticalStrike), liveStat(e, 'luck'), overhaul, dmg], criticalModel(e, { overhaul, modules: { criticalStrikesIncreaseDamage: dmg } }));
  }
}
for (const lvl of [0, 1, 5, 14, 15, 30, -3, 0.5]) for (const def of REFERENCE_FOES) {
  const f = referenceFoe(lvl, def);
  P.put('refFoe', [lvl, def.id], { skills: f.skills, armor: f.armorValues[0] });
}
const stats = (o = {}) => ({ strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, ...o });
const skillsAll = (v, o = {}) => ({ ...Object.fromEntries(Array.from({ length: 35 }, (_, i) => [i, v])), ...o });
const mkPlayer = (o = {}) => ({
  isPlayer: true, level: 5, raceId: 1, stats: stats(), skills: skillsAll(40), health: 50, maxHealth: 60, items: [],
  career: { weaponArmorShieldsBitfield: 0, abilityFlagsAndSpellPointsBitfield: 0 }, armorValues: new Array(7).fill(100),
  reflexes: 2, biographyAvoidHitMod: 0, ...o,
});
uninstallPcaao();
for (let i = 0; i < 14; i++) {
  const st = { strength: 20 + Math.floor(R() * 80), agility: 20 + Math.floor(R() * 80), speed: 20 + Math.floor(R() * 80), luck: 20 + Math.floor(R() * 80) };
  const p = mkPlayer({ level: 1 + Math.floor(R() * 30), stats: stats(st), skills: skillsAll(Math.floor(R() * 100), { [SKILLS.CriticalStrike]: Math.floor(R() * 100), [SKILLS.Backstabbing]: pick([0, 1, 2, 50, 120]) }) });
  const weapon = R() < 0.3 ? null : { group: 'Weapons', templateIndex: pick([113, 116, 120, 122, 124, 127, 130]), material: Math.floor(R() * 10), flags: 0, maxCondition: 1e9, currentCondition: 1e9, name: 'W' };
  const overhaul = i % 2 === 1;
  const dmg = i % 4 === 3;
  const modules = pcaaoModules((k) => ({ Enabled: true, armorHitFormulaRedone: true, criticalStrikesIncreaseDamage: dmg })[k], () => undefined);
  const s = computeCombatStats(p, { core: overhaul ? 'overhaul' : 'classic', weapon, modules });
  P.put('card', { overhaul, dmg, stats: st, crit: skillValue(p, SKILLS.CriticalStrike), backstab: skillValue(p, SKILLS.Backstabbing), luck: liveStat(p, 'luck') }, {
    crit: s.crit, backstab: s.backstab.chance,
    effects: [s.attributes.find((a) => a.key === 'agility').effect, s.attributes.find((a) => a.key === 'speed').effect, s.attributes.find((a) => a.key === 'luck').effect],
    swings: s.swings.map((w) => w.byFoe.map((b, fi) => ({ terms: b.terms, hit: b.hit, hitPlain: b.hitPlain, hitCrit: b.hitCrit, avg: b.dmg.avg, critAvg: b.dmg.critAvg, perSwing: b.perSwing, fi }))),
  });
}
for (const n of [0, -0, 3, -3, 0.5, -2.25, 1e21, -1e-7, NaN]) P.put('signed', [n], signed(n));

// ---- bloodMarks.js ------------------------------------------------------------------------------------------
for (let i = 0; i < 120; i++) {
  const from = [num(-5, 5), num(-2, 4), num(-5, 5)], to = [num(-5, 5), num(-3, 5), num(-5, 5)];
  const g = R() < 0.8 ? DROP_GRAVITY : num(-2, 20);
  const launch = R() < 0.5 ? DROP_LAUNCH : DRIP_LAUNCH;
  const t = tape();
  const arc = dropArc(from, to, t, g, launch);
  const ts = [num(-0.5, 1.5), num(0, 1), 0, Infinity];
  P.put('dropArc', { from, to, g, drip: launch === DRIP_LAUNCH, tape: t.t, ts }, { arc, at: arc ? ts.map((x) => dropAt({ ...arc, from, to }, x, [0, 0, 0], g)) : null });
}

// ---- the Diverse Weapons index ------------------------------------------------------------------------------
P.put('dwStems', [], Object.entries(DIVERSE_WEAPONS_STEMS));
P.put('dwCount', [], DIVERSE_WEAPONS_SPRITE_COUNT);
P.put('dwIcons', [], diverseWeaponsIconEntries());
{
  const keys = Object.keys(DIVERSE_WEAPONS_STEMS);
  const names = ['w_0', 'w_1', '', 'LONGSWORD.CIF_0-0', 'LONGSWORD.CIF_0-0_Iron', 'LONGSWORD.CIF_0-0_Bogus', 'LONGSWORD.CIF_0-0_', 'x\n233_0-0', '233_0-0_Silver_x', '233_5-0_Elven', 'w_LONGSWORD.CIF_0-0_Iron', 'a_1-2_b_3-4', '_1-2'];
  for (let i = 0; i < 300; i++) {
    const k = pick(keys);
    names.push(R() < 0.3 ? k : `${k}_${pick(['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric', 'Glass', 'iron'])}`);
  }
  for (const n of names) P.put('dwHas', [n], hasDiverseWeaponsSprite(n));
}

// ---- swapPace.js, pcaaoMeanerMonsters.js --------------------------------------------------------------------
for (const pvp of [true, false]) P.put('swapPace', [pvp], swapPace(pvp));
const base = { minDamage: -1, maxDamage: -1, minHealth: -1, maxHealth: -1, level: -1, armorValue: -1, team: 'x' };
for (let m = -1; m < 46; m++) for (const on of [true, false]) P.put('meaner', [m, on], meanerMonstersRow(m, base, on));
P.put('meanerCount', [], Object.keys(MEANER_MONSTERS).length);

// ---- rriEnemyEquipment.js -------------------------------------------------------------------------------------
setModSetting('roleplay-realism-items', 'Enabled', true);
for (const newArmor of [false, true]) {
  setModSetting('roleplay-realism-items', 'newArmor', newArmor);
  for (const slot of ['ChestArmor', 'LegsArmor', 'LeftArm', 'RightArm', 'Feet', 'Gloves', 'Head', 'Shield', '']) {
    for (const [c, l] of [[false, false], [true, false], [false, true], [true, true]]) {
      const t = tape();
      P.put('rriArmor', { slot, chain: c, leather: l, newArmor, tape: t.t }, getArmorTemplateIndex(slot, c, l, t));
    }
  }
}
for (let i = 0; i < 40; i++) {
  const mob = pick([24, 23, 22, 128]);
  const team = R() < 0.7 ? 'Orcs' : 'Humans';
  const wm = () => Math.floor(R() * 10);
  const am = () => pick([0x0000, 0x0100, 0x0103, 0x0200, 0x0204, 0x0205, 0x0206, 0x0207, 0x0209]);
  const eq = {
    rightHand: { group: 'Weapons', templateIndex: 120, material: wm() }, leftHand: R() < 0.5 ? null : { group: 'Weapons', templateIndex: 113, material: wm() },
    armorPieces: [{ material: am(), item: { group: 'Armor', templateIndex: 102, material: 0 } }, { material: am() }],
  };
  eq.armorPieces[0].item.material = eq.armorPieces[0].material;
  const before = { r: eq.rightHand.material, l: eq.leftHand?.material ?? null, a: eq.armorPieces.map((a) => a.material) };
  const t = tape();
  convertOrcish({ mobileType: mob, basics: { team } }, eq, t);
  P.put('orcish', { mob, team, before, tape: t.t }, { r: eq.rightHand.material, l: eq.leftHand?.material ?? null, a: eq.armorPieces.map((a) => a.material) });
}

// ---- combatVoices.js --------------------------------------------------------------------------------------------
for (let i = 0; i < 20; i++) { const t = tape(); P.put('voiceRace', { tape: t.t }, rollVoiceRace(t)); }
for (let race = 0; race <= 9; race++) for (const gender of ['male', 'female']) for (let k = 0; k < 4; k++) {
  const heavy = k % 2 === 1;
  const t1 = tape(); const a = raceGenderAttackSound(race, gender, t1);
  const t2 = tape(); const p = raceGenderPainSound(race, gender, heavy, t2);
  const t3 = tape(); const cv = combatVoice({ race, gender, isAttack: k < 2, heavyDamage: heavy, rolls: t3 });
  const t4 = tape(); const pv = playerVoice({ race, gender, isAttack: k < 2, heavyDamage: heavy, rolls: t4 });
  P.put('voice', { race, gender, heavy, attack: k < 2, t1: t1.t, t2: t2.t, t3: t3.t, t4: t4.t }, { a, p, cv, pv });
}
for (const [d, m] of [[25, 100], [24, 100], [24.9, 99], [0, 3], [1, 3], [-1, -3], [NaN, 10], [10, NaN], [5, Infinity]]) P.put('heavy', [d, m], isHeavyDamage(d, m));

console.log(`actors/combat: ${P.done()} cases`);
