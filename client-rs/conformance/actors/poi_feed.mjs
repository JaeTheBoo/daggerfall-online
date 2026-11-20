// The POI feed (src/poi/poiFeed.js createPoiFeed) driven over a fake service, a fake kept copy and a hand clock:
// each step is an act and what the feed then shows (its version, generation, every standing POI, a few pixels, past
// the Iliac Bay too) and the ask it made. tests/poi_feed.rs replays the steps on dfo_actors::poi::feed.
import { part } from './enc.mjs';
import { createPoiFeed } from '../../../src/poi/poiFeed.js';
import { DEFAULT_MATERIAL } from '../../../src/poi/poiLaw.js';

const P = part('poi_feed');
const SHA = (c) => c.repeat(64);
const doc = (id, px, py, name = 'Spot') => ({
  v: 1, id, name,
  place: { px, py, x: 10, z: 20, y: 0, ground: 'snap', r: [0, 0, 0, 1], s: 1 },
  parts: [{ key: 'a', mesh: SHA('a'), t: [0, 0, 0], r: [0, 0, 0, 1], s: [1, 1, 1], collide: 'mesh', shadow: true, materials: [structuredClone(DEFAULT_MATERIAL)] }],
});
const id = (n) => `poi-${String(n).padStart(12, '0')}`;
const body = (v, pois) => JSON.stringify({ v, pois });
const PIXELS = [[120, 340], [-3000, 4000], [999, 499], [5000, -7000], [1, 1]];

let T = 1000, base = 'https://a.example';
const queue = [];
const kept = new Map();
let lastAsk = null;
const feed = createPoiFeed({
  base: () => base,
  fetch: async (url, init) => {
    lastAsk = { url, inm: init?.headers?.['if-none-match'] ?? null };
    const r = queue.shift();
    if (r.net) throw new Error('net');
    return { status: r.status, ok: r.status >= 200 && r.status < 300, text: async () => r.text, headers: { get: (k) => (k === 'etag' ? r.etag ?? null : null) } };
  },
  cache: { get: async (k) => kept.get(k) ?? null, put: async (k, b) => void kept.set(k, b) },
  now: () => T,
  log: null,
});
const snap = () => ({
  version: feed.version(),
  gen: feed.generation(),
  all: feed.all().map((e) => [e.id, e.rev, !!e.draft, e.doc.name]),
  at: PIXELS.map(([x, y]) => feed.atPixel(x, y).map((e) => e.id)),
  live: feed.liveOf(id(1))?.rev ?? null,
});
const steps = [];
async function step(act, extra = {}) {
  lastAsk = null;
  const res = extra.res ?? null;
  if (res) queue.push(res);
  if (act === 'start') await feed.start();
  else if (act === 'tick') await feed.tick(T);
  else if (act === 'refresh') await feed.refresh();
  else if (act === 'overlay') feed.setOverlay(new Map(extra.drafts));
  if (res && queue.length) queue.length = 0; // an answer no ask took
  steps.push({ act, t: T, base, res, drafts: extra.drafts ?? null, kept: extra.kept ?? null, ask: lastAsk, after: snap() });
}

// a start over a kept copy of this service's, then the service's own answers
const keptCopy = JSON.stringify({ base, etag: '"k1"', body: { v: 3, pois: [{ id: id(1), rev: 1, doc: doc(id(1), 120, 340, 'Kept') }] } });
kept.set('poi:feed', new TextEncoder().encode(keptCopy));
await step('start', { kept: keptCopy });
await step('tick', { res: { status: 304, text: '' } });
await step('tick');
T += 60_000;
await step('tick', {
  res: {
    status: 200, etag: '"e5"',
    text: body(5, [
      { id: id(1), rev: 2, doc: doc(id(1), 120, 340, 'Tower') },
      { id: id(2), rev: 1, doc: doc(id(2), -3000, 4000, 'Far east') },
      { id: id(3), rev: 1, doc: doc(id(3), 120, 340, 'Second') },
      { id: id(4), rev: 1, doc: { ...doc(id(4), 1, 1), name: '' } },
      { id: id(5), rev: 1.5, doc: doc(id(5), 1, 1) },
      { id: id(6), rev: 1, doc: doc(id(7), 1, 1) },
      { id: id(8), rev: 1, doc: doc(id(8), 5000, -7000) },
      { id: id(8), rev: 2, doc: doc(id(8), 999, 499, 'Moved') },
      null, 7,
    ]),
  },
});
T += 60_000;
await step('tick', { res: { status: 200, text: body(4, []) } }); // older than the floor: not taken
T += 60_000;
await step('tick', { res: { status: 500, text: 'down' } });
T += 5_000;
await step('tick', { res: { net: true } });
T += 9_000;
await step('tick');
T += 1_000;
await step('tick', { res: { status: 200, text: 'not json' } });
T += 20_000;
await step('tick', { res: { status: 200, text: JSON.stringify({ v: 'x', pois: [] }) } });
T += 40_000;
await step('tick', { res: { status: 200, text: body(5, [{ id: id(1), rev: 3, doc: doc(id(1), 120, 340, 'Same v') }]) } });
await step('overlay', { drafts: [[id(9), { rev: 0, doc: doc(id(9), 1, 1, 'Draft') }], [id(1), { doc: doc(id(1), 999, 499, 'Draft over') }], [id(2), null]] });
await step('refresh', { res: { status: 200, text: body(6, [{ id: id(2), rev: 4, doc: doc(id(2), -3000, 4000) }]) } });
await step('overlay', { drafts: [] });
base = 'https://b.example';
await step('refresh', { res: { status: 200, etag: '"b1"', text: body(1, [{ id: id(1), rev: 1, doc: doc(id(1), 1, 1, 'B') }]) } });
T += 60_000;
await step('tick', { res: { status: 304, text: '' } });
base = null;
T += 60_000;
await step('tick');
await step('refresh');
P.put('steps', {}, steps);

// a start whose kept copy is another service's, or will not read
for (const k of [JSON.stringify({ base: 'https://other.example', body: { v: 9, pois: [] } }), 'not json', JSON.stringify({ base: 'https://a.example', body: { v: 2, pois: [{ id: id(1), rev: 1, doc: doc(id(1), 0, 0) }] } })]) {
  const f = createPoiFeed({ base: () => 'https://a.example', cache: { get: async () => new TextEncoder().encode(k), put: async () => {} }, log: null });
  await f.start();
  P.put('kept', { kept: k }, { version: f.version(), all: f.all().map((e) => e.id), etagFree: true });
}
console.log(`actors/poi_feed: ${P.done()} cases`);
