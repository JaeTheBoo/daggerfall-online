// Part a's champions, building hours and ambient text (crates/dfo-sysa), run on the real JS and recorded for
// crates/dfo-sysa/tests/a_misc.rs. Deterministic: every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as champ from '../../../src/systems/champions.js';
import * as locks from '../../../src/systems/buildingLocks.js';
import * as at from '../../../src/systems/ambientText.js';
import { lootRarityOn } from '../../../src/systems/loot/lootRarity.js';

const { add, write } = sysaCases();

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261122);
const num = (lo, hi) => Math.round((lo + R() * (hi - lo)) * 1e4) / 1e4;
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

// champions
const on = lootRarityOn();
add('champ.on', [], on);
for (let i = 0; i < 40; i++) {
  const records = Array.from({ length: int(0, 40) }, () => (R() < 0.1 ? null : { allied: R() < 0.1, ...(R() < 0.05 ? { champion: 1 } : {}) }));
  const key = pick([int(0, 1e6), int(-1e6, 0), num(0, 9e9), 'x']);
  const before = clone(records);
  const n = champ.markDungeonChampions(records, key);
  add('champ.mark', [before, key], [n, clone(records)]);
}
champ._resetStreetChampionsForTests();
{
  const rolls = [];
  for (let i = 0; i < 400; i++) {
    const feet = pick([[num(-500, 500), 0, num(-500, 500)], null, ['x', 0, 1]]);
    const mt = int(0, 300);
    rolls.push([clone(feet), mt, champ.rollStreetChampion(feet, mt)]);
  }
  add('champ.street', [], rolls);
}
for (let i = 0; i < 200; i++) {
  const e = { level: pick([1, 2, 3, 10, '5', undefined]), mobileType: pick([146, 1, 20]), team: pick([undefined, 'PlayerAlly', 'Enemy']), maxHealth: pick([int(1, 300), undefined]), healthMult: pick([undefined, 1.5]), damageScale: pick([undefined, 2, NaN]), stats: pick([undefined, { speed: int(0, 99) }, {}]) };
  const ti = pick([0, 1, 2, 3, 4, 5, -1, 1.5]);
  const before = clone(e);
  const ok = champ.applyChampion(e, ti, { own: false });
  add('champ.apply', [before, ti], [ok, clone(e)]);
}
for (let i = 0; i < 150; i++) {
  const att = { champion: pick(['vampiric', 'thorned', 'mighty', 2, undefined]), health: pick([int(1, 100), 0]), maxHealth: pick([int(50, 120), undefined]) };
  const dmg = pick([int(1, 60), 0, -3, num(0, 9)]);
  const isP = R() < 0.8;
  const a2 = { ...att };
  champ.championStruck(a2, { isPlayer: isP }, dmg);
  add('champ.struck', [att, isP, dmg], a2.health);
}
for (const e of [{ properName: 'aldo' }, { properName: '' }, {}, { properName: 'élan' }, { properName: 3 }]) add('champ.proper', [e], champ.properName(e));
for (const id of ['mighty', 'thorned', 'nope']) add('champ.index', [id], champ.championIndex(id));
for (const e of [{ champion: 'mighty', mobileType: 1 }, { champion: 'swift', mobileType: 999 }, { mobileType: 1 }]) add('champ.lines', [e], champ.championLines(e));

// building hours
for (let i = 0; i < 400; i++) {
  const t = pick([int(-1, 26), int(0, 24), 1.5]);
  const hour = int(0, 25);
  const hol = pick([-1, 31, 5]);
  const online = R() < 0.5;
  add('locks.hours', [t, hour, hol, online], locks.buildingHoursState(t, { hour, holidayId: hol, online }));
}
for (let i = 0; i < 400; i++) {
  const b = { buildingType: pick([int(-1, 26), 11, 18, 24, undefined]), buildingKey: 7, factionId: pick([0, 41, undefined]) };
  const g = pick([null, { hallAccessAnytime: true, isMember: false }, { hallAccessAnytime: false, isMember: true }]);
  const opts = { hour: int(0, 24), holidayId: pick([-1, 31]), online: R() < 0.5, isHouseOwned: () => R() < 0.1, isActiveQuestBuilding: () => false, guildForBuilding: () => g, ownsShip: R() < 0.5 };
  const owned = R() < 0.1;
  opts.isHouseOwned = () => owned;
  add('locks.unlocked', [b, clone(g), opts.hour, opts.holidayId, opts.online, owned, opts.ownsShip], locks.buildingIsUnlocked(b, opts));
}
for (const t of [0, 11, 3, 25, -1]) for (const s of [null, 'The bank']) add('locks.closed', [t, s], locks.buildingClosedText(t, { subject: s }));
for (const q of [0, 1, 7, 20, -3]) add('locks.lock', [q], locks.buildingLockValue(q));

// ambient text
for (let i = 0; i < 300; i++) {
  const w = { insideDungeon: R() < 0.3, dungeonType: int(0, 20), inLocationRect: R() < 0.5, locationType: pick([int(0, 15), 65535]), isDay: R() < 0.5, climateIndex: int(220, 235), weather: pick(['sunny', 'rain', 'thunder', 'snow', 'fog', 'overcast', 'ashfall', 'x']) };
  const idx = int(0, 9),
    tail = int(0, 2);
  const key = at.ambientTextKey({ ...w, index: idx, tail });
  add('at.key', [w, idx, tail], [key, at.hasAmbientText(key)]);
}
for (const g of [{ textChance: '30', interval: '5', postTextInterval: 9, textDisplayTime: 4.7 }, {}, { textChance: 2.9 }]) add('at.settings', [g], at.readAmbientTextSettings((k) => g[k]));
for (let run = 0; run < 30; run++) {
  const seed = int(1, 1e9);
  const settings = { textChance: pick([50, 100, 0]), stdInterval: pick([5, 30]), postTextInterval: 60, textDisplayTime: 5 };
  const frames = [];
  let where = { insideDungeon: false, isDay: true, climateIndex: 231, weather: 'rain', inLocationRect: true, locationType: 0 };
  let inside = false;
  const said = [];
  const mod = at.createAmbientText({ settings: () => settings, where: () => where, insideBuilding: () => inside, say: (t, s) => said.push([t, s]), rolls: rng(seed) });
  let t = 0;
  for (let k = 0; k < 120; k++) {
    t += pick([1, 2, 7, 0.5]);
    if (R() < 0.05) where = { ...where, insideDungeon: !where.insideDungeon, dungeonType: int(0, 18) };
    inside = R() < 0.1;
    const out = mod.update(t);
    frames.push([t, clone(where), inside, out]);
  }
  add('at.run', [seed, settings], frames);
}

console.log(`sysa a_misc: ${write('a_misc.json')} cases`);
