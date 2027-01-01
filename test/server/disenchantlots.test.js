// @ts-check
// Many pieces disenchanted in one request (server-account/src/disenchant.js): all of them or none, each that cannot go
// named with its reason, and the lot paid exactly what its pieces pay one at a time. Driven through the real Worker over
// the real migrations.
import test from 'node:test';
import assert from 'node:assert/strict';

import { DISENCHANT_BODY_MAX } from '../../server-account/src/disenchant.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { ENCHANT_FEE, STORES_MAX, journeymanHoldXp, trackXpForRank, xpForRank } from '../../src/net/professionLaw.js';
import { recipeById } from '../../src/net/recipeLaw.js';
import { SPECIAL_GEMS } from '../../src/net/specialGemLaw.js';
import {
  DISENCHANT_MOST,
  OWN_STATION_FEE,
  VOUCHER_MAX,
  refusalTrue,
  voucherSig,
  voucherText,
} from '../../src/net/stationLaw.js';
import { newHeld } from '../../src/net/realm/heldClock.js';
import { setGemValue } from '../../src/systems/specialGems/setGems.js';
import { standService, T0 } from '../accountDb.mjs';
import { freshSave, layRecord, recordOf } from '../realmSeat.mjs';

const realNow = Date.now;
Date.now = () => T0 * 1000;
test.after(() => {
  Date.now = realNow;
});

const KEY = 'vault-key-for-the-lot-pins';
const WORK = '00000000000000a1';
/** 19 Essence and 285 experience each below rank 50, and a tier-1 ring that pays less from rank 40. */
const GOLD_RING = 'ring:gold:set';
const SILVER_RING = 'ring:silver:set';
/** A piece of its family has no enchantment to give. */
const DISH = 'stew:north';

let _rid = 0;
const rid = () => `lots-${String(++_rid).padStart(6, '0')}`;
let _piece = 0;
const provenance = () => (++_piece).toString(16).padStart(16, '0');

/** A piece as a record holds it. @param {{ id: string, recipe: string }} piece @param {object} [extra] */
const itemOf = ({ id, recipe }, extra = {}) => ({
  name: recipe,
  templateIndex: recipeById(recipe).templateIndex,
  recipe,
  provenance: id,
  ...extra,
});

/** The service, and what a test reads and lays there. @param {object} [settings] */
async function stand(settings = {}) {
  _resetVaultKey();
  const s = await standService({
    VAULT_KEY: KEY,
    PROFESSIONS_OPEN: 'on',
    MARKS_OPEN: 'on',
    BOARD_OPEN: 'on',
    ...settings,
  });
  const raw = s.env.DB._raw;
  /** A piece `who` made, in no record yet. @param {any} who @param {string} [recipe] @param {string | null} [boughtWith] */
  const made = (who, recipe = GOLD_RING, boughtWith = null) => {
    const id = provenance();
    const { templateIndex, material } = recipeById(recipe);
    raw
      .prepare(
        `INSERT INTO products (provenance, owner, char_id, maker, recipe, template, material, quality, seed, record, made_at, bought_with)
      VALUES (?, ?, ?, 'Mac', ?, ?, ?, 1, 7, 'x', 1, ?)`,
      )
      .run(id, who.id, who.character, recipe, templateIndex, material ?? 0, boughtWith);
    return { id, recipe };
  };
  /** Lays a record that holds `items`. @param {any} who @param {any[]} items @param {object} [extra] */
  const carry = (who, items, extra = {}) =>
    layRecord(s.env, who.character, freshSave({ name: who.handle, characterId: who.character, items, ...extra }));
  const track = (/** @type {any} */ who, /** @type {string} */ profession, /** @type {number} */ xp) =>
    raw
      .prepare(
        `INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)
      ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp`,
      )
      .run(who.id, who.character, profession, xp);
  const give = (/** @type {any} */ who, /** @type {number} */ qty) =>
    raw
      .prepare(
        "INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, 'essence:arcane', 'loose', ?)",
      )
      .run(who.id, who.character, qty);
  /** One request for some pieces. @param {any} who @param {readonly string[]} provenances @param {object} [extra] */
  const ask = (who, provenances, extra = {}) =>
    s.call(
      '/v1/prof/disenchant',
      { character: who.character, provenances, rid: rid(), realm: who.at(), ...extra },
      who.secret,
    );
  const rows = (/** @type {any} */ who) =>
    raw
      .prepare(
        'SELECT recipe, points, essence, kept, origin, xp FROM prof_disenchants WHERE player = ? ORDER BY at, rowid',
      )
      .all(who.id)
      .map((row) => ({ ...row }));
  /** All a disenchant moves. @param {any} who */
  const standing = (who) => ({
    stores: raw
      .prepare(
        "SELECT origin, qty FROM prof_stores WHERE player = ? AND material = 'essence:arcane' AND qty > 0 ORDER BY origin",
      )
      .all(who.id)
      .map(({ origin, qty }) => [origin, Number(qty)]),
    xp: Number(
      raw.prepare("SELECT xp FROM prof_tracks WHERE player = ? AND profession = 'enchanting'").get(who.id)?.xp ?? 0,
    ),
    products: Number(raw.prepare('SELECT COUNT(*) AS n FROM products WHERE owner = ?').get(who.id)?.n),
    pack: recordOf(s.env, who.character).items.map((/** @type {any} */ item) => item.provenance ?? item.name),
    seq: who.at().seq,
  });
  return { ...s, raw, made, carry, track, give, ask, rows, standing };
}

