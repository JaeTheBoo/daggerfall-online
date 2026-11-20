// The living world's lines, meetings and ways (crates/dfo-society lw_lines, lw_meetups, lw_town_paths, lw_ways,
// lw_beyond_ways, lw_port_crews, lw_quarry, lw_watched_origin): every table and case runs through the real JS and is
// written down for tests/lines.rs to match exactly. Floats are written as JS prints them, so a match is bit for bit.
// The streets, grids, roads and grounds are small made-up ones the test builds the same way. Nothing reads ARENA2.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as L from '../../src/systems/livingWorld/lines.js';
import * as M from '../../src/systems/livingWorld/meetups.js';
import * as P from '../../src/systems/livingWorld/townPaths.js';
import { createWayBook } from '../../src/systems/livingWorld/ways.js';
import { createBeyondWays } from '../../src/systems/livingWorld/beyondWays.js';
import * as C from '../../src/systems/livingWorld/portCrews.js';
import { makeQuarry, QUARRY_BLOW } from '../../src/systems/livingWorld/quarry.js';
import { escortGold, counterTold } from '../../src/systems/livingWorld/watchedOrigin.js';
import { proofOf } from '../../src/systems/proofTold.js';
import { coinOriginOf } from '../../src/systems/coinOrigin.js';
import { LIVING_WORLD_KEY, LIVING_WORLD_TUNING, livingWorldOn } from '../../src/systems/livingWorld/livingSwitch.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'society_lines');
mkdirSync(out, { recursive: true });
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data));

// The cases' own generator (mulberry32), so every run writes the same fixtures.
const caseRng = (s) => {
  let a = s >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};
const R = caseRng(0x11e5);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (list) => list[Math.floor(R() * list.length)];
const f = (n) => String(n); // a float as JS prints it: the shortest that reads back to the same bits
const ord = (v) =>
  Array.isArray(v) ? v.map(ord) : v && typeof v === 'object' ? Object.entries(v).map(([k, x]) => [k, ord(x)]) : v;

