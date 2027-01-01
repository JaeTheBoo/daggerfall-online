// A socket tried for from the page: the bench's host (src/scenes/socketBenchHost.js) and the professions' book
// (src/net/profBook.js socket) against the account service itself, by hand and with a kit out of the realm's record.
import '../chargenDom.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';

import { sessionStorageOf, T0 } from '../accountDb.mjs';
import { drawing, standJeweler } from '../jewelStand.mjs';
import { layRecord, realmAt, recordOf } from '../realmSeat.mjs';
import { weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { accountProf, SESSION_KEY } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { ARCANE_ESSENCE, xpForRank } from '../../src/net/professionLaw.js';
import { madeOfClaims, readProductRecord } from '../../src/net/productRecord.js';
import { createSocketBench } from '../../src/scenes/socketBenchHost.js';
import { setLocked } from '../../src/systems/item/itemLock.js';
import { setActSink } from '../../src/systems/questlines/qlActs.js';
import { mintPiece } from '../../src/systems/smithItems.js';

const LANDS = 0;
const FAILS = 0xffffffff;
const HAND = { gem: 'chipped-ruby', ore: null };
const memory = () => {
  const kept = new Map();
  return { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, String(value)) };
};
const longsword = () => {
  const sword = weaponOfMaterial(120, 1);
  sword.isIdentified = true;
  return sword;
};

/**
 * A jeweler of rank `rank` at the bench, holding the goods of ten first sockets, a longsword in the pack. `lose` drops the
 * next answer of a try; `kits` first kits are made and lie in the pack and in the record.
 */
async function stand({ rank = 25, kits = 0, spec100 = null } = {}) {
  const s = await standJeweler({ now: () => T0 });
  const mac = await s.seated('Mac');
  s.setXp(mac, xpForRank(rank), { spec100 });
  s.give(mac, 'metal:silver', 'own', 30);
  s.give(mac, 'metal:brass', 'own', 10);
  s.give(mac, 'gem:chipped-ruby', 'own', 10);
  const state = {
    atBench: true,
    lose: false,
    asks: /** @type {any[]} */ ([]),
    changes: 0,
    checkpoints: 0,
    held: new Set(),
  };
  const fetch = async (/** @type {string} */ url, /** @type {any} */ init) => {
    const answer = await s.fetch(url, init);
    if (!String(url).endsWith('/v1/prof/socket')) return answer;
    state.asks.push(JSON.parse(init.body));
    if (!state.lose) return answer;
    state.lose = false;
    throw new TypeError('the answer was lost');
  };
  const door = accountProf({ fetch, storage: sessionStorageOf(SESSION_KEY, mac) });
  const book = createProfBook({
    door,
    storage: memory(),
    character: () => mac.character,
    sleep: () => Promise.resolve(),
  });
  assert.equal((await book.refresh()).ok, true);
  const sword = longsword();
  const player = { characterId: mac.character, items: [sword] };
  for (let made = 0; made < kits; made++) {
    const r = await s.craft(mac, 'socket-kit-weapon:silver', { gems: ['gem:chipped-ruby'] });
    const [{ provenance, record }] = r.body.pieces;
    player.items.push(mintPiece(madeOfClaims(readProductRecord(record)), provenance));
  }
  layRecord(s.env, mac.character, { ...recordOf(s.env, mac.character), items: player.items.slice(1) });
  // the realm's session, one act at a time: the record's place after each is the next one's
  const session = { transact: async (/** @type {any} */ act) => act(realmAt(s.env, mac.character)) };
  const bench = createSocketBench({
    book,
    player,
    session,
    atBench: () => state.atBench,
    checkpoint: () => (state.checkpoints += 1),
    changed: () => (state.changes += 1),
    isKept: (provenance) => state.held.has(provenance),
  });
  const left = (/** @type {string} */ key) => s.stores(mac, key).reduce((sum, [, qty]) => sum + qty, 0);
  const inRecord = () => recordOf(s.env, mac.character).items.length;
  const tries = () => Number(s.raw.prepare('SELECT COUNT(*) AS n FROM prof_sockets').get().n);
  return { s, mac, book, bench, player, sword, state, left, inRecord, tries };
}

