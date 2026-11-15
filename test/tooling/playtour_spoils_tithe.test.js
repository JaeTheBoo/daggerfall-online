// The play tour, a Tithe-Imp's tithe under `claims on`: the relay's tithe word to one who struck the Imp is given its
// signed receipt as it is said (server/src/gateTithe.js), the word crosses the wire and the page's fold, and the court
// hands the receipt to its real home (test/homeHarness.mjs). The real judge rolls the tithe at the home's level, and
// the page's pack watch and gain door take it in. An honest page keeps the gold and the gem; a cheating page is refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { standHome } from '../homeHarness.mjs';
import { titheReceipted } from '../../server/src/gateTithe.js';
import { mintTitheReceipt } from '../../src/net/gate/titheReceipt.js';
import { mintReceipt } from '../../src/net/gate/gateReceipt.js';
import { validGateOut } from '../../src/net/wire.js';
import { foldGate, GATE_STATE_EMPTY } from '../../src/net/gate/gateLink.js';
import { HOST, HOST_GONE } from '../../src/net/gate/gateBrain.js';
import { titheList } from '../../src/systems/gate/gateSpoils.js';
import { createGateCourt } from '../../src/scenes/gate/gateCourt.js';
import { courtToDungeon } from '../../src/world/gate/gateArena.js';
import { setSpoilHome, servedSpoils, spoilGold } from '../../src/systems/spoilHome.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { setGainHome } from '../../src/systems/gainGate.js';
import { addGoldPieces, addItem } from '../../src/systems/inventory.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import '../../src/systems/professions/profTemplates.js';

const { subtle } = globalThis.crypto;
const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
const pair = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
const RELAY_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', pair.privateKey))).toString('base64');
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
const DAY = 7;
/** A tithe receipt's signed fields, issue and expiry aside. */
const readTitheFields = (/** @type {string} */ r) => {
  const { i: _i, e: _e, ...rest } = JSON.parse(Buffer.from(r.split('.')[1], 'base64url').toString());
  return rest;
};
const SEED = 0x7177e5;

/** A real home under `claims`, the real judge behind it, and a page over it with the spoils door. */
async function stand(claims = 'on') {
  const H = await standHome(claims, { level: 12 });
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
  };
  setPackHome(session, entity, { later: () => {} });
  setGainHome(session, entity, { later: () => {} });
  setSpoilHome(session, claims);
  await packRead();
  const take = (/** @type {any} */ p) => {
    if (p.kind === 'gold') addGoldPieces(entity, p.gold, spoilGold(p));
    else if (p.item) addItem(entity.items, p.item);
  };
  const read = async () => {
    await settle();
    await packRead();
    await settle();
  };
  return { H, entity, session, take, read, player: H.home.held.player, purse: () => H.home._goldHeld(H.home.held) };
}

/** The relay's tithe word for `sub`, receipted as the relay says it, through the wire and the page's fold. */
async function titheWord(/** @type {string} */ sub, c = SEED, key = pair.privateKey) {
  const fight = { day: DAY, players: { [sub]: { lv: 30 } } };
  const [said] = await titheReceipted([{ k: 'tithe', to: sub, c, at: 5000 }], fight, async () => key, Date.now());
  const { to, ...word } = said;
  assert.equal(to, sub);
  return foldGate({ ...GATE_STATE_EMPTY, day: DAY, boss: 'ruhn', phase: 1, hp: 900, max: 1000, wrathAt: 1e12, x: 0, z: 0, lg: { ads: [], gone: [{ i: 1, k: HOST.tithe, x: 4, z: -3, w: HOST_GONE.slain, n: 'F0', at: 5000 }] } }, validGateOut(word), 5000);
}

/** The court's frames until it takes its tithe (the home asked meanwhile), as the court runs it in play. */
async function courtTakes(/** @type {any} */ st, /** @type {(p: any) => void} */ take) {
  const taken = /** @type {any[]} */ ([]);
  const court = createGateCourt({ link: { state: () => st, watching: () => false }, now: () => 5100, feet: () => courtToDungeon(2, 0, 2), player: () => ({ health: 100, maxHealth: 100, level: 30 }), takeSpoil: (p) => { taken.push(p); take(p); }, say: () => {} });
  const end = Date.now() + ANSWER_MS;
  while (!taken.length && Date.now() < end) {
    court.frame();
    await new Promise((r) => setTimeout(r, 5));
  }
  court.frame();
  return taken;
}

const after = () => {
  setPackHome(null);
  setGainHome(null);
  setSpoilHome(null);
};

test("a Tithe-Imp's tithe played under claims on: the relay's word carries its signed receipt, and the court takes the server's roll at the home's level into the pack once, gold and gem kept (mutants: the word goes unreceipted; the court rolls its own; the tithe is no spoils pool)", async (t) => {
  t.after(after);
  const P = await stand('on');
  const st = await titheWord(P.player);
  assert.equal(typeof st.tithe?.r, 'string', 'the receipt crossed the wire and the fold');
  assert.deepEqual(readTitheFields(st.tithe.r), { td: DAY, s: P.player, c: SEED, l: 30 });
  const had = P.purse();
  const taken = await courtTakes(st, P.take);
  const want = titheList(SEED, 12);
  assert.equal(taken.length, 2, 'once');
  assert.equal(taken[0].gold, want[0].gold, "the home's level (12), not the page's (30)");
  assert.equal(typeof taken[0].key, 'string', "the gold is the roll's slot");
  assert.equal(printOf(taken[1].item), printOf(want[1].item));
  await P.read();
  assert.equal(P.purse(), had + want[0].gold, 'the gold paid');
  assert.ok(P.entity.items.some((it) => printOf(it) === printOf(want[1].item)), 'the gem in the pack');
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.every((x) => !x.no), JSON.stringify(packed.filter((x) => x.no)));
  assert.ok(!Object.keys(P.H.home.held.flags ?? {}).some((k) => k.startsWith('item-') || k.startsWith('spoil-')), JSON.stringify(P.H.home.held.flags));
});