// ─── LINES ────────────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const names = [
    'TOWN_TALKS', 'JOB_TALKS', 'WEATHER_TALKS', 'MORNING_TALKS', 'DAY_TALKS', 'EVENING_TALKS', 'NIGHT_TALKS',
    'LIVING_KEEPSAKE', 'ROOM_TALKS', 'ROAD_TALKS', 'CAMP_TALKS', 'ROAD_PASS_SCRIPTS', 'ROAD_PASS_WARNINGS',
    'BAND_WARNINGS', 'MINSTREL_SONGS', 'PATROL_HALT_LINES', 'ROAD_GREETINGS', 'COMPANY_GREETINGS', 'LIVING_GREETINGS',
    'WATCH_GREETINGS', 'TOKEN_FALLBACK', 'ROAD_NEWS', 'DIVE_NEWS', 'SLAIN_NEWS', 'DIED_NEWS', 'KILLED_NEWS',
    'HOME_NEWS', 'ROUTED_NEWS', 'HELD_NEWS', 'HELPED_NEWS', 'SEA_NEWS', 'KIN_NEWS', 'CHAPTER_NEWS',
    'CHAPTER_EVENT_NEWS', 'CARRIED_OPENERS', 'HEARD_GREETINGS', 'CHALLENGE_SCRIPTS', 'GATE_SCRIPTS',
    'QUARREL_SCRIPTS', 'BREAK_UP_LINES', 'HAGGLE_SCRIPTS', 'PLEA_SCRIPTS', 'WATCH_CALLS', 'STALL_CRIES',
    'BEGGAR_CRIES', 'DRINKING_SONGS', 'WATCH_HOURS',
  ];
  const tables = Object.fromEntries(names.map((n) => [n, ord(L[n])]));
  // the text core's tables, as t(key, english) answers them in English
  const spoken = {
    TOWN_ECON_NEWS: L.townEconNews(), MORNING_WATCH_WORDS: L.morningWatchWords(), WATCH_WORDS: L.watchWords(),
    WATCH_BUYS: L.watchBuys(), BEGGAR_WORDS: L.beggarWords(), MOVE_ALONG: L.moveAlong(),
    CUTPURSE_SCRIPTS: L.cutpurseScripts(), CHASE_LINES: L.chaseLines(), GOT_AWAY_LINES: L.gotAwayLines(),
    DICE_SCRIPTS: L.diceScripts(), SERMON_SCRIPTS: L.sermonScripts(), FLIRT_SCRIPTS: L.flirtScripts(),
    NEWS_CRIES: L.newsCries(), THE_DIVINES: L.theDivines(),
  };
  for (const [k, v] of Object.entries(spoken)) tables[k] = ord(v);
  const consts = {
    MINSTREL_EVERY_MIN: L.MINSTREL_EVERY_MIN, MINSTREL_UP_MIN: L.MINSTREL_UP_MIN, CHAPTER_NEWS_DAYS: L.CHAPTER_NEWS_DAYS,
    TOWN_ECON_NEWS_DAYS: L.TOWN_ECON_NEWS_DAYS, NEWS_SHARE: L.NEWS_SHARE, CARRIED_SHARE: L.CARRIED_SHARE,
  };

  // every line any table holds, filled under a few readers' words
  const texts = new Set();
  const walk = (v) => {
    if (typeof v === 'string') texts.add(v);
    else if (v && typeof v === 'object' && 'text' in v) texts.add(v.text);
    else if (v && typeof v === 'object') for (const x of Object.values(v)) walk(x);
  };
  for (const n of names) walk(L[n]);
  for (const v of Object.values(spoken)) walk(v);
  for (const t of [
    '{unknown} said so.', '{ town}', '{}', 'x. {who} y', 'Hm? {a}{b}!', '{a}', 'a.{b}', 'a. \t{b}', 'a.\n{b}',
    '{town', 'town}', '{{town}}', '{tö}', '{place} or {place}. {place}', 'Wait! {player}', '{hour}', '{band}',
    '{company}', '{god}', 'Is it {foe}? {foe}.',
  ])
    texts.add(t);
  const ctxs = [
    {},
    { town: 'Daggerfall', region: 'Wayrest', a: 'Bran', b: 'Eilonwy', place: 'Shornhelm', player: 'Ysolde', who: 'the Red Hand', foe: 'orcs', house: 'Mercer', hour: 'Ten o\'clock', guild: 'the fighters guild', from: 'Sentinel', band: 'the Black Dogs', company: 'the Gold Road', god: 'Arkay' },
    { town: '', who: 'ébène', foe: 'ßharks', place: '𐐨ld town', player: 'éric' },
  ];
  const fills = [];
  for (const text of texts) for (const ctx of ctxs) fills.push([text, L.fillLine(text, ctx)]);

  const foeNames = [
    'Orc', 'Harpy', 'Imp', 'Giant', 'Werewolf', 'Thief', 'Lich', 'Ancient Lich', 'Frost Daedra', 'Fire Daedra',
    'Dreugh', 'Slaughterfish', 'Witch', 'Fox', 'Ash', 'Bush', 'Day', 'Boy', 'y', 'Y', 'ky', 'KY', 'Ogre', 'umbra',
    '  Spider  ', '', '   ', 'Mage', 'Zombie', 'Sabretooth Tiger', 'Lamia', 'Daedra Lord', 'Gargoyle', 'Box', 'BOX',
    'Church', 'Lynx', 'Daedra', 'éy', 'Ïmp',
  ];
  const foes = [];
  for (const name of foeNames) for (const n of [1, 2, 0, 1.5]) foes.push({ name, n, w: L.foeWord(name, n) });

  const rooms = [];
  for (let t = -2; t < 30; t++) rooms.push([t, L.roomKindOf(t)]);
  for (const t of [0x74, 0xdf, 0xfffd, 0xffff, 1.5, 17.5]) rooms.push([t, L.roomKindOf(t)]);
  const firstNames = ['Bran Mercer', 'Bran', ' Bran', 'Bran  Mercer', '', 'A B C', 'Éric Doe'].map((n) => [n, L.firstNameOf(n)]);

  const jobs = [...Object.keys(L.JOB_TALKS), 'nobody', ''];
  const weathers = [...Object.keys(L.WEATHER_TALKS), null, '', 'hail'];
  const roomKinds = [...Object.keys(L.ROOM_TALKS), null, '', 'cellar'];
  const roads = [null, 'walk', 'camp', '', 'ride'];
  const hours = [0, 3, 4.99, 5, 7, 8, 10.5, 11, 12, 17.99, 18, 20, 22.5, 23, 23.5, NaN, -1, 24];
  const picks = [];
  for (let i = 0; i < 1500; i++) {
    const o = {
      jobs: Array.from({ length: int(0, 3) }, () => pick(jobs)),
      weather: pick(weathers), hour: pick(hours), road: pick(roads), room: pick(roomKinds),
    };
    const seed = int(0, 0xffffffff);
    picks.push({ seed, o: { ...o, hour: f(o.hour) }, script: L.pickScript(seed, o) });
  }
  for (const seed of [0, 1, 0xffffffff]) picks.push({ seed, o: null, script: L.pickScript(seed) });

  const kinds = ['driven', 'won', 'fled', 'fell', 'robbed', 'slain', 'died', 'killed', 'home', 'routed', 'held',
    'booming', 'thriving', 'struggling', 'destitute', 'steady', 'failing', 'ascendant', 'schism', 'shut', 'wed', 'born',
    'rested', 'nothing'];
  const newsItem = () => {
    const it = { kind: pick(kinds), who: pick(['Bran Mercer', 'the Red Hand', 'Ysolde', '']), foe: pick(['orcs', 'the Black Dogs', '']), place: pick(['Shornhelm', 'Glenpoint', '']) };
    for (const b of ['dive', 'helped', 'seen', 'sea', 'watch', 'kin', 'chapter', 'econ', 'carried']) if (R() < 0.2) it[b] = true;
    if (R() < 0.3) it.house = 'Mercer';
    if (R() < 0.3) it.guild = 'the mages guild';
    if (R() < 0.3) it.from = 'Sentinel';
    return it;
  };
  const newsLists = Array.from({ length: 60 }, () => Array.from({ length: int(0, 5) }, newsItem));
  const news = [];
  for (let i = 0; i < 2000; i++) {
    const li = int(0, newsLists.length - 1);
    const seed = int(0, 0xffffffff);
    const told = L.newsScript(seed, newsLists[li]);
    news.push({ seed, list: li, item: told ? newsLists[li].indexOf(told.item) : null, script: told?.script ?? null });
  }

  const minstrels = [];
  for (const id of ['m1', 'Bard of Daggerfall', 'é𐐨', '']) for (const t of [0, 1, 1.49, 1.5, 3.99, 4, 5.4, 1e6 + 0.3, -3, -0.5, 12345.25, NaN]) minstrels.push({ id, t: f(t), line: L.minstrelLine({ id }, t, { place: 'Shornhelm' }) });
  const bands = [];
  for (const rep of [-50, -1, -0.5, 0, 5, 10, 10.5, 40, 40.5, 99, NaN]) for (const known of [false, true]) bands.push({ rep: f(rep), known, band: L.watchBand(rep, known) });

  write('lines.json', { tables, consts, fills, ctxs, foes, rooms, firstNames, picks, newsLists, news, minstrels, bands });
}

