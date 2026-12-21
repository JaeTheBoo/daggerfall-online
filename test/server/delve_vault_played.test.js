// A delve's vault played under `claims on`: the relay mints a share's receipt as it lets an earner open its share, the
// page hands it to its real home (test/homeHarness.mjs) through its vault door (scenes/delve/delveVaultServed.js), the
// real judge rolls the vault at the level the home holds, and the page's pack watch and gain door take it in. An honest
// page keeps every piece and coin; a page that rolls its own vault, asks twice, hands another's receipt or a forged one,
// or names its coin twice is refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { standHome } from '../homeHarness.mjs';
import { mintDelveReceipt, verifyDelveReceipt } from '../../src/net/delve/delveReceipt.js';
import { delveVaultList, vaultLocationOf } from '../../game-server/src/delveVaultRoll.js';
import { vaultServed } from '../../src/scenes/delve/delveVaultServed.js';
import { setSpoilHome } from '../../src/systems/spoilHome.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { setGainHome } from '../../src/systems/gainGate.js';
import { addItem } from '../../src/systems/inventory.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { validDelveOut } from '../../src/net/wire.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const { subtle } = globalThis.crypto;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const pair = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
const RELAY_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', pair.privateKey))).toString('base64');
const stranger = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
const nowS = () => Math.floor(Date.now() / 1000);
const id = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** A dungeon whose type the files name, and the seed the relay drew for the share. */
const ROOM = 'dungeon:m187853213';
const SEED = 0x5eed0d;
/** The page's own dungeon, an Orc Stronghold (DFRegion.DungeonTypes 2), for its own roll. */
const ORC_STRONGHOLD = { mapTableData: { dungeonType: 2 } };
const mint = (/** @type {string} */ s, /** @type {any} */ o = {}) =>
  mintDelveReceipt({ w: ROOM, h: 0x1234abcd, n: 3, s, c: SEED, t: 0, ...o }, o.key === undefined ? pair.privateKey : o.key, { subtle, nowS: nowS() });

/** A real home under `claims`, the real judge behind it and the relay's key in its environment, with a page over it. */
async function stand(claims = 'on', save = {}) {
  const H = await standHome(claims, save);
  Object.assign(H.env, {
    GATE_SIGNING_KEY: RELAY_KEY,
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  const held = JSON.parse(H.home.held.save);
  const entity = { name: held.name, level: held.level ?? 1, items: structuredClone(held.items ?? []), wagonItems: [], bagItems: [], goldPieces: held.goldPieces ?? 0, characterId: H.a.character };
  let q = 0;
  const ask = async (/** @type {any} */ frame, /** @type {string} */ t, ms = 0) => {
    const n = ++q;
    await H.send({ ...frame, q: n });
    const got = () => H.ws.frames.find((/** @type {any} */ g) => g.t === t && g.q === n) ?? null;
    for (const end = Date.now() + ms; !got() && Date.now() < end; ) await new Promise((r) => setTimeout(r, 5));
    return got();
  };
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const f = await ask({ t: 'pack', ...asks }, 'packed');
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
    gain: async (/** @type {any[]} */ cs, sp = 0) => {
      const f = await ask({ t: 'gain', cs, ...(sp > 0 ? { sp } : {}) }, 'gained');
      return f?.ok ? { ok: true, rs: f.rs } : { ok: false, why: f?.why ?? 'timeout' };
    },
    spoil: async (/** @type {any} */ word) => {
      const f = await ask({ t: 'spoil', ...word }, 'spoiled', 15_000);
      return f?.ok ? { ok: true, s: f.s, ls: f.ls } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  setGainHome(session, entity, { later: () => {} });
  setSpoilHome(session, claims);
  await packRead();
  const read = async () => {
    await settle();
    await packRead();
    await settle();
  };
  return { H, entity, session, read, player: H.home.held.player, purse: () => H.home._goldHeld(H.home.held) };
}

const after = () => {
  setPackHome(null);
  setGainHome(null);
  setSpoilHome(null);
};

test('delve vault: the relay mints a share\'s receipt its home can verify, and the wire carries it to the page (mutants: the receipt is not passed on)', async () => {
  const r = await mint('acct-0001');
  const v = await verifyDelveReceipt(r, pair.publicKey, { subtle, nowS: nowS() });
  assert.equal(v.ok, true, JSON.stringify(v));
  assert.deepEqual(validDelveOut({ t: 'dv', k: 'v', ph: 7, i: 3, ok: 1, r }), { k: 'v', ph: 7, i: 3, ok: 1, r });
  assert.equal(validDelveOut({ t: 'dv', k: 'v', ph: 7, i: 3, ok: 1, r: 'x'.repeat(641) })?.r, undefined);
  // a room key no world room has, and an unsigned receipt, are never a share
  await assert.rejects(() => mint('acct-0001', { w: 'nowhere' }));
  assert.equal((await verifyDelveReceipt(await mint('acct-0001', { key: null }), pair.publicKey, { subtle, nowS: nowS() })).why, 'unsigned');
});

test('delve vault played: an honest page shows the server\'s roll at its home\'s level and keeps every piece and coin under claims on (mutants: the page rolls its own; the pieces arrive unproved; the gold is refused)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on');
  const had = P.purse();
  const r = await mint(P.player);
  // the page's own roll is at its own level (30); the server's is the home's (1), on the receipt's seed
  const own = () => delveVaultList(0x0badf00d, 30, { location: ORC_STRONGHOLD }).map((p) => (p.kind === 'gold' ? { stackCount: p.gold, templateIndex: 570, name: 'Gold' } : p.item));
  const items = await vaultServed(r, own, P.entity);
  assert.ok(items);
  const shown = asOnlinePage(() => delveVaultList(SEED, 1, { location: vaultLocationOf(ROOM) }));
  assert.deepEqual(items.map((it) => printOf(it)), shown.filter((p) => p.kind === 'item').map((p) => printOf(p.item)));
  for (const it of items) addItem(P.entity.items, it);
  await P.read();
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.length >= 1 && packed.every((x) => !x.no), JSON.stringify(packed));
  const gold = shown.filter((p) => p.kind === 'gold').reduce((n, p) => n + p.gold, 0);
  assert.ok(gold > 0);
  assert.equal(P.purse(), had + gold, 'the roll\'s gold, paid');
  const save = JSON.parse(P.H.home.held.save);
  for (const p of shown.filter((x) => x.kind === 'item' && !x.item.stackable)) assert.ok(save.items.some((it) => printOf(it) === printOf(p.item)), `the home holds ${p.item.name}`);
  assert.ok(!Object.keys(P.H.home.held.flags ?? {}).some((k) => k.startsWith('item-') || k === 'cap' || k === 'purse'), JSON.stringify(P.H.home.held.flags));
});