test('a try by hand spends its goods, and its answer is laid on the piece: a failed one with the next odds, one that lands with its socket', async () => {
  const c = await stand();
  const failed = await drawing([FAILS], () => c.bench.tryByHand(c.sword, HAND));
  assert.deepEqual([failed.ok, failed.opened, c.sword.socketFails], [true, false, 1]);
  assert.match(failed.text, /The try failed\. The next one has a chance of 45%/);
  assert.match(failed.text, /\+20 Jewelcrafting experience/);
  assert.deepEqual([c.left('metal:silver'), c.left('metal:brass'), c.left('gem:chipped-ruby')], [27, 9, 9]);
  const landed = await drawing([LANDS], () => c.bench.tryByHand(c.sword, HAND));
  assert.deepEqual([landed.opened, c.sword.sockets, c.sword.socketFails], [true, ['empty'], undefined]);
  assert.match(landed.text, /Longsword has a new open socket/);
  assert.deepEqual([c.state.changes, c.tries()], [2, 2]);
  // the second socket is past this jeweler's rank, and its goods are asked for by name
  const past = await c.bench.tryByHand(c.sword, { gem: 'jade', ore: null });
  assert.equal(past.ok, false);
  assert.deepEqual(c.sword.sockets, ['empty']);
});

test('a lost answer is asked for again under its own id, so a press after it spends nothing more and lays the same try', async () => {
  const c = await stand();
  c.state.lose = true;
  const r = await drawing([LANDS], () => c.bench.tryByHand(c.sword, HAND));
  assert.equal(r.opened, true, r.text);
  assert.equal(c.state.asks.length, 2);
  assert.equal(c.state.asks[0].rid, c.state.asks[1].rid);
  assert.deepEqual([c.tries(), c.left('metal:silver')], [1, 27]);
});

test('the kits of the pack are listed by the socket they are for: a locked one and one a market act holds are not', async () => {
  const c = await stand({ kits: 3 });
  assert.deepEqual(
    [c.bench.kits('weapon', 1).length, c.bench.kits('weapon', 2).length, c.bench.kits('armour', 1).length],
    [3, 0, 0],
  );
  setLocked(c.player.items[1], true);
  c.state.held.add(c.player.items[2].provenance);
  assert.deepEqual(c.bench.kits('weapon', 1), [c.player.items[3]]);
  assert.deepEqual(
    c.bench.pieces().map(({ item }) => item),
    [c.sword],
    'a kit is no piece to work',
  );
});

test("a try with a kit takes it out of the pack and the realm's record, at any rank and for no goods", async () => {
  const c = await stand({ kits: 2, rank: 25 });
  c.s.setXp(c.mac, 0);
  const silver = c.left('metal:silver');
  const failed = await drawing([FAILS], () => c.bench.tryWithKit(c.sword));
  assert.deepEqual([failed.ok, failed.opened, c.sword.socketFails], [true, false, 1], failed.text);
  assert.doesNotMatch(failed.text, /experience/, 'a kit pays its maker');
  assert.deepEqual([c.player.items.length, c.inRecord(), c.left('metal:silver')], [2, 1, silver]);
  assert.equal(c.state.checkpoints, 2, 'the save goes before the act and after it');
  const landed = await drawing([LANDS], () => c.bench.tryWithKit(c.sword));
  assert.deepEqual([landed.opened, c.sword.sockets, c.player.items.length, c.inRecord()], [true, ['empty'], 1, 0]);
  const none = await c.bench.tryWithKit(c.sword);
  assert.equal(none.ok, false, 'no kit is left');
});

test("a kit's lost answer is asked for again one place on, and its result laid", async () => {
  const c = await stand({ kits: 1 });
  c.state.lose = true;
  const r = await drawing([LANDS], () => c.bench.tryWithKit(c.sword));
  assert.equal(r.opened, true, r.text);
  assert.deepEqual([c.sword.sockets, c.player.items.length, c.inRecord(), c.tries()], [['empty'], 1, 0, 1]);
});

