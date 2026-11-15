// The play tour, an Elite Breach's spoils under `claims on`: the relay signs a Redoubt's receipt (or an end's), the
// page claims it at the real account service as the breach's client does, then hands the receipt to its real home
// (test/homeHarness.mjs). The home reads the claim's own rows from the service (the seed it drew, the Panoply's pity,
// the week's pay, the embers), the real judge rolls the spoils at the home's level, and the page's pool, pack watch and
// gain door take them in. An honest page keeps every piece and coin of that roll; a cheating page is refused.
import { test, after as afterAll } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { standHome } from '../homeHarness.mjs';
import { mintEgReceipt } from '../../src/net/eliteGates/egReceipt.js';
import { egSpoilsList, egReliquaryList } from '../../src/systems/eliteGates/egSpoils.js';
import { createSpoilsPool } from '../../src/scenes/spoilsPool.js';
import { setSpoilHome, servedGrant, servedSpoils, spoilGold } from '../../src/systems/spoilHome.js';
import { lostSpoilsMail } from '../../src/net/lostSpoils.js';
import worker from '../../server-account/src/index.js';
import { _resetKeyForTests } from '../../server-account/src/signing.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { setGainHome } from '../../src/systems/gainGate.js';
import { addGoldPieces, addItem } from '../../src/systems/inventory.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import '../../src/systems/professions/profTemplates.js';

const { subtle } = globalThis.crypto;
const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
const pair = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
const RELAY_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', pair.privateKey))).toString('base64');
const RELAY_PUB = Buffer.from(new Uint8Array(await subtle.exportKey('raw', pair.publicKey))).toString('base64url');
const stranger = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
const nowS = () => Math.floor(Date.now() / 1000);
const id = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const ANSWER_MS = 15_000;
const until = async (/** @type {() => boolean} */ fn, ms = 5_000) => {
  const end = Date.now() + ms;
  while (!fn() && Date.now() < end) await new Promise((r) => setTimeout(r, 5));
  return fn();
};

/** The relay's mint of a Redoubt's receipt (`w`) and an end's (`x`), as it signs them in a breach. */
const BREACH = 'a1b2c3d4e5f60718';
const mintW = (/** @type {string} */ s, o = {}) =>
  mintEgReceipt({ q: 'w', b: BREACH, s, z: 'z'.repeat(16), c: 0x5eed0e, w: 3, h: 3, t: 600, n: 2, ew: 1, l: 30, ...o }, /** @type {any} */ (o).key ?? pair.privateKey, { subtle, nowS: nowS() });
const mintX = (/** @type {string} */ s, o = {}) =>
  mintEgReceipt({ q: 'x', b: BREACH, s, z: 'z'.repeat(16), c: 0x5eed0f, h: 4, t: 900, n: 2, ew: 1, l: 30, why: 'seal', rl: [1, 2], ...o }, pair.privateKey, { subtle, nowS: nowS() });