test('a lot pays exactly what its pieces pay one at a time: each row, each origin, the room the Stores have left and a rank that rises on the way (mutants: every piece at the first rank; the Stores room counted once)', async () => {
  const s = await stand();
  /** One player's pieces, a few short of rank 40, and Stores with room for some of their Essence. */
  const seat = async (/** @type {string} */ name) => {
    const who = await s.seated(name);
    const pieces = [
      s.made(who, SILVER_RING),
      s.made(who, GOLD_RING),
      s.made(who, SILVER_RING, 'marks'),
      s.made(who, SILVER_RING),
      s.made(who, GOLD_RING, 'gold'),
    ];
    s.carry(who, [{ name: 'Torch', templateIndex: 247 }, ...pieces.map((piece) => itemOf(piece))]);
    s.track(who, 'enchanting', xpForRank(40) - 200);
    s.give(who, STORES_MAX - 50);
    return { who, ids: pieces.map(({ id }) => id) };
  };
  const [lot, singles] = [await seat('Lot'), await seat('Single')];
  const all = await s.ask(lot.who, lot.ids);
  assert.equal(all.status, 200, JSON.stringify(all.body));
  for (const id of singles.ids) assert.equal((await s.ask(singles.who, [id])).status, 200);

  const [rows, one] = [s.rows(lot.who), s.rows(singles.who)];
  assert.deepEqual(rows, one, 'each piece as it would be on its own');
  assert.ok(new Set(rows.filter(({ recipe }) => recipe === SILVER_RING).map(({ xp }) => xp)).size > 1, 'the rank rose');
  assert.ok(
    rows.some(({ kept, essence }) => Number(kept) > 0 && Number(kept) < Number(essence)),
    'and the Stores filled',
  );
  const sum = (/** @type {string} */ what) => rows.reduce((total, row) => total + Number(row[what]), 0);
  const { seq, ...moved } = s.standing(lot.who);
  const { seq: seqOfOne, ...movedOne } = s.standing(singles.who);
  assert.deepEqual(moved, movedOne);
  assert.deepEqual([seq, seqOfOne], [2, 1 + singles.ids.length], 'one move of the record for the lot');
  assert.deepEqual(
    [all.body.count, all.body.essence, all.body.kept, all.body.xp, all.body.realm, all.body.track.xp],
    [5, sum('essence'), 50, sum('xp'), { seq: 2 }, moved.xp],
    'the answer is what the whole lot gave',
  );
  assert.equal(all.body.rows, undefined, 'and not its rows');
  assert.deepEqual(moved.pack, ['Torch']);
});

test("a lot under the crafter's limit takes what is left of it, piece after piece (mutants: each piece credited as if it were the first)", async () => {
  const s = await stand();
  const mac = await s.seated('Mac');
  for (const craft of ['smithing', 'outfitting', 'building']) s.track(mac, craft, trackXpForRank(craft, 55));
  const held = journeymanHoldXp('enchanting');
  s.track(mac, 'enchanting', held - 300);
  const pieces = [s.made(mac), s.made(mac), s.made(mac)];
  s.carry(
    mac,
    pieces.map((piece) => itemOf(piece)),
  );
  const answer = await s.ask(
    mac,
    pieces.map(({ id }) => id),
  );
  assert.equal(answer.status, 200, JSON.stringify(answer.body));
  assert.deepEqual(
    s.rows(mac).map(({ xp }) => Number(xp)),
    [285, 15, 0],
  );
  assert.deepEqual([answer.body.xp, s.standing(mac).xp], [300, held]);
});

