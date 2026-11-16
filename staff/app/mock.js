// Made-up answers for the metrics routes, so the page can be judged with no server behind it. Everything is worked
// out from the minute it belongs to, so two asks agree, the graphs match the dots, and time moves it along. A lag
// spike comes round every SPIKE_EVERY minutes with a crowded room under it. Nothing here is read by a server.
import { METRIC_EVENT_KINDS, METRIC_MINUTE_MS, metricJoinOf } from '../../src/net/metricsLaw.js';
import { pictureToWorld } from './worldFrame.js';

export const SPIKE_EVERY = 45;
export const SPIKE_LASTS = 6;
const SPIKE_STARTS = 12;

/** A number in [0, 1) from two whole numbers: the same pair always gives the same number. */
export function chance(a, b = 0) {
  let x = Math.imul(a | 0, 0x9e3779b1) ^ Math.imul((b | 0) + 0x7f4a7c15, 0x85ebca6b);
  x ^= x >>> 15;
  x = Math.imul(x, 0x2c1b3c6d);
  x ^= x >>> 12;
  x = Math.imul(x, 0x297a2d39);
  x ^= x >>> 15;
  return (x >>> 0) / 4294967296;
}

const cellRoom = (x, y) => `world:${Math.floor(x / 16)},${Math.floor(y / 16)}`;
const past = (px, py) => pictureToWorld(px, py);

/** Where things happen: land pixels of the Bay, three places past it, and two rooms no pixel is known for. */
const PLACES = [
  { x: 207, y: 213, share: 0.3 },
  { x: 397, y: 384, share: 0.22 },
  { x: 120, y: 100, share: 0.05 },
  { x: 560, y: 90, share: 0.06 },
  { x: 850, y: 300, share: 0.05 },
  { x: 300, y: 420, share: 0.04 },
  { x: 620, y: 380, share: 0.05 },
  { x: 450, y: 150, share: 0.04 },
  { x: 760, y: 120, share: 0.05 },
  { x: 930, y: 430, share: 0.03 },
  { at: past(190, 118), share: 0.04 },
  { at: past(150, 40), share: 0.02 },
  { at: past(238, 70), share: 0.02 },
  { room: 'dungeon:m51232', share: 0.02 },
  { room: 'interior:m208412.3', share: 0.01 },
].map((p) => {
  const [x, y] = p.at ?? [p.x ?? null, p.y ?? null];
  return { x, y, share: p.share, room: p.room ?? cellRoom(x, y) };
});
const SPIKE_PLACE = PLACES[0];

const NAMES = ['Ysolde Marrin', 'Brannoc', 'Tavia Sunmere', 'Old Garrick', 'Mirelle', 'Dunstan Vale', 'Kheshi', 'Rollo Fenwick', 'Aldith', 'Corvane', 'Seph', 'Hargrim', 'Lysa Wren', 'Odo', 'Tamsin Reed', 'Varek', 'Nim', 'Elowen', 'Jorund', 'Pell'];
const PEOPLE = NAMES.map((cn, i) => ({ cn, c: `ch${(1000 + i * 37).toString(36)}x${i}`, an: `${cn.split(' ')[0].toLowerCase()}${10 + i}`, a: `acc${(50_000 + i * 911).toString(36)}` }));

/** Whys as the tellers name them: the game server's and the homes' own words. */
const WHYS = {
  cheat: ['loot-far', 'loot-rate', 'loot-wall', 'blow-number', 'use-potion', 'page-build', 'purse', 'cap', 'item-source', 'item-gold', 'quest-steps', 'no-proof', 'stock-coin'],
  watch: ['watch-gold', 'watch-pieces', 'log-trade', 'sentence'],
  move: ['speed', 'wall', 'jump', 'ahead', 'placed', 'put-back', 'step-warp'],
  vitals: ['cut', 'magicka-cut', 'fatigue-cut', 'rise-refused'],
  slow: ['tick'],
  error: ['worker', 'room-step', 'frame'],
  death: ['death', 'page', 'server'],
};
const HOME_WHYS = new Set(['purse', 'cap', 'item-source', 'item-gold', 'quest-steps', 'no-proof', 'stock-coin']);
const KIND_ODDS = [['move', 0.26], ['cheat', 0.2], ['death', 0.2], ['watch', 0.17], ['vitals', 0.13], ['error', 0.04]];

const pick = (list, r) => list[Math.min(list.length - 1, Math.floor(r * list.length))];
function pickKind(r) {
  let at = 0;
  for (const [kind, odds] of KIND_ODDS) {
    at += odds;
    if (r < at) return kind;
  }
  return 'move';
}
function pickPlace(r) {
  let at = 0;
  for (const p of PLACES) {
    at += p.share;
    if (r < at) return p;
  }
  return PLACES[0];
}