test("a Tithe-Imp's tithe cheated under claims on: no receipt, an unsigned one, a stranger's, one with its seed changed, another account's, a kill's receipt passed as a tithe and a tithe's as a kill, a bigger purse and a repeat are refused (mutants: the account or the signature is not read; the tithe verifier reads a kill's)", async (t) => {
  t.after(after);
  const P = await stand('on');
  // the page's own tithe with no receipt: its gem is no server piece, its keyless gold pays nothing
  const own = titheList(SEED, 12);
  assert.equal((await P.session.pack({ as: [{ i: id(1), k: 'find', it: own[1].item }] })).rs[0].no, 'source');
  const pay = async (/** @type {number} */ n, /** @type {any} */ c) => (await P.session.gain([{ i: id(n), k: 'spoil', ...c }])).rs.map((/** @type {any} */ x) => x.c);
  assert.deepEqual(await pay(2, { c: own[0].gold }), [0]);
  // unsigned, a stranger's, a changed seed, another account's
  assert.equal((await P.session.spoil({ p: 'tithe', r: await mintTitheReceipt({ d: DAY, s: P.player, c: SEED, l: 30 }, null, { subtle, nowS: nowS() }) })).why, 'sign');
  assert.equal((await P.session.spoil({ p: 'tithe', r: await mintTitheReceipt({ d: DAY, s: P.player, c: SEED, l: 30 }, stranger.privateKey, { subtle, nowS: nowS() }) })).why, 'sign');
  const r = (await titheWord(P.player)).tithe.r;
  const [v, body, sig] = r.split('.');
  const reseeded = Buffer.from(JSON.stringify({ ...JSON.parse(Buffer.from(body, 'base64url').toString()), c: 1 })).toString('base64url');
  assert.equal((await P.session.spoil({ p: 'tithe', r: `${v}.${reseeded}.${sig}` })).why, 'sign');
  assert.equal((await P.session.spoil({ p: 'tithe', r: (await titheWord('someone-else-entirely')).tithe.r })).why, 'acct');
  // one signed shape never read as another
  const kill = await mintReceipt({ d: DAY, b: 'ruhn', s: P.player, c: SEED, x: 'dealt', l: 30 }, pair.privateKey, { subtle, nowS: nowS() });
  assert.equal((await P.session.spoil({ p: 'tithe', r: kill })).why, 'sign');
  assert.equal((await P.session.spoil({ p: 'gate', r })).why, 'sign');
  // the honest roll: a bigger purse under its key pays the slot once; asked again, never a second roll
  const spoil = await P.session.spoil({ p: 'tithe', r });
  assert.equal(spoil.ok, true, JSON.stringify(spoil));
  const gold = spoil.ls.find((/** @type {any} */ p) => p.kind === 'gold');
  const had = P.purse();
  assert.deepEqual(await pay(3, { key: gold.key, c: gold.gold * 10 }), [gold.gold]);
  assert.deepEqual(await pay(4, { key: gold.key, c: gold.gold }), [0]);
  assert.equal(P.purse(), had + gold.gold);
  const again = await P.session.spoil({ p: 'tithe', r });
  assert.ok(again.ok && !again.ls.some((/** @type {any} */ p) => p.kind === 'gold'), JSON.stringify(again.ls));
});

test("a Tithe-Imp's tithe under claims log: the server's roll is shown, and a refused receipt is only counted, the page rolling its own as before (mutant: log refuses)", async (t) => {
  t.after(after);
  const P = await stand('log');
  const local = () => titheList(SEED, 30);
  const forged = await mintTitheReceipt({ d: DAY, s: P.player, c: SEED, l: 30 }, stranger.privateKey, { subtle, nowS: nowS() });
  assert.equal(await servedSpoils('tithe', forged, local), local, "the page's own roll, as before");
  assert.equal(P.H.home.held.flags?.['log-spoil-sign'], 1, JSON.stringify(P.H.home.held.flags));
  const served = await servedSpoils('tithe', (await titheWord(P.player)).tithe.r, local);
  assert.ok(served && served !== local);
  assert.deepEqual(served().map((p) => p.gold ?? printOf(p.item)), titheList(SEED, 12).map((p) => p.gold ?? printOf(p.item)));
});

test("the relay's door: a tithe word is receipted as it is said, after the fight is kept, and the words that are no tithe pass as they were (mutants: the fan skips the receipt; another fighter's level is signed)", async () => {
  const src = readFileSync(new URL('../../server/src/index.js', import.meta.url), 'utf8');
  assert.match(src, /await this\._gateSave\(f, now, true\);\n {4}this\._gateFan\(await titheReceipted\(frames, f, \(\) => this\._receiptKeyOf\(\), now\)\);/);
  const plain = [{ k: 'hp', hp: 3 }];
  assert.equal(await titheReceipted(plain, {}, async () => pair.privateKey, Date.now()), plain);
  const out = await titheReceipted([{ k: 'tithe', to: 'acct-a', c: 5, at: 1 }, { k: 'tithe', to: 'acct-b', c: 6, at: 1 }, { k: 'hp' }], { day: 3, players: { 'acct-a': { lv: 4 }, 'acct-b': { lv: 40 } } }, async () => pair.privateKey, Date.now());
  assert.deepEqual(out.map((fr) => (fr.r ? readTitheFields(fr.r) : fr.k)), [{ td: 3, s: 'acct-a', c: 5, l: 4 }, { td: 3, s: 'acct-b', c: 6, l: 40 }, 'hp']);
});
