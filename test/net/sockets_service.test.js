// A socket tried for, as the account service decides it (server-account/src/sockets.js), and the Socket Kits its craft
// makes: the goods, the rank, the odds, the experience, a Lapidary's gem, a kit out of its holder's record and used once,
// the switch and the signed word the home lays on the piece. Driven through the real Worker over node:sqlite with every
// migration applied (test/accountDb.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { T0 } from '../accountDb.mjs';
import { drawing, freshRid, standJeweler } from '../jewelStand.mjs';
import { layRecord, realmAt, recordOf } from '../realmSeat.mjs';
import { mintPiece } from '../../src/systems/smithItems.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { STORES_MAX, xpForRank } from '../../src/net/professionLaw.js';
import { madeOfClaims, MINT_V_JEWEL_KIN, readProductRecord, verifyProductRecord } from '../../src/net/productRecord.js';
import { madeClaimsValid, verifyMadeWord } from '../../src/net/realm/madeGrant.js';
import { recipeById, SOCKET_KIT_RECIPES } from '../../src/net/recipeLaw.js';
import { SOCKET_TRIES, socketFailsMost, socketTryOf } from '../../src/net/socketLaw.js';

let clockS = T0;
const realNow = Date.now;
Date.now = () => clockS * 1000;
test.after(() => {
  Date.now = realNow;
});
test.beforeEach(() => {
  clockS = T0;
});

/** The dice at their two ends: a draw under every odds, and one over all but a certain try's. */
const LANDS = 0;
const FAILS = 0xffffffff;
/** The goods of each try, by its gear and its place. */
const GOODS = {
  'weapon 1': { 'metal:silver': 3, 'metal:brass': 1, 'gem:chipped-ruby': 1 },
  'weapon 2': { 'metal:gold': 3, 'metal:brass': 2, 'essence:arcane': 50, 'gem:jade': 1 },
  'weapon 3': {
    'metal:platinum': 3,
    'metal:brass': 2,
    'essence:arcane': 100,
    'gem:flawless-ruby': 1,
    'ore:ebony': 1,
  },
  'accessory 1': { 'metal:gold': 2, 'metal:brass': 1, 'gem:jade': 1 },
};

/** A jeweler at `rank` holding the goods of `times` tries. */
async function jewelerFor(goods, { rank = 100, times = 1, spec100 = null, origin = 'own', ...env } = {}) {
  const s = await standJeweler({ now: () => clockS, ...env });
  const mac = await s.seated('Mac');
  s.setXp(mac, xpForRank(rank), { spec100 });
  for (const [key, n] of Object.entries(goods)) s.give(mac, key, origin, n * times);
  return { s, mac };
}
/** A try asked for `who`. */
const tries = (s, who, asked) =>
  s.call(
    '/v1/prof/socket',
    { character: who.character, gear: 'weapon', nth: 1, fails: 0, hard: false, rid: freshRid(), ...asked },
    who.secret,
  );
/** What the Stores hold in all of each of `goods`. */
const held = (s, who, goods) =>
  Object.keys(goods).map((key) => s.stores(who, key).reduce((sum, [, qty]) => sum + qty, 0));
const rows = (s) => s.raw.prepare('SELECT * FROM prof_sockets ORDER BY rowid').all();

test('a try by hand: a weapon third socket spends its platinum, Brass, Essence, gem and ore, pays 120 XP whether it lands or fails, and answers a word signed for the home', async () => {
  const goods = GOODS['weapon 3'];
  const { s, mac } = await jewelerFor(goods, { rank: 70, times: 2 });
  const ask = { nth: 3, gem: 'flawless-ruby', ore: 'ore:ebony' };
  const landed = await drawing([LANDS], () => tries(s, mac, ask));
  assert.equal(landed.status, 200, JSON.stringify(landed.body));
  assert.deepEqual(
    [landed.body.gear, landed.body.nth, landed.body.fails, landed.body.hard, landed.body.opened, landed.body.xp],
    ['weapon', 3, 0, false, true, 120],
  );
  assert.deepEqual(held(s, mac, goods), Object.values(goods), 'one try gone, one left');
  assert.deepEqual(landed.body.stores.map((store) => store.material).sort(), Object.keys(goods).sort());
  const failed = await drawing([FAILS], () => tries(s, mac, { ...ask, fails: 4, hard: true }));
  assert.deepEqual([failed.body.opened, failed.body.xp, failed.body.kept], [false, 120, null]);
  assert.deepEqual(held(s, mac, goods), [0, 0, 0, 0, 0], 'a failed try spends the same');
  assert.equal(s.xpOf(mac), xpForRank(70) + 240);
  const word = await verifyMadeWord(failed.body.mw, s.identityPublic, { subtle: globalThis.crypto.subtle });
  assert.deepEqual([word.w, word.g], ['socket', [['socket', 'weapon', 3, 4, true, false]]]);
});

