// A Profession Scroll read at the account service (server-account/src/profScroll.js): the home's voucher takes one
// craft above Journeyman back to rank 50 and spends itself in the reset's own batch, so one scroll makes one read. A
// refused read is written unmade and answered with the service's signed refusal, on which the home gives the scroll
// back. The rank-100 choice goes with the ranks, and a Firmament the lower Craft points no longer pay for is cleared.
// Driven through the real Worker over the real migrations.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';
import { CRAFTS_ABOVE_JOURNEYMAN, JOURNEYMAN_RANK, craftXpCap, rankOfXp, trackXpForRank, xpForRank } from '../../src/net/professionLaw.js';
import { firmCostOf, packTree, pathTo } from '../../src/net/firmament/firmamentLaw.js';
import { scrollRefusalTrue, scrollVoucherSig, scrollVoucherText } from '../../src/net/scrollVoucher.js';

const KEY = 'vault-key-for-the-scroll-pins';
const W1 = '00000000000000a1';
const W2 = '00000000000000b2';
const W3 = '00000000000000c3';
const RESET_XP = xpForRank(JOURNEYMAN_RANK);

/** Mac with his tracks at `ranks` (`{ smithing: 100 }`), the crafts in `places` specialized in, and `more` columns laid on Smithing's row. */
async function stood({ ranks = { smithing: 100, building: 60 }, places = [], more = {}, env = {} } = {}) {
  _resetVaultKey();
  const S = await standService({ VAULT_KEY: KEY, PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', ...env });
  const raw = S.env.DB._raw;
  const mac = await S.seated('Mac', { save: freshSave({ name: 'Mac', level: 9 }) });
  for (const [profession, rank] of Object.entries(ranks))
    raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(mac.id, mac.character, profession, xpForRank(rank));
  for (const profession of places)
    raw.prepare('INSERT INTO prof_places (player, char_id, profession, at) VALUES (?, ?, ?, 1)').run(mac.id, mac.character, profession);
  for (const [column, value] of Object.entries(more))
    raw.prepare(`UPDATE prof_tracks SET ${column} = ? WHERE player = ? AND char_id = ? AND profession = 'smithing'`).run(value, mac.id, mac.character);
  const voucher = async (w, ci = mac.character) => scrollVoucherText(w, /** @type {string} */ (await scrollVoucherSig(KEY, ci, w)));
  const read = (profession, v) => S.call('/v1/prof/scroll', { character: mac.character, profession, v }, mac.secret);
  const track = (profession = 'smithing') => raw.prepare('SELECT * FROM prof_tracks WHERE player = ? AND char_id = ? AND profession = ?').get(mac.id, mac.character, profession);
  const row = (w) => {
    const r = raw.prepare('SELECT profession, made FROM prof_scroll_reads WHERE char_id = ? AND w = ?').get(mac.character, w);
    return r ? { profession: r.profession, made: Number(r.made) } : undefined;
  };
  const ranksNow = () =>
    Object.fromEntries(raw.prepare('SELECT profession, xp FROM prof_tracks WHERE player = ? AND char_id = ?').all(mac.id, mac.character).map((r) => [r.profession, rankOfXp(Number(r.xp))]));
  const placesNow = () => raw.prepare('SELECT profession FROM prof_places WHERE player = ? AND char_id = ? ORDER BY profession').all(mac.id, mac.character).map((r) => r.profession);
  return { S, raw, mac, voucher, read, track, row, ranksNow, placesNow };
}

test('prof scroll service: the state says the service reads scroll vouchers, and not with no vault key', async () => {
  const { S, mac } = await stood();
  assert.equal((await S.call('/v1/prof/state', { character: mac.character }, mac.secret)).body.scrolls, 1);
  delete S.env.VAULT_KEY;
  assert.equal((await S.call('/v1/prof/state', { character: mac.character }, mac.secret)).body.scrolls, 0);
});

test('prof scroll service: a read takes the craft back to rank 50, clears its rank-100 choice, and frees a place under the limit (mutants: reset not made; rank-100 choice kept)', async () => {
  const t = await stood({ ranks: { smithing: 100, building: 60, enchanting: 55, outfitting: 50 }, more: { spec50: 'a50', spec100: 'b100', spec100_at: 5, free_respec: 3 } });
  const held = { ...t.ranksNow(), outfitting: 51 };
  assert.equal(craftXpCap('outfitting', held), xpForRank(JOURNEYMAN_RANK + 1) - 1, 'a fourth craft is held below 51');
  const r = await t.read('smithing', await t.voucher(W1));
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual([r.body.track.rank, r.body.track.xp], [JOURNEYMAN_RANK, RESET_XP]);
  const tr = t.track();
  assert.deepEqual([Number(tr.xp), tr.spec50, tr.spec100, tr.spec100_at, Number(tr.free_respec)], [RESET_XP, 'a50', null, null, 1], 'rank 50\'s choice and its free change stay');
  assert.deepEqual(t.row(W1), { profession: 'smithing', made: 1 });
  const after = { ...t.ranksNow(), outfitting: 51 };
  assert.ok(craftXpCap('outfitting', after) > xpForRank(JOURNEYMAN_RANK + 1), `with two crafts past ${JOURNEYMAN_RANK} of ${CRAFTS_ABOVE_JOURNEYMAN}, a third may pass`);
});

test('prof scroll service: Alchemy goes back to its own rank 50, on its own curve (mutants: the shared curve read)', async () => {
  const t = await stood({ ranks: { smithing: 60 } });
  t.raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(t.mac.id, t.mac.character, 'alchemy', trackXpForRank('alchemy', 80));
  const r = await t.read('alchemy', await t.voucher(W1));
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual([r.body.track.rank, Number(t.track('alchemy').xp)], [JOURNEYMAN_RANK, trackXpForRank('alchemy', JOURNEYMAN_RANK)]);
});

test('prof scroll service: Jewelcrafting is read as a craft of its own, and Smithing keeps its rank (mutants: its row read as Smithing\'s)', async () => {
  const t = await stood({ ranks: { smithing: 100, jewelcrafting: 80 } });
  const r = await t.read('jewelcrafting', await t.voucher(W1));
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual(t.ranksNow(), { smithing: 100, jewelcrafting: JOURNEYMAN_RANK });
  assert.deepEqual(t.row(W1), { profession: 'jewelcrafting', made: 1 });
});

test('prof scroll service: a read asked again answers as made and moves nothing; its voucher on another craft is used (mutants: voucher used twice)', async () => {
  const t = await stood();
  const v = await t.voucher(W1);
  assert.equal((await t.read('smithing', v)).status, 200);
  t.raw.prepare("UPDATE prof_tracks SET xp = ? WHERE player = ? AND profession = 'smithing'").run(xpForRank(70), t.mac.id);
  const again = await t.read('smithing', v);
  assert.equal(again.status, 200, JSON.stringify(again.body));
  assert.equal(again.body.repeat, true);
  assert.equal(Number(t.track().xp), xpForRank(70), 'the read was not made twice');
  const other = await t.read('building', v);
  assert.equal(other.body.error, 'prof-scroll-used');
  assert.equal(other.body.rs, undefined, 'a scroll a read was made on is never given back');
  assert.equal(Number(t.track('building').xp), xpForRank(60));
});

test('prof scroll service: a voucher not the home\'s, or another character\'s, makes nothing (mutants: voucher unchecked)', async () => {
  const t = await stood();
  assert.equal((await t.read('smithing', `${W1}.${'ab'.repeat(32)}`)).body.error, 'prof-scroll-voucher');
  assert.equal((await t.read('smithing', await t.voucher(W1, 'char-someone-else'))).body.error, 'prof-scroll-voucher');
  assert.equal((await t.read('smithing', 'nonsense')).body.error, 'prof-scroll-voucher');
  assert.equal(Number(t.track().xp), xpForRank(100));
  assert.equal(t.row(W1), undefined);
});

test('prof scroll service: a craft at 50 or below, or a gathering track, is refused with the signed refusal, and the voucher pays for nothing later (mutants: rank unchecked; gathering read)', async () => {
  const t = await stood({ ranks: { smithing: 100, building: 50, mining: 90 } });
  const low = await t.read('building', await t.voucher(W1));
  assert.equal(low.body.error, 'prof-scroll-rank');
  assert.equal(await scrollRefusalTrue(KEY, t.mac.character, W1, low.body.rs), true, 'the home can give the scroll back on it');
  assert.deepEqual(t.row(W1), { profession: 'building', made: 0 });
  const gather = await t.read('mining', await t.voucher(W2));
  assert.equal(gather.body.error, 'prof-scroll-craft');
  assert.equal(await scrollRefusalTrue(KEY, t.mac.character, W2, gather.body.rs), true);
  assert.equal(Number(t.track('mining').xp), xpForRank(90));
  // the refused voucher on a craft that could be read: still refused, with its refusal again
  const later = await t.read('smithing', await t.voucher(W1));
  assert.equal(later.body.error, 'prof-scroll-used');
  assert.equal(await scrollRefusalTrue(KEY, t.mac.character, W1, later.body.rs), true);
  assert.equal(Number(t.track().xp), xpForRank(100));
  // a refusal is the service's word for that read alone
  assert.equal(await scrollRefusalTrue(KEY, t.mac.character, W3, low.body.rs), false);
});

/** A tree of the life ring alone, walked from the Wayfarer's start, and what it costs. */
function lifeTree() {
  const tree = { start: 'wr.start', keys: /** @type {string[]} */ ([]) };
  tree.keys.push(...pathTo(tree, 'wr.l2.1'));
  return { tree, cost: firmCostOf(tree.keys).life };
}

test('prof scroll service: a Firmament the lower Craft points still pay for is kept, and one they no longer pay for is cleared (mutants: tree never cleared; tree always cleared)', async () => {
  const { tree, cost } = lifeTree();
  // Craft points are a rank sum over 8: Smithing 60 and Mining `rest` pay exactly `cost` before, and fall short after
  const rest = cost * 8 - 60;
  const short = await stood({ ranks: { smithing: 60, mining: rest }, env: { FIRMAMENT_OPEN: 'on' } });
  short.raw.prepare('INSERT INTO firmament (player, char_id, tree, updated_at) VALUES (?, ?, ?, 1)').run(short.mac.id, short.mac.character, packTree(tree));
  const cleared = await short.read('smithing', await short.voucher(W1));
  assert.equal(cleared.status, 200, JSON.stringify(cleared.body));
  assert.equal(cleared.body.firmament, 'cleared');
  assert.equal(short.raw.prepare('SELECT tree FROM firmament WHERE player = ?').get(short.mac.id).tree, '');
  const room = await stood({ ranks: { smithing: 60, mining: rest + 30 }, env: { FIRMAMENT_OPEN: 'on' } });
  room.raw.prepare('INSERT INTO firmament (player, char_id, tree, updated_at) VALUES (?, ?, ?, 1)').run(room.mac.id, room.mac.character, packTree(tree));
  const kept = await room.read('smithing', await room.voucher(W1));
  assert.equal(kept.status, 200, JSON.stringify(kept.body));
  assert.equal(kept.body.firmament, undefined);
  assert.equal(room.raw.prepare('SELECT tree FROM firmament WHERE player = ?').get(room.mac.id).tree, packTree(tree));
});

test('prof scroll service: a craft that fell to 50 before the batch is not reset again, and the read is not made (mutants: the reset unguarded)', async () => {
  const t = await stood();
  const v = await t.voucher(W1);
  // the track falls under the guard between the read's decision and its batch: the batch's own rows refuse it
  const real = t.S.env.DB.batch.bind(t.S.env.DB);
  let once = true;
  t.S.env.DB.batch = async (/** @type {any[]} */ steps) => {
    if (once) {
      once = false;
      t.raw.prepare("UPDATE prof_tracks SET xp = ? WHERE player = ? AND profession = 'smithing'").run(xpForRank(40), t.mac.id);
    }
    return real(steps);
  };
  const r = await t.read('smithing', v);
  assert.equal(r.body.error, 'prof-scroll-rank', JSON.stringify(r.body));
  assert.equal(Number(t.track().xp), xpForRank(40));
  assert.deepEqual(t.row(W1), { profession: 'smithing', made: 0 });
});

test('prof scroll service: a read gives up a craft\'s place - one specialized in at rank 50 keeps its XP and loses the place, one past 50 is reset and loses it too; with the place gone a second scroll is refused (mutants: the place kept)', async () => {
  const t = await stood({ ranks: { smithing: 50, building: 60, outfitting: 70 }, places: ['smithing', 'outfitting'] });
  const at50 = await t.read('smithing', await t.voucher(W1));
  assert.equal(at50.status, 200, JSON.stringify(at50.body));
  assert.deepEqual([Number(t.track().xp), at50.body.track.pastJourneyman], [RESET_XP, undefined]);
  assert.deepEqual(t.placesNow(), ['outfitting']);
  const past = await t.read('outfitting', await t.voucher(W2));
  assert.equal(past.status, 200, JSON.stringify(past.body));
  assert.equal(Number(t.track('outfitting').xp), RESET_XP);
  assert.deepEqual(t.placesNow(), []);
  const again = await t.read('smithing', await t.voucher(W3));
  assert.equal(again.body.error, 'prof-scroll-rank');
});

test('prof scroll service: a place given up between the read\'s decision and its batch is not given up twice, and the read is not made (mutants: the place read before the batch)', async () => {
  const t = await stood({ ranks: { smithing: 50, building: 60 }, places: ['smithing'] });
  const v = await t.voucher(W1);
  const real = t.S.env.DB.batch.bind(t.S.env.DB);
  let once = true;
  t.S.env.DB.batch = async (/** @type {any[]} */ steps) => {
    if (once) {
      once = false;
      t.raw.prepare("DELETE FROM prof_places WHERE player = ? AND profession = 'smithing'").run(t.mac.id);
    }
    return real(steps);
  };
  const r = await t.read('smithing', v);
  assert.equal(r.body.error, 'prof-scroll-rank', JSON.stringify(r.body));
  assert.deepEqual(t.row(W1), { profession: 'smithing', made: 0 }, 'the scroll comes back on its refusal');
});
