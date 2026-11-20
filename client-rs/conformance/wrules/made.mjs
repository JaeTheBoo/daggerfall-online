// world/gate/gateArena.js and world/ketch/ketchShip.js: the made places' records and the court's rules.
import * as G from '../../../src/world/gate/gateArena.js';
import * as K from '../../../src/world/ketch/ketchShip.js';
import { wrulesCases, mulberry32 } from './cases.mjs';

const c = wrulesCases();
const rng = mulberry32(31);

c.add('courtText', [], G.COURT_TEXT);
c.add('consts', [], [G.ARRIVE_Z, G.WAY_IN_Z, G.EXIT_HALF_W, G.EXIT_H, G.COURT_DOOR_DEPTH, G.PORTAL_AFTER_MS, G.PORTAL_RISE_MS,
  G.PORTAL_CLOSE_MS, G.WAY_IN_HOLD_MS, G.WAY_IN_OPEN_MS, G.WAY_IN_NEAR_M, G.COURT_SILENT_MS, G.COURT_DOOR_WAIT_MS,
  G.COURT_FRAME_GAP_MS, G.PORTAL_DROP, G.GATE_LANDING_M, G.GATE_ARENA_BLOCK, G.GATE_ARENA_BLOCK_INDEX, G.GATE_ARENA_LOCATION_ID,
  K.KT_SHIP_BLOCK, K.KT_SHIP_BLOCK_INDEX, K.KT_SHIP_LOCATION_ID]);
for (let i = 0; i < 200; i++) {
  const fell = Math.round(rng() * 1e5), t = fell + Math.round(rng() * 9000) - 1000, end = fell + Math.round(rng() * 20000);
  c.add('portalFade', [t, fell, end], G.portalFade(t, fell, end));
}
for (const [o, dt, held] of [[0, 100, true], [0.9, 300, true], [1, 100, false], [0.5, 1e9, false], [NaN, 50, true], [-2, NaN, true], [3, 0, false], [0.2, -50, true]])
  c.add('wayInStep', [o, dt, held], G.wayInStep(o, dt, held));
const days = [null, 0, 1, 2, 3, 10, 57, 123, 400, 1.5, -1];
for (let d = 0; d < 60; d++) days.push(d * 7 + 3);
for (const day of days) {
  c.add('gateArenaBlock', [day], G.gateArenaBlock(day));
  c.add('arrivalOf', [day], G.arrivalOf(G.planOfDay(day)));
}
for (let i = 0; i < 300; i++) {
  const day = days[i % days.length];
  const xa = Array.from({ length: 6 }, () => (rng() < 0.4 ? rng() * 5000 : null));
  const now = rng() * 8000;
  const pos = [rng() * 120 - 30, 0, rng() * 120 - 30];
  const a = G.courtArena(xa, now, day);
  c.add('courtClamp', [pos, xa, now, day, i % 3 ? 0 : 1.5], a.clamp(pos, i % 3 ? 0 : 1.5));
}
for (const at of [[0, 0], [3.5, -7], [-12, 20]]) {
  const door = G.portalDoor(at);
  c.add('portalDoor', [at], door);
  c.add('courtDoorAabb', [at], G.courtDoorAabb(door));
}
c.add('courtDoorAabbX', [], G.courtDoorAabb({ matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 4, 1, 9, 1], centre: { x: 0, y: 2.3, z: 0 }, normal: { x: 1, y: 0, z: 0.5 } }));
const tr = (px, py) => [(px - 500) * 819.2, 0, (250 - py) * 819.2];
const h = (x, z) => (x > 1e6 ? NaN : 0.01 * x - 0.02 * z);
for (const g of [{ day: 5, px: 10, py: 20, spot: [100, 200] }, { day: 1.5, yaw: 0.7, px: -40, py: 600, spot: [3, 4] }, { yaw: 2, px: 2000, py: -10, spot: [0, 0] },
  { px: 1, py: 1, spot: [1, 1] }, { day: 77, px: 900, py: 400, spot: [500, 10] }, { day: 9, px: 3000, py: 0, spot: [1, 1] }, null, { day: 3, px: 1, py: 1 }])
  c.add('gateLandingFor', [g], G.gateLandingFor(g, { pixelTranslation: tr, heightAt: h }));
c.add('gateArenaLocation', [12, 'Wayrest', 17, 'Wayrest', [231, 2], null], G.gateArenaLocation({ day: 12, near: 'Wayrest', regionIndex: 17, regionName: 'Wayrest', landing: null }));
c.add('gateArenaLocation', [3, '', -1, '', [228, 1], { pos: [1, 2, 3] }], G.gateArenaLocation({ day: 3, climate: { worldClimate: 228, climateType: 1 }, landing: { pos: [1, 2, 3] } }));
for (const [n, owner] of [[1, '0123456789abcdef'], [70000, 'ffffffffffffffff'], [1.5, '0123456789abcdef'], [2, 'nothex']])
  c.add('ketchShipLocation', [n, owner, 17, 'Daggerfall', [231, 2]], K.ketchShipLocation({ n, owner }));
c.add('ketchShipBlock', [], K.ketchShipBlock());
const real = { getBlockIndex: () => -7, getBlock: () => null };
for (const name of ['GATECOURT.RDB', 'SKYKETCH.RDB', 'N0000001.RDB'])
  c.add('madeBlockIndex', [name], [G.gateArenaBlocks(null).getBlockIndex(name), K.ketchShipBlocks(null).getBlockIndex(name)]);
console.log(`wrules/made: ${c.write('made.json')} cases`);
