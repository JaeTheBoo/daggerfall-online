// The Metrics tab's view models: every number the page draws is worked out here, from the service's answers, by
// pure functions. Nothing in this module touches the document, the network or the clock.
import { METRIC_FAMILIES, METRIC_MINUTE_MS, metricJoinOf } from '../../src/net/metricsLaw.js';
import { KIND_ORDER, kindGravity } from './kinds.js';

/** The spans of time the picker offers, each with the minutes one bucket of a graph holds. */
export const SPANS = Object.freeze([
  Object.freeze({ key: '15m', words: '15 min', ms: 15 * 60_000, step: 1 }),
  Object.freeze({ key: '1h', words: '1 h', ms: 60 * 60_000, step: 1 }),
  Object.freeze({ key: '6h', words: '6 h', ms: 6 * 60 * 60_000, step: 5 }),
  Object.freeze({ key: '24h', words: '24 h', ms: 24 * 60 * 60_000, step: 15 }),
  Object.freeze({ key: '7d', words: '7 d', ms: 7 * 24 * 60 * 60_000, step: 60 }),
]);
export const DEFAULT_SPAN = '1h';
export const spanOf = (key) => SPANS.find((s) => s.key === key) ?? SPANS.find((s) => s.key === DEFAULT_SPAN);

/** The window a span shows at `nowMs`: it ends at the close of the bucket now stands in. */
export function spanWindow(span, nowMs) {
  const stepMs = span.step * METRIC_MINUTE_MS;
  const to = Math.ceil((nowMs + 1) / stepMs) * stepMs;
  return { from: to - span.ms, to, step: span.step, stepMs };
}

/** The families asked in one read. One with a long tail of keys is asked alone, so it never crowds the rest out. */
const SERIES_GROUPS = [['seats', 'rooms', 'homes', 'main', 'tick', 'mem'], ['gold'], ['cheat'], ['watch', 'move', 'vitals']];

/**
 * The counters' reads: each a `keys` query of some families, asked both bare and by family, since a family's one key
 * may carry no tail. Every family the law names is in one of them.
 */
export function seriesKeysQueries() {
  const all = Object.keys(METRIC_FAMILIES);
  const named = SERIES_GROUPS.map((g) => g.filter((f) => all.includes(f))).filter((g) => g.length);
  const rest = all.filter((f) => !named.some((g) => g.includes(f)));
  return [...named, ...(rest.length ? [rest] : [])].map((g) => g.flatMap((f) => [f, `${f}.*`]).join(','));
}

/** The start of each bucket of a window. */
export function bucketStarts({ from, to, stepMs }) {
  const out = [];
  for (let t = from; t < to; t += stepMs) out.push(t);
  return out;
}

/**
 * A key's points laid on a window's buckets: `vals` a bucket's number (a sum's empty bucket is 0, a gauge's is
 * null, so a line breaks where nothing was told) and `most` a gauge's largest.
 */
export function alignPoints(pts, win, join) {
  const n = Math.max(0, Math.round((win.to - win.from) / win.stepMs));
  const vals = new Array(n).fill(join === 'sum' ? 0 : null);
  const most = new Array(n).fill(null);
  for (const p of pts ?? []) {
    const i = Math.floor((p[0] - win.from) / win.stepMs);
    if (i < 0 || i >= n || !Number.isFinite(p[1])) continue;
    vals[i] = join === 'sum' ? vals[i] + p[1] : p[1];
    if (Number.isFinite(p[2])) most[i] = Math.max(most[i] ?? -Infinity, p[2]);
  }
  return { vals, most };
}

const sumOf = (vals) => vals.reduce((a, v) => a + (v ?? 0), 0);
const peakOf = (vals) => vals.reduce((a, v) => (v == null ? a : Math.max(a, v)), 0);

/**
 * The rows a graph draws for `prefix` (a family, or a family and part of its tail): every key the answer holds
 * that is the prefix or stands under it. A row's `tail` is the key past the prefix, its `total` the span's sum
 * (a gauge's: its peak).
 * @param {Record<string, { join?: string, pts: number[][] }>} keys the series answer's `keys`
 */
export function rowsOf(keys, prefix, win) {
  const rows = [];
  for (const [key, held] of Object.entries(keys ?? {})) {
    if (key !== prefix && !key.startsWith(`${prefix}.`)) continue;
    const join = held?.join === 'gauge' || held?.join === 'sum' ? held.join : metricJoinOf(key);
    const { vals, most } = alignPoints(held?.pts, win, join);
    rows.push({ key, tail: key === prefix ? key : key.slice(prefix.length + 1), join, vals, most, total: join === 'sum' ? sumOf(vals) : peakOf(vals) });
  }
  return rows.sort((a, b) => b.total - a.total || (a.key < b.key ? -1 : 1));
}

