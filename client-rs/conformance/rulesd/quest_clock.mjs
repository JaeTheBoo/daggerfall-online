// quest/clock.js's leftovers against crates/dfo-rulesd/src/systems/quest/clock_rules.rs: every vendored quest's
// clockCounts and waveIsAwaited, the online charge arithmetic, and travelTimeSeconds over a stand-in world (Places in
// the Bay, past it on their own pixel, and missing; at-home individuals as questors).
import * as C from '../../../src/systems/quest/clock.js';
import { raisedSince } from '../../../src/systems/quest/questStamps.js';
import { rulesdCases } from './cases.mjs';
import { parseQuest, questNames, quiet } from './quest_kit.mjs';

const { add, write } = rulesdCases();
add('consts', [], [C.PLAYED_STEP_MAX_SECONDS, C.ONLINE_DELAY_SECONDS]);

const names = questNames();
for (const name of names) {
  const p = parseQuest(name);
  if (!p) continue;
  const { quest } = p;
  const counts = {},
    waves = {};
  for (const r of quest.resources.values()) {
    if (r.isClock) counts[r.symbol.name] = C.clockCounts(quest, r);
    if (r.isFoe) waves[r.symbol.name] = C.waveIsAwaited(quest, r.symbol.name);
  }
  waves[''] = C.waveIsAwaited(quest, '');
  waves.nosuchfoe = C.waveIsAwaited(quest, 'nosuchfoe');
  counts.nosuchclock = C.clockCounts(quest, { symbol: { name: 'nosuchclock' } });
  add('clockCounts', [name], counts);
  add('waveIsAwaited', [name], waves);
}

// ---- the online charge ----
const N = NaN;
const charges = [
  [100, 40, Infinity, N, N],
  [100.9, 40, Infinity, 5, 1],
  [100, 40, 1800, N, N],
  [100, 40, 1800, 30, 10],
  [100, 40, 1800, 10, 30],
  [100, 40, 1800, 100, 0],
  [100000, 40, 1800, N, N],
  [10, 40, 1800, N, N],
  [10, 40, Infinity, N, N],
  [5000.5, 0, 1800, 0, 0],
  [-3.5, -10, NaN, N, N],
];
for (const [now, last, step, raised, rsample] of charges) {
  const self = { _lastWorldTimeSample: last, _lastRaisedSample: Number.isNaN(rsample) ? null : rsample };
  const caller = {
    nowSeconds: () => now,
    questClockStepMax: Number.isNaN(step) ? undefined : () => step,
    raisedSeconds: Number.isNaN(raised) ? undefined : () => raised,
  };
  add('charge', [now, last, step, raised, rsample], C.Clock.prototype.chargeSeconds.call(self, caller));
}
for (const [a, b] of [[10, 4], [4, 10], [N, 1], [1, N], [0, 0], [-1, -5]]) add('raisedSince', [a, b], raisedSince(a, b));

// liveRemainingSeconds / tick / expandMacro with waitsShort handed in
for (const enabled of [true, false])
  for (const finished of [false, true])
    for (const short of [false, true])
      for (const [rem, charge] of [[5000, 30], [1000, 30], [20, 30], [0, 0], [3000, 2000]]) {
        const self = {
          clockEnabled: enabled,
          clockFinished: finished,
          remainingTimeInSeconds: rem,
          get waitsShort() {
            return short;
          },
          chargeSeconds: () => charge,
        };
        add('live', [enabled, finished, rem, short, charge], C.Clock.prototype.liveRemainingSeconds.call(self, {}));
      }
for (const short of [false, true])
  for (const [rem, charge] of [[5000, 30], [1000, 30], [20, 30], [30, 30], [3000, 2000]]) {
    let started = 0;
    const self = {
      clockEnabled: true,
      clockFinished: false,
      remainingTimeInSeconds: rem,
      _lastWorldTimeSample: 0,
      symbol: { name: 'x' },
      get waitsShort() {
        return short;
      },
      chargeSeconds: () => charge,
      _triggerTask: () => started++,
    };
    C.Clock.prototype.tick.call(self, { nowSeconds: () => 0 });
    add('tick', [rem, short, charge], [self.remainingTimeInSeconds, started === 1]);
  }