const spikeAt = (m) => {
  const k = ((m % SPIKE_EVERY) + SPIKE_EVERY) % SPIKE_EVERY;
  return k >= SPIKE_STARTS && k < SPIKE_STARTS + SPIKE_LASTS;
};
const seatsAt = (m) => Math.max(4, Math.round(62 + 34 * Math.sin((m / 1440) * 2 * Math.PI) + 11 * Math.sin(m / 31) + 8 * (chance(m, 11) - 0.5) + (spikeAt(m) ? 46 : 0)));

function detailOf(kind, why, r, seats) {
  const max = 80 + Math.floor(r * 240);
  if (kind === 'cheat') {
    if (HOME_WHYS.has(why)) return why === 'cap' ? { over: 400 + Math.floor(r * 90_000) } : { t: 'gained', cs: [['sale', 48_000 + Math.floor(r * 9000), 1200, why], ['quest', 900, 900]] };
    return why === 'blow-number' ? { said: 400 + Math.floor(r * 900), most: 61 } : { m: Math.round((9 + r * 60) * 10) / 10 };
  }
  if (kind === 'watch') return why === 'sentence' ? { o: 'theft', f: 120 + Math.floor(r * 900), days: 1 + Math.floor(r * 9) } : { over: 2000 + Math.floor(r * 30_000) };
  if (kind === 'move') return why === 'put-back' ? { why: 'speed' } : why === 'step-warp' ? { from: 'world:12,13', to: 'world:40,2', px: 310, k: 3 } : { m: Math.round((1 + r * 30) * 10) / 10 };
  if (kind === 'vitals') return why === 'cut' ? { cut: 20 + Math.floor(r * 90), hp: Math.floor(max * r), max } : why === 'rise-refused' ? { hp: 0, max } : { cut: 10 + Math.floor(r * 50), left: Math.floor(r * 40), max };
  if (kind === 'slow') return { ms: 61 + Math.floor(r * 40), most: 120 + Math.floor(r * 160), ticks: 1200, seats, foes: 180 + Math.floor(r * 240) };
  if (kind === 'error') return { m: 'TypeError: cannot read a body that left the room' };
  return why === 'death' ? { hp: 0, max, why: 'blow', foe: pick(['Boar', 'Skeletal Warrior', 'Nymph', 'Giant Bat', 'Orc Shaman'], r), dmg: 8 + Math.floor(r * 60) } : { gold: Math.floor(r * 900) };
}

function eventOf(m, j, kind, place, seats) {
  const r = chance(m, 100 + j * 7);
  const why = pick(WHYS[kind], chance(m, 200 + j * 7));
  const who = kind === 'error' || kind === 'slow' ? null : pick(PEOPLE, chance(m, 300 + j * 7));
  const many = kind === 'slow' ? 300 + Math.floor(r * 700) : kind === 'move' ? 1 + Math.floor(r * r * 40) : kind === 'cheat' && r > 0.8 ? 2 + Math.floor(r * 12) : 1;
  const e = { id: m * 16 + j, at: m * METRIC_MINUTE_MS + Math.floor(chance(m, 400 + j) * METRIC_MINUTE_MS), src: HOME_WHYS.has(why) || kind === 'watch' ? 'home' : 'gs', k: kind, w: why, sev: METRIC_EVENT_KINDS[kind] };
  if (who) Object.assign(e, who);
  if (place) Object.assign(e, { r: place.room, x: place.x, y: place.y });
  else Object.assign(e, { x: null, y: null });
  if (many > 1) e.n = many;
  e.d = detailOf(kind, why, r, seats);
  return e;
}

/** The events of minute `m`, oldest first. */
function eventsOfMinute(m) {
  const seats = seatsAt(m);
  const out = [];
  let count = (chance(m, 1) < 0.2 ? 1 : 0) + (chance(m, 2) < 0.05 ? 2 : 0);
  if (spikeAt(m)) {
    out.push(eventOf(m, 0, 'slow', SPIKE_PLACE, Math.round(seats * 0.7)));
    count += 1;
  }
  for (let j = 1; j <= count; j++) {
    const kind = spikeAt(m) && j === 1 ? 'move' : pickKind(chance(m, 20 + j));
    const nowhere = kind === 'error' || chance(m, 30 + j) < 0.06;
    out.push(eventOf(m, j, kind, nowhere ? null : spikeAt(m) && j === 1 ? SPIKE_PLACE : pickPlace(chance(m, 40 + j)), seats));
  }
  // numbered in the order they happened, so the newest first is the largest id first and a page's edge is one id
  out.sort((a, b) => a.at - b.at);
  out.forEach((e, i) => (e.id = m * 16 + i));
  return out;
}

