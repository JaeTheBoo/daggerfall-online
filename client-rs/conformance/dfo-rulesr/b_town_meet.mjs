// townMeet.js (townMeetOf, applyTownMeets, meetLiftAt, townMeetsAbout and its keep) against the Rust (crates/dfo-rulesr
// town_meet). A pixel's samples are cases.mjs samplesOf (a seeded field over the world's samples) and a town's outline
// shapeOf (a disc of buildings and its margin), so only their numbers go in the fixture; a meet's edges are hashed.
// townMeetsAbout's own reads (terrainSampler.js generateSamples, which needs WOODS.WLD) are a load hook's
// (`globalThis.__gen`), which logs each read and answers samplesOf's.
const src = '../../../src/';
const { register } = await import('node:module');
const hook = `export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  if (!url.endsWith('/world/terrain/townMeet.js')) return r;
  const text = String(r.source);
  const n = text.split('S = generateSamples(').length - 1;
  if (n !== 2) throw new Error('townMeet.js tap: ' + n + ' reads');
  return { ...r, source: text.replaceAll('S = generateSamples(', 'S = globalThis.__gen(') };
}`;
register('data:text/javascript,' + encodeURIComponent(hook));
const M = await import(`${src}world/terrain/townMeet.js`);
const { rulesrCases, mulberry32, fnvF32, samplesOf, shapeOf } = await import('./cases.mjs');

const { add, write } = rulesrCases();

const meetJson = (m) =>
  m && {
    target: m.target,
    edges: Object.fromEntries(M.MEET_SIDES.map((s) => [s, m.edges[s] && { R: fnvF32(m.edges[s].R), E: fnvF32(m.edges[s].E) }])),
  };

// ── one town's meet: its ground low, high, steep; its outline in the middle, at an edge, at a corner ──
const rng = mulberry32(5);
const TOWNS = [];
for (let k = 0; k < 40; k++) {
  const seed = 1 + Math.floor(rng() * 1000), px = Math.floor(rng() * 1200) - 100, py = Math.floor(rng() * 700) - 100;
  const lo = [0.002, 0.012, 0.03, 0.06][k % 4], amp = [0.02, 0.05, 0.12, 0.3][(k >> 2) % 4];
  const cx = [64, 110, 20, 120, 8][k % 5] + rng() * 6, cy = [64, 100, 120, 10, 64][(k >> 1) % 5] + rng() * 6;
  const rb = 4 + rng() * 10, rm = rb + 2 + rng() * 6;
  TOWNS.push({ seed, px, py, lo, amp, town: [cx, cy, rb, rm] });
}
for (const t of TOWNS) {
  const C = samplesOf(t.seed, t.px, t.py, t.lo, t.amp);
  const shape = shapeOf(...t.town);
  const S = C.map((v, i) => v + ((i % 7) - 3) * 0.0004);
  add('townMeetOf', [t], { plain: meetJson(M.townMeetOf(C, shape, C)), shaped: meetJson(M.townMeetOf(S, shape, C)) });
}

// ── the meets on a pixel: the towns of its 3 x 3 (its own among them), applied and lifted ──
for (let k = 0; k < 12; k++) {
  const seed = 50 + k, px = 300 + k * 7, py = 100 - k * 9, lo = [0.003, 0.02, 0.05][k % 3], amp = [0.05, 0.15, 0.3][(k >> 1) % 3];
  const r = mulberry32(seed);
  const about = [];
  for (let dy = -1; dy <= 1; dy++)
    for (let dx = -1; dx <= 1; dx++) {
      if (r() < 0.45) continue;
      about.push({ px: px + dx, py: py + dy, town: [8 + r() * 112, 8 + r() * 112, 3 + r() * 8, 8 + r() * 10] });
    }
  about.push({ px: px + 2, py, town: [64, 64, 6, 12] }); // out of the 3 x 3: never read
  const meets = about.map((q) => {
    const C = samplesOf(seed, q.px, q.py, lo, amp);
    return { px: q.px, py: q.py, meet: M.townMeetOf(C, shapeOf(...q.town), C) };
  });
  const S = samplesOf(seed, px, py, lo, amp);
  const n = M.applyTownMeets(S, px, py, meets);
  const lifts = [];
  for (const [x, y, v] of [[-1, 64, 0.01], [129, 0, 0.0], [64, -1, 0.2], [0, 129, -0.01], [64, 64, 0.004], [3.5, 120.25, 0.02]])
    lifts.push(M.meetLiftAt(px, py, meets, x, y, v));
  add('applyTownMeets', [seed, px, py, lo, amp, about], { n, S: fnvF32(S), lifts });
}

// ── townMeetsAbout: the keep - the same ground read once, another world or landforms read again, the oldest let go ──
const log = [];
globalThis.__gen = (woods, qx, qy, hDim, landforms, C) => {
  log.push([woods.id, qx, qy, landforms ? 1 : 0]);
  const plain = samplesOf(woods.id, qx, qy, 0.01, 0.12);
  if (C) {
    C.set(plain);
    return plain.map((v, i) => v + (i % 5) * 0.0005);
  }
  return plain;
};
const WOODS = [{ id: 7 }, { id: 8 }];
const LF = (v) => ({ inputs: { woods: v, roads: 1, sites: 2, beyond: 3, climates: 4, hills: 5, ranges: v + 1 } });
const steps = [];
const r = mulberry32(99);
for (let k = 0; k < 160; k++) {
  const px = 200 + Math.floor(r() * 12), py = 50 + Math.floor(r() * 12);
  const about = [];
  for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (r() < 0.3) about.push({ px: px + dx, py: py + dy, town: [30 + 60 * r(), 30 + 60 * r(), 5, 12] });
  if (r() < 0.2) about.push({ px, py, town: null });
  const w = r() < 0.85 ? 0 : 1, lf = r() < 0.5 ? null : r() < 0.8 ? 1 : 2, own = r() < 0.3;
  steps.push({ px, py, about, w, lf, own });
}
for (const s of steps) {
  log.length = 0;
  const own = s.own ? { samples: samplesOf(31, s.px, s.py, 0.02, 0.1), classic: samplesOf(32, s.px, s.py, 0.02, 0.1) } : null;
  const about = s.about.map((q) => ({ px: q.px, py: q.py, shape: q.town ? shapeOf(...q.town) : null }));
  const out = M.townMeetsAbout(about, { woods: WOODS[s.w], landforms: s.lf ? LF(s.lf) : null, px: s.px, py: s.py, own });
  add('townMeetsAbout', [s], { out: out.map((m) => ({ px: m.px, py: m.py, plain: meetJson(m.plain), shaped: meetJson(m.shaped) })), reads: [...log] });
}
console.log(`b_town_meet: ${write('b_town_meet.json')} cases`);
