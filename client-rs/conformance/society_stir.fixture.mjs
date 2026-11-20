// The street's stir (crates/dfo-society lw_stir): a spot's incidents, their lines, a cutpurse's run, the gate's
// word and the small voices. Each case runs through the real JS and is written down for tests/stir.rs to match
// exactly. The stays are dealt here from a seeded stream; nothing here reads ARENA2.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as stir from '../../src/systems/livingWorld/stir.js';
import { lineMinutes } from '../../src/systems/livingWorld/meetups.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'society_stir');
mkdirSync(out, { recursive: true });
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data));

const caseRng = (s) => {
  let a = s >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};
const R = caseRng(0x57112);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (list) => list[Math.floor(R() * list.length)];
const num = (x) => (Number.isFinite(x) ? x : String(x));

const JOBS = ['beggar', 'labourer', 'merchant', 'fisher', 'farmer', 'carter', 'courier', 'priest', 'mercenary', 'sailor',
  'smith', 'guard', 'noble', 'Ælfwine'];
const FIRST = ['Finn', 'Ada', 'Bram', 'Cyra', 'Dagny', 'Émile', 'Gro'];
const LAST = ['Hale', 'Marsh', 'Oakes', ''];
const MAPS = [1234, 4000000123];
const SPOTS = ['gate:n', 'sq:market', 'temple:7', 'dock', 'Ω:well'];
const RATES = [0.5, 1, 2, 4, 1 / 3];

/** One of the street; `light` asks for one light of finger. */
const person = (mapId, i, o = {}) => {
  let job = o.job ?? pick(JOBS);
  let id = `p${int(0, 99999)}~${i}`;
  if (o.light) for (let k = 0; k < 200 && !stir.lightFingered({ id, job, guard: false }); k++) id = `p${int(0, 99999)}~${i}`;
  const r = R();
  const who = {
    id,
    name: `${pick(FIRST)} ${pick(LAST)}`.trim(),
    job,
    guard: o.guard ?? job === 'guard',
  };
  const town = o.town !== undefined ? o.town : r < 0.65 ? mapId : r < 0.9 ? pick([77, 5, -3]) : undefined;
  if (town !== undefined) who.town = town;
  if (R() < 0.85) who.drink = R();
  if (R() < 0.5) who.work = pick([7, 9, null]);
  return who;
};
const whoRow = (w) => [w.id, w.name, w.job, w.town ?? null, !!w.guard, w.drink ?? null, w.work ?? null];
const stayRow = (s) => [whoRow(s.who), s.kind, s.t0, s.t1, !!s.duty, s.pair ?? null];

/** A day's stays at one spot. */
const dealStays = (spotKey, mapId, day, perS, spot) => {
  const base = day * 1440;
  const hourBias = pick([null, 7, 10, 13, 18.5, 20, 22]);
  const at = () => base + (hourBias == null ? R() * 1440 : (hourBias + R() * 3) * 60) + (R() < 0.3 ? 0 : R());
  const n = R() < 0.06 ? int(60, 140) : int(2, 34);
  const people = Array.from({ length: Math.max(4, Math.ceil(n * 0.8)) }, (_, i) =>
    person(mapId, i, R() < 0.12 ? { job: pick(['beggar', 'labourer']), light: true, town: mapId } : {}),
  );
  const stays = [];
  for (let i = 0; i < n; i++) {
    const who = R() < 0.25 ? pick(people) : people[i % people.length];
    const t0 = at();
    const len = R() < 0.15 ? R() * 300 : 3 + R() * 60;
    const kind = who.guard
      ? pick(['watch', 'watch', 'post', 'social'])
      : who.job === 'beggar'
        ? pick(['beg', 'beg', 'social'])
        : ['merchant', 'fisher', 'farmer', 'carter', 'courier', 'smith'].includes(who.job) && R() < 0.5
          ? 'stall'
          : pick(['social', 'walk', 'idle', 'social']);
    const s = { who, kind, t0, t1: t0 + len };
    if (who.guard && kind !== 'social') {
      s.duty = true;
      const p = R();
      if (p < 0.5) s.pair = p < 0.25 ? 0 : 1;
    }
    stays.push(s);
  }
  // a gate's arrivals: a party of strangers halted together, a post keeping the gate through them
  if (R() < 0.35) {
    const post = person(mapId, 900, { job: 'guard', guard: true, town: mapId });
    const t0 = at();
    stays.push({ who: post, kind: 'post', t0: t0 - 30, t1: t0 + 200, duty: true });
    for (let p = int(1, 3); p > 0; p--) {
      const inT = t0 + int(0, 120) + (R() < 0.5 ? 0 : 0.5);
      const halt = stir.gateHalt(spotKey, day, inT, perS) || 5;
      for (let k = int(1, 3); k > 0; k--)
        stays.push({ who: person(mapId, 800 + p * 10 + k, { town: pick([77, 5]) }), kind: 'gate', t0: inT, t1: inT + halt });
    }
  }
  // a priest at their own temple's door
  if (spot?.building != null && R() < 0.6) {
    const who = person(mapId, 700, { job: 'priest', town: mapId });
    who.work = spot.building;
    const t0 = at();
    stays.push({ who, kind: 'social', t0, t1: t0 + 20 + R() * 90 });
  }
  return stays;
};