// ─── MEETUPS ──────────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const consts = Object.fromEntries(
    ['ROUND_S', 'GATHER_BEAT_S', 'SLOT_LINES', 'CLOSE_S', 'TALK_SHARE', 'CIRCLE_APART', 'CIRCLE_OUT', 'SPACE_M',
      'SPACE_STEP_M', 'SPACE_FAR_M', 'FACE_M', 'STAND_BEARINGS', 'STAND_SOUND_M', 'STAND_MARGIN_M', 'ALONE_NEED_M',
      'ALONE_FAR_M'].map((k) => [k, M[k]]),
  );
  consts.OPEN_S = M.OPEN_S;
  consts.PAUSE_S = M.PAUSE_S;
  consts.lineMinutes = f(M.lineMinutes(0.4));

  const rounds = [];
  for (const key of ['market', 'well:3', 'gate', '', 'tavern-1']) for (const t of [0, 1, 59.5, 600, 1439.9, 10000, -30]) for (const rm of [2, 0.8, 1]) {
    const r = M.spotRound(key, t, rm);
    rounds.push({ key, t, rm, round: f(r.round), start: f(r.start), end: f(r.end) });
  }

  const jobs = [...Object.keys(L.JOB_TALKS), 'nobody'];
  const firsts = ['Bran', 'Eilonwy', 'Ysolde', 'Mara', 'Tobin', 'Gwen', 'Aldo', 'Cyrus'];
  const people = Array.from({ length: 40 }, (_, i) => ({ id: `res:${int(0, 99999)}:${i}`, name: `${pick(firsts)} ${pick(['Mercer', 'Gale', ''])}`.trim(), job: pick(jobs) }));
  const spots = [];
  for (let i = 0; i < 40; i++) {
    const key = `spot:${i}`;
    const present = Array.from({ length: int(0, 9) }, () => ({ who: pick(people), t0: int(0, 600), t1: int(400, 1440) }));
    const t = int(0, 1440) + R();
    const rm = pick([2, 0.8, 1.6, 0, -1]);
    const circles = M.spotCircles(key, present, t, rm);
    spots.push({ key, present: present.map((p) => ({ who: people.indexOf(p.who), t0: p.t0, t1: p.t1 })), t: f(t), rm, circles: circles.map((c) => ({ members: c.members.map((m) => people.indexOf(m)), seed: c.seed, start: f(c.start), end: f(c.end), from: f(c.from), index: c.index })) });
  }

  // a circle's talk through its round, under a few readers' words
  const ctxs = [
    {},
    { town: 'Daggerfall', region: 'Daggerfall', places: ['Shornhelm', 'Glenpoint', 'Kingsguard'], weather: 'rain', player: 'Ysolde' },
    { town: 'Wayrest', place: 'Anticlere', weather: 'snow', room: 'tavern', news: null },
    { town: 'Sentinel', road: 'walk', place: 'Tulune' },
    { town: 'Camlorn', news: [{ kind: 'fell', who: 'Bran Mercer', foe: 'orcs', place: 'Glenpoint' }, { kind: 'routed', who: 'the Red Hand', foe: '', place: '' }, { kind: 'died', kin: true, who: 'Aldo Gale', house: 'Gale', foe: '', place: '' }, { kind: 'failing', chapter: true, guild: 'the mages guild', who: '', foe: '', place: '' }, { kind: 'won', carried: true, from: 'Sentinel', who: 'Tobin', foe: 'harpies', place: 'Ilessan Hills' }] },
  ];
  const talks = [];
  for (let i = 0; i < 70; i++) {
    const n = pick([2, 2, 3]);
    const members = Array.from({ length: n }, () => pick(people));
    const start = int(0, 1440) + R();
    const rm = pick([2, 0.8, 1.6]);
    const lineMin = pick([0.0226, 0.05, 0.1, 0.0113]);
    const circle = { members, seed: int(0, 0xffffffff), start, end: start + rm, from: start + R() * 0.1, index: int(0, 5) };
    const ci = i % ctxs.length;
    const memo = new Map();
    const slots = M.circleSlots(circle, lineMin);
    const lines = [];
    for (let t = start - 0.05; t < start + rm + 0.05; t += lineMin / 1.6) {
      const at = M.exchangeAt(circle, t, lineMin);
      const said = M.circleLine(circle, t, lineMin, ctxs[ci], memo);
      lines.push({ t: f(t), at: at && { k: at.k, s: f(at.s) }, said: said && { who: people.indexOf(said.who), text: said.text, index: said.index, k: said.k } });
    }
    const spoken = slots.map((_, k) => M.slotSpoken(circle, k));
    talks.push({ circle: { members: members.map((m) => people.indexOf(m)), seed: circle.seed, start: f(circle.start), end: f(circle.end), from: f(circle.from), index: circle.index }, lineMin: f(lineMin), ctx: ci, slots: slots.map(f), spoken, lines });
  }
  // the reader without a keep, and a line's time that is none
  {
    const circle = { members: [people[0], people[1]], seed: 77, start: 100, end: 102, from: 100.02, index: 0 };
    const lines = [];
    for (let t = 99.9; t < 102.1; t += 0.03) lines.push(M.circleLine(circle, t, 0.0226, ctxs[1])?.text ?? null);
    talks.push({ bare: { lines, none: [M.exchangeAt(circle, 100.5, 0), M.exchangeAt(circle, 100.5, NaN), M.circleSlots(circle, NaN)] } });
  }

  // a made-up street: a wall east of the spot, a wall south of it, and a post standing in it
  const streetOf = (s) => {
    const inPost = (x, z) => (x - s.px) * (x - s.px) + (z - s.pz) * (z - s.pz) < s.pr * s.pr;
    const holds = (x, z) => x <= s.wx && z >= s.wz && !inPost(x, z);
    return {
      holds,
      reach(ax, az, bx, bz) {
        const dx = bx - ax, dz = bz - az, len = Math.sqrt(dx * dx + dz * dz);
        let t = 1;
        if (bx > s.wx) t = Math.min(t, (s.wx - ax) / dx);
        if (bz < s.wz) t = Math.min(t, (s.wz - az) / dz);
        return Math.max(0, t) * len;
      },
      clear: (ax, az, bx, bz) => holds(ax, az) && holds(bx, bz) && holds((ax + bx) / 2, (az + bz) / 2),
    };
  };
  const streets = [
    { wx: Infinity, wz: -Infinity, px: 1e9, pz: 0, pr: 0 },
    { wx: 2.3, wz: -Infinity, px: 1e9, pz: 0, pr: 0 },
    { wx: 1.1, wz: -0.9, px: -1.5, pz: 1.2, pr: 0.7 },
    { wx: 0.6, wz: -0.5, px: -1, pz: 0.2, pr: 0.3 },
    { wx: 0.05, wz: -0.05, px: 1e9, pz: 0, pr: 0 },
    { wx: 3.2, wz: -1.0, px: 0.5, pz: 2.5, pr: 1.2 },
  ];
  const stands = [];
  const st = (p) => ({ x: f(p.x), z: f(p.z), yaw: f(p.yaw) });
  for (let i = 0; i < 36; i++) {
    const si = i % streets.length;
    const s = streets[si];
    const spot = { x: int(-50, 50) + R(), z: int(-50, 50) + R(), key: i % 4 === 3 ? undefined : `stand:${i}` };
    const sAt = { ...s, wx: spot.x + s.wx, wz: spot.z + s.wz, px: spot.x + s.px, pz: spot.z + s.pz };
    const street = streetOf(sAt);
    const shapes = Array.from({ length: int(1, 6) }, (_, index) => ({ index, members: Array.from({ length: pick([2, 2, 3]) }) }));
    const bare = shapes.map((c) => ({ stands: M.circleStands(spot, c).map(st), mid: ((m) => [f(m.x), f(m.z)])(M.circleMiddle(spot, c)) }));
    const own = shapes.map((c) => M.circleStands(spot, c, street).map(st));
    const mids = shapes.map((c) => ((m) => [f(m.x), f(m.z)])(M.circleMiddle(spot, c, street)));
    const laid = M.circlesStands(spot, shapes, street);
    const ids = Array.from({ length: int(0, 14) }, () => pick(people).id);
    const beside = new Map();
    for (let k = 0; k < ids.length; k++) if (R() < 0.3) beside.set(ids[k], R() < 0.85 ? pick(ids) : 'nobody');
    const taken = laid.flat();
    const alone = M.aloneStands(spot, ids, taken, street, beside);
    const aloneBare = ids.map((id) => st(M.aloneStand(spot, id)));
    const aloneOwn = ids.map((id) => st(M.aloneStand(spot, id, street)));
    const bearings = [0, 1, 2.5, -1, 7, NaN].map((a) => { const need = pick([1, 2.85, 3.5, 20]); const r = M.openBearing(spot, street, a, need); return [f(a), need, f(r.b), f(r.hold)]; });
    stands.push({
      spot: { x: f(spot.x), z: f(spot.z), key: spot.key ?? null }, street: si, shapes: shapes.map((c) => c.members.length),
      bare, own, mids, laid: laid.map((c) => c.map(st)), ids, beside: [...beside], taken: taken.map((p) => [f(p.x), f(p.z)]),
      alone: [...alone].map(([id, p]) => [id, st(p)]), aloneBare, aloneOwn, bearings,
    });
  }
  write('meetups.json', { consts, rounds, people, spots, ctxs, talks, streets: streets.map((s) => Object.fromEntries(Object.entries(s).map(([k, v]) => [k, f(v)]))), stands });
}