/** The rows of exactly these keys, in the order given; a key the answer lacks is left out. */
export function rowsOfKeys(keys, wanted, win) {
  return wanted
    .filter((k) => Object.hasOwn(keys ?? {}, k))
    .map((k) => rowsOf({ [k]: keys[k] }, k, win)[0]);
}

/**
 * The largest `most` rows as they are, and the rest added together as one row named `other`. A teller folds its
 * own long tail under a key that ends `other`: that row joins the rest, so a graph has one `other` and not two.
 */
export function largestRows(rows, most = 8) {
  const sorted = [...rows].sort((a, b) => b.total - a.total || (a.key < b.key ? -1 : 1));
  const named = sorted.filter((r) => r.tail !== 'other');
  const folded = sorted.filter((r) => r.tail === 'other');
  if (named.length <= most && !folded.length) return named;
  const kept = named.slice(0, most);
  const rest = [...named.slice(most), ...folded];
  const vals = rest[0].vals.map((_, i) => rest.reduce((a, r) => a + (r.vals[i] ?? 0), 0));
  kept.push({ key: 'other', tail: 'other', join: rest[0].join, vals, most: vals.map(() => null), total: sumOf(vals), parts: rest.length });
  return kept;
}

/** What came in less what went out, a bucket at a time. */
export function netOf(inRows, outRows, count) {
  const vals = new Array(count).fill(0);
  for (const r of inRows) r.vals.forEach((v, i) => (vals[i] += v ?? 0));
  for (const r of outRows) r.vals.forEach((v, i) => (vals[i] -= v ?? 0));
  return vals;
}

/** How many an event stands for. */
export const eventCount = (e) => (Number.isSafeInteger(e?.n) && e.n > 0 ? e.n : 1);

/**
 * Events counted a bucket and a kind: `{ starts, byKind: { kind: number[] }, totals }`. Each event counts once:
 * what it stands for differs by kind (a slow room's is its late steps), so the sums would not compare.
 */
export function bucketEvents(events, win) {
  const starts = bucketStarts(win);
  const byKind = Object.fromEntries(KIND_ORDER.map((k) => [k, new Array(starts.length).fill(0)]));
  const totals = new Array(starts.length).fill(0);
  for (const e of events ?? []) {
    const i = Math.floor((e.at - win.from) / win.stepMs);
    if (i < 0 || i >= starts.length) continue;
    (byKind[e.k] ??= new Array(starts.length).fill(0))[i] += 1;
    totals[i] += 1;
  }
  return { starts, byKind, totals };
}

/**
 * Whether an event passes the page's filters: the kinds shown, a slice of time, one character, one room.
 * @param {{ kinds?: Set<string> | null, slice?: [number, number] | null, c?: string | null, r?: string | null }} f
 */
export function eventShown(e, f) {
  if (f.kinds && !f.kinds.has(e.k)) return false;
  if (f.slice && (e.at < f.slice[0] || e.at >= f.slice[1])) return false;
  if (f.c && e.c !== f.c) return false;
  if (f.r && e.r !== f.r) return false;
  return true;
}

/** Whether a thing the servers placed has a pixel of the world's map. */
export const hasPlace = (o) => Number.isFinite(o?.x) && Number.isFinite(o?.y);

/** A dot's size on the map (screen pixels) by its gravity and how many it stands for. */
export const eventRadius = (sev, n = 1) => Math.min(12, 2.5 + Math.max(1, Math.min(3, sev || 1)) * 1.2 + Math.log10(Math.max(1, n)) * 1.6);

/** A hotspot's size on the map (screen pixels) by the players in the room. */
export const roomRadius = (seats) => Math.min(44, 6 + 3.2 * Math.sqrt(Math.max(0, seats || 0)));

