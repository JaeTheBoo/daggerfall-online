// src/scenes/bodyLootHost.js createBodyLoot, the owner's half (ownerPeek, ownerClaims, the owner's own takes judged
// at its next word, the verdict ledger and its frames in flight), as src/scenes/exteriorFoes.js wires it, against the
// Rust (crates/dfo-rulesm body_owner).
//
// Each case is one pool with up to three dead bodies of its own, minted in order (placesLeft), and a script of peers'
// words: peeks, claims (new and re-asked, of the body named or another generation), the owner's own takes, and the
// fates of the verdict frames in flight. The case records each word's answer and every frame the owner sent.
const src = '../../../src/';
await import('../items/boot.mjs');
// a fixed generation base, so the bodies' generations are the case's own
Object.defineProperty(globalThis, 'crypto', { value: { getRandomValues: (a) => { a[0] = 1000; return a; } }, configurable: true });
const { createBodyLoot } = await import(`${src}scenes/bodyLootHost.js`);
const bl = await import(`${src}net/bodyLoot.js`);
const { rulesmCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesmCases();
const rng = mulberry32(31);
const pick = (a) => a[Math.floor(rng() * a.length)];

const PIECES = [
  () => ({ group: 'Weapons', templateIndex: 113, material: 2, value: 5 }),
  () => ({ group: 'Gems', templateIndex: 0, stackCount: 1 + Math.floor(rng() * 6) }),
  () => ({ group: 'Gems', templateIndex: 1 }),
  () => ({ group: 'Weapons', templateIndex: 113 }),
  () => ({ group: 'Nope', templateIndex: 99999 }),
  () => ({ group: 'Weapons', templateIndex: 113, bound: true }),
];
const PEERS = ['p1', 'p2', 'p3'];
const TAKE_RANGE = 7, LEAP_SLACK = 2;

for (let n = 0; n < 90; n++) {
  let now = 1e6 + Math.floor(rng() * 1e6);
  const bodies = [];
  for (let i = 0; i < 3; i++) {
    const items = Array.from({ length: 1 + Math.floor(rng() * 5) }, () => pick(PIECES)());
    bodies.push({ seq: i, corpse: rng() < 0.9, entity: { items }, ai: { feet: [rng() * 10, 0, rng() * 10] }, served: rng() < 0.1, gone: false });
  }
  const peers = Object.fromEntries(PEERS.map((p) => [p, { feet: [rng() * 12, 0, rng() * 12] }]));
  const peersAt = Object.fromEntries(PEERS.map((p) => [p, peers[p].feet]));
  const ownerRecs = {};
  const sent = [];
  const fates = [];
  const room = pick(['cell:1:2', null]);
  const loot = createBodyLoot({
    foes: bodies, playerEntity: { items: [], goldPieces: 0 }, say: null, audio: null,
    net: () => ({ toWire: true, selfId: () => 'me', room: () => room, onPeerHit: (frame, fate) => { sent.push(frame); if (fate) fates.push(fate); } }),
    now: () => now,
    ownerOf: (from) => (ownerRecs[from] ??= {}),
    ownerKey: () => null,
    puppetOf: () => null,
    ownBody: (i) => { const b = bodies[i]; return b && !b.gone ? b : undefined; },
    peerCandidate: (from) => (peers[from]?.seen === false ? null : peers[from] ?? null),
    foesSeq: () => 0,
    takeRange: TAKE_RANGE,
    leapSlack: LEAP_SLACK,
    served: (f) => (f.served ? { window: (w) => w, after: () => {} } : null),
  });
  // mint every body in order (a served body mints none); the records the Rust is handed are the JS's own
  const minted = bodies.map((b) => {
    if (!b.corpse || b.served) return null;
    loot.placesLeft(b);
    return b.entity.items.map((it) => bl.shareableRecord(it));
  });
  const shape = bodies.map((b, i) => ({ corpse: b.corpse, served: b.served, feet: b.ai.feet, items: b.entity.items.map((it) => (Number.isInteger(it.stackCount) ? it.stackCount : null)), records: minted[i] }));
  const ops = [];
  const out = [];
  let claimN = 0;
  const madeIds = [];
  for (let k = 0; k < 30; k++) {
    now += pick([0, 10, 100, 250, 1000, 3000, 700_000]);
    const r = rng();
    const from = pick([...PEERS, 'p9']);
    if (r < 0.08) { const p = pick(PEERS); peers[p].feet = [rng() * 12, 0, rng() * 12]; ops.push(['move', now, p, peers[p].feet]); out.push(null); continue; }
    if (r < 0.12) { const p = pick(PEERS); peers[p].seen = !(peers[p].seen ?? true); ops.push(['seen', now, p, peers[p].seen]); out.push(null); continue; }
    if (r < 0.16) { const b = pick(bodies); b.gone = !b.gone; ops.push(['gone', now, b.seq, b.gone]); out.push(null); continue; }
    if (r < 0.24) {
      // the frames in flight land or drop: their verdicts may be said again
      const m = fates.length;
      for (const f of fates.splice(0)) (rng() < 0.5 ? f.sent : f.dropped)();
      ops.push(['fates', now, m, null]); out.push(null); continue;
    }
    if (r < 0.34) {
      // the owner takes the j-th piece of a body's list (a peer's grant may have beaten it)
      const b = pick(bodies);
      const j = Math.floor(rng() * Math.max(1, b.entity.items.length));
      if (!minted[b.seq] || b.entity.items[j] == null) { ops.push(['ownTake', now, b.seq, -1]); out.push(null); continue; }
      b.entity.items.splice(j, 1);
      ops.push(['ownTake', now, b.seq, j]); out.push(null); continue;
    }
    const i = pick([0, 1, 2, 0, 1, 2, 2.5, 7]);
    const data = { i };
    if (rng() < 0.3) data.k = 'cell:9:9';
    if (r < 0.45) {
      data.bp = pick([[0, 1, 2], [3, 0], [], [9, 1], [1, 'x', -1, 2.5, 1]]);
      const sb = sent.length;
      const ans = loot.applyHit(from, data);
      ops.push(['peek', now, from, data]);
      out.push([ans ?? null, sent.slice(sb)]);
      continue;
    }
    // a claim word: new claims of this peer's, re-asks of earlier ones, and a stranger's id
    const bq = [];
    const cnt = 1 + Math.floor(rng() * 3);
    for (let c = 0; c < cnt; c++) {
      if (madeIds.length && rng() < 0.35) { bq.push(pick(madeIds)); continue; }
      const id = rng() < 0.9 ? `${from}:s:${++claimN}` : `zz:s:${++claimN}`;
      const cl = { id, p: Math.floor(rng() * 4), n: pick([1, 1, 2, 5, 0]) };
      madeIds.push(cl);
      bq.push(cl);
    }
    data.bq = bq;
    data.g = rng() < 0.85 ? 1001 + (minted.slice(0, Number.isInteger(i) ? i : 0).filter(Boolean).length) : 999;
    const sb = sent.length;
    const ans = loot.applyHit(from, data);
    ops.push(['claims', now, from, data]);
    out.push([ans ?? null, sent.slice(sb)]);
  }
  add('bodyOwner', [shape, peersAt, room, TAKE_RANGE, LEAP_SLACK, ops], out);
}
console.log(`c_body: ${write('c_body.json')} cases`);