/** A real home under `claims`, the real judge and service behind it, and a page over it with the spoils door. */
async function stand(claims = 'on') {
  const H = await standHome(claims, { level: 12 });
  H.S.env.GATE_PUBLIC_KEY = RELAY_PUB;
  _resetKeyForTests();
  Object.assign(H.env, {
    GATE_SIGNING_KEY: RELAY_KEY,
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  const held = JSON.parse(H.home.held.save);
  const entity = { name: held.name, level: 12, items: structuredClone(held.items ?? []), wagonItems: [], bagItems: [], goldPieces: held.goldPieces ?? 0, characterId: H.a.character };
  let q = 0;
  const ask = async (/** @type {any} */ frame, /** @type {string} */ t, ms = 0) => {
    const n = ++q;
    await H.send({ ...frame, q: n });
    const got = () => H.ws.frames.find((/** @type {any} */ g) => g.t === t && g.q === n) ?? null;
    if (!got() && ms > 0) await until(() => !!got(), ms);
    return got();
  };
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const f = await ask({ t: 'pack', ...asks }, 'packed');
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
    gain: async (/** @type {any[]} */ cs) => {
      const f = await ask({ t: 'gain', cs }, 'gained');
      return f?.ok ? { ok: true, rs: f.rs } : { ok: false, why: f?.why ?? 'timeout' };
    },
    spoil: async (/** @type {any} */ word) => {
      const f = await ask({ t: 'spoil', ...word }, 'spoiled', ANSWER_MS);
      return f?.ok ? { ok: true, s: f.s, ls: f.ls } : { ok: false, why: f?.why ?? 'timeout' };
    },
    leftovers: async (/** @type {any} */ word) => {
      const f = await ask({ t: 'lost', ...word }, 'losted');
      return f?.ok ? { ok: true, sent: f.sent, kept: f.kept } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  setGainHome(session, entity, { later: () => {} });
  setSpoilHome(session, claims);
  await packRead();
  const take = (/** @type {any} */ p) => {
    if (p.kind === 'gold') addGoldPieces(entity, p.gold, spoilGold(p));
    else if (p.item) addItem(entity.items, p.item);
  };
  const pool = createSpoilsPool({ ray: () => null, now: () => Date.now(), take, who: () => H.a.character });
  const read = async () => {
    await settle();
    await packRead();
    await settle();
  };
  /** The breach's client's claim of a receipt at the account service: its answer, as the page hears it. */
  const claim = async (/** @type {string} */ r) => (await H.S.call('/v1/eg/claim', { receipt: r }, H.a.secret)).body;
  return { H, entity, session, pool, read, claim, player: H.home.held.player, purse: () => H.home._goldHeld(H.home.held) };
}

const after = () => {
  setPackHome(null);
  setGainHome(null);
  setSpoilHome(null);
};
afterAll(() => _resetKeyForTests());

/** What the page's own grant would roll: the receipt's own seed at the receipt's level, the service's word unread. */
const pageRoll = (/** @type {number} */ c, /** @type {number} */ w) => () => egSpoilsList(c, 30, w, {});

test("an Elite Breach's spoils played under claims on: a Redoubt's and an end's Reliquaries are the server's roll on the claim's own seed at the home's level, kept whole (mutants: the pool is the page's; the claim's seed, pity or embers are not read; the end's circles are the page's)", async (t) => {
  t.after(after);
  const P = await stand('on');
  const r = await mintW(P.player);
  const d = await P.claim(r);
  assert.equal(d.recorded, true, JSON.stringify(d));
  assert.equal(d.paid, true);
  const had = P.purse();
  assert.equal(await servedGrant(P.pool, 'eg', r, { day: `eg:${BREACH}:3`, acct: P.player, roll: pageRoll(0x5eed0e, 3), text: '' }), true);
  const shown = egSpoilsList(d.seed, 12, 3, { lord: '', pity: d.pity, goldOnly: false, embers: d.embers });
  const items = shown.filter((p) => p.kind === 'item');
  assert.ok(items.length >= 2 && d.embers > 0, 'the roll has pieces and the claim paid embers');
  for (const p of items) assert.ok(P.entity.items.some((it) => printOf(it) === printOf(p.item)), `the pack holds ${p.item.name}`);
  await P.read();
  const gold = shown.filter((p) => p.kind === 'gold').reduce((n, p) => n + p.gold, 0);
  assert.equal(P.purse(), had + gold, "the roll's gold, paid");
  // an end's Reliquaries: the circles the service opened, on the end's own claim's seed
  const x = await mintX(P.player);
  const e = await P.claim(x);
  assert.deepEqual(e.rl, [1, 2], JSON.stringify(e));
  const had2 = P.purse();
  assert.equal(await servedGrant(P.pool, 'eg', x, { day: `eg:${BREACH}:rl`, acct: P.player, roll: () => egReliquaryList(0x5eed0f, 30, [1, 2]), text: '' }), true);
  const opened = egReliquaryList(e.seed, 12, e.rl);
  for (const p of opened.filter((q) => q.kind === 'item')) assert.ok(P.entity.items.some((it) => printOf(it) === printOf(p.item)), `the pack holds ${p.item.name}`);
  await P.read();
  assert.equal(P.purse(), had2 + opened.filter((p) => p.kind === 'gold').reduce((n, p) => n + p.gold, 0));
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.length >= 1 && packed.every((x) => !x.no), JSON.stringify(packed.filter((x) => x.no)));
  assert.ok(!Object.keys(P.H.home.held.flags ?? {}).some((k) => k.startsWith('item-') || k.startsWith('spoil-') || k.endsWith('-left')), JSON.stringify(P.H.home.held.flags));
});

test("an Elite Breach's spoils cheated under claims on: a receipt never claimed, a Rehearsal's, another account's, a forged or a stranger's, the page's own roll ahead on the receipt's seed, a bigger purse and a second take are refused; a Redoubt the week paid already pays its gold alone (mutants: the claim is not asked; the week's pay is not read; the account or the signature is not read)", async (t) => {
  t.after(after);
  const P = await stand('on');
  // never claimed at the service: the home finds no claim, and rolls nothing
  const lone = await mintW(P.player, { b: 'ffffffffffffff01' });
  assert.equal((await P.session.spoil({ p: 'eg', r: lone })).why, 'terms');
  // a Rehearsal's, another account's, one re-signed by a stranger, one with its number raised
  const rh = await mintW(P.player, { b: 'ffffffffffffff02', rh: 1 });
  await P.claim(rh);
  assert.equal((await P.session.spoil({ p: 'eg', r: rh })).why, 'terms');
  assert.equal((await P.session.spoil({ p: 'eg', r: await mintW('someone-else-entirely') })).why, 'acct');
  assert.equal((await P.session.spoil({ p: 'eg', r: await mintW(P.player, { key: stranger.privateKey }) })).why, 'sign');
  const r = await mintW(P.player);
  const d = await P.claim(r);
  const [v, body, sig] = r.split('.');
  const raised = Buffer.from(JSON.stringify({ ...JSON.parse(Buffer.from(body, 'base64url').toString()), w: 19 })).toString('base64url');
  assert.equal((await P.session.spoil({ p: 'eg', r: `${v}.${raised}.${sig}` })).why, 'sign');
  // the honest roll, then the page's own roll ahead on the receipt's own seed: none of its pieces is the server's
  const spoil = await P.session.spoil({ p: 'eg', r });
  assert.equal(spoil.ok, true, JSON.stringify(spoil));
  const served = new Set(spoil.ls.filter((p) => p.item).map((p) => printOf(p.item)));
  const ahead = egSpoilsList(0x5eed0e, 12, 3, { pity: [0] }).filter((p) => p.kind === 'item' && !p.item.stackable && !served.has(printOf(p.item)));
  assert.ok(ahead.length >= 2);
  for (const [n, p] of ahead.entries()) assert.equal((await P.session.pack({ as: [{ i: id(10 + n), k: 'find', it: p.item }] })).rs[0].no, 'source', p.item.name);
  // a bigger purse under the roll's own key: the slot's coin, once; a keyless purse: nothing
  const gold = spoil.ls.find((p) => p.kind === 'gold');
  const had = P.purse();
  const pay = async (/** @type {number} */ n, /** @type {any} */ c) => (await P.session.gain([{ i: id(n), k: 'spoil', ...c }])).rs.map((/** @type {any} */ x) => x.c);
  assert.deepEqual(await pay(1, { key: gold.key, c: gold.gold * 10 }), [gold.gold]);
  assert.deepEqual(await pay(2, { key: gold.key, c: gold.gold }), [0]);
  assert.deepEqual(await pay(3, { c: 50_000 }), [0]);
  assert.equal(P.purse(), had + gold.gold);
  // asked again: what is left of the one roll, never a second roll
  const again = await P.session.spoil({ p: 'eg', r });
  assert.ok(again.ok && !again.ls.some((p) => p.kind === 'gold'), JSON.stringify(again.ls.map((p) => p.kind)));
  // the same Redoubt taken again this week in another breach: the service pays it no more, and the home rolls its gold alone
  const twice = await mintW(P.player, { b: 'ffffffffffffff03', c: 0x5eed10 });
  const d2 = await P.claim(twice);
  assert.equal(d2.paid, false, JSON.stringify(d2));
  const second = await P.session.spoil({ p: 'eg', r: twice });
  assert.ok(second.ok && second.ls.every((p) => p.kind === 'gold'), JSON.stringify(second.ls?.map((p) => p.kind)));
  const full = egSpoilsList(d2.seed, 12, 3, { pity: [] }).filter((p) => p.kind === 'item' && !p.item.stackable);
  assert.equal((await P.session.pack({ as: [{ i: id(40), k: 'find', it: full[0].item }] })).rs[0].no, 'source');
  assert.ok(d.seed !== 0x5eed0e);
});

test("an Elite Breach's spoils under claims log: the server's roll is shown, and a receipt never claimed is only counted, the page rolling its own as before (mutant: log refuses)", async (t) => {
  t.after(after);
  const P = await stand('log');
  const lone = await mintW(P.player, { b: 'ffffffffffffff04' });
  const local = pageRoll(0x5eed0e, 3);
  const roll = await servedSpoils('eg', lone, local);
  assert.equal(roll, local, "the page's own roll, as before");
  assert.equal(P.H.home.held.flags?.['log-spoil-terms'], 1, JSON.stringify(P.H.home.held.flags));
  const r = await mintW(P.player);
  const d = await P.claim(r);
  const served = await servedSpoils('eg', r, local);
  assert.ok(served && served !== local);
  assert.deepEqual(served().map((p) => p.gold ?? printOf(p.item)), egSpoilsList(d.seed, 12, 3, { pity: d.pity, embers: d.embers }).map((p) => p.gold ?? printOf(p.item)));
});

test("a Redoubt's leftovers to the Lost and Found under claims on: the server's own pieces reach the post through the home by the Redoubt's floor key; another Redoubt's floor is refused (mutants: eg is no Lost and Found pool; the floor key is not checked against the receipt)", async (t) => {
  t.after(after);
  const P = await stand('on');
  P.H.S.env.LOST_SPOILS = 'home';
  const io = { fetch: (/** @type {any} */ url, /** @type {any} */ init) => worker.fetch(new Request(url, init), P.H.S.env), base: 'https://accounts.invalid', secret: P.H.a.secret };
  const mail = lostSpoilsMail({ box: () => ({ state: 'ready', ioOf: () => io }) });
  const post = () => P.H.S.env.DB._raw.prepare('SELECT item FROM server_post WHERE to_id = ?').all(P.player).map((/** @type {any} */ x) => JSON.parse(x.item));
  const r = await mintW(P.player);
  await P.claim(r);
  const roll = await servedSpoils('eg', r, () => []);
  assert.ok(roll);
  const left = roll().map((p, i) => ({ i, p })).filter((x) => x.p.kind === 'item' && !x.p.item.stackable).map((x) => ({ i: x.i, item: x.p.item }));
  assert.ok(left.length >= 1);
  // another Redoubt's floor, with this receipt's pieces: refused, nothing posted
  assert.equal((await P.session.leftovers({ p: 'eg', r, day: `eg:${BREACH}:4`, pieces: left })).why, 'day');
  assert.equal(await mail.send({ day: `eg:${BREACH}:4`, pieces: left }), 'refused');
  assert.equal(post().length, 0);
  assert.equal(await mail.send({ day: `eg:${BREACH}:3`, pieces: left }), 'ok');
  assert.deepEqual(post().map(printOf).sort(), left.map((x) => printOf(x.item)).sort());
  assert.equal((await P.session.pack({ as: [{ i: id(90), k: 'find', it: left[0].item }] })).rs[0].no, 'source', 'a piece posted never reaches the pack as well');
});