const GOLD_IN = [['loot', 9], ['quest', 7], ['sale', 6], ['take', 4], ['bounty', 3], ['spoil', 2.4], ['pile', 2], ['withdraw', 1.6], ['cargosell', 1.1], ['tribute', 0.7], ['pocket', 0.4], ['over', 0.2], ['other', 0.9]];
const GOLD_OUT = [['buy', 8], ['spend', 5], ['deposit', 3.4], ['train', 3], ['repair', 2], ['journey', 1.4], ['rentroom', 1.2], ['offer', 1], ['death', 0.6], ['sentence', 0.3], ['shipbuy', 0.3]];

/** Every counter of minute `m`: a key to its number. */
function countersOfMinute(m) {
  const spike = spikeAt(m);
  const seats = seatsAt(m);
  const wobble = (salt) => 0.75 + 0.5 * chance(m, salt);
  const busy = Math.min(99, Math.round(16 + seats * 0.34 + 6 * chance(m, 50) + (spike ? 44 : 0)));
  const p99 = Math.round((11 + seats * 0.11 + 4 * chance(m, 51) + (spike ? 108 : 0)) * 10) / 10;
  const rows = {
    seats,
    rooms: Math.round(seats / 4.5) + 3,
    homes: seats + 5,
    'main.busy': busy,
    'main.loop99': Math.round((5 + busy * 0.18 + (spike ? 70 : 0)) * 10) / 10,
    'tick.p50': Math.round((3.5 + seats * 0.03 + chance(m, 52)) * 10) / 10,
    'tick.p99': p99,
    'tick.late99': Math.max(0, Math.round((p99 - 50) * 10) / 10),
    'mem.rss': Math.round(880 + seats * 2.1 + 60 * Math.sin(m / 400)),
    'loot.takes': Math.round(seats * 0.9 * wobble(60)),
    'loot.pieces': Math.round(seats * 1.7 * wobble(61)),
    'loot.gold': Math.round(seats * 38 * wobble(62)),
    'acts.ok': Math.round(seats * 31 * wobble(63)),
    'acts.refused': Math.round(seats * 0.05 * wobble(64)),
    'acts.failed': Math.round(seats * 0.02 * wobble(68)),
    'net.in': Math.round(seats * 5200 * wobble(65)),
    'net.out': Math.round(seats * 21_000 * wobble(66)),
  };
  GOLD_IN.forEach(([src, w], i) => (rows[`gold.in.${src}`] = Math.round(seats * w * 4 * wobble(70 + i))));
  GOLD_OUT.forEach(([src, w], i) => (rows[`gold.out.${src}`] = Math.round(seats * w * 4.6 * wobble(90 + i))));
  if (spike) rows['events.dropped'] = Math.floor(chance(m, 67) * 5);
  for (const e of eventsOfMinute(m)) {
    const n = e.n ?? 1;
    const add = (key, by = n) => (rows[key] = (rows[key] ?? 0) + by);
    if (e.k === 'death') add('deaths');
    else if (e.k === 'slow' || e.k === 'error') add(`events.${e.k}`, 1);
    else add(`${e.k}.${e.w.replace(/^watch-/, '')}`);
    if (e.k === 'cheat') add('acts.refused');
    if (e.w === 'sentence') add('acts.sentence', 1);
  }
  return rows;
}

const kept = new Map();
function minuteOf(m) {
  let rows = kept.get(m);
  if (!rows) {
    if (kept.size > 12_000) kept.clear();
    rows = countersOfMinute(m);
    kept.set(m, rows);
  }
  return rows;
}

const HOME_KEYS = /^(homes|gold|cheat|watch)\b/;
const wants = (patterns, key) => patterns.some((p) => (p.endsWith('.*') ? key.startsWith(p.slice(0, -1)) : key === p));
const span = (q, nowMs) => {
  const to = Math.min(Number(q.to) || nowMs, nowMs);
  const from = Number(q.from) || to - 3_600_000;
  return { m0: Math.floor(from / METRIC_MINUTE_MS), m1: Math.ceil(to / METRIC_MINUTE_MS), from, to: Number(q.to) || nowMs };
};

