// What a piece's power does between players (src/combat/pvpGearPowers.js) against
// crates/dfo-rulesc/src/combat/pvp_gear.rs: fixtures/rulesc/combat_pvp_gear.json. Each seed plays a script on one
// wearer: the case hands the Rust side what its host reads (the worn powers, the striking piece's damage lines, the
// sky, the foe's sight) and the JS's answers.
import * as G from '../../../src/combat/pvpGearPowers.js';
import { readLines } from '../../../src/systems/loot/lootRarity.js';
import { isHandWraps } from '../../../src/characters/handWrapsIds.js';
import { isNight } from '../../../src/world/worldClock.js';
import { skyMinutes, setWorldMinutes } from '../../../src/systems/worldTick.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], G.PVP_GEAR);
const IDS = ['anseis-edge', 'tsaesci-fang', 'gauntlets-of-the-rose', 'mountains-root', 'aegis-of-dawn', 'witch-sisters-ring', 'nightwhisper', 'glenmoril-bow', 'gortwogs-cleaver', 'warp-edge', 'the-warden', 'night-mothers-embrace', 'wall-of-daggerfall', 'duelists-vambrace'];
const sights = { a: { h: 80, fighting: true }, b: { h: 20, fighting: false }, c: { h: null, fighting: false } };
for (let seed = 1; seed <= 80; seed++) {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const piece = (id, weapon) => ({ rarity: pick(['legendary', 'legendary', 'rare', 'gilded']), legendary: id, imprint: id, gilded: id, group: weapon ? 'Weapons' : 'Armor', templateIndex: weapon ? pick([113, 563]) : 100, affixes: rnd() < 0.5 ? [{ id: 'damage', value: pick([3, 5, 12]) }] : [] });
  const slots = Array.from({ length: 2 + Math.floor(rnd() * 4) }, () => piece(pick(IDS), rnd() < 0.4));
  const entity = { equip: { slots }, health: Math.floor(rnd() * 100), maxHealth: pick([100, 0]) };
  G._resetPvpGearForTests();
  G.setPvpFoeSight((id) => sights[id] ?? { h: null, fighting: false });
  let now = 1000;
  G._setPvpGearClockForTests(() => now);
  const ops = [];
  const outs = [];
  for (let k = 0; k < 20; k++) {
    now += pick([0.5, 2, 5, 30, 61]);
    const minutes = pick([0, 300, 720, 1300]);
    setWorldMinutes(minutes);
    const weapon = rnd() < 0.3 ? null : pick(slots.filter((s) => s.group === 'Weapons').concat([null]));
    const foe = pick(['a', 'b', 'c', null]);
    const op = pick(['pct', 'pct', 'flat', 'landed', 'struck', 'kept', 'guard']);
    const striking = weapon ?? slots.find(isHandWraps) ?? null;
    const worn = G.pvpWornPowers(entity).map((w) => [Object.fromEntries(Object.entries(w.power).filter(([k]) => !['name', 'brief', 'text'].includes(k))), w.item.group === 'Weapons', w.item === striking]);
    const read = {
      line: readLines(striking).reduce((n, a) => n + (a?.id === 'damage' ? a.value : 0), 0),
      bare: !weapon || isHandWraps(weapon),
      share: entity.maxHealth > 0 ? entity.health / entity.maxHealth : 1,
      night: isNight(skyMinutes()),
      foe,
      sight: foe != null ? sights[foe] : null,
    };
    ops.push([op, now, worn, read]);
    if (op === 'pct') outs.push(G.pvpGearBlowPct(entity, weapon, now, foe));
    else if (op === 'flat') outs.push(G.pvpGearBlowFlat(entity, weapon, foe));
    else if (op === 'landed') outs.push(G.pvpGearLanded(entity, now, foe) ?? null);
    else if (op === 'struck') outs.push(G.pvpGearStruck(entity, now) ?? null);
    else if (op === 'kept') outs.push(G.pvpGearKept(entity, now));
    else outs.push(G.pvpGuardWithGear([10, 33, 0, 57], entity));
  }
  add('gearScript', [ops], outs);
}
G._resetPvpGearForTests();
G._setPvpGearClockForTests(null);
setWorldMinutes(0);
console.log(`combat_pvp_gear: ${write('combat_pvp_gear.json')} cases`);
