// dfo-rulesg node_law and dfo-net prof_ground: the gathering nodes a pixel's day stands and the profession book's ground
// as the gathering host reads it, recorded off the real JS. Writes fixtures/net10prof/net10prof.json, read by
// crates/dfo-rulesg/tests/node_law.rs and crates/dfo-net/tests/net10_prof.rs:
// - law: src/net/nodeLaw.js herbPatches, veins, boulders, trees, dungeonVeins and schoolSpots over seeded grounds - the
//   Bay's pixels, the Jungle of Bantha's, and pixels past the Bay (Skyrim's, Cyrodiil's, the far grid's) - every climate,
//   a crown's, a Free Land's, a march's and the provinces' regions, confirmed or not, across the seasons;
// - book: the real src/net/profBook.js createProfBook over a scripted door (the account service's answers): each step's
//   door calls and the ground the gathering host stands from it - src/scenes/gatherHost.js stand()'s bare test (the
//   switch shut, or the witnesses' other word) and each kind's nodesOf law call (herbHost.js, mineHost.js, treeHost.js;
//   a school's spots are the law's alone, the water under them the host's), and standDungeon()'s deep veins.
// Synthetic data only.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net10prof');
const src = '../../src/';
await import('../../test/modsOff.js');

const law = await import(`${src}net/nodeLaw.js`);
const { createProfBook } = await import(`${src}net/profBook.js`);
const { SURVEYOR } = await import(`${src}net/professionLaw.js`);
const { HERB_TABLES, herbPatches, veins, boulders, trees, dungeonVeins, schoolSpots, utcDayOfMs } = law;

// a small seeded roll (mulberry32), so the cases are the same every run
let seed = 0x9e3779b9;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const any = (l) => l[Math.floor(rnd() * l.length)];

// ---- law ----
const CLIMATES = [223, 224, 225, 226, 227, 228, 229, 230, 231, 232];
// null; Daggerfall's 17 and 59; Wayrest's 23; Sentinel's 20; Orsinium 26, the Wrothgarian 16, Balfiera 9; a march 19;
// a plain Bay region 2; the provinces 62..70 (Skyrim 64, Cyrodiil 70)
const REGIONS = [null, 17, 59, 23, 20, 26, 16, 9, 19, 2, 62, 63, 64, 65, 66, 67, 68, 69, 70];
// the Bay's map, Bantha's area (row 272, 902..908; row 280, 593), the Eltheric's box, and past the Bay both ways
const PIXELS = [[412, 188], [902, 272], [593, 280], [0, 0], [999, 499], [-300, 1200], [5000, -3000], [1500, 260], [-8191, 8191]];
// UTC days across the sky's seasons (and one well past today)
const DAYS = [20724, 20760, 20800, 20850, 20900, 20950, 21000, 21100, 22222];
const cases = [];
for (let i = 0; i < 400; i++) {
  const [x, y] = any(PIXELS);
  const g = { x, y, day: any(DAYS), climate: any(CLIMATES), region: any(REGIONS), confirmed: rnd() < 0.6 };
  const seasonalEye = rnd() < 0.3, surveyed = rnd() < 0.3, jungle = rnd() < 0.4;
  cases.push({
    ...g, seasonalEye, surveyed, jungle,
    herbs: herbPatches({ ...g, seasonalEye }),
    veins: veins({ ...g, surveyed }),
    boulders: boulders(g),
    trees: trees({ ...g, jungle }),
    schools: i % 7 === 0 ? [0, 1].map((k) => schoolSpots(x, y, g.day, k)) : null,
  });
}
const DUNGEON_IDS = [0, 1, 4093, 1048575, 1048576, 123456789, 4294967295, 4294967296, -1, 2.5];
const dungeons = [];
for (const id of DUNGEON_IDS) {
  for (const day of [20724, 20800, 21000]) {
    for (const climate of [224, 231, 232, 226]) {
      for (const confirmed of [false, true]) dungeons.push({ id, day, climate, confirmed, veins: dungeonVeins({ dungeon: id, day, climate, confirmed }) });
    }
  }
}
const keys = [
  law.nodeKey({ kind: 'herb', x: 412, y: 188, day: 20724, slot: 2 }),
  law.nodeKey({ kind: 'vein', x: -300, y: 1200, day: 20724, slot: 11 }),
  law.dveinKey({ dungeon: 4294967295, day: 20724, slot: 3 }),
];