function seriesAnswer(q, nowMs) {
  const { m0, m1, from, to } = span(q, nowMs);
  const step = Math.max(1, Math.floor(Number(q.step) || 1));
  const patterns = String(q.keys ?? '')
    .split(',')
    .filter(Boolean);
  /** @type {Record<string, { join: string, pts: number[][] }>} */
  const keys = {};
  const first = Math.floor(m0 / step) * step;
  for (let b = first; b < m1; b += step) {
    /** @type {Record<string, { sum: number, most: number, n: number }>} */
    const acc = {};
    for (let m = Math.max(b, m0); m < Math.min(b + step, m1); m++) {
      for (const [k, v] of Object.entries(minuteOf(m))) {
        if (!wants(patterns, k)) continue;
        const a = (acc[k] ??= { sum: 0, most: -Infinity, n: 0 });
        a.sum += v;
        a.most = Math.max(a.most, v);
        a.n += 1;
      }
    }
    for (const [k, a] of Object.entries(acc)) {
      const join = metricJoinOf(k);
      (keys[k] ??= { join, pts: [] }).pts.push(join === 'sum' ? [b * METRIC_MINUTE_MS, a.sum, a.most] : [b * METRIC_MINUTE_MS, Math.round((a.sum / a.n) * 100) / 100, a.most]);
    }
  }
  return { ok: true, from, to, step, keys };
}

function keysAnswer(q, nowMs) {
  const { m0, m1 } = span(q, nowMs);
  const seen = new Set();
  for (let m = Math.max(m0, m1 - 240); m < m1; m++) for (const k of Object.keys(minuteOf(m))) seen.add(k);
  return { ok: true, keys: [...seen].sort().map((k) => ({ k, join: metricJoinOf(k), src: HOME_KEYS.test(k) ? 'home' : 'gs' })) };
}

function eventsAnswer(q, nowMs) {
  const { m0, m1, from } = span(q, nowMs);
  const to = Math.min(Number(q.to) || nowMs, nowMs);
  const limit = Math.max(1, Math.min(500, Math.floor(Number(q.limit) || 200)));
  const before = q.before == null || q.before === '' ? Infinity : Number(q.before);
  const kinds = q.kinds ? String(q.kinds).split(',') : null;
  const ev = [];
  let more = false;
  for (let m = m1 - 1; m >= m0 && !more; m--) {
    for (const e of eventsOfMinute(m).reverse()) {
      if (e.at < from || e.at >= to || e.id >= before) continue;
      if ((kinds && !kinds.includes(e.k)) || (q.c && e.c !== q.c) || (q.r && e.r !== q.r)) continue;
      if (ev.length >= limit) {
        more = true;
        break;
      }
      ev.push(e);
    }
  }
  return { ok: true, ev, more };
}

/** A room steps twenty times a second; a minute of it is this many steps. */
const STEPS_A_MINUTE = 1200;

function roomsAnswer(q, nowMs) {
  const { m0, m1 } = span(q, nowMs);
  const stride = Math.max(1, Math.floor((m1 - m0) / 720));
  const rooms = PLACES.map((p, i) => {
    let seats = 0;
    let time = 0;
    let most = 0;
    let minutes = 0;
    for (let m = m0; m < m1; m += stride) {
      const hot = p === SPIKE_PLACE && spikeAt(m);
      const here = Math.round(seatsAt(m) * p.share * (0.8 + 0.4 * chance(m, 500 + i)) * (hot ? 2.1 : 1));
      if (!here) continue;
      const step = 4 + here * 0.14 + 2 * chance(m, 600 + i) + (hot ? 92 + 40 * chance(m, 700) : 0);
      seats = Math.max(seats, here);
      time += step * STEPS_A_MINUTE * stride;
      most = Math.max(most, step * (1.3 + 0.6 * chance(m, 800 + i)));
      minutes += stride;
    }
    if (!minutes) return null;
    return { r: p.room, x: p.x, y: p.y, seats, foes: Math.round(seats * (2 + 3 * chance(i, 9))), tickMs: Math.round(time), tickMost: Math.round(most * 10) / 10, ticks: minutes * STEPS_A_MINUTE, minutes };
  }).filter(Boolean);
  return { ok: true, rooms };
}

function nowAnswer(nowMs) {
  const m = Math.floor(nowMs / METRIC_MINUTE_MS) - 1;
  const rows = minuteOf(m);
  const head = Object.fromEntries(Object.entries(rows).filter(([k]) => metricJoinOf(k) === 'gauge'));
  return { ok: true, on: true, last: { gs: nowMs - 9000 - (nowMs % 41_000), home: nowMs - 14_000 - (nowMs % 53_000) }, head };
}

/**
 * The made-up answer to a read of `path` with query `q` at `nowMs`, in the shape the page's reads answer.
 * @param {string} path @param {Record<string, any>} q @param {number} nowMs
 */
export function mockAnswer(path, q, nowMs) {
  const routes = { '/v1/metrics/now': () => nowAnswer(nowMs), '/v1/metrics/keys': () => keysAnswer(q, nowMs), '/v1/metrics/series': () => seriesAnswer(q, nowMs), '/v1/metrics/events': () => eventsAnswer(q, nowMs), '/v1/metrics/rooms': () => roomsAnswer(q, nowMs) };
  const route = routes[path];
  return route ? { ok: true, data: route(), status: 200 } : { ok: false, error: 'not-found', status: 404 };
}