for (const short of [false, true])
  for (const cd of [false, true])
    for (const [rem, start] of [[86400, 172800], [1, 0], [0, 0], [90000, 90000], [-5, 86401]]) {
      const self = {
        get waitsShort() {
          return short;
        },
        remainingTimeInSeconds: rem,
        startingTimeInSeconds: start,
        parentQuest: { hooks: { world: { showClocksAsCountdown: () => cd } } },
      };
      add('days', [short, cd, rem, start], C.Clock.prototype.expandMacro.call(self, 5));
    }

// ---- travelTimeSeconds over a stand-in world ----
const LOCS = {
  'Daggerfall/Daggerfall': [32768 * 207 + 5, 32768 * (499 - 213) + 9],
  'Wayrest/Wayrest': [32768 * 840 + 1, 32768 * (499 - 301)],
  'Sentinel/Sentinel': [32768 * 90, 32768 * (499 - 340)],
  'Daggerfall/Ruins': [32768 * 210, 32768 * (499 - 240)],
};
const REGIONS = { 17: 'Daggerfall', 19: 'Wayrest', 20: 'Sentinel', 61: 'Skyrim' };
const world = (player) => ({
  playerPixel: () => (player ? { x: player[0], y: player[1] } : null),
  maps: {
    getLocationByName: (r, l) => {
      const at = LOCS[`${r}/${l}`];
      return at ? { exterior: { recordElement: { header: { x: at[0], y: at[1] } } } } : null;
    },
    getRegion: (i) => (REGIONS[i] ? { name: REGIONS[i] } : null),
    getClimateIndex: (x, y) => 224 + ((x + y) % 7),
  },
});
const SITES = [
  { regionName: 'Daggerfall', locationName: 'Ruins' },
  { regionName: 'Wayrest', locationName: 'Wayrest' },
  { regionName: 'Skyrim', locationName: 'Solitude', worldPixel: { x: 1712, y: 233 } },
  { regionName: 'Nowhere', locationName: 'Lost' },
  { regionName: 'Daggerfall', locationName: 'Daggerfall' },
];
const PICK = ['A0C00Y00', 'S0000002', 'S0000006', 'S0000012', 'K0C00Y02', 'N0B00Y17', 'B0B81Y02', 'M0B11Y18', '_BRISIEN'];
const players = [[207, 213], [840, 301], [1700, 240]];
for (const name of PICK.filter((n) => names.includes(n))) {
  const p = parseQuest(name);
  if (!p) continue;
  const { quest } = p;
  const places = {};
  let i = 0;
  for (const r of quest.resources.values()) {
    if (!r.isPlace) continue;
    const sd = SITES[i++ % SITES.length];
    r.siteDetails = { ...sd };
    places[r.symbol.name] = { regionName: sd.regionName, locationName: sd.locationName, worldPixel: sd.worldPixel ? [sd.worldPixel.x, sd.worldPixel.y] : null };
  }
  const persons = {};
  let k = 0;
  for (const t of quest.tasks.values())
    for (const a of t.actions) {
      if (a.typeName !== 'AddAsQuestor') continue;
      const person = quest.resources.get(a.target?.name);
      if (!person?.isPerson) continue;
      const region = [17, 19, 20, 61, 5][k % 5];
      person.isIndividualNPC = k % 4 !== 3;
      person.isIndividualAtHome = k % 3 !== 2;
      person.factionData = { ...(person.factionData ?? {}), region };
      persons[person.symbol.name] = { individual: person.isIndividualNPC, atHome: person.isIndividualAtHome, region };
      k++;
    }
  for (const player of players) {
    quest.hooks = { ...quest.hooks, world: world(player) };
    const out = {};
    out.all = quiet(() => C.travelTimeSeconds(quest, null, true));
    out.allHome = quiet(() => C.travelTimeSeconds(quest, null, true, { home: true }));
    out.allOneWay = quiet(() => C.travelTimeSeconds(quest, null, false, { home: true }));
    for (const r of quest.resources.values())
      if (r.isPlace) {
        out[`one:${r.symbol.name}`] = quiet(() => C.travelTimeSeconds(quest, r, true));
        out[`way:${r.symbol.name}`] = quiet(() => C.travelTimeSeconds(quest, r, false));
      }
    add('travel', [name, places, persons, player], out);
  }
}

console.log(`quest_clock: ${write('quest_clock.json')} cases`);
