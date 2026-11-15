// A harvest's trophy and a Master Joiner's furniture on the account service's word, played under `claims on`. The
// harvest route's made word names a haul's fish (its key and the climate it was cast on) and a Trophy Hunter's mount
// (the hide the service gave); the page tells the trophy it lays in the pack with that word (systems/madeWords.js
// madeGiven, hunt/trophies.js trophyDoor), and the judge mints what the word names (game-server/src/madeMints.js). A
// Master Joiner's piece made with no maker's name is marked by the craft's answer alone. An honest angler's fish, a
// hunter's mount named in the page's own language and an unnamed joiner's table are kept. A page that mints a trophy
// with no word, another fish or beast on one, a word spent twice, a forged word or a better table is refused.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standHome } from '../homeHarness.mjs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { proofsCleared } from '../../src/systems/proofTold.js';
import { madeReset, madeGiven } from '../../src/systems/madeWords.js';
import { madeWordOf, madeGoodsOf } from '../../server-account/src/madeWords.js';
import { haulKey, bodyKey } from '../../src/net/nodeLaw.js';
import { speciesOfHaul } from '../../src/world/haulSpecies.js';
import { createFishItem } from '../../src/systems/deepWater/deepWatersFishItems.js';
import { mintTrophy, trophyDoor } from '../../src/systems/hunt/trophies.js';
import { PASSIVE_FISH_SPECIES } from '../../src/world/passiveFish.js';
import { addItem } from '../../src/systems/inventory.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { mintProductRecord } from '../../src/net/productRecord.js';
import { mintPieces } from '../../src/systems/smithItems.js';
import { madeAnswered } from '../../src/systems/madeWords.js';
import { signingKey } from '../../server-account/src/signing.js';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
const hex = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const settle = async () => {
  for (let n = 0; n < 30; n++) await new Promise((r) => setImmediate(r));
};
const DAY = Math.floor(Date.now() / 86_400_000);
const WOODS = 231;
const HAUL = haulKey({ x: 420, y: 160, day: DAY, id: 'abcdef012345' });
const BODY = bodyKey({ day: DAY, id: '0123456789ab' });
/** The Dreugh's hide, tier 5, skinned from two beasts. */
const DREUGH = 'hide:dreugh';