// ---- book ----
// The ground the gathering host stands from the book now (src/scenes/gatherHost.js stand / standDungeon, each kind's
// nodesOf as herbHost.js, mineHost.js, treeHost.js and fishHost.js call the law).
function ground(book, stood, dungeon, nowMs) {
  const day = utcDayOfMs(nowMs);
  const specs = (p) => book.track(p).specs ?? { 50: null, 100: null };
  const open = book.state.open;
  const pixels = stood.map(({ x, y, info }) => {
    const inf = open === true ? info : null;
    if (!inf) return { x, y, bare: true, fact: null, confirmed: false };
    const fact = book.pixel(x, y) ?? null;
    const confirmed = fact?.state === 'confirmed' || fact?.state === 'disputed';
    if (confirmed && (fact.climate !== inf.climate || fact.region !== inf.region || (fact.jungle === true) !== (inf.jungle === true))) return { x, y, bare: true, fact, confirmed };
    const g = { x, y, day, climate: inf.climate, region: inf.region, confirmed };
    return {
      x, y, bare: false, fact, confirmed,
      herbs: HERB_TABLES[inf.climate] ? herbPatches({ ...g, seasonalEye: specs('herbalism')[100] === 'seasonal-eye' }) : [],
      veins: veins({ ...g, surveyed: specs('mining')?.[100] === SURVEYOR }),
      boulders: boulders(g),
      trees: trees({ ...g, jungle: inf.jungle === true }),
    };
  });
  let deep = null;
  if (open === true && dungeon) {
    const fact = book.dungeon(dungeon.id) ?? null;
    const confirmed = fact?.state === 'confirmed' || fact?.state === 'disputed';
    const bare = confirmed && (fact.climate !== dungeon.climate || fact.region !== dungeon.region);
    deep = { id: dungeon.id, bare, fact, confirmed, veins: bare ? [] : dungeonVeins({ dungeon: dungeon.id, day, climate: dungeon.climate, confirmed }) };
  }
  return { open, day, pixels, dungeon: deep, taken: [...book.state.taken] };
}

const D = 20800;
let t = D * 86_400_000 + 3_600_000;
let calls = [];
let answers = {};
const door = {
  account: () => 'a1',
  state: async (c) => { calls.push(['state', [c]]); return answers.state; },
  pixels: async (c, pixels, dungeons = []) => { calls.push(['pixels', [c, pixels, dungeons]]); return answers.pixels; },
};
const book = createProfBook({ door, storage: null, character: () => 'c1', now: () => t, sleep: async () => {}, turnMs: 0 });
const stood = [
  { x: 412, y: 188, info: { climate: 231, region: 17, jungle: false } },
  { x: 413, y: 188, info: { climate: 226, region: 23, jungle: false } },
  { x: 902, y: 272, info: { climate: 227, region: 20, jungle: false } },
  { x: -300, y: 1200, info: { climate: 227, region: 68, jungle: true } },
  { x: 1500, y: 260, info: { climate: 230, region: 64, jungle: false } },
  { x: 2000, y: -900, info: { climate: 224, region: 70, jungle: false } },
];
const dungeon = { id: 123456789, climate: 231, region: 17 };
const TRACKS = [
  { profession: 'herbalism', xp: 9000, rank: 100, specs: { 50: 'gardener', 100: 'seasonal-eye' }, respec: null },
  { profession: 'mining', xp: 9000, rank: 100, specs: { 50: 'prospector', 100: SURVEYOR }, respec: null },
];
const steps = [];
async function step(op, answer, run) {
  calls = [];
  answers = answer;
  const result = await run();
  steps.push({ op, now: t, answers: answer, calls, result: result ?? null, ground: ground(book, stood, dungeon, t) });
}
const want = () => stood.map((s) => [s.x, s.y]).filter(([x, y]) => book.pixelWanted(x, y));
// before any read: the switch not yet said, every pixel bare
await step('none', {}, async () => null);
await step('state', { state: { ok: true, data: { day: D, character: 'c1', tracks: TRACKS, today: { herbalism: 3 }, taken: [`herb:412:188:${D}:0|herbs`, `vein:413:188:${D}:1|ore`, `herb:412:188:${D}:0|herbs`] } } }, () => book.refresh());
await step('pixels', { pixels: { ok: true, data: { pixels: [
  { x: 412, y: 188, state: 'confirmed', climate: 231, region: 17 },
  { x: 413, y: 188, state: 'disputed', climate: 230, region: 23 },
  { x: 902, y: 272, state: 'pending', climate: 227, region: 20 },
  { x: -300, y: 1200, state: 'confirmed', climate: 227, region: 68, jungle: true },
  { x: 1500, y: 260, state: 'confirmed', climate: 230, region: 64 },
] } } }, () => book.askPixels(want()));
await step('dungeon', { pixels: { ok: true, data: { pixels: [], dungeons: [{ id: 123456789, state: 'confirmed', climate: 231, region: 17 }] } } }, () => book.askDungeon(dungeon.id));
// a refused ask changes nothing it did not answer
await step('pixels-refused', { pixels: { ok: false, error: 'rate' } }, () => book.askPixels(want()));
// the day turns: yesterday's word is stale, today's read again
t += 86_400_000;
await step('state-next-day', { state: { ok: true, data: { day: D + 1, character: 'c1', tracks: TRACKS.slice(0, 1), today: {}, taken: [] } } }, () => book.refresh(true));
await step('pixels-next-day', { pixels: { ok: true, data: { pixels: [{ x: 412, y: 188, state: 'confirmed', climate: 232, region: 17 }] } } }, () => book.askPixels(want()));
// the switch shut: every pixel stands bare
await step('state-closed', { state: { ok: false, error: 'prof-closed' } }, () => book.refresh(true));