test('a lot with pieces that cannot go moves nothing, and names every one of them with its reason; the rest go when asked for alone (mutants: the good pieces taken anyway)', async () => {
  const s = await stand();
  const [mac, ann] = [await s.seated('Mac'), await s.seated('Ann')];
  const [good, past, dish, hers] = [s.made(mac), s.made(mac), s.made(mac, DISH), s.made(ann)];
  const pieces = [good, past, dish, hers];
  s.carry(
    mac,
    pieces.map((piece) => itemOf(piece)),
  );
  assert.equal((await s.ask(mac, [past.id])).status, 200);
  s.carry(
    mac,
    pieces.map((piece) => itemOf(piece)),
  ); // a save that kept the piece past its lost answer
  const before = s.standing(mac);
  const never = provenance();

  const answer = await s.ask(mac, [good.id, past.id, never, hers.id, dish.id]);
  assert.equal(answer.status, 404);
  assert.deepEqual(answer.body, {
    error: 'prof-no-piece',
    why: 'disenchanted',
    refused: [
      { provenance: past.id, error: 'prof-no-piece', why: 'disenchanted' },
      { provenance: never, error: 'prof-no-piece' },
      { provenance: hers.id, error: 'prof-not-yours' },
      { provenance: dish.id, error: 'prof-no-essence' },
    ],
  });
  assert.deepEqual(s.standing(mac), before, 'nothing moved');
  assert.equal((await s.ask(mac, [good.id])).body.count, 1);
});

test('what the record does not hold loose is named, and so is a piece listed, on the road or standing in a home, with the record left where it stood (mutants: the busy pieces unnamed; the record moved)', async () => {
  const s = await stand();
  const mac = await s.seated('Mac');
  const [good, worn, sold, listed, sent, placed] = Array.from({ length: 6 }, () => s.made(mac));
  s.carry(mac, [itemOf(good), itemOf(worn, { equipSlot: 3 }), ...[listed, sent, placed].map((piece) => itemOf(piece))]);
  const before = s.standing(mac);
  const gone = await s.ask(mac, [good.id, worn.id, sold.id, listed.id]);
  assert.deepEqual([gone.status, gone.body.error], [409, 'prof-piece-gone']);
  assert.deepEqual(
    gone.body.refused.map((/** @type {any} */ one) => one.provenance),
    [worn.id, sold.id],
  );

  s.raw.prepare('UPDATE products SET listed = 1 WHERE provenance = ?').run(listed.id);
  s.raw
    .prepare(
      `INSERT INTO market_deliveries (id, player, char_id, provenance, wear, why, arrives_at, at)
    VALUES ('d1', ?, ?, ?, 1000, 'returned', 1, 1)`,
    )
    .run(mac.id, mac.character, sent.id);
  s.raw
    .prepare(
      `INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, entry, price, bought_at)
    VALUES (1, 2, ?, ?, 'Mac', 17, 'private', 9000, 1)`,
    )
    .run(mac.id, mac.character);
  s.raw
    .prepare(
      `INSERT INTO home_decor (map_id, building_key, id, model, place, placed_at, paid, yard, item)
    VALUES (1, 2, 'h1', 41000, '{}', 1, 0, 0, ?)`,
    )
    .run(JSON.stringify({ pv: placed.id }));
  const busy = await s.ask(mac, [listed.id, good.id, sent.id, placed.id]);
  assert.deepEqual([busy.status, busy.body.error], [409, 'prof-piece-busy'], JSON.stringify(busy.body));
  assert.deepEqual(
    busy.body.refused.map((/** @type {any} */ one) => one.provenance),
    [listed.id, sent.id, placed.id],
  );
  assert.deepEqual(s.standing(mac), before, 'nothing moved');
  assert.equal((await s.ask(mac, [good.id])).status, 200);
});

test('a piece the record may not give is named: a known copy, one held twice, one whose set gem has no record, one its home took in unproved', async () => {
  const s = await stand({ HANDOVER: 'on' });
  const mac = await s.seated('Mac');
  const uid = '00000000000000ee';
  const [good, copy, twice, gem, unproved] = Array.from({ length: 5 }, () => s.made(mac));
  const gemWord = setGemValue(SPECIAL_GEMS[0].id, provenance());
  const items = [
    itemOf(good),
    itemOf(copy),
    itemOf(twice),
    itemOf(gem, { sockets: [gemWord] }),
    itemOf(unproved, { uid }),
  ];
  const held = { ...newHeld(), pb: { un: [uid] } };
  s.carry(mac, items, { wagonItems: [itemOf(twice)], held });
  s.raw
    .prepare("INSERT INTO item_dupes (uid, char_id, at, kind) VALUES (?, ?, 1, 'claim')")
    .run(copy.id, mac.character);
  const named = async (/** @type {{ id: string }[]} */ pieces) => {
    const { body } = await s.ask(
      mac,
      pieces.map(({ id }) => id),
    );
    return [body.error, (body.refused ?? []).map((/** @type {any} */ one) => one.provenance)];
  };
  assert.deepEqual(await named([good, copy, twice]), ['piece-dupe', [copy.id, twice.id]]);
  assert.deepEqual(await named([good, gem]), ['prof-gem-new', [gem.id]]);
  assert.deepEqual(await named([good, unproved]), ['piece-unproved', [unproved.id]]);
  assert.deepEqual(await named([good]), [undefined, []]);
});