/** A player held by a home under `claims on`, the judge behind it, and the page's pack watch over its pack. */
async function angler(/** @type {any} */ t) {
  const H = await standHome('on', { goldPieces: 100, items: [] });
  Object.assign(H.env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  const entity = { items: structuredClone(H.kept().items ?? []), wagonItems: [], bagItems: [], goldPieces: 100 };
  let q = 0;
  const session = {
    pack: async (/** @type {any} */ f) => {
      const n = ++q;
      await H.send({ t: 'pack', q: n, ...f });
      const g = H.ws.frames.find((/** @type {any} */ x) => x.t === 'packed' && x.q === n);
      return g?.ok ? { ok: true, rs: g.rs ?? [], us: g.us ?? [], ws: g.ws ?? [] } : { ok: false, why: g?.why ?? 'timeout' };
    },
  };
  madeReset();
  proofsCleared();
  setPackHome(session, entity, { later: () => {} });
  t.after(() => {
    setPackHome(null);
    proofsCleared();
    madeReset();
  });
  const ctx = { db: H.S.env.DB, subtle: globalThis.crypto.subtle, nowS: Math.floor(Date.now() / 1000) };
  /** The word the harvest route signs for answer `r` to request `body`. */
  const word = async (/** @type {any} */ r, /** @type {any} */ body) =>
    (await madeWordOf(ctx, H.S.env, { id: H.a.id }, '/v1/prof/harvest', { character: H.a.character, ...body }, { ok: true, ...r })).mw;
  const read = async () => {
    const was = q;
    await packRead();
    await settle();
    return q > was ? H.ws.frames.find((/** @type {any} */ x) => x.t === 'packed' && x.q === q) : null;
  };
  const kept = (/** @type {(it: any) => boolean} */ pred) => (H.kept().items ?? []).filter(pred).length;
  let f = 5000;
  /** A pack frame as a bot sends it, and the home's answer. */
  const frame = async (/** @type {any} */ fr) => {
    const n = ++f;
    await H.send({ t: 'pack', q: n, ...fr });
    return H.ws.frames.find((/** @type {any} */ x) => x.t === 'packed' && x.q === n);
  };
  return { H, entity, word, read, kept, frame };
}

test('trophy words: a haul names its fish by its key and climate, a Trophy Hunter\'s pelt the mount of its hide, a harvest in the Stores its trophy alone (mutants: no trophy good)', () => {
  const body = { rid: 'haul-0000000001', climate: WOODS };
  assert.deepEqual(madeGoodsOf('haul', { ok: true, carry: false, node: HAUL, material: 'fish:raw', qty: 2, trophy: true }, body), [['fish', HAUL, WOODS]]);
  assert.deepEqual(madeGoodsOf('haul', { ok: true, carry: true, node: BODY, material: DREUGH, qty: 1, trophy: true }, {}), [['stuff', DREUGH, 1], ['mount', DREUGH]]);
  assert.equal(madeGoodsOf('haul', { ok: true, carry: false, node: HAUL, material: 'fish:raw', qty: 2 }, body), null, 'no trophy, nothing carried: no word');
});

test('trophies played under claims on: an angler\'s fish and a hunter\'s mount in the page\'s own words are kept on the harvest\'s word (mutants: the mount\'s name read; the fish not minted)', async (t) => {
  const c = await angler(t);
  // the haul: the page's fish host mints the species its key names (professionsHost.js trophy) and tells the word
  const d = { trophy: true, node: HAUL, mw: await c.word({ carry: false, node: HAUL, material: 'fish:raw', qty: 2, trophy: true }, { rid: 'haul-0000000001', climate: WOODS }) };
  assert.equal(typeof d.mw, 'string');
  const fish = createFishItem(speciesOfHaul(HAUL, WOODS));
  madeGiven(fish, d);
  addItem(c.entity.items, fish);
  const one = await c.read();
  assert.ok(one && one.rs.every((/** @type {any} */ r) => !r.no), JSON.stringify(one));
  assert.equal(c.kept((it) => printOf(it) === printOf(fish)), 1, 'the home keeps the fish');
  // the hunt: a Trophy Hunter's pelt of a Dreugh, through the hunt host's door, its name in another language
  const h = { trophy: true, node: BODY, material: DREUGH, mw: await c.word({ carry: true, node: BODY, material: DREUGH, qty: 1, trophy: true }, { rid: 'hunt-0000000001' }) };
  const door = trophyDoor({ changed: () => {} }, (it, w) => {
    it.name = 'Trophée : Dreugh';
    madeGiven(it, w);
  });
  assert.equal(door(279, c.entity, h), true);
  const two = await c.read();
  const sent = two?.rs ?? [];
  assert.ok(sent.length && sent.every((/** @type {any} */ r) => !r.no), JSON.stringify(two));
  assert.equal(c.kept((it) => it.templateIndex === 601 && it.message === 279), 1, 'the home keeps the mount');
});

test('trophies, a cheating page under claims on: a trophy with no word, another fish or another beast on the word, a word spent twice and a forged one are refused, and nothing is kept (mutants: the fish not the word\'s; any beast a mount)', async (t) => {
  const c = await angler(t);
  const mw = await c.word({ carry: false, node: HAUL, material: 'fish:raw', qty: 2, trophy: true }, { rid: 'haul-0000000002', climate: WOODS });
  const hw = await c.word({ carry: true, node: BODY, material: DREUGH, qty: 1, trophy: true }, { rid: 'hunt-0000000002' });
  const fish = createFishItem(speciesOfHaul(HAUL, WOODS));
  const other = createFishItem(PASSIVE_FISH_SPECIES.find((s) => s.templateIndex !== fish.templateIndex));
  const dragon = mintTrophy(34);
  let r = await c.frame({ as: [{ i: hex(1), k: 'find', it: fish, n: 1 }] });
  assert.equal(r.rs[0].no, 'source', 'no word');
  r = await c.frame({ as: [{ i: hex(2), k: 'made', it: other, n: 1, pf: { mg: [mw] } }] });
  assert.equal(r.rs[0].no, 'unlike', 'another fish');
  r = await c.frame({ as: [{ i: hex(3), k: 'made', it: dragon, n: 1, pf: { mg: [hw] } }] });
  assert.equal(r.rs[0].no, 'unlike', "a Dragonling's mount on a Dreugh's pelt");
  r = await c.frame({ as: [{ i: hex(4), k: 'made', it: fish, n: 1, pf: { mg: [mw] } }] });
  assert.equal(r.rs[0].no, undefined, JSON.stringify(r));
  r = await c.frame({ as: [{ i: hex(5), k: 'made', it: createFishItem(speciesOfHaul(HAUL, WOODS)), n: 1, pf: { mg: [mw] } }] });
  assert.equal(r.rs[0].no, 'spent', 'the one word gives one fish');
  // a word whose goods the bot rewrote, its signature kept
  const [v, body, sig] = hw.split('.');
  const cl = JSON.parse(Buffer.from(body, 'base64url').toString('utf8'));
  cl.g = [['mount', 'hide:dragonling']];
  r = await c.frame({ as: [{ i: hex(6), k: 'made', it: dragon, n: 1, pf: { mg: [`${v}.${Buffer.from(JSON.stringify(cl)).toString('base64url')}.${sig}`] } }] });
  assert.equal(r.rs[0].no, 'forged');
  assert.equal(c.kept((it) => it.templateIndex === 601), 0, 'no mount kept');
  assert.equal(c.kept((it) => it.templateIndex === other.templateIndex && other.templateIndex !== fish.templateIndex), 0);
  assert.equal(c.kept((it) => printOf(it) === printOf(fish)), 1, 'the one fish the word gave');
});

test("a Master Joiner's furniture under claims on: a table made with no maker's name, marked by the craft's answer, is kept; the record laid on a better table is refused (mutants: the unnamed mark not minted)", async (t) => {
  const c = await angler(t);
  const key = await signingKey(c.H.S.env, globalThis.crypto.subtle);
  const made = async (/** @type {string} */ p) =>
    mintProductRecord({ p, s: c.H.a.id, h: c.H.a.character, r: 'table-large:oak', q: 2, m: null, c: 77 }, key, { subtle: globalThis.crypto.subtle, nowS: Math.floor(Date.now() / 1000) });
  // the craft's answer as the service gives a Master Joiner's: its row marked, no name to mark it with
  const data = { ok: true, recipe: 'table-large:oak', quality: 2, seed: 77, maker: null, marked: true, pieces: [{ provenance: 'a1b2c3d4e5f60718', record: await made('a1b2c3d4e5f60718') }] };
  madeAnswered(data);
  const [table] = mintPieces(data);
  assert.equal(table.marked, true, 'the page marks it as the answer says');
  (c.entity.furnishings ??= []).push(table);
  const one = await c.read();
  assert.ok(one && one.rs.length && one.rs.every((/** @type {any} */ r) => !r.no), JSON.stringify(one));
  const held = (/** @type {any} */ k) => [...(k.items ?? []), ...(k.furnishings ?? [])].filter((it) => it.provenance === table.provenance).length;
  assert.equal(held(c.H.kept()), 1, 'the home keeps the table');
  // the next table's record laid on a better one
  const rec = await made('0f1e2d3c4b5a6978');
  const [better] = mintPieces({ ...data, quality: 4, pieces: [{ provenance: '0f1e2d3c4b5a6978', record: rec }] });
  const r = await c.frame({ as: [{ i: hex(9), k: 'made', it: better, n: 1, pf: { mg: [rec] } }] });
  assert.equal(r.rs[0].no, 'unlike', JSON.stringify(r.rs));
});