/** The time a server's tick may take: twenty a second. test/staff/model.test.js holds it to the sim's own. */
export const TICK_BUDGET_MS = 50;
/** How hot a room runs, 0 calm to 1 at or past the budget, by its mean step. */
export const tickHeat = (meanMs) => Math.max(0, Math.min(1, (meanMs || 0) / TICK_BUDGET_MS));
/** A room's mean step: the service tells the span's step time summed and the count of steps. */
export const roomMean = (room) => (room?.ticks > 0 && Number.isFinite(room.tickMs) ? room.tickMs / room.ticks : 0);
/** A room as the page draws it: its row with its mean step beside it. */
export const roomView = (room) => ({ ...room, mean: roomMean(room) });
/** Whether a room fell behind: its mean step, or its worst, ran past the budget. */
export const roomLate = (room) => roomMean(room) >= TICK_BUDGET_MS || (room?.tickMost ?? 0) >= TICK_BUDGET_MS;

/**
 * Dots near one another on the screen gathered into one. `points` carry a screen place (`sx`, `sy`) and their
 * event (`e`). The gravest stand first, so a cluster sits on its gravest member; `same` says every member shares
 * one pixel of the map, which no zoom can part.
 * @param {{ sx: number, sy: number, e: any }[]} points @param {number} reach screen pixels
 */
export function clusterPoints(points, reach) {
  const order = [...points].sort((a, b) => (b.e.sev ?? kindGravity(b.e.k)) - (a.e.sev ?? kindGravity(a.e.k)) || eventCount(b.e) - eventCount(a.e) || b.e.at - a.e.at);
  /** @type {Map<string, any[]>} */
  const cells = new Map();
  const clusters = [];
  for (const p of order) {
    const cx = Math.floor(p.sx / reach);
    const cy = Math.floor(p.sy / reach);
    let home = null;
    for (let dy = -1; dy <= 1 && !home; dy++) {
      for (let dx = -1; dx <= 1 && !home; dx++) {
        for (const c of cells.get(`${cx + dx},${cy + dy}`) ?? []) {
          if (Math.hypot(c.sx - p.sx, c.sy - p.sy) <= reach) {
            home = c;
            break;
          }
        }
      }
    }
    if (!home) {
      home = { sx: p.sx, sy: p.sy, items: [], n: 0, sev: 0, kinds: {}, same: true };
      clusters.push(home);
      const key = `${cx},${cy}`;
      if (!cells.has(key)) cells.set(key, []);
      cells.get(key).push(home);
    }
    const first = home.items[0];
    if (first && (first.x !== p.e.x || first.y !== p.e.y)) home.same = false;
    home.items.push(p.e);
    home.n += eventCount(p.e);
    home.sev = Math.max(home.sev, p.e.sev ?? kindGravity(p.e.k));
    home.kinds[p.e.k] = (home.kinds[p.e.k] ?? 0) + 1;
  }
  for (const c of clusters) c.kind = c.items[0].k;
  return clusters;
}

/** Where the members of a cluster at one place stand when it opens: a ring about the place, the first at the top. */
export function fanOffsets(count, gap = 14) {
  if (count <= 1) return [[0, 0]];
  const r = Math.max(gap, (count * gap) / (2 * Math.PI));
  return Array.from({ length: count }, (_, i) => {
    const a = -Math.PI / 2 + (i * 2 * Math.PI) / count;
    return [r * Math.cos(a), r * Math.sin(a)];
  });
}

/** The most members a cluster at one place opens as a ring; past it the cluster shows its count. */
export const FAN_MOST = 8;

/** How fresh a server's last word is: `ok`, `late` (a minute or two missed), `stale`, or `never`. */
export function freshness(lastMs, nowMs) {
  if (!Number.isFinite(lastMs) || lastMs <= 0) return 'never';
  const age = nowMs - lastMs;
  if (age <= 150_000) return 'ok';
  return age <= 600_000 ? 'late' : 'stale';
}

/**
 * How long the homes' last batch still counts its characters as on, ms. A playing character's home tells every
 * minute or few, and a relay with no one playing tells nothing, so a longer quiet means no one is on.
 */
export const PLAYERS_FRESH_MS = 5 * 60_000;

/**
 * Players online: the characters the relays' homes hold (`homes`, one a player in play), 0 once the homes have
 * been quiet past PLAYERS_FRESH_MS, or null when they never told. The game server's `seats` count only players
 * inside a dungeon, so they are no count of who is on.
 */
export function playersOnline(head, lastHomeMs, nowMs) {
  if (!Number.isFinite(lastHomeMs) || lastHomeMs <= 0) return null;
  if (nowMs - lastHomeMs > PLAYERS_FRESH_MS) return 0;
  return Number.isFinite(head?.homes) ? head.homes : 0;
}