mkdirSync(OUT, { recursive: true });
writeFileSync(join(OUT, 'net10prof.json'), JSON.stringify({ cases, dungeons, keys, stood, dungeonAt: dungeon, steps }));

// ---- stand: each kind's nodesOf over a synthetic pixel's ground (fixtures/net10prof/stand.json) ----
// The real kinds (herbHost.js herbKind, mineHost.js mineKind, treeHost.js treeKind, huntHost.js huntKind, fishHost.js
// fishKind) in professionsHost.js's order, as gatherHost.js stand calls them; the ground made by a formula the Rust test
// makes again. Held by crates/dfo-rulesg/tests/gather_stand.rs.
const { herbKind } = await import(`${src}scenes/herbHost.js`);
const { mineKind, standDungeonVeins } = await import(`${src}scenes/mineHost.js`);
const { treeKind } = await import(`${src}scenes/treeHost.js`);
const { huntKind } = await import(`${src}scenes/huntHost.js`);
const { fishKind } = await import(`${src}scenes/fishHost.js`);
const { TERRAIN_SIZE } = await import(`${src}world/terrain/terrainSampler.js`);

/** The ground formula: a 129 x 129 heightmap and a 128 x 128 tile map. */
function terrain({ seed, base, amp }) {
  const samples = new Float32Array(129 * 129);
  for (let a = 0; a < 129; a++) for (let b = 0; b < 129; b++) samples[a * 129 + b] = Math.fround(base + ((a * 3 + b * 5 + seed) % 97) / 97 * amp);
  const tiles = [1, 2, 3, 3, 2, 0, 1, 2];
  const tilemap = new Uint8Array(128 * 128);
  for (let y = 0; y < 128; y++) for (let x = 0; x < 128; x++) tilemap[y * 128 + x] = tiles[(x * 7 + y * 13 + seed) % 8] | ((x + y) % 5 === 0 ? 0x40 : 0);
  return { samples, tilemap };
}
/** A town's outline: a disk of tiles. */
function disk(cx, cy, r) {
  const s = new Uint8Array(128 * 128);
  for (let y = 0; y < 128; y++) for (let x = 0; x < 128; x++) s[y * 128 + x] = (x - cx) ** 2 + (y - cy) ** 2 <= r * r ? 1 : 0;
  return s;
}
const forestOf = (n, s) => Array.from({ length: n }, (_, i) => ({
  id: i, group: `g${i % 3}`, i, x: (((i * 37 + s) % 128) + 0.5) * 6.4, y: 3 + (i % 7), z: (((i * 53 + s * 3) % 128) + 0.5) * 6.4,
  ...(i % 4 === 0 ? { wood: 0.6 } : i % 4 === 1 ? { wood: 0.2 } : {}),
}));
const verge = (x, z, reach) => Math.floor(x + z) % 97 > reach * 20;
const WINTER = 20463, SUMMER = 20644;
const STANDS = [
  { day: WINTER, px: [200, 100], info: { climate: 231, region: 17 }, confirmed: false, specs: { herbalism: 'seasonal-eye' }, ground: { seed: 3, base: 0.022, amp: 0.02 },
    rocks: [[100, 0, 100, 140, 20, 130], [300, 0, 500, 330, 15, 560], [600, 0, 50, 640, 25, 90]], near: [[0, 0, 0, 30, 5, 30]], forest: 80 },
  { day: WINTER, px: [201, 100], info: { climate: 231, region: 17 }, confirmed: false, ground: { seed: 3, base: 0.022, amp: 0.02 }, forest: 80 },
  { day: SUMMER, px: [210, 105], info: { climate: 226, region: 17 }, confirmed: true, specs: { mining: SURVEYOR }, ground: { seed: 11, base: 0.03, amp: 0.025 },
    rect: { xMin: 40, xMax: 60, yMin: 50, yMax: 70 }, verge: true, rocks: [[200, 0, 200, 260, 30, 240], [210, 0, 220, 280, 30, 300]], forest: 30 },
  { day: SUMMER, px: [210, 106], info: { climate: 226, region: 17 }, confirmed: false, specs: { mining: SURVEYOR }, ground: { seed: 13, base: 0.03, amp: 0.02 }, forest: 0 },
  { day: SUMMER, px: [-300, 120], info: { climate: 224, region: 63 }, confirmed: true, ground: { seed: 5, base: 0.024, amp: 0.02 }, forest: 0 },
  { day: SUMMER, px: [-900, 700], info: { climate: 227, region: 68, jungle: true }, confirmed: true, ground: { seed: 7, base: 0.023, amp: 0.02 }, forest: 120 },
  { day: WINTER, px: [-1000, 300], info: { climate: 231, region: 70 }, confirmed: true, ground: { seed: 9, base: 0.025, amp: 0.02 }, forest: 60,
    shape: [64, 64, 20], rect: { xMin: 44, xMax: 85, yMin: 44, yMax: 85 } },
  { day: SUMMER, px: [902, 272], info: { climate: 227, region: 20 }, confirmed: false, ground: { seed: 1, base: 0.026, amp: 0.03 }, forest: 200, verge: true },
  { day: SUMMER, px: [412, 188], info: { climate: 228, region: 2 }, confirmed: true, ground: { seed: 17, base: 0.004, amp: 0.05 }, forest: 40,
    rocks: [[50, 0, 50, 90, 10, 90]] },
  { day: SUMMER, px: [5, 7], info: { climate: 223, region: null }, confirmed: false, ground: { seed: 19, base: 0.002, amp: 0.01 }, forest: 10 },
];
const standBook = createProfBook({ door: { account: () => null }, character: () => null, now: () => 0, sleep: async () => {} });
const kinds = [herbKind({ book: standBook }), mineKind({ book: standBook, lodes: null, marks: null }), treeKind({ book: standBook }),
  huntKind({ book: standBook, bodies: () => [] }), fishKind({ book: standBook, host: {} })];
