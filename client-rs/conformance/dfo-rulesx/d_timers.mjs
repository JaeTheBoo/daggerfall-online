// The Timers window's source against the Rust (crates/dfo-rulesx timers_source): src/scenes/world.js timersSource.
// It lives inside world.js's boot closure: its text is read from the source and run over a fake host, with the real
// shared clock (worldTick.js setSharedClock and sharedWallMs over wire.js wallMsForClassicMinutes, installed as
// world.js installs it). Each case is a run of reads; each read keeps the source as JSON carries it (the fellAt and
// the boards' door are functions, so they drop out), whether it asked the seat list, and the serpent's fellAt.
import { readFileSync } from 'node:fs';
import { setSharedClock } from '../../../src/systems/worldTick.js';
import { sharedWallMs } from '../../../src/systems/worldTick.js';
import { wallMsForClassicMinutes } from '../../../src/net/wire.js';
import { rulesxCases } from './cases.mjs';

const { add, write } = rulesxCases();
const src = readFileSync(new URL('../../../src/scenes/world.js', import.meta.url), 'utf8');
const m = src.match(/const timersSource = seatEventBoard\(\(\{ ask = false \} = \{\}\) => \{[\s\S]*?\n {2}\}, \(text\) => chatNotice\(text\), townTalk\);/);
if (!m) throw new Error('world.js: timersSource not found');
const names = ['h', 'sharedWallMs', 'seatEventBoard', 'chatNotice', 'townTalk', 'EVENT_SOON_MS', 'REGION_NAMES'];
// the host's names are read live through `with`, as the closure reads them where the code stands
const HOST = ['online', '_sharedClockHeard', 'battleNowMs', 'seatBook', '_sharedOffsetMs', 'playerTravelPixel', 'gateOmen', 'gateLink', 'serpentOmen',
  'serpentLink', 'sdHost', 'starfall', 'egClient', 'egBoardDoor', 'raidRegionNow', 'raidingPartiesOn', 'raidTimerList'];
const make = new Function(...names, `let _timersSeatAsk = -Infinity; with (h) { ${m[0]} return timersSource; }`);
const REGION_NAMES = ['Alik\'r Desert', 'Dragontail Mountains', 'Glenpoint Foothills', 'Daggerfall'];
const MINUTES = [0, 1, 12345678.5, 600000000, -3, NaN, Infinity, 1e15];

// One host's run: `reads` each sets what the host holds now, then reads with `ask`.
const run = (offset, reads) => {
  setSharedClock(() => 0, (mm) => wallMsForClassicMinutes(mm) - offset);
  const st = {};
  let seatReads = 0;
  const h = new Proxy({}, { has: (_t, k) => HOST.includes(k), get: (_t, k) => {
    switch (k) {
      case 'online': return st.online ? {} : null;
      case '_sharedClockHeard': return st.heard;
      case 'battleNowMs': return () => st.now;
      case 'seatBook': return st.seat ? { open: st.seat.open, data: st.seat.data, zero: st.seat.zero, read: () => { seatReads++; return Promise.resolve(); } } : null;
      case '_sharedOffsetMs': return offset;
      case 'playerTravelPixel': return () => st.pixel;
      case 'gateOmen': return st.gate === undefined ? null
        : { current: () => (st.gate ? { site: st.gate } : null), currents: () => st.lanes, lanesOk: () => st.lanesOk };
      case 'gateLink': return { fellAt: (day) => day * 2 };
      case 'serpentOmen': return st.serpent === undefined ? null : { current: () => (st.serpent ? { site: st.serpent } : null) };
      case 'serpentLink': return { fellAt: (day, site) => (st.serpentFell ? day * 10 + site.day : null) };
      case 'sdHost': return st.sd === undefined ? null : { timers: () => st.sd };
      case 'starfall': return st.stars === undefined ? null : { timerRows: () => st.stars };
      case 'egClient': return st.eg === false ? null : { timers: () => st.elite };
      case 'egBoardDoor': return () => 'door';
      case 'raidRegionNow': return () => st.region;
      case 'raidingPartiesOn': return () => st.raidsOn;
      case 'raidTimerList': return (relayOf, nameOf, soon) => ({ at: MINUTES.map(relayOf), name: nameOf(1), soon });
      default: if (typeof k === 'symbol') return undefined; throw new Error(`timersSource read ${String(k)}`);
    }
  } });
  const timersSource = make(h, sharedWallMs, (fn) => fn, () => {}, {}, 1800000, REGION_NAMES);
  return reads.map((r) => {
    for (const key of Object.keys(st)) delete st[key];
    Object.assign(st, r.st);
    const before = seatReads;
    const got = timersSource({ ask: r.ask });
    const serpentFell = got && st.serpent ? [st.serpent.day, st.serpent.day + 1].map((d) => got.serpent.fellAt(d)) : null;
    return { got, asked: seatReads - before, serpentFell };   // the writer drops the functions and keeps NaN tagged
  });
};

const full = (now, over = {}) => ({
  online: true, heard: true, now, pixel: { x: 200, y: 300 },
  gate: { place: 'Daggerfall', day: 3, px: 10 }, lanes: [{ lane: 2, c: { site: { place: 'Solitude', day: 3 } } }, { lane: 0, c: { site: { place: 'x' } } },
    { lane: 5, c: { site: null } }, { lane: 7, c: { site: { day: 1 } } }], lanesOk: true,
  serpent: { near: 'Sentinel', day: 4 }, serpentFell: true, sd: { hub: 1 }, stars: [{ at: 5 }], elite: { open: now + 5 },
  seat: { open: true, data: { seats: [{ seat: 1 }] }, zero: 1234 }, region: 3, raidsOn: true, ...over,
});
const t0 = 1_790_000_000_000;
const runs = [
  [0, [{ ask: true, st: full(t0) }, { ask: true, st: full(t0 + 30_000) }, { ask: true, st: full(t0 + 60_001) }, { ask: false, st: full(t0 + 200_000) },
    { ask: true, st: full(t0 + 200_000) }]],
  [-123456.789, [{ ask: true, st: full(t0, { online: false }) }, { ask: true, st: full(t0, { heard: false }) }, { ask: true, st: full(t0, { seat: { open: false, data: { seats: [1] }, zero: 9 } }) },
    { ask: true, st: full(t0 + 1, { seat: { open: undefined, data: null } }) }, { ask: true, st: full(t0 + 70_000, { seat: null }) },
    { ask: true, st: full(t0 + 140_001, { seat: { open: true, data: null } }) }]],
  [987654321.25, [{ ask: false, st: full(t0, { gate: undefined, serpent: undefined, sd: undefined, stars: undefined, eg: false, raidsOn: false, region: 99, lanes: [], lanesOk: false }) },
    { ask: false, st: full(t0, { gate: null, serpent: null, lanesOk: false, region: -1 }) },
    { ask: false, st: full(t0, { gate: { day: 2 }, serpent: { day: 9 }, serpentFell: false, sd: null, stars: null, elite: null, seat: { open: 'yes', data: { seats: [] } } }) },
    { ask: false, st: full(t0 + 0.5, { pixel: { x: -4000, y: 2500 }, lanes: [{ lane: 1, c: { site: { place: null } } }, { lane: '', c: { site: { place: 'p' } } }] }) }]],
];
for (const [offset, reads] of runs) add('timersRun', [offset, reads, MINUTES], run(offset, reads));

console.log(`dfo-rulesx d_timers: ${write('d_timers.json')} cases`);
