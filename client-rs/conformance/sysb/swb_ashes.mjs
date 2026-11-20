// Warm Ashes - Ships (crates/dfo-sysb/src/swb/warm_ashes_ships.rs): warmAshesShips.js's state machine on seeded
// scripts against a logging host.
import { register } from 'node:module';
// a fresh worktree lacks the generated FIRST-VISIT pins: a hook stands in for them
register('data:text/javascript,' + encodeURIComponent(`export async function resolve(s, ctx, next) {
  if (s.endsWith('firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
  return next(s, ctx);
}`));
const w = await import('../../../src/systems/warmAshesShips.js');
import { mulberry32 } from '../../../src/combat/blood/bloodArt.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const s of ['Leave Ship', 'x Leave Ship y', 'leave ship', 'Leave  Ship', '']) c.add('leaveMatches', [s], new w.LeaveShip(null).test(s) ? true : false);

const GATES = ['proceed', 'wait', 'naval', null];
for (const seed of [1, 2, 3, 4, 5, 6]) {
  const r = mulberry32(seed);
  w._resetWarmAshesShips();
  const log = [];
  let owns = false, region = 31, gate = null, running = false, questFound = true;
  w.setWarmAshesHost({
    random: () => r(),
    ownsShip: () => owns,
    assignShip: (t) => log.push(['assign', t]),
    resetShip: () => log.push(['reset']),
    getQuest: (n, f) => (log.push(['get', n, f]), questFound ? { n } : null),
    startQuest: () => log.push(['start']),
    setTransportModeShip: () => log.push(['ship']),
    currentRegionIndex: () => region,
    setBlockVariant: (b, v, k) => log.push(['variant', b, v, k]),
    leaveShipGate: () => gate ?? undefined,
    raidAshore: () => log.push(['ashore']),
    raidRunning: () => running,
  });
  const steps = [];
  for (let s = 0; s < 60; s++) {
    const op = Math.floor(r() * 8);
    owns = r() < 0.4;
    region = r() < 0.6 ? 31 : 17;
    gate = GATES[Math.floor(r() * 4)];
    running = r() < 0.15;
    questFound = r() < 0.8;
    let ans = null;
    if (op === 0 || op === 1) {
      const ocean = [0, 5, -1, NaN, 120][Math.floor(r() * 5)];
      ans = w.onPreFastTravel({ oceanPixels: ocean, travelShip: r() < 0.7 });
    } else if (op === 2) ans = w.raidAtSea();
    else if (op === 3) ans = (w.onPostFastTravel(), null);
    else if (op === 4) ans = w.frame([0.01, 0.05, 0.1, 0][Math.floor(r() * 4)]);
    else if (op === 5) {
      const q = { questBreak: false, endQuest() { log.push(['end']); } };
      const a = new w.LeaveShip(q);
      a.update();
      ans = [a.complete ?? a.isComplete ?? null, q.questBreak];
    } else if (op === 6) ans = w.raidRefusal();
    else ans = (w.restoreSaveData([null, { TempShip: true }, { HasTraveledbyShip: true, TempShip: 1 }][Math.floor(r() * 3)]), null);
    steps.push([op, owns, region, gate, running, questFound, ans, w.getSaveData(), w.boardPending(), w.raidUnderWay(), log.splice(0)]);
  }
  c.add('script', [seed], steps);
}
console.log(`sysb swb_ashes: ${c.write('swb_ashes.json')} cases`);