test('a word for a socket names a socket its gear can have, no more failed tries than it can come to, and two yes or no answers', () => {
  const says = (...good) =>
    madeClaimsValid({
      m: 'a'.repeat(16),
      s: 'player-1',
      h: 'b'.repeat(16),
      w: 'socket',
      g: [['socket', ...good]],
      i: T0,
    });
  const most = socketFailsMost(socketTryOf('weapon', 1), false);
  assert.equal(says('weapon', 1, most, false, true), true);
  for (const bad of [
    ['weapon', 1, most + 1, false, true],
    ['weapon', 1, -1, false, true],
    ['weapon', 4, 0, false, true],
    ['clothing', 1, 0, false, true],
    ['weapon', 1, 0, 0, true],
    ['weapon', 1, 0, false, 1],
  ])
    assert.equal(says(...bad), false, JSON.stringify(bad));
});

test('the odds are the piece’s: a draw just under them lands and one at them fails, after failed tries and at half on hard gear', async () => {
  const goods = GOODS['weapon 2'];
  const { s, mac } = await jewelerFor(goods, { times: 8 });
  const at = (percent) => Math.round((percent / 100) * 2 ** 32);
  for (const [fails, hard, odds] of [
    [0, false, 10],
    [3, false, 16],
    [0, true, 5],
    [3, true, 8],
  ]) {
    const ask = { nth: 2, gem: 'jade', fails, hard };
    const under = await drawing([at(odds) - 1000], () => tries(s, mac, ask));
    const over = await drawing([at(odds) + 1000], () => tries(s, mac, ask));
    assert.deepEqual([under.body.opened, over.body.opened], [true, false], `${fails} failed, hard ${hard}`);
  }
});

test('the same request asked again answers the same result and spends nothing more', async () => {
  const goods = GOODS['accessory 1'];
  const { s, mac } = await jewelerFor(goods, { rank: 25, times: 2 });
  const ask = { gear: 'accessory', gem: 'jade', rid: freshRid() };
  const first = await drawing([FAILS], () => tries(s, mac, ask));
  const again = await drawing([LANDS], () => tries(s, mac, ask));
  assert.equal(first.body.xp, 60);
  assert.deepEqual([again.body.repeat, again.body.opened, again.body.mw], [true, false, first.body.mw]);
  assert.deepEqual(held(s, mac, goods), Object.values(goods));
  assert.equal(rows(s).length, 1);
});