// ─── A SPOT'S INCIDENTS ───────────────────────────────────────────────────────────────────────────────────────────────
const incRow = (inc) => ({
  kind: inc.kind,
  spot: inc.spot,
  members: inc.members.map((m) => m.id),
  anchor: inc.anchor,
  guard: inc.guard?.id ?? null,
  mood: inc.mood,
  script: inc.script.map((l) => `${l.by}${l.loud ? '!' : '.'}${l.text}`),
  seed: inc.seed,
  round: inc.round,
  t0: inc.t0,
  from: inc.from,
  end: inc.end,
  loudFrom: num(inc.loudFrom),
  god: inc.god ?? null,
});
const ctxs = [
  {},
  { town: 'Daggerfall', region: 'the Bay', places: ['Wayrest', 'Sentinel', 'Évora'] },
  { town: 'Ripmarket', places: [], home: 'Orsinium' },
  { region: 'Hammerfell', home: '' },
];
const kinds = {};
const incidentCases = [];
for (let c = 0; c < 360; c++) {
  const spotKey = pick(SPOTS);
  const mapId = pick(MAPS);
  const day = int(0, 9000);
  const perS = pick(RATES);
  const lineMin = R() < 0.9 ? lineMinutes(perS) : pick([0, -1, 0.7]);
  const spot = R() < 0.5 ? null : { building: pick([7, 9, null]), god: pick([null, 'Arkay', 'Mara']) };
  const stays = c === 0 ? [] : dealStays(spotKey, mapId, day, perS, spot);
  const antics = R() < 0.85;
  const incs = stir.spotIncidents(spotKey, stays, day, mapId, lineMin, perS, spot, { antics });
  const lines = [];
  const runs = [];
  for (const inc of incs) {
    kinds[inc.kind] = (kinds[inc.kind] ?? 0) + 1;
    const ctx = pick(ctxs);
    for (let k = 0; k < 4; k++) {
      const t = k === 0 ? inc.from - 0.01 : inc.from + R() * (inc.end - inc.from + lineMin);
      const said = stir.stirLine(inc, t, lineMin, ctx);
      lines.push([t, ctxs.indexOf(ctx), said && [said.who.id, said.text, said.loud, said.index], stir.stirLoud(inc, t)]);
    }
    if (inc.kind === 'cutpurse')
      for (let k = 0; k < 4; k++) {
        const t = inc.loudFrom + R() * (inc.end - inc.loudFrom + 1);
        const speed = pick([2.5, 4, 6]),
          reach = pick([stir.CHASE_M, 3]);
        const run = stir.cutpurseRun(inc, t, perS, speed, reach);
        runs.push([t, speed, reach, run && [run.thief, run.guard, run.running]]);
      }
  }
  incidentCases.push({
    spotKey, mapId, day, perS, lineMin, antics,
    spot: spot && [spot.building, spot.god],
    stays: stays.map(stayRow),
    want: incs.map(incRow),
    lines,
    runs,
  });
}
for (const k of ['gate', 'challenge', 'quarrel', 'haggle', 'plea', 'watchword', 'cutpurse', 'dice', 'sermon', 'flirt'])
  if (!kinds[k]) throw new Error(`no ${k} incident dealt: widen the cases`);
write('incidents.json', { ctxs, cases: incidentCases });

// ─── THE GATE'S WORD, A STRANGER'S HUMOUR, LIGHT FINGERS ──────────────────────────────────────────────────────────────
const gateCases = [];
for (let c = 0; c < 300; c++) {
  const spotKey = pick(SPOTS),
    day = int(0, 9000),
    inT = day * 1440 + R() * 1440,
    perS = R() < 0.95 ? pick(RATES) : pick([0, NaN]);
  const w = stir.gateWord(spotKey, day, inT, perS);
  gateCases.push([spotKey, day, inT, num(perS), w && [w.halt, w.round]]);
}
const whoCases = [];
for (let c = 0; c < 300; c++) {
  const who = person(1234, c);
  const day = int(0, 9000);
  whoCases.push([whoRow(who), day, stir.humourOf(who, day), stir.lightFingered(who), stir.strangerOf(who, 1234)]);
}
write('people.json', { gate: gateCases, who: whoCases, gateLines: stir.GATE_LINES, pleaUnnamed: stir.PLEA_UNNAMED.length });

// ─── THE SMALL VOICES ─────────────────────────────────────────────────────────────────────────────────────────────────
const vctxs = [
  {},
  { town: 'Daggerfall', weather: 'rain', places: ['Wayrest', 'Sentinel'] },
  { town: 'Ripmarket', weather: 'fog', places: [] },
  { weather: 'thunder' },
  { town: 'Évora', weather: 'snow', places: ['Ald'] },
  { town: 'X', weather: 'clear' },
];
const voiceCases = [];
const voiceKinds = {};
for (let c = 0; c < 2500; c++) {
  const who = person(1234, c, R() < 0.3 ? { job: 'courier' } : {});
  const kind = pick(['watch', 'post', 'stall', 'beg', 'walk', 'social']);
  const e = R() < 0.03 ? null : { kind, duty: R() < 0.6, pair: pick([null, 0, 1]) };
  const t = int(0, 9000) * 1440 + R() * 1440 + (R() < 0.05 ? -2000000 : 0);
  const perS = R() < 0.97 ? pick(RATES) : 0;
  const ci = int(0, vctxs.length - 1);
  const tavern = R() < 0.6;
  const v = stir.smallVoice(who, e, t, perS, vctxs[ci], () => tavern);
  if (v) voiceKinds[v.kind] = (voiceKinds[v.kind] ?? 0) + 1;
  voiceCases.push([whoRow(who), e && [e.kind, e.duty, e.pair], t, perS, ci, tavern, v && [v.text, v.kind]]);
}
write('voices.json', { ctxs: vctxs, cases: voiceCases });
console.log('society_stir:', JSON.stringify(kinds), JSON.stringify(voiceKinds));