// ─── TOWN PATHS ───────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const grids = [];
  for (let g = 0; g < 14; g++) {
    const width = int(1, 34), height = int(1, 26);
    const weights = Array.from({ length: width * height }, () => (R() < 0.22 ? 0 : int(1, 15)));
    const bytes = g % 2 ? weights.map((w) => (w << 4) | int(0, 15)) : null;
    const nav = { width, height, weightAt: (x, y) => weights[y * width + x], ...(bytes ? { grid: Uint8Array.from(bytes) } : {}) };
    const cell = () => [int(-1, width), int(-1, height)];
    const finds = [];
    for (let i = 0; i < 30; i++) {
      const a = i % 7 ? [int(0, width - 1), int(0, height - 1)] : cell(), b = i % 5 ? [int(0, width - 1), int(0, height - 1)] : cell();
      const opts = i % 4 === 3 ? { maxExpansions: int(1, 40), hWeight: pick([1, 1.5, 3]) } : {};
      const cells = P.findTownPath(nav, a, b, opts);
      const sliced = [];
      const search = P.townPathSearch(nav, a, b, opts);
      let got;
      for (let k = 0; k < 400 && got === undefined; k++) {
        if (k % 3 === 2) P.findTownPath(nav, [0, 0], [width - 1, height - 1]); // another search over the scratch
        const n = int(1, 9);
        got = search.step(n);
        sliced.push([n, search.spent]);
      }
      const line = cells ? P.pathLine(cells) : null;
      const points = line ? [-1, 0, 0.7, 1.6, 3.3, line.len / 2, line.len, line.len + 4, NaN].map((s) => ((p) => [f(p.x), f(p.z), f(p.yaw)])(P.pointOnLine(line, s))) : null;
      finds.push({ a, b, opts, cells, sliced, got: got === undefined ? 'wait' : got, line: line && { pts: line.pts.map((p) => p.map(f)), len: f(line.len), cum: line.cum.map(f) }, points });
    }
    // the book: walks asked over frames, a few cells a frame
    const book = P.createPathBook(nav, { max: 6 });
    const ops = [];
    for (let i = 0; i < 120; i++) {
      const r = R();
      if (r < 0.1) { const n = int(0, 4); book.budget(n); ops.push({ op: 'budget', n }); }
      else if (r < 0.25) { const n = pick([0, 5, 40, 300, Infinity]); book.cells(n); ops.push({ op: 'cells', n: f(n) }); }
      else if (r < 0.32) { book.run(); ops.push({ op: 'run' }); }
      else {
        const a = [int(0, width - 1), int(0, height - 1)], b = [int(0, width - 1), int(0, height - 1)], first = R() < 0.4;
        const w = book.want(a, b, first);
        ops.push({ op: 'want', a, b, first, got: w === undefined ? 'wait' : w && { len: f(w.len), pts: w.pts.length } });
      }
      ops[ops.length - 1].after = [f(book.spent()), book.waiting(), book.size()];
    }
    grids.push({ width, height, weights, bytes, finds, ops });
  }
  write('town_paths.json', { stepCost: [0, 1, 4, 6, 7, 12, 15].map((w) => f(P.stepCost(w))), grids });
}