test('refused with nothing spent: no such socket, more failed tries than it can have, another grade of gem, an ore where none goes and none where one does, a rank too low, goods short, and the switch closed', async () => {
  const goods = { ...GOODS['weapon 3'], ...GOODS['weapon 1'] };
  const { s, mac } = await jewelerFor(goods, { rank: 69 });
  for (const [ask, status, error] of [
    [{ nth: 4, gem: 'chipped-ruby' }, 400, 'prof-socket'],
    [{ gear: 'accessory', nth: 2, gem: 'jade' }, 400, 'prof-socket'],
    [{ gear: 'garment', gem: 'jade' }, 400, 'prof-socket'],
    [{ gem: 'chipped-ruby', fails: 13 }, 400, 'prof-socket'],
    [{ gem: 'chipped-ruby', fails: -1 }, 400, 'prof-socket'],
    [{ gem: 'chipped-ruby', hard: 'yes' }, 400, 'prof-socket'],
    [{ gem: 'ruby' }, 400, 'prof-gems'],
    [{ gem: null }, 400, 'prof-gems'],
    [{ gem: 'chipped-ruby', ore: 'ore:ebony' }, 400, 'prof-gems'],
    [{ nth: 3, gem: 'flawless-ruby' }, 400, 'prof-gems'],
    [{ nth: 3, gem: 'flawless-ruby', ore: 'ore:iron' }, 400, 'prof-gems'],
    [{ nth: 3, gem: 'flawless-ruby', ore: 'ore:ebony' }, 403, 'prof-rank'],
    [{ gem: 'chipped-jade' }, 409, 'stores-short'],
  ]) {
    const asked = await tries(s, mac, ask);
    assert.deepEqual([asked.status, asked.body.error], [status, error], JSON.stringify(ask));
  }
  assert.deepEqual(held(s, mac, goods), Object.values(goods));
  assert.equal(rows(s).length, 0);
  assert.equal(
    (await tries(s, mac, { gem: 'chipped-ruby', fails: 12 })).status,
    200,
    'the most a first socket can fail',
  );

  const shut = await jewelerFor(goods);
  shut.s.setPart('sockets', 'off');
  const closed = await tries(shut.s, shut.mac, { gem: 'chipped-ruby' });
  assert.deepEqual([closed.status, closed.body], [403, { error: 'prof-sockets-closed' }]);
  const kit = await shut.s.craft(shut.mac, 'socket-kit-weapon:silver', { gems: ['gem:chipped-ruby'] });
  assert.deepEqual([kit.status, kit.body], [403, { error: 'prof-sockets-closed' }]);
});

test('a Lapidary keeps the gem of a failed try and spends it on one that lands', async () => {
  const goods = GOODS['weapon 3'];
  const { s, mac } = await jewelerFor(goods, { times: 2, spec100: 'lapidary' });
  const ask = { nth: 3, gem: 'flawless-ruby', ore: 'ore:ebony' };
  const failed = await drawing([FAILS], () => tries(s, mac, ask));
  assert.equal(failed.body.kept, 'flawless-ruby');
  assert.deepEqual(held(s, mac, goods), [3, 2, 100, 2, 1], 'all but the gem');
  const landed = await drawing([LANDS], () => tries(s, mac, ask));
  assert.equal(landed.body.kept, null);
  assert.deepEqual(held(s, mac, goods), [0, 0, 0, 1, 0]);
});

test('every kit is made from the goods of its try, once its rank is reached, pays its XP and no first craft, and mints a lawful kit from a signed record', async () => {
  const picks = { chipped: 'gem:chipped-ruby', plain: 'gem:jade', flawless: 'gem:flawless-ruby' };
  assert.equal(SOCKET_KIT_RECIPES.length, Object.values(SOCKET_TRIES).flat().length);
  for (const recipe of SOCKET_KIT_RECIPES) {
    const [, gear, metal] = /^socket-kit-(\w+):(\w+)$/.exec(recipe.id);
    const nth = gear === 'accessory' ? 1 : { silver: 1, gold: 2, platinum: 3 }[metal];
    const attempt = SOCKET_TRIES[gear][nth - 1];
    const asked = { gems: [picks[attempt.grade]], ...(attempt.ore ? { ore: 'ore:adamantium' } : {}) };
    const goods = Object.fromEntries([
      ...recipe.inputs.map(({ key, n }) => [key, n]),
      [asked.gems[0], 1],
      ...(asked.ore ? [[asked.ore, 1]] : []),
    ]);
    const { s, mac } = await jewelerFor(goods, { rank: attempt.rank });
    const before = s.xpOf(mac);
    const made = await s.craft(mac, recipe.id, asked);
    assert.equal(made.status, 200, `${recipe.id} ${JSON.stringify(made.body)}`);
    assert.deepEqual(
      [made.body.quality, made.body.count, made.body.first, made.body.firstPaid, made.body.xp],
      [-1, 1, false, false, attempt.xp],
    );
    assert.equal(s.xpOf(mac) - before, attempt.xp);
    assert.ok(
      held(s, mac, goods).every((left) => left === 0),
      `${recipe.id} spends what its try does`,
    );
    assert.deepEqual(made.body.stores.map((store) => store.material).sort(), Object.keys(goods).sort());
    const [{ provenance, record }] = made.body.pieces;
    const { ok, claims } = await verifyProductRecord(record, s.identityPublic, { subtle: globalThis.crypto.subtle });
    assert.deepEqual([ok, claims.j], [true, undefined]);
    const item = mintPiece(madeOfClaims(claims), provenance);
    assert.deepEqual([item.name, item.provenance, item.gemBack], [recipe.name, provenance, undefined]);
    assert.deepEqual(itemFindings(item), []);

    const low = await jewelerFor(goods, { rank: attempt.rank - 1 });
    assert.equal((await low.s.craft(low.mac, recipe.id, asked)).body.error, 'prof-rank');
  }
});