const stands = STANDS.map((c) => {
  const [px, py] = c.px;
  const ground = terrain(c.ground);
  const rect = c.rect ? { ...c.rect, ...(c.shape ? { shape: disk(...c.shape) } : {}) } : null;
  const entry = { px, py, samples: ground.samples, tilemap: ground.tilemap, locationRect: rect, rocks: c.rocks ?? [], verge: c.verge ? verge : null, beach: null, forest: { trees: forestOf(c.forest, c.ground.seed) } };
  const specs = (p) => ({ 50: null, 100: c.specs?.[p] ?? null });
  const ctx = { entry, px, py, day: c.day, info: c.info, confirmed: c.confirmed, specs, book: standBook, near: c.near ?? [] };
  return { ...c, nodes: JSON.parse(JSON.stringify(kinds.flatMap((k) => k.nodesOf(ctx).map((n) => ({ ...n, kind: k.id }))))) };
});
const wall = (m, b) => (m < 0.8 ? [m * 100, 1.5, Math.cos(b) * 10] : null);
const deep = [];
for (const id of [0, 77, 123456, 4294967295, -1, 1.5]) {
  for (const climate of [231, 226, 232]) {
    for (const confirmed of [false, true]) deep.push({ id, day: SUMMER, climate, confirmed, nodes: standDungeonVeins({ dungeon: id, day: SUMMER, climate, confirmed, wall }) });
  }
}
writeFileSync(join(OUT, 'stand.json'), JSON.stringify({ terrainSize: TERRAIN_SIZE, stands, deep }));