// ─── WAYS ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
// A made-up world: the drawn network by its id, a planner that walks a straight line, a clock that ticks 0.7 a read,
// and ways past the Bay that wait one ask in three.
{
  const towns = [
    { mapId: 1, px: 100, py: 100 }, { mapId: 2, px: 110, py: 104 }, { mapId: 3, px: 990, py: 250 },
    { mapId: 7, px: 1012, py: 255 }, { mapId: 9, px: -40, py: 30 }, { mapId: 5, px: 500, py: 499 },
    { mapId: 12, px: 2400, py: -300 }, { mapId: 4, px: 999, py: 0 }, { mapId: 30, px: 500, py: 520 },
  ];
  const runs = [];
  for (const withBeyond of [false, true]) {
    let netId = null, epoch = 0, clock = 0, bcalls = 0, frames = 0, clears = 0;
    const resolvers = new Map();
    let token = 0;
    const nets = new Map();
    const world = {
      roads: () => (netId === null ? null : { roads: nets.get(netId) ?? nets.set(netId, { id: netId }).get(netId), tracks: null }),
      ground: () => ({}),
      plan: (a, b) => ((a.x + b.x) % 5 === 0 ? null : { pixels: [a, { x: (a.x + b.x) >> 1, y: (a.y + b.y) >> 1 }, b], kinds: ['road', 'track', 'road'], cost: a.x + b.y }),
      now: () => (clock += 0.7),
      keep: (_ground, raw) => {
        if (raw.roads.id % 2 === 0) return null;
        const id = ++token;
        const p = new Promise((res) => resolvers.set(id, res));
        p.token = id;
        return p;
      },
      beyond: withBeyond ? {
        epoch: () => epoch,
        plan: (a, b, cross) => {
          bcalls++;
          if (bcalls % 3 === 0) return undefined;
          if ((a.x + a.y + b.x) % 4 === 0) return null;
          return { pixels: [a, b], kinds: [cross ? 'cross' : 'far'], cost: 3 };
        },
        frame: () => frames++,
        clear: () => clears++,
      } : null,
    };
    const book = createWayBook(world);
    const ops = [];
    for (let i = 0; i < 220; i++) {
      const r = R();
      let op;
      if (r < 0.06) { netId = pick([null, 2, 3, 4, 5]); op = { op: 'net', id: netId }; }
      else if (r < 0.1) { epoch = pick([0, 1, 2, 3]); op = { op: 'epoch', e: epoch }; }
      else if (r < 0.2) { const n = int(0, 3), ms = pick([0, 2, 5]); book.frame(n, ms); op = { op: 'frame', n, ms }; }
      else if (r < 0.25) {
        const k = book.keeping;
        if (k) { resolvers.get(k.token)(true); await new Promise((res) => setTimeout(res, 0)); }
        op = { op: 'settle', token: k ? k.token : null };
      } else {
        const a = pick(towns), b = pick(towns);
        const w = book.wayOf(a, b);
        op = { op: 'way', a: towns.indexOf(a), b: towns.indexOf(b), got: w === undefined ? 'wait' : w && { pixels: w.pixels.map((p) => [p.x, p.y]), kinds: w.kinds, cost: w.cost ?? null } };
      }
      op.after = { generation: book.generation, size: book.size, keeping: book.keeping ? book.keeping.token : null, frames, clears, clock: f(clock) };
      ops.push(op);
    }
    runs.push({ withBeyond, ops });
  }
  write('ways.json', { towns, runs });
}