test('a kit refused with nothing spent: no gem, two gems, a gem of another grade, a third kit with no ore, a page too old to mint one, and an ore on any other craft', async () => {
  const goods = { ...GOODS['weapon 3'], ...GOODS['weapon 1'] };
  const { s, mac } = await jewelerFor(goods, { times: 2 });
  s.stock(mac, 'ring:silver:set');
  const before = held(s, mac, goods);
  for (const [recipe, asked, error] of [
    ['socket-kit-weapon:silver', {}, 'prof-gems'],
    ['socket-kit-weapon:silver', { gems: ['gem:chipped-ruby', 'gem:chipped-ruby'] }, 'prof-gems'],
    ['socket-kit-weapon:silver', { gems: ['gem:flawless-ruby'] }, 'prof-gems'],
    ['socket-kit-weapon:silver', { gems: 'gem:chipped-ruby' }, 'prof-gems'],
    ['socket-kit-weapon:platinum', { gems: ['gem:flawless-ruby'] }, 'prof-gems'],
    ['socket-kit-weapon:silver', { gems: ['gem:chipped-ruby'], mint: MINT_V_JEWEL_KIN }, 'prof-reload'],
    ['ring:silver:set', { ore: 'ore:ebony' }, 'prof-gems'],
  ])
    assert.equal((await s.craft(mac, recipe, asked)).body.error, error, `${recipe} ${JSON.stringify(asked)}`);
  assert.deepEqual(held(s, mac, goods), before);
});

/** A kit made by a jeweler and held in the record of `who`, the jeweler or another. */
async function kitHeld({
  recipe = 'socket-kit-weapon:platinum',
  spec100 = 'lapidary',
  origin = 'own',
  toAnother = false,
} = {}) {
  const { s, mac } = await jewelerFor(GOODS['weapon 3'], { spec100, origin });
  const made = await s.craft(mac, recipe, { gems: ['gem:flawless-ruby'], ore: 'ore:ebony' });
  assert.equal(made.status, 200, JSON.stringify(made.body));
  const [{ provenance, record }] = made.body.pieces;
  const kit = { ...mintPiece(madeOfClaims(readProductRecord(record)), provenance), stackCount: 1 };
  const who = toAnother ? await s.seated('Wren') : mac;
  layRecord(s.env, who.character, { ...recordOf(s.env, who.character), items: [kit] });
  const use = (asked = {}) =>
    tries(s, who, { nth: 3, kit: provenance, realm: realmAt(s.env, who.character), ...asked });
  return { s, mac, who, provenance, kit, use };
}
const kitsIn = (s, who) => recordOf(s.env, who.character).items.length;

test('a kit is used at any rank by the one who holds it: out of the record and gone from the service, no XP, the odds the piece’s, and a second use of it refused', async () => {
  const { s, who, provenance, use } = await kitHeld({ toAnother: true });
  assert.equal(s.xpOf(who), 0, 'no jeweler');
  const landed = await drawing([LANDS], () => use({ fails: 2 }));
  assert.equal(landed.status, 200, JSON.stringify(landed.body));
  assert.deepEqual(
    [landed.body.opened, landed.body.kit, landed.body.kept, landed.body.xp],
    [true, provenance, null, 0],
  );
  assert.ok(landed.body.mw && landed.body.realm.seq > 0);
  assert.equal(kitsIn(s, who), 0);
  assert.equal(s.product(provenance), undefined);
  assert.equal(s.xpOf(who), 0);
  assert.deepEqual(s.stores(who, 'gem:flawless-ruby'), [], 'its gem went into the socket’s try');
  // a copy of the kit back in the record is no kit the service knows
  layRecord(s.env, who.character, {
    ...recordOf(s.env, who.character),
    items: [{ templateIndex: 1938, group: 'UselessItems2', provenance }],
  });
  const copy = await use();
  assert.deepEqual([copy.status, copy.body.error], [404, 'prof-no-piece']);
  assert.equal(rows(s).length, 1);
});

