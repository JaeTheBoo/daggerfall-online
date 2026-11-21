// grantLaw.js's reader half and seasonHost.js's Maul claim against the Rust (crates/dfo-rulesg grant_law, maul_claim).
//
// The grants are signed by the real signGrant under a fixed Ed25519 key (its raw public half in the case), so
// verifyGrant is checked on real signatures and on tampered ones. Pixels past the Bay are among them.
//
// The Maul's claim runs the real season host: its claimMaul is reached through the relay's proof hearer
// (net/maulProof.js hearMaulProof), the service a stand-in answering each case's script. Each case records the asks'
// bodies, the waits and whether a piece was taken.
await import('../items/boot.mjs');
const src = '../../../src/';
const G = await import(`${src}net/grantLaw.js`);
const { createSeasonHost } = await import(`${src}scenes/seasonHost.js`);
const { hearMaulProof } = await import(`${src}net/maulProof.js`);
const { accountSeasonMaul } = await import(`${src}net/accountClient.js`);
const { rulesgCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesgCases();
const { subtle } = globalThis.crypto;

// ── the constants ──
add('consts', [], {
  GRANT_SIG_V: G.GRANT_SIG_V, GRANT_TTL_MS: G.GRANT_TTL_MS, GRANT_SKEW_MS: G.GRANT_SKEW_MS,
  GRANT_OPEN_KINDS: G.GRANT_OPEN_KINDS, GRANT_ROOM_KINDS: G.GRANT_ROOM_KINDS, GRANT_REFUSALS: G.GRANT_REFUSALS,
  GRANT_DICE: G.GRANT_DICE, GRANT_MARKLESS: G.GRANT_MARKLESS, GRANT_RELAY_MIN: G.GRANT_RELAY_MIN,
  GRANT_STATS_RELAY_MIN: G.GRANT_STATS_RELAY_MIN, STAR_GRANT_RELAY_MIN: G.STAR_GRANT_RELAY_MIN,
  GRANT_WORLD_RELAY_MIN: G.GRANT_WORLD_RELAY_MIN, GRANT_ASK_ID_MAX: G.GRANT_ASK_ID_MAX, GRANT_RENEW_MAX: G.GRANT_RENEW_MAX,
  GRANT_TALLY_ROWS_MAX: G.GRANT_TALLY_ROWS_MAX, GRANT_TALLY_MS: G.GRANT_TALLY_MS, GRANT_TALLY_COUNT_MAX: G.GRANT_TALLY_COUNT_MAX,
  GRANT_READER_REFUSALS: G.GRANT_READER_REFUSALS, GRANT_CASE_REASONS: G.GRANT_CASE_REASONS,
  GRANT_STANDDOWN_REASONS: G.GRANT_STANDDOWN_REASONS, GRANT_HZ_MAX: G.GRANT_HZ_MAX, GRANT_BURST_MAX: G.GRANT_BURST_MAX,
  GRANT_WAIT_MS: G.GRANT_WAIT_MS, GRANT_RENEW_LEAD_MS: G.GRANT_RENEW_LEAD_MS, GRANT_FRAME_GRANTS_MAX: G.GRANT_FRAME_GRANTS_MAX,
});

// ── grants, signed for real ──
// fixed keys (a PKCS#8 wrap of a 32-byte seed), so the fixture is the same every run: Ed25519 signs deterministically
const keyOf = async (seed) => {
  const der = Buffer.concat([Buffer.from('302e020100300506032b657004220420', 'hex'), Buffer.alloc(32, seed)]);
  const privateKey = await subtle.importKey('pkcs8', der, { name: 'Ed25519' }, true, ['sign']);
  const x = Buffer.from((await subtle.exportKey('jwk', privateKey)).x, 'base64url');
  return { privateKey, publicKey: await subtle.importKey('raw', x, { name: 'Ed25519' }, true, ['verify']), hex: x.toString('hex') };
};
const pair = await keyOf(7), other = await keyOf(9);
const pub = pair.hex, otherPub = other.hex;
const rng = mulberry32(0x6a17);
const pick = (a) => a[Math.floor(rng() * a.length)];
const KINDS = Object.keys(G.GRANT_KINDS);
const PIXELS = [[300, 200], [0, 0], [999, 499], [1000, 499], [999, 500], [-4500, 10], [2400, -1800], [-1, 3]];
const grants = [];
for (let i = 0; i < 40; i++) {
  const k = pick(KINDS);
  const n = 1 + Math.floor(rng() * G.GRANT_KINDS[k].max);
  const marks = G.grantMarksFor(k, Math.floor(rng() * 2 ** 32), n, Math.floor(rng() * 12));
  const g = {
    g: Math.floor(rng() * 5000), o: pick(['sock1abc', 'peerZ_-9', 'abcd']), q: pick(['world:12,34', 'cell:2:3,8', 'world:-45,7', 'dng:9.x']),
    a: pick(['', 'acct_1234']), k, p: pick(PIXELS), m: Math.floor(rng() * 1e6), l: pick([0, 1, 40, 113]), r: pick([0, 1, 7, 50]),
    n, s: Math.floor(rng() * 2 ** 32), e: marks.e, c: marks.c, h: rng() < 0.3 ? Math.floor(rng() * n) : -1, x: 1_800_000_000_000 + Math.floor(rng() * 1e6),
  };
  g.sg = await G.signGrant(g, pair.privateKey, { subtle });
  grants.push(g);
}

// each case names its grant by index into the 'grants' case
add('grants', [], grants);
for (const [gi, g] of grants.entries()) {
  add('bytes', [gi], G.grantBytes(g));
  add('verify', [gi, pub], await G.verifyGrant(g, pair.publicKey, { subtle }));
  add('verify', [gi, otherPub], await G.verifyGrant(g, other.publicKey, { subtle }));
  add('verifyRaw', [{ ...g, m: g.m + 1 }, pub], await G.verifyGrant({ ...g, m: g.m + 1 }, pair.publicKey, { subtle }));
  const bad = g.sg.slice(0, 85) + (g.sg[85] === 'A' ? 'B' : 'A');
  add('verifyRaw', [{ ...g, sg: bad }, pub], await G.verifyGrant({ ...g, sg: bad }, pair.publicKey, { subtle }));
  add('wire', [gi], G.wireGrant(g));
  add('wireRaw', [{ ...g, sg: undefined, _members: 3 }], G.wireGrant({ ...g, sg: undefined, _members: 3 }));
  for (const world of [true, false]) add('readBack', [gi, world], G.grantPixelReadBack(g, world));
  for (const i of [-1, 0, 1, 2, 5, 23, 31, 32, 1.5]) {
    add('elite', [gi, i], G.grantElite(g, i));
    for (const rec of [{}, { z: 1 }, { z: true, cp: 2 }, { cp: g.c[Math.max(0, Math.floor(i))] ?? 0 }, { cp: null, z: 0 }, { cp: -1 }, { cp: '1' }])
      add('marksAllow', [gi, i, rec], G.grantMarksAllow(g, i, rec));
  }
  if (gi < 10) for (const from of [g.o, 'stranger']) for (const cell of [g.q, 'world:3,4', 'cell:2:3,8']) for (const cover of [undefined, 'cell:2:3,8', 'cell:3:1,4'])
    for (const nowMs of [g.x - 1, g.x + G.GRANT_SKEW_MS, g.x + G.GRANT_SKEW_MS + 1, NaN])
      for (const i of [0, g.n - 1, g.n, -1, 0.5, Math.max(0, g.h)]) {
        const at = { from, cell, nowMs, i, ...(cover === undefined ? {} : { cover }) };
        add('refusal', [gi, at], G.grantRefusal(g, at));
      }
}
// garbage the verifier never believes
for (const v of [null, 7, 'x', {}, { ...grants[0], sg: 'short' }, { ...grants[0], n: 99 }, { ...grants[0], sg: undefined }])
  add('verifyRaw', [v ?? null, pub], await G.verifyGrant(v, pair.publicKey, { subtle }));
add('verifyRaw', [grants[0], null], await G.verifyGrant(grants[0], null, { subtle }));
add('verifyRaw', [grants[0], 'abcd'], false);   // a key of no shape: importPublicKey gives null, so nothing verifies

// ── a stand's kind, the dice, the relays ──
for (const o of [{}, { allied: true }, { questBehaviour: 1 }, { zoneGiant: 0 }, { zoneGiant: null }, { revenant: 'x' }, { kept: true },
  { managed: 1 }, { delve: true }, { replacing: 1 }, { loose: true }, { site: 's' }, { placed: true }, { allied: 0, site: '' }, { zoneGiant: 3, allied: true }])
  add('kindOf', [o], G.grantKindOf(o));
for (const s of [0, 1, 4294967295, 4294967296, -1, 123456789, 2 ** 31]) for (const i of [0, 1, 7, 23]) {
  const d = G.grantDice(s, i);
  add('dice', [s, i], Object.fromEntries(G.GRANT_DICE.map((w) => [w, [d[w](), d[w](), d[w]()]])));
}
for (const v of ['world217', 'world218', 'world223', 'world238', 'world276', 'world300', 'world', 'worldx', 'world 300', '', null, 'world0300'])
  add('relay', [v], [G.relaySupportsGrant(v), G.relaySupportsGrantStats(v), G.relaySupportsStarGrant(v), G.relaySupportsGrantWorld(v)]);

// ── the Maul's claim ──
const posted = [];
const fetch = async (u, i) => { posted.push([u, JSON.parse(i.body)]); return { ok: true, status: 200, json: async () => ({ ok: true }) }; };
const api = accountSeasonMaul({ fetch, storage: { getItem: (k) => (/session/i.test(k) ? JSON.stringify({ id: 'acct1', secret: 's3cret' }) : null), setItem() {} } });
for (const [rid, proof] of [['00000000000000ab', null], ['00000000000000ab', 'o1.x.y'], ['r1', '']]) {
  posted.length = 0;
  await api.claim(rid, proof);
  add('body', [rid, proof], posted.map(([u, b]) => [new URL(u, 'http://x').pathname, b]));
}

const store = new Map();
const run = { script: [], asks: [], waits: [], taken: 0 };
createSeasonHost({
  state: { pixelTranslation: (px, py, out) => out }, exteriorFoes: null, online: {}, bindPass: false, roads: null,
  storage: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, String(v)) },
  who: () => 'acct1|char', say: () => {}, take: () => { run.taken++; }, askCheckpoint: () => {},
  hearRealmSaves: () => {}, onSlotSaved: () => {}, onSlotLoaded: () => {},
  maulApi: { claim: async (rid, proof) => { run.asks.push({ rid, proof }); return run.script.shift(); } },
  wait: async (ms) => { run.waits.push(ms); },
});
const b64 = (o) => Buffer.from(JSON.stringify(o)).toString('base64url');
const proofOf = (n) => `o1.${b64({ s: 'acct1', n, i: 1000, e: 2000 })}.sig`;
const settle = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
const ANSWERS = [
  { ok: true, data: { day: 20412 } }, { ok: true }, { ok: 1, data: { day: null } }, { ok: false, error: 'taken', status: 409 },
  { ok: false, error: 'closed' }, { ok: false, error: 'offline' }, { ok: false, error: 'server' }, { ok: false, status: 503 },
  { ok: false, status: '500' }, { ok: false, status: 499 }, { ok: false, status: null }, undefined, null, {},
];
let ridN = 0;
for (const first of ANSWERS) for (const second of [ANSWERS[0], ANSWERS[5], ANSWERS[3]]) {
  const script = [first, second, ANSWERS[5], ANSWERS[0]];
  Object.assign(run, { script: [...script], asks: [], waits: [], taken: 0 });
  const rid = (++ridN).toString(16).padStart(16, '0');
  hearMaulProof({ p: proofOf(rid) });
  await settle();
  add('claim', [rid, proofOf(rid), script], { asks: run.asks, waits: run.waits, taken: run.taken > 0, held: JSON.parse(store.get('dagger:maulHeld') ?? '{}')[rid] ?? null });
}
// a proof the hearer claims with, and proofs it passes over
for (const p of [proofOf('00000000000000aa'), proofOf('short'), 'o1.x', `o2.${b64({ s: 'acct1', n: '00000000000000aa', i: 1, e: 2 })}.s`, proofOf('00000000000000aa').slice(0, -3) + '.', 7]) {
  Object.assign(run, { script: [ANSWERS[0]], asks: [], waits: [], taken: 0 });
  hearMaulProof({ p });
  await settle();
  add('proof', [p], run.asks.length > 0);
}

console.log(`rulesg f_grant: ${write('f_grant.json')} cases`);