// ─── WAYS PAST THE BAY ────────────────────────────────────────────────────────────────────────────────────────────────
// A made-up ground past the Bay: its roads, tracks, joins and dry land by a hash of the pixel; the Bay's own table by
// another; and a planner that answers from a checksum of the table it is handed.
{
  const hash = (x, y, k) => (Math.imul(x, 73856093) ^ Math.imul(y, 19349663) ^ Math.imul(k + 1, 83492791)) >>> 0;
  const layerFor = (kind) => ({ get: (key) => { const x = (key % 65536) - 32768, y = Math.floor(key / 65536) - 32768, v = hash(x, y, kind); return v % 9 === 0 ? (v >>> 8) % 300 : undefined; } });
  const bayRoads = Uint8Array.from({ length: 500000 }, (_, i) => (hash(i % 1000, Math.floor(i / 1000), 7) % 6 === 0 ? 3 : 0));
  const bayTracks = Uint8Array.from({ length: 500000 }, (_, i) => (hash(i % 1000, Math.floor(i / 1000), 8) % 5 === 0 ? 1 : 0));
  const runs = [];
  for (const tilesPerFrame of [1, 6]) {
    let laid = true, bayOn = 0, pending = null;
    const log = [];
    const beyond = createBeyondWays({
      layer: () => (laid ? { roads: layerFor(0), tracks: layerFor(1), join: layerFor(2) } : null),
      dry: (x, y) => hash(x, y, 3) % 5 !== 0,
      bay: () => (bayOn ? { roads: bayOn === 1 ? bayRoads : bayTracks, tracks: bayTracks, isWater: (x, y) => hash(x, y, 4) % 7 === 0 } : null),
      landedIn: (x0, y0, x1, y1) => !pending || !(pending[0] < x1 && pending[2] > x0 && pending[1] < y1 && pending[3] > y0),
      tilesPerFrame,
      plan: (a, b, g) => {
        let sum = 0;
        for (let i = 0; i < g.width * g.height; i++) sum = (Math.imul(sum, 31) + g.roads[i] * 3 + g.tracks[i] * 5 + (g.isWater(i % g.width, Math.floor(i / g.width)) ? 7 : 0)) >>> 0;
        log.push([a.x, a.y, b.x, b.y, g.width, g.height, [...g.margins], sum, g.isWater(-1, 0), g.isWater(a.x, a.y)]);
        if (g.isWater(a.x, a.y) && sum % 3 === 0) return null;
        return { pixels: [a, b], kinds: [`k${sum % 4}`], cost: (Math.abs(a.x - b.x) + Math.abs(a.y - b.y)) * (sum % 2 ? 0.9 : 1.7) };
      },
    });
    const pairs = [
      [[-200, 40], [-190, 52]], [[1100, 700], [1130, 690]], [[2500, -300], [2496, -310]], [[990, 250], [1010, 260]],
      [[5, 495], [-8, 510]], [[-3000, -3000], [-2950, -2990]], [[1500, 100], [1501, 100]], [[400, 600], [420, 640]],
      [[1000, 499], [1000, 500]],
    ];
    const ops = [];
    for (let i = 0; i < 260; i++) {
      const r = R();
      let op;
      if (r < 0.25) { const n = R() < 0.5 ? undefined : int(0, 8); beyond.frame(n); op = { op: 'frame', n: n ?? null }; }
      else if (r < 0.28) { beyond.clear(); op = { op: 'clear' }; }
      else if (r < 0.32) { const d = [int(-400, 1400), int(-400, 900)]; const box = [d[0], d[1], d[0] + int(1, 200), d[1] + int(1, 200)]; beyond.drop(...box); op = { op: 'drop', box }; }
      else if (r < 0.35) { bayOn = int(0, 2); op = { op: 'bay', on: bayOn }; }
      else if (r < 0.38) { laid = R() < 0.7; op = { op: 'laid', laid }; }
      else if (r < 0.41) { pending = R() < 0.5 ? null : [int(-300, 1200), int(-300, 800), 0, 0]; if (pending) { pending[2] = pending[0] + 150; pending[3] = pending[1] + 150; } op = { op: 'pending', box: pending }; }
      else {
        const [a, b] = pick(pairs);
        const cross = R() < 0.4;
        const n0 = log.length;
        const got = beyond.plan({ x: a[0], y: a[1] }, { x: b[0], y: b[1] }, cross);
        op = { op: 'plan', a, b, cross, got: got === undefined ? 'wait' : got && { pixels: got.pixels.map((p) => [p.x, p.y]), kinds: got.kinds, cost: f(got.cost) }, asked: log.slice(n0) };
      }
      op.tiles = beyond.tiles;
      ops.push(op);
    }
    runs.push({ tilesPerFrame, ops });
  }
  write('beyond_ways.json', { runs });
}

