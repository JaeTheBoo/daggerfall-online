// net/sailingCabinLink.js against the Rust (crates/dfo-rulese files::sailing_cabin_link): the boat's lane while the
// player stands in its cabin. A fake session records what the lane does each tick (a new lane, a join with its pose,
// a pose, a full record sent, a leave); the halo's rooms are wire.js cellHaloFor's and are not recorded.
import { createSailingCabinLink } from '../../../src/net/sailingCabinLink.js';
import { ruleseCases } from './cases.mjs';

const { add, write } = ruleseCases();
const log = [];
let sendOk = true;
let others = 0;
let welcomes = 0;
let status = 'open';
let last = null;
class Session {
  constructor(o) { this.room = null; this.url = o.url; last = this; log.push(['new', o.id]); }
  get status() { return status; }
  get othersHere() { return others; }
  get welcomes() { return welcomes; }
  inRoom(k) { return k === this.room; }
  join(room, pose) { this.room = room; log.push(['join', room, pose]); }
  sendPose(pose) { log.push(['pose', pose]); }
  setHalo() {}
  haloRooms() { return []; }
  tick() {}
  leave() { log.push(['leave']); }
  sendFoes(f) { log.push(['foes', f.k, f.n]); return sendOk; }
  drawable() { return []; }
}
const lane = createSailingCabinLink({ frame: () => ({ n: 7 }), receive: () => {}, sweep: () => {}, Session });
const mainA = { url: 'u', id: 'p1', room: 'interior:x', inRoom: () => false };
const mainB = { url: 'u', id: 'p2', room: 'interior:y', inRoom: () => false };
const cabin = { origin: [10.5, -2, 300], yaw: 1.25 };
// [main, cabin?, pixel, now, others, welcomes, sendOk, status, the session's room reset (a reconnect)?]
const ticks = [
  ['A', 1, { x: 40, y: 50 }, 0, 0, 0, true, 'open'],
  ['A', 1, { x: 40, y: 50 }, 100, 1, 0, true, 'open'],
  ['A', 1, { x: 40, y: 50 }, 500, 1, 0, true, 'open'],
  ['A', 1, { x: 40, y: 50 }, 1100, 1, 0, true, 'open'],
  ['A', 1, { x: 40, y: 50 }, 1200, 1, 1, false, 'open'],
  ['A', 1, { x: 40, y: 50 }, 1300, 1, 1, true, 'open'],
  ['A', 1, { x: 40, y: 50 }, 1400, 0, 1, true, 'open'],
  ['A', 1, { x: 40, y: 50 }, 1500, 2, 1, true, 'open'],
  ['A', 1, { x: 40, y: 50 }, 1600, 2, 1, true, 'connecting'],
  ['A', 1, { x: 60, y: 50 }, 3000, 2, 1, true, 'open'],
  ['A', 1, { x: 2000, y: -40 }, 3100, 1, 1, true, 'open'],
  ['inroom', 1, { x: 40, y: 50 }, 3200, 1, 1, true, 'open'],
  ['B', 1, { x: 40, y: 50 }, 3300, 1, 1, true, 'open'],
  ['B', 0, { x: 40, y: 50 }, 3400, 1, 1, true, 'open'],
  ['B', 1, null, 3500, 1, 1, true, 'open'],
  ['terminal', 1, { x: 40, y: 50 }, 3600, 1, 1, true, 'open'],
  ['B', 1, { x: 40, y: 50 }, 3700, 1, 1, true, 'open'],
  ['B', 1, { x: 40, y: 50 }, 3800, 1, 1, true, 'open', true],
  ['B', 1, { x: 40, y: 50 }, 3900, 1, 1, true, 'open'],
];
const out = [];
for (const [m, c, pixel, now, o, w, ok, st, reset] of ticks) {
  log.length = 0;
  if (reset && last) last.room = null;
  others = o;
  welcomes = w;
  sendOk = ok;
  status = st;
  const main = m === 'A' ? mainA : m === 'B' ? mainB : m === 'inroom' ? { ...mainA, inRoom: (k) => k === 'world:2,3' } : { ...mainB, terminal: true };
  lane.tick(main, c ? cabin : null, pixel, now);
  out.push(log.slice());
}
add('ticks', [ticks, cabin], out);
console.log(`rulese files_sailing_cabin: ${write('files_sailing_cabin.json')} cases`);