/** A count in few characters: 950, 12.3k, 4.5M. */
export function fmtCount(v) {
  if (v == null || !Number.isFinite(v)) return '-';
  const a = Math.abs(v);
  if (a >= 1e9) return `${(v / 1e9).toFixed(1)}B`;
  if (a >= 1e6) return `${(v / 1e6).toFixed(1)}M`;
  if (a >= 1e4) return `${(v / 1e3).toFixed(1)}k`;
  if (Number.isInteger(v)) return v.toLocaleString('en-US');
  return a >= 100 ? v.toFixed(0) : v.toFixed(1);
}

/** A count in full, with thousands parted. */
export const fmtFull = (v) => (v == null || !Number.isFinite(v) ? '-' : Math.round(v * 100) / 100).toLocaleString('en-US');

/** An age in words: 12 s, 3 min, 2 h, 4 d. */
export function fmtAge(ms) {
  if (!Number.isFinite(ms)) return '-';
  const s = Math.max(0, Math.round(ms / 1000));
  if (s < 90) return `${s} s`;
  if (s < 5400) return `${Math.round(s / 60)} min`;
  if (s < 129_600) return `${Math.round(s / 3600)} h`;
  return `${Math.round(s / 86_400)} d`;
}

const two = (n) => String(n).padStart(2, '0');
/** A time of day, with its day when `withDay`. Local time, as the reader's clock shows it. */
export function fmtClock(ms, withDay = false) {
  const d = new Date(ms);
  const day = `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())} `;
  return `${withDay ? day : ''}${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())}`;
}

/** A value of a key in the unit its family is told in. */
export function fmtKeyValue(key, v) {
  if (v == null || !Number.isFinite(v)) return '-';
  if (key === 'main.busy') return `${fmtCount(v)}%`;
  if (key.startsWith('tick.') || key === 'main.loop99') return `${fmtCount(v)} ms`;
  if (key === 'mem.rss') return `${fmtCount(v)} MB`;
  return fmtCount(v);
}

/** The names of an event's detail the page knows, by kind first: one letter means two things in two kinds. */
const DETAIL_WORDS = {
  move: { m: 'Metres', why: 'Why' },
  error: { m: 'Message' },
  slow: { ms: 'Mean step (ms)', most: 'Worst step (ms)', ticks: 'Steps', seats: 'Players', foes: 'Foes' },
  '': { hp: 'Health', max: 'At most', cut: 'Cut', left: 'Left', why: 'Why', foe: 'Foe', dmg: 'Damage', gold: 'Gold', over: 'Over', days: 'Days', room: 'Room', t: 'What' },
};
const detailName = (kind, key) => DETAIL_WORDS[kind]?.[key] ?? DETAIL_WORDS[''][key] ?? key;
const plain = (v) => (typeof v === 'number' ? fmtFull(v) : v && typeof v === 'object' ? JSON.stringify(v) : String(v));

/**
 * An event's detail as rows of a name and a value, whatever it holds: a nested object's names are joined by dots,
 * a list of plain things is one row, and a list of lists or objects is a row each, numbered.
 * @param {any} d @param {string} [kind] the event's kind, for the names the page knows
 */
export function detailRows(d, kind = '', prefix = '') {
  if (!d || typeof d !== 'object') return [];
  const rows = [];
  for (const [k, v] of Object.entries(d)) {
    const name = prefix ? `${prefix}.${k}` : detailName(kind, k);
    if (Array.isArray(v)) {
      if (v.some((x) => x && typeof x === 'object')) v.forEach((x, i) => rows.push([`${name} ${i + 1}`, Array.isArray(x) ? x.map(plain).join(', ') : plain(x)]));
      else rows.push([name, v.map(plain).join(', ')]);
    } else if (v && typeof v === 'object') rows.push(...detailRows(v, kind, name));
    else rows.push([name, plain(v)]);
  }
  return rows;
}

/** Who an event is about, name and id both where the service gave them. */
export function whoWords(e) {
  if (e?.cn && e?.c) return `${e.cn} (${e.c})`;
  if (e?.cn || e?.c) return String(e.cn ?? e.c);
  if (e?.an && e?.a) return `${e.an} (${e.a})`;
  return e?.an ?? e?.a ?? 'no one';
}

/** A room's key parted into its kind and the rest. */
export function roomParts(r) {
  const s = String(r ?? '');
  const at = s.indexOf(':');
  return at < 0 ? { kind: '', rest: s } : { kind: s.slice(0, at), rest: s.slice(at + 1) };
}
