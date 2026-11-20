// campEncounters.js against crates/dfo-rulesd systems::camp_encounters: the anchor, the window, the rolls and the
// groups (the classic tables, no mod selector; the player's own reading as the rolls take it).
import {
  campAnchorSpot, campWindowOpen, rollCampKind, campGroupBearings, rollGroupComposition, rollCampEncounter,
  rollCampEncounterOnChunkLoad, rollCampEncountersOnChunkLoad, CAMP_WINDOW_MINUTES,
} from '../../../src/systems/campEncounters.js';
import { factionOf } from '../../../src/characters/mobile/mobileFactions.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const c = rulesdCases();
c.add('window', [], CAMP_WINDOW_MINUTES);
for (let id = -1; id < 150; id++) c.add('factionOf', [id], factionOf(id));
for (const m of [0, 179, 180, 180.9, 360, -180, NaN, 1e9]) c.add('campWindowOpen', [m], campWindowOpen(m));
for (const r of [0, 0.49, 0.5, 1]) c.add('rollCampKind', [r], rollCampKind(r));
for (const n of [0, 1, 2, 3, 4, 7]) c.add('campGroupBearings', [n], campGroupBearings(60, n));
const ground = (x, z) => (x > 1e4 ? NaN : Math.sin(x / 50) * 3 + z / 100);
for (let s = 1; s <= 30; s++) {
  const r = mulberry32(s);
  const feet = [r() * 2000 - 1000, 0, r() * 2000 - 1000], yaw = r() * 6, fov = 40 + r() * 40;
  const bearing = s % 3 === 0 ? [0, 90, 270][s % 3] + s : null;
  const rolls = mulberry32(s * 7);
  const spot = campAnchorSpot({ feet: s === 5 ? [2e4, 0, 0] : feet, yawRad: yaw, fovDegrees: fov, groundAt: ground, rolls, bearingDegrees: bearing });
  c.add('campAnchorSpot', [s === 5 ? [2e4, 0, 0] : feet, yaw, fov, bearing, s * 7], spot ? [spot.x, spot.y, spot.z] : null);
}
const asJson = (g) => g && { kind: g.kind, mobileTypes: g.mobileTypes, spacing: g.spacing, alertRadius: g.alertRadius, minDistance: g.minDistance, maxDistance: g.maxDistance, bearingDegrees: g.bearingDegrees ?? null };
const r0 = mulberry32(42);
for (let s = 0; s < 220; s++) {
  const ctx = {
    climateIndex: [223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 999][s % 11],
    playerLevel: 1 + Math.floor(r0() * 20),
    gameMinutes: Math.floor(r0() * 3) * 180 + (r0() < 0.3 ? 7 : 0),
    inside: s % 23 === 0, inLocationRect: s % 17 === 0, preventEnemySpawns: s % 29 === 0,
  };
  if (s % 5 === 0) ctx.skyMinutes = r0() * 2000 - 300;
  if (s % 13 === 0) ctx.underwater = true;
  if (s % 19 === 0) ctx.dungeonType = s % 7;
  const size = s % 9 === 0 ? 1 : s % 11 === 0 ? 6 : s % 7 === 0 ? 2.5 : undefined;
  c.add('rollGroupComposition', [ctx, size ?? '#undef', s], asJson(rollGroupComposition({ ...ctx, size }, mulberry32(s))));
  c.add('rollCampEncounter', [ctx, s], asJson(rollCampEncounter({ ...ctx }, mulberry32(s))));
  c.add('rollCampEncounterOnChunkLoad', [ctx, s], asJson(rollCampEncounterOnChunkLoad({ ...ctx }, mulberry32(s))));
  c.add('rollCampEncountersOnChunkLoad', [ctx, s, 1 + (s % 5)], rollCampEncountersOnChunkLoad({ ...ctx }, mulberry32(s), { groups: 1 + (s % 5) })?.map(asJson) ?? null);
}
console.log(`sys_camp_encounters: ${c.write('sys_camp_encounters.json')} cases`);