test('delve vault played: a cheating page is refused its own pieces, its coin twice, a second roll, another\'s receipt and a forged one (mutants: the account is not checked; a slot pays twice; the signature is not read)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on');
  const r = await mint(P.player);
  const spoil = await P.session.spoil({ p: 'delve', r });
  assert.equal(spoil.ok, true, JSON.stringify(spoil));
  const golds = spoil.ls.filter((p) => p.kind === 'gold');
  assert.ok(golds.length >= 1);
  const had = P.purse();
  const claim = (/** @type {number} */ n, /** @type {any} */ c) => P.session.gain([{ i: id(n), k: 'spoil', ...c }]);
  // the coin claimed bigger is paid only the roll's; claimed again, nothing; a key of its own making, nothing
  assert.deepEqual((await claim(1, { key: golds[0].key, c: golds[0].gold * 40 })).rs.map((x) => x.c), [golds[0].gold]);
  assert.deepEqual((await claim(2, { key: golds[0].key, c: golds[0].gold })).rs.map((x) => x.c), [0]);
  assert.deepEqual((await claim(3, { key: 'zzzz.0', c: 5_000 })).rs.map((x) => x.c), [0]);
  assert.equal(P.purse(), had + golds[0].gold);
  // pieces of its own roll, on a seed of its own: none arrives; the server's piece made better: refused
  const served = new Set(spoil.ls.filter((x) => x.item).map((x) => printOf(x.item)));
  const ownPieces = delveVaultList(0x0badf00d, 30, { location: ORC_STRONGHOLD }).filter((p) => p.kind === 'item' && !p.item.stackable && !served.has(printOf(p.item)));
  assert.ok(ownPieces.length >= 2);
  const at = (/** @type {number} */ n, /** @type {any} */ it) => P.session.pack({ as: [{ i: id(n), k: 'find', it }] });
  for (const [n, p] of ownPieces.entries()) assert.equal((await at(10 + n, p.item)).rs[0].no, 'source', p.item.name);
  const piece = spoil.ls.find((p) => p.kind === 'item' && !p.item.stackable).item;
  assert.equal((await at(30, { ...piece, value: piece.value * 50 })).rs[0].no, 'source');
  assert.ok((await at(31, piece)).rs[0].uid);
  assert.equal((await at(32, structuredClone(piece))).rs[0].no, 'source');
  // the same receipt again: what is left of the one roll, never a second roll
  const again = await P.session.spoil({ p: 'delve', r });
  assert.ok(again.ok && again.ls.length === spoil.ls.length - 2, JSON.stringify(again.ls.map((p) => p.kind)));
  // another account's share, an elite's claimed on a plain site's receipt, another key's, an unsigned one, another pool's
  assert.equal((await P.session.spoil({ p: 'delve', r: await mint('someone-else-entirely') })).why, 'acct');
  const [v, body, sig] = r.split('.');
  const claims = JSON.parse(Buffer.from(body, 'base64url').toString());
  assert.equal((await P.session.spoil({ p: 'delve', r: `${v}.${Buffer.from(JSON.stringify({ ...claims, t: 1 })).toString('base64url')}.${sig}` })).why, 'sign');
  assert.equal((await P.session.spoil({ p: 'delve', r: await mint(P.player, { key: stranger.privateKey }) })).why, 'sign');
  assert.equal((await P.session.spoil({ p: 'delve', r: `${v}.${body}.` })).why, 'sign');
  assert.equal((await P.session.spoil({ p: 'gate', r })).why, 'sign');
  // and the page's door shows nothing of a share its home refused
  assert.equal(await vaultServed(await mint('someone-else-entirely'), () => [], P.entity), null);
  // nor its own roll where the relay handed no receipt
  assert.deepEqual(await vaultServed('', () => [piece], P.entity), []);
});