test('a request names a lot only with whole ids, each once, and no more than one request takes; an empty one is no lot', async () => {
  const s = await stand();
  const mac = await s.seated('Mac');
  const [a, b] = [s.made(mac), s.made(mac)];
  s.carry(mac, [itemOf(a), itemOf(b)]);
  const tooMany = Array.from({ length: DISENCHANT_MOST + 1 }, provenance);
  for (const ids of [[], [a.id, a.id], [a.id, 7], [a.id, 'not-a-piece'], tooMany]) {
    const answer = await s.ask(mac, /** @type {any} */ (ids));
    assert.deepEqual([answer.status, answer.body], [400, { error: 'bad-piece' }], `${ids.length}`);
  }
  assert.equal(s.standing(mac).products, 2);
});

test('a lot asked again under its id is answered what it gave, and nothing moves twice; a later lot of other pieces is its own', async () => {
  const s = await stand();
  const mac = await s.seated('Mac');
  const pieces = Array.from({ length: 12 }, () => s.made(mac));
  s.carry(
    mac,
    pieces.map((piece) => itemOf(piece)),
  );
  const ids = pieces.map(({ id }) => id);
  const id = rid();
  const first = await s.ask(mac, ids.slice(0, 11), { rid: id });
  const after = s.standing(mac);
  const again = await s.ask(mac, ids.slice(0, 11), { rid: id });
  const { realm, ...gave } = first.body;
  assert.deepEqual(again.body, { ...gave, repeat: true });
  assert.deepEqual(s.standing(mac), after);
  const last = await s.ask(mac, ids.slice(11));
  assert.deepEqual([last.body.count, last.body.essence, last.body.repeat], [1, 19, undefined]);
});

test('one voucher pays for a lot only when it holds a fee for each of its pieces; a wrong count is refused and given back (mutants: a voucher for one piece pays for many)', async () => {
  const s = await stand();
  const mac = await s.seated('Mac');
  const pieces = [s.made(mac), s.made(mac), s.made(mac)];
  s.carry(
    mac,
    pieces.map((piece) => itemOf(piece)),
  );
  const ids = pieces.map(({ id }) => id);
  const before = s.standing(mac);
  const voucher = async (/** @type {string} */ work, /** @type {number} */ gold) =>
    voucherText(
      work,
      'enchant',
      gold,
      /** @type {string} */ (await voucherSig(KEY, mac.character, work, 'enchant', gold)),
    );
  const wrong = [
    ['00000000000000b1', ENCHANT_FEE],
    ['00000000000000b2', 2 * ENCHANT_FEE],
    ['00000000000000b4', 4 * ENCHANT_FEE],
  ];
  for (const [work, gold] of /** @type {[string, number][]} */ (wrong)) {
    const answer = await s.ask(mac, ids, { v: await voucher(work, gold) });
    assert.deepEqual([answer.status, answer.body.error], [403, 'voucher'], `${gold} gold for three pieces`);
    assert.equal(await refusalTrue(KEY, mac.character, work, answer.body.rs), true, 'the home gives the fee back');
  }
  assert.deepEqual(s.standing(mac), before);

  // a lot refused for one of its pieces gives its whole fee back, and that voucher pays for nothing later
  const barred = await s.ask(mac, [...ids, provenance()], { v: await voucher(WORK, 4 * ENCHANT_FEE) });
  assert.equal(barred.body.refused.length, 1);
  assert.equal(await refusalTrue(KEY, mac.character, WORK, barred.body.rs), true);
  const made = (/** @type {string} */ work) =>
    Number(s.raw.prepare('SELECT made FROM station_vouchers WHERE w = ?').get(work)?.made);
  assert.equal(made(WORK), 0);
  const paid = await s.ask(mac, ids, { v: await voucher('00000000000000c1', 3 * ENCHANT_FEE) });
  assert.deepEqual([paid.status, paid.body.count, made('00000000000000c1')], [200, 3, 1], JSON.stringify(paid.body));
  // a station of the character's own asks nothing, however many the pieces
  const own = [s.made(mac), s.made(mac)];
  s.carry(
    mac,
    own.map((piece) => itemOf(piece)),
  );
  const free = await s.ask(
    mac,
    own.map(({ id }) => id),
    { v: await voucher('00000000000000c2', OWN_STATION_FEE) },
  );
  assert.deepEqual([free.status, free.body.count], [200, 2], JSON.stringify(free.body));
});