// ─── PORT CREWS, QUARRY, WATCHED WORDS, THE SWITCH ────────────────────────────────────────────────────────────────────
{
  const ports = [3, 8, 15, 21, 40];
  const cases = [];
  for (let c = 0; c < 30; c++) {
    const lanes = [];
    for (let i = 0; i < int(0, 7); i++) {
      const a = pick(ports), b = pick(ports.filter((p) => p !== a));
      lanes.push({ key: `${pick(['lane', 'Lane', 'é'])}:${a}-${b}:${int(0, 9)}`, a: { id: a }, b: { id: b } });
    }
    const counts = new Map(lanes.map((l) => [l.key, pick([0, 1, 2, 3, 2.7, -1])]));
    const countOf = (lane) => counts.get(lane.key);
    const salt = int(0, 5);
    const packetAt = (berth) => {
      const h = (berth.k + berth.lane.key.length + salt) % 4;
      if (h === 3) return null;
      return h === 0 ? { phase: 'sail' } : { phase: 'dwell', port: h === 1 ? berth.lane.a : berth.lane.b, until: h === 2 ? 50 + berth.k : null };
    };
    const rosters = new Map(ports.map((p) => [p, Array.from({ length: int(0, 6) }, () => ({ slot: int(0, 12), name: `s${int(0, 999)}` }))]));
    const sailorsOf = (p) => rosters.get(p);
    const per = ports.map((p) => {
      const packets = C.portPackets(lanes, p, countOf);
      const sailors = rosters.get(p);
      return {
        port: p,
        packets: packets.map((b) => [b.lane.key, b.k, b.count]),
        berths: sailors.map((s) => { const b = C.berthOf(s, sailors, packets); return b && [b.lane.key, b.k]; }),
        at: sailors.map((s) => C.sailorAt(C.berthOf(s, sailors, packets), p, packetAt)),
        ashore: C.crewsAshore(p, lanes, countOf, packetAt, sailorsOf).map((x) => [x.res.name, x.until, x.berth.lane.key, x.berth.k]),
      };
    });
    cases.push({ lanes: lanes.map((l) => [l.key, l.a.id, l.b.id]), counts: [...counts], salt, rosters: [...rosters], per });
  }

  const struck = [];
  const q = makeQuarry({ living: { id: 'res:1' } }, (who, by) => struck.push([who.living.id, by]));
  const blows = [q.hurtFromFoe(5, null, 'wolf'), q.hurtFromFoe(5, null, 'bear'), q.hurtFromFoe(0, null, 'imp')];
  const quarry = { blows, struck, health: q.entity.health, height: q.ai.height, centre: q.ai.centreOffset, blow: QUARRY_BLOW() };

  const ids = [undefined, null, '', 'trip:1', 'x'.repeat(200), 'é'.repeat(70), `${'a'.repeat(62)}𐐨tail`, 5];
  const escort = ids.map((id) => ({ id: typeof id === 'string' ? id : null, gold: escortGold(id) }));
  const counter = ids.map((id, n) => {
    const items = [
      { group: 'Weapons', templateIndex: 900 + n * 10 },
      { group: 'Currency', templateIndex: 901 + n * 10, stackCount: 40 },
      { group: 'Ingredients', templateIndex: 902 + n * 10, stackCount: 6 },
      { group: 'Books', templateIndex: 903 + n * 10, stackCount: 1.5 },
    ];
    counterTold(items, id);
    return { id: typeof id === 'string' ? id : null, proofs: items.map((it) => proofOf(it)?.pf ?? null), coin: items.map((it) => coinOriginOf(it)) };
  });

  const switches = [true, false].map((o) => { LIVING_WORLD_TUNING.override = o; return livingWorldOn(); });
  LIVING_WORLD_TUNING.override = null;
  write('small.json', { cases, quarry, escort, counter, switchKey: LIVING_WORLD_KEY, switches });
}

console.log('society_lines fixtures written to', out);
