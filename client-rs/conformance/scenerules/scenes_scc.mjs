// Rules the drawing thread flagged back (scc-gate, scc-deeproads): the gate's stand-ins (stand_in.rs) and the deep's
// share (deep_water.rs stands_the_deep, deep_max_live_near).
import * as GB from '../../../src/world/gate/gateBoss.js';
import { standsTheDeep, deepWatersEnemySettingsNear, DEEP_SHARE_RADIUS } from '../../../src/scenes/deepWater/deepWatersHost.js';
import { deepWatersEnemySettings } from '../../../src/scenes/deepWater/deepWatersHost.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
c.add('wholes', [], [GB.STAND_IN_WHOLE, GB.EG_STAND_IN_WHOLE, GB.BOSS_ARMOR, GB.CRYSTAL_ARMOR]);
for (const lv of [1, 7, 30, 60, 61, 0, -5, 2.5])
  for (const bx of [null, 'fn-null', 'throw', 0.5, 1, 1.1, 1.25, 12.5, 99, NaN, Infinity, '2'])
    c.add('blowCap', [bx, lv], GB.standInBlowCap(bx === null ? {} : { relayBlowX: () => { if (bx === 'throw') throw new Error('x'); return bx === 'fn-null' ? null : bx; } }, lv));
const look = { mobile: 2 };
const view = (e) => ({ name: e.name, armor: e.armor, armorValues: e.armorValues, whole: e.maxHealth, health: e.health, minMetalToHit: e.minMetalToHit, skills: e.skills === 0 ? 0 : null, crystal: e.crystal ?? null, crystalC: e.crystalC ?? null, hostI: e.hostI ?? null, pacifyImmune: e.pacifyImmune, spareGear: e.spareGear, relayHealth: e.relayHealth });
c.add('standIn', ['boss', 'Lord Ruhn', null], view(GB.bossStandIn(look, 'Lord Ruhn')));
for (const k of [null, 0, 3]) c.add('standIn', ['crystal', null, k], view(GB.crystalStandIn(look, k)));
for (const i of [null, 2]) c.add('standIn', ['host', 'Imp', i], view(GB.hostStandIn({ mobile: 5, name: 'Imp' }, i)));
c.add('standIn', ['breach', 'Lord Ruhn', null], view(GB.breachStandIn(GB.bossStandIn(look, 'Lord Ruhn'))));
for (const [eye, feet, h, r] of [
  [[0, 1.6, 0], [3, 0, 4], 6, 1.8], [[3, 1.6, 4], [3, 0, 4], 6, 1.8], [[0, 9, 0], [1, 0, 0], 4, 0.5], [[0, -3, 0], [0, 0, 2], 4, 0.5],
  [[4000, 50, -2500], [4002, 48, -2499], 3, 1], [[0, 0, 0], [NaN, 0, 0], 2, 1], [[1, 1, 1], [1.5, 1, 1], 2, 1],
]) {
  const R = GB.bossReach(eye, { feet, height: h, radius: r });
  c.add('bossReach', [eye, feet, h, r], [R.point, R.dist]);
}
// the deep's share: past the Bay (far coordinates), ids that sort as strings, the hysteresis
const R = DEEP_SHARE_RADIUS;
for (const [me, feet, peers] of [
  ['b', [0, 0, 0], []],
  [null, [0, 0, 0], [{ id: 'a', feet: [1, 0, 1] }]],
  ['b', null, [{ id: 'a', feet: [1, 0, 1] }]],
  ['b', [0, 0, 0], [{ id: 'a', feet: [R, 0, 0] }]],
  ['b', [0, 0, 0], [{ id: 'a', feet: [R + 1, 0, 0] }]],
  ['b', [0, 0, 0], [{ id: 'a', feet: [R * 1.25, 0, 0] }]],
  ['b', [0, 0, 0], [{ id: 'a', feet: [R * 1.25 + 0.01, 0, 0] }]],
  ['10', [90000, 0, -70000], [{ id: '9', feet: [90100, 0, -70000] }]],
  ['c', [0, 0, 0], [{ id: 'a', feet: [150, 0, 0] }, { id: 'b', feet: [-150, 0, 0] }]],
  ['c', [0, 0, 0], [{ id: 'a', feet: [300, 0, 0] }, { id: 'b', feet: [150, 0, 0] }]],
  ['a', [0, 0, 0], [{ id: 'a', feet: [0, 0, 0] }, { id: 'b', feet: [1, 0, 0] }]],
])
  for (const standing of [true, false]) c.add('standsTheDeep', [me, feet, peers, standing], standsTheDeep(me, feet, peers, standing));
const base = deepWatersEnemySettings().maxLive;
for (const n of [0, 1, 3, base, base + 5, -1, NaN]) c.add('maxLiveNear', [base, n], deepWatersEnemySettingsNear(n).maxLive);
console.log(`scenerules scenes_scc: ${c.write('scenes_scc.json')} cases`);
