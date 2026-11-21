// dfo-net poi_feed: the approved POIs as the world's POI host reads them (src/scenes/poiHost.js over
// src/poi/poiFeed.js createPoiFeed), recorded off the real feed over a fake service and a hand clock. Writes
// fixtures/net10poi/feed.json, read by crates/dfo-net/tests/net10_poi.rs, which serves the same answers from a local
// HTTP server to the net world's pump:
// - steps: each frame's tick at its time; the ask it sent (its address and If-None-Match), the answer the service gave,
//   and the rows the host then reads (the version, the generation, every standing POI, a few pixels past the Bay too);
// - kept: a second start over the copy the first one kept, before the service answers.
// Synthetic data only.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net10poi');
const src = '../../src/';
await import('../../test/modsOff.js');
const { createPoiFeed } = await import(`${src}poi/poiFeed.js`);
const { DEFAULT_MATERIAL } = await import(`${src}poi/poiLaw.js`);

const SHA = (c) => c.repeat(64);
const doc = (id, px, py, name = 'Spot') => ({
  v: 1, id, name,
  place: { px, py, x: 10, z: 20, y: 0, ground: 'snap', r: [0, 0, 0, 1], s: 1 },
  parts: [{ key: 'a', mesh: SHA('a'), t: [0, 0, 0], r: [0, 0, 0, 1], s: [1, 1, 1], collide: 'mesh', shadow: true, materials: [structuredClone(DEFAULT_MATERIAL)] }],
});
const id = (n) => `poi-${String(n).padStart(12, '0')}`;
const body = (v, pois) => JSON.stringify({ v, pois });
// the Bay's own pixels and pixels past it (TAMRIEL-WIDE)
const PIXELS = [[120, 340], [-3000, 4000], [999, 499], [5000, -7000], [1, 1]];

let T = 1000;
const queue = [];
const kept = new Map();
let lastAsk = null;
const cache = { get: async (k) => kept.get(k) ?? null, put: async (k, b) => void kept.set(k, b) };
const fetch = async (url, init) => {
  lastAsk = { url, inm: init?.headers?.['if-none-match'] ?? null };
  const r = queue.shift();
  if (!r) throw new Error('no answer');
  return { status: r.status, ok: r.status >= 200 && r.status < 300, text: async () => r.text, headers: { get: (k) => (k === 'etag' ? r.etag ?? null : null) } };
};
const BASE = 'BASE'; // the test's local server stands in for it
const feed = createPoiFeed({ base: () => BASE, fetch, cache, now: () => T, log: null });
const rows = (f) => ({
  version: f.version(),
  gen: f.generation(),
  all: f.all().map((e) => [e.id, e.rev, e.doc.name]),
  at: PIXELS.map(([x, y]) => f.atPixel(x, y).map((e) => e.id)),
});

const steps = [];
async function step(res) {
  lastAsk = null;
  if (res) queue.push(res);
  await feed.tick(T);
  await new Promise((r) => setTimeout(r, 0)); // the kept copy's write lands
  const asked = lastAsk;
  if (!asked) queue.length = 0;
  steps.push({ t: T, ask: asked, res: asked ? res : null, after: rows(feed) });
}

await feed.start();
await step({
  status: 200, etag: '"e5"',
  text: body(5, [
    { id: id(1), rev: 2, doc: doc(id(1), 120, 340, 'Tower') },
    { id: id(2), rev: 1, doc: doc(id(2), -3000, 4000, 'Far east') },
    { id: id(3), rev: 1, doc: doc(id(3), 120, 340, 'Second') },
    { id: id(4), rev: 1, doc: { ...doc(id(4), 1, 1), name: '' } }, // the law refuses it
    { id: id(8), rev: 1, doc: doc(id(8), 5000, -7000, 'South') },
  ]),
});
T += 30_000;
await step(null); // not yet a minute: nothing asked
T += 30_000;
await step({ status: 304, text: '' });
T += 60_000;
await step({ status: 500, text: 'down' });
T += 5_000;
await step({ status: 200, etag: '"e6"', text: body(6, [{ id: id(1), rev: 3, doc: doc(id(1), 999, 499, 'Moved') }]) });
T += 60_000;
await step({ status: 200, text: body(4, []) }); // older than the floor: a stale isolate's, not taken
{
  const keptText = new TextDecoder().decode(kept.get('poi:feed'));
  // a second start over the copy the first kept: the POIs stand before the service answers
  const again = createPoiFeed({ base: () => BASE, fetch: async () => { throw new Error('offline'); }, cache, now: () => T, log: null });
  await again.start();
  const before = rows(again);
  lastAsk = null;
  await again.tick(T);
  mkdirSync(OUT, { recursive: true });
  writeFileSync(join(OUT, 'feed.json'), JSON.stringify({ pixels: PIXELS, steps, kept: { etag: JSON.parse(keptText).etag, before, after: rows(again) } }, null, 1) + '\n');
}
console.log(`net10poi: ${steps.length} steps`);