test('a Lapidary’s kit gives its gem to the player whose try failed, with the wall of what it was bought with, and another jeweler’s gives none', async () => {
  for (const [how, origin] of [
    [{}, 'own'],
    [{ toAnother: true }, 'bought'],
    [{ origin: 'bought' }, 'bought'],
    [{ origin: 'loose' }, 'loose'],
    [{ origin: 'gold' }, 'loose'],
  ]) {
    const { s, who, kit, use } = await kitHeld(how);
    assert.equal(kit.gemBack, 'flawless-ruby');
    const failed = await drawing([FAILS], () => use());
    assert.deepEqual([failed.body.opened, failed.body.kept], [false, 'flawless-ruby']);
    assert.deepEqual(s.stores(who, 'gem:flawless-ruby'), [[origin, 1]], JSON.stringify(how));
    assert.deepEqual(
      failed.body.stores.map((store) => store.material),
      ['gem:flawless-ruby'],
    );
  }
  const plain = await kitHeld({ spec100: null });
  assert.equal(plain.kit.gemBack, undefined);
  const failed = await drawing([FAILS], () => plain.use());
  assert.equal(failed.body.kept, null);
  assert.deepEqual(plain.s.stores(plain.who, 'gem:flawless-ruby'), []);
});

test('a gem with no room in the Stores is not given back, and the try stands', async () => {
  const { s, who, use } = await kitHeld();
  s.give(who, 'gem:flawless-ruby', 'own', STORES_MAX);
  const failed = await drawing([FAILS], () => use());
  assert.deepEqual([failed.status, failed.body.opened, failed.body.kept], [200, false, null]);
  assert.deepEqual(s.stores(who, 'gem:flawless-ruby'), [['own', STORES_MAX]]);
});

test('a kit refused and still held: for another socket or other gear, with a gem beside it, one the record does not hold, one on the Market, no kit at all, and no word of where the record stands', async () => {
  const { s, who, provenance, use } = await kitHeld();
  for (const [ask, status, error] of [
    [{ nth: 2 }, 409, 'prof-socket-kit'],
    [{ gear: 'armour', nth: 1 }, 409, 'prof-socket-kit'],
    [{ gem: 'flawless-ruby' }, 400, 'prof-gems'],
    [{ kit: 'not-a-record' }, 400, 'bad-piece'],
    [{ kit: '00000000000000ff' }, 404, 'prof-no-piece'],
    [{ realm: null }, 400, 'realm-needed'],
  ]) {
    const asked = await use(ask);
    assert.deepEqual([asked.status, asked.body.error], [status, error], JSON.stringify(ask));
  }
  s.raw.prepare('UPDATE products SET listed = 1 WHERE provenance = ?').run(provenance);
  assert.equal((await use()).body.error, 'prof-piece-busy');
  assert.equal(kitsIn(s, who), 1, 'the record keeps it: no try, no kit out');
  s.raw.prepare('UPDATE products SET listed = 0 WHERE provenance = ?').run(provenance);
  layRecord(s.env, who.character, { ...recordOf(s.env, who.character), items: [] });
  assert.deepEqual([(await use()).status, (await use()).body.error], [409, 'prof-piece-gone']);
  assert.ok(s.product(provenance));
  assert.equal(rows(s).length, 0);
});

test('a kit asks no station fee, as a try by hand asks none', async () => {
  const { workStation } = await import('../../src/net/stationLaw.js');
  assert.equal(workStation('craft', { recipe: 'socket-kit-weapon:silver' }), null);
  assert.equal(workStation('craft', { recipe: 'ring:silver:set' }), 'jewel');
  assert.equal(recipeById('socket-kit-weapon:silver').rank, 10);
});