test("a fault of the database's own leaves the lot and its voucher unspent, so the same request asked again lands (mutants: the fault taken for a refusal)", async () => {
  const s = await stand();
  const mac = await s.seated('Mac');
  const pieces = [s.made(mac), s.made(mac)];
  s.carry(
    mac,
    pieces.map((piece) => itemOf(piece)),
  );
  const before = s.standing(mac);
  const objects = s.env.SAVES._map.size;
  const gold = 2 * ENCHANT_FEE;
  const v = voucherText(
    WORK,
    'enchant',
    gold,
    /** @type {string} */ (await voucherSig(KEY, mac.character, WORK, 'enchant', gold)),
  );
  const ask = { rid: rid(), v };
  const batch = s.env.DB.batch.bind(s.env.DB);
  s.env.DB.batch = async () => {
    throw new Error('D1_ERROR: the database is away');
  };
  const lost = await s
    .ask(
      mac,
      pieces.map(({ id }) => id),
      ask,
    )
    .finally(() => {
      s.env.DB.batch = batch;
    });
  assert.deepEqual([lost.status, lost.body.error, lost.body.rs], [500, 'server', undefined]);
  assert.deepEqual([s.standing(mac), s.env.SAVES._map.size], [before, objects], 'the save it wrote is dropped');
  const landed = await s.ask(
    mac,
    pieces.map(({ id }) => id),
    ask,
  );
  assert.deepEqual([landed.status, landed.body.count], [200, 2], JSON.stringify(landed.body));
});

test('a voucher an earlier ask burnt pays for no later lot, and says so', async () => {
  const s = await stand();
  const mac = await s.seated('Mac');
  const piece = s.made(mac);
  s.carry(mac, [itemOf(piece)]);
  const v = voucherText(
    WORK,
    'enchant',
    ENCHANT_FEE,
    /** @type {string} */ (await voucherSig(KEY, mac.character, WORK, 'enchant', ENCHANT_FEE)),
  );
  s.raw.prepare('UPDATE products SET listed = 1 WHERE provenance = ?').run(piece.id);
  assert.equal((await s.ask(mac, [piece.id], { v })).body.error, 'prof-piece-busy');
  s.raw.prepare('UPDATE products SET listed = 0 WHERE provenance = ?').run(piece.id);
  const later = await s.ask(mac, [piece.id], { v });
  assert.deepEqual([later.status, later.body.error, typeof later.body.rs], [409, 'voucher-used', 'string']);
  assert.equal(s.standing(mac).products, 1);
});

test('the most pieces one request takes: it fits the route, and the work of the database does not grow with them (mutants: the plain body limit)', async () => {
  const s = await stand();
  const mac = await s.seated('Mac');
  const pieces = Array.from({ length: DISENCHANT_MOST }, () => s.made(mac));
  s.carry(
    mac,
    pieces.map((piece) => itemOf(piece)),
  );
  const ids = pieces.map(({ id }) => id);
  const body = { character: mac.character, provenances: ids, rid: 'r'.repeat(64), v: 'v'.repeat(VOUCHER_MAX) };
  const bytes = JSON.stringify({ ...body, realm: mac.at(), free: [-(2 ** 31), 2 ** 32 - 1] }).length;
  assert.ok(bytes <= DISENCHANT_BODY_MAX, `${bytes} bytes in ${DISENCHANT_BODY_MAX}`);

  let statements = 0;
  const batch = s.env.DB.batch.bind(s.env.DB);
  s.env.DB.batch = (/** @type {any[]} */ list) => {
    statements += list.length;
    return batch(list);
  };
  const answer = await s.ask(mac, ids);
  assert.equal(answer.status, 200, JSON.stringify(answer.body).slice(0, 300));
  assert.ok(statements > 0 && statements < 40, `${statements} statements`);
  const { products, pack, seq } = s.standing(mac);
  assert.deepEqual([answer.body.count, products, pack, seq], [DISENCHANT_MOST, 0, [], 2]);
  assert.equal(answer.body.essence, 19 * DISENCHANT_MOST);
});
