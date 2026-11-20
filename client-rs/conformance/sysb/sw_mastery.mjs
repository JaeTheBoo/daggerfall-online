// The weapon past 100 (crates/dfo-sysb/src/sw/weapon_mastery.rs): weaponMastery.js on sheets with climbs, gear and
// beast form, weapons of each family, and foes at each half of their health.
import * as wm from '../../../src/systems/weaponMastery.js';
import { weaponSkillUsed } from '../../../src/characters/weapons.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const sheet = (o) => ({ isPlayer: true, _online: true, level: 30, ...o });
const ents = [
  sheet({ skills: { 29: 200, 28: 160, 31: 180, 32: 140, 33: 120, 30: 190 }, masteredSkills: [28, 29, 30, 31, 32, 33] }),
  sheet({ skills: { 29: 200, 31: 200 }, masteredSkills: [29], _mods: { skills: { 29: 30, 31: 900, 30: 20 } } }),
  sheet({ skills: { 29: 150 }, masteredSkills: [29], _enchantMods: { skillMods: { 29: 12, 28: -5 } } }),
  sheet({ skills: { 29: 200 }, masteredSkills: [29], isInBeastForm: true, _mods: { skills: { 29: 10 } } }),
  sheet({ skills: { 29: 200 }, masteredSkills: [29], peer: true }),
  sheet({ skills: { 29: 200 }, masteredSkills: [29], peer: true, servedPlayer: true }),
  sheet({ skills: { 29: 200 }, masteredSkills: [29], isPlayer: false }),
  sheet({ skills: { 32: 200 }, masteredSkills: [32], _mentor: { level: 10 }, _mods: { skills: { 32: 40 } } }),
  sheet({ skills: { 29: 90 }, masteredSkills: [] }),
];
const weapons = [
  null,
  { group: 'Weapons', templateIndex: 118 },
  { group: 'Weapons', templateIndex: 113 },
  { group: 'Weapons', templateIndex: 127 },
  { group: 'Weapons', templateIndex: 124 },
  { group: 'Weapons', templateIndex: 129 },
  { group: 'Weapons', templateIndex: 560 },
  { group: 'Armor', templateIndex: 103 },
  { group: 'Armor', templateIndex: 104 },
  { group: 'Weapons', templateIndex: 131 },
];
// the skill each template uses (characters/weapons.js weaponSkillUsed): the Rust piece carries it
const wj = (w) => (w ? { ...w, skillUsed: weaponSkillUsed(w.templateIndex) ?? null } : null);
const targets = [
  null,
  { health: 100, maxHealth: 100 },
  { health: 30, maxHealth: 100 },
  { health: 50, maxHealth: 100 },
  { health: 50, maxHealth: 0 },
  { relayHealth: true, relayShare: () => 0.2 },
  { relayHealth: true },
  { health: 10, maxHealth: 100, isPlayer: true },
  { health: 10, maxHealth: 100, warded: true },
];
const tj = (t) => (t ? { ...t, relayShare: t.relayShare ? t.relayShare() : undefined } : null);
for (const skill of [29, 28, 30, 31, 32, 33, 1.5, null, 99])
  for (let i = 0; i < ents.length; i++)
    for (const online of [true, false])
      c.add('climbGear', [ents[i], skill, online], [wm.weaponClimb(ents[i], skill, { online }), wm.weaponGearPct(ents[i], skill, { online })]);
for (const w of weapons) c.add('blowSkillOf', [wj(w)], wm.blowSkillOf(w));
for (let i = 0; i < ents.length; i++)
  for (const w of weapons)
    for (const t of targets)
      c.add('weaponPastPct', [ents[i], wj(w), tj(t)], wm.weaponPastPct(w, ents[i], t ?? {}, { online: true }));
// the blow: a run of blows, the fraction carried per weapon (online is the served record: no page lane in node)
for (let i = 0; i < ents.length; i++) {
  wm._resetWeaponMasteryForTests();
  const e = { ...ents[i], servedPlayer: ents[i].servedPlayer ?? true };
  const out = [];
  const plan = [];
  for (let k = 0; k < 30; k++) {
    const wi = k % 4, ti = (k * 7) % targets.length, dmg = [7, 13, 0, -2, 31, 2.5, NaN][k % 7], est = k % 5 === 4;
    plan.push([wi, ti, dmg, est]);
    out.push(wm.weaponMasteryBlow(weapons[wi], dmg, e, targets[ti], est ? { estimate: true } : null));
  }
  c.add('weaponMasteryBlow', [e, weapons.slice(0, 4).map(wj), targets.map(tj), plan], out);
}
for (let i = 0; i < ents.length; i++)
  for (const fam of ['shortBlade', 'longBlade'])
    c.add('weaponMasteryPace', [{ ...ents[i], servedPlayer: true }, fam], wm.weaponMasteryPace({ entity: { ...ents[i], servedPlayer: true } }, { family: fam }));
c.add('weaponMasteryPace', [null, 'shortBlade'], wm.weaponMasteryPace({}, { family: 'shortBlade' }));
console.log(`sysb sw_mastery: ${c.write('sw_mastery.json')} cases`);