test('a refused kit comes back to its place in the pack, and one the service has no record of leaves it', async () => {
  const c = await stand({ kits: 2 });
  const [, first, second] = c.player.items;
  c.s.raw.prepare('UPDATE products SET listed = 1 WHERE provenance = ?').run(first.provenance);
  const busy = await c.bench.tryWithKit(c.sword);
  assert.deepEqual([busy.ok, c.player.items], [false, [c.sword, first, second]]);
  assert.match(busy.text, /on the market/);
  c.s.raw.prepare('DELETE FROM products WHERE provenance = ?').run(first.provenance);
  const gone = await c.bench.tryWithKit(c.sword);
  assert.deepEqual([gone.ok, c.player.items], [false, [c.sword, second]]);
  assert.match(gone.text, /was used already/);
  assert.equal(c.sword.socketFails, undefined);
});

test('a try laid on its piece is work on a socket to the quests, by hand or with a kit, whether it lands or fails; a refused one is not', async () => {
  const c = await stand({ kits: 1 });
  const heard = /** @type {string[]} */ ([]);
  setActSink((/** @type {string} */ kind) => heard.push(kind));
  try {
    c.state.atBench = false;
    await c.bench.tryByHand(c.sword, HAND);
    assert.deepEqual(heard, []);
    c.state.atBench = true;
    await drawing([FAILS], () => c.bench.tryByHand(c.sword, HAND));
    assert.deepEqual(heard, ['gem-socketed']);
    await drawing([LANDS], () => c.bench.tryWithKit(c.sword));
    assert.deepEqual(heard, ['gem-socketed', 'gem-socketed']);
  } finally {
    setActSink(null);
  }
});

test('nothing is asked away from the bench, or for a piece that is not in the pack, takes no socket, is unknown or is held by a market act', async () => {
  const c = await stand({ kits: 1 });
  c.state.atBench = false;
  assert.match((await c.bench.tryByHand(c.sword, HAND)).text, /not at a jeweler/);
  assert.match((await c.bench.tryWithKit(c.sword)).text, /not at a jeweler/);
  c.state.atBench = true;
  const unknown = { ...longsword(), enchantments: [{ type: 1, param: 0 }], isIdentified: false };
  const full = { ...longsword(), sockets: ['empty', 'empty', 'empty'] };
  const held = { ...longsword(), provenance: '0123456789abcdef' };
  c.state.held.add(held.provenance);
  c.player.items.push(unknown, full, held);
  for (const item of [longsword(), unknown, full, held]) {
    assert.match((await c.bench.tryByHand(item, HAND)).text, /That piece has changed/);
    assert.match((await c.bench.tryWithKit(item)).text, /That piece has changed/);
  }
  assert.equal(c.state.asks.length, 0);
  assert.deepEqual(
    c.bench.pieces().map(({ why }) => why),
    [null, 'unknown', 'full'],
  );
  const ids = c.bench.pieces().map(({ id }) => id);
  assert.equal(new Set(ids).size, 3);
  assert.deepEqual(
    c.bench.pieces().map(({ id }) => id),
    ids,
    'a piece keeps its name',
  );
});

test('a character changed during a try is told so, and no piece of the new one is touched', async () => {
  const c = await stand();
  const own = c.player.items;
  const asked = drawing([LANDS], () => c.bench.tryByHand(c.sword, HAND));
  c.player.items = [];
  const r = await asked;
  assert.deepEqual([r.ok, own[0].sockets], [false, undefined]);
  assert.match(r.text, /Your character changed during the try/);
});

test("a Lapidary's failed try says which gem came back", async () => {
  const c = await stand({ rank: 100, spec100: 'lapidary' });
  c.s.give(c.mac, ARCANE_ESSENCE.key, 'own', 50);
  const r = await drawing([FAILS], () => c.bench.tryByHand(c.sword, HAND));
  assert.match(r.text, /You get the Chipped Ruby back/);
  assert.equal(c.left('gem:chipped-ruby'), 10);
});
