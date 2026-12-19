// @ts-check
// The game server holds a take to what the character can carry (src/systems/loot/lootCarry.js, game-server/src/
// lootCarry.js). A seat on its record's sheet is weighed: its pack and purse, what the room granted since the read,
// under its strength's limit and its wagon's free room. A take past that is cut, or refused for its weight, told to its
// page, and the record is read again a moment later. A seat on no record's sheet is not weighed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsLoot } from '../../src/net/gsWire.js';
import { carryRoom, wagonRoomKg, LOOT_CARRY_WHY } from '../../src/systems/loot/lootCarry.js';
import { goldStack, weightInGPUnits, totalWeight, pieceKg } from '../../src/systems/inventory.js';
import { entityMaxEncumbrance } from '../../src/combat/formulas.js';
import { newWagonItem, SMALL_CART_KG } from '../../src/systems/wagon/wagonKinds.js';
import { LootCarry, LOOT_CARRY_REREAD_MS } from '../../game-server/src/lootCarry.js';
import { LOOT_REFUSALS } from '../../game-server/src/loot.js';
import { stockSheet } from '../../game-server/src/character.js';
import * as RL from '../../src/systems/roomLoot.js';
import { skip, PARITY, seatAt, roomFoes, kill, take, takeBonus, claimOf } from './gsLootSeats.mjs';

/** A character's sheet at `strength`, its pack and purse empty: 75 kg at 50. */
const sheetOf = (strength = 50) => ({ items: [], wagonItems: [], goldPieces: 0, stats: { strength } });
/** The most gold pieces the sheet's pack can hold, empty. @param {any} sheet */
const packCoins = (sheet) => weightInGPUnits(entityMaxEncumbrance(sheet));
/** A seat on its record's sheet `sheet`, whose reads of its record are counted. @param {any} sheet */
function recordSeat(sheet, pos = [0, 0, 0]) {
  const seat = /** @type {any} */ (seatAt(pos, { renown: 45, sheet }));
  seat.sheetFrom = 'record';
  seat.reads = 0;
  seat.rereadRecord = () => {
    seat.reads += 1;
    return Promise.resolve(false);
  };
  return seat;
}

test('carry law: a take lands as far as the pack and the wagon\'s free room hold, after what was granted since the read', () => {
  const sheet = sheetOf();
  const coin = goldStack(1);
  const most = packCoins(sheet);
  assert.equal(most, 30000, 'strength 50 carries 75 kg, a coin weighs 0.0025 kg');
  assert.equal(carryRoom(sheet, coin, 10, 0), 10, 'all of a take that fits');
  assert.equal(carryRoom(sheet, coin, most + 5, 0), most, 'cut to the limit');
  sheet.goldPieces = most - 40;
  assert.equal(carryRoom(sheet, coin, 100, 0), 40, 'the purse weighs');
  assert.equal(carryRoom(sheet, coin, 100, 0.05), 20, 'and what was granted since the read');
  assert.equal(carryRoom(sheet, coin, 100, 1), 0, 'never fewer than none');
  assert.equal(wagonRoomKg(sheet), 0, 'no wagon, no room');
  sheet.items.push(newWagonItem('cart'));
  const wagonKg = totalWeight(sheet.items);
  assert.equal(wagonRoomKg(sheet), SMALL_CART_KG, 'a wagon\'s capacity, all free');
  sheet.wagonItems.push(goldStack(400));
  assert.equal(wagonRoomKg(sheet), SMALL_CART_KG - 1, 'past what it holds');
  const room = carryRoom(sheet, coin, Infinity, 0);
  assert.equal(room, weightInGPUnits(SMALL_CART_KG - 1) + 40 - weightInGPUnits(wagonKg), 'the pack and the wagon are one room');
});

test('carry ledger: a seat on its record is weighed with its grants until its sheet is read again; a seat on none is not', () => {
  const carry = new LootCarry();
  const coin = goldStack(1);
  const sheet = sheetOf();
  sheet.goldPieces = packCoins(sheet) - 100;
  const seat = recordSeat(sheet);
  assert.equal(carry.room(seat, coin, 500), 100);
  carry.took(seat, coin, 60);
  assert.equal(carry.room(seat, coin, 500), 40, 'a grant weighs on the next take');
  carry.took(seat, coin, 40);
  assert.equal(carry.room(seat, coin, 500), 0);
  seat.sheet = { ...sheet, goldPieces: packCoins(sheet) - 50 };
  assert.equal(carry.room(seat, coin, 500), 50, 'a new sheet holds what was granted: none counted twice');
  const stock = { ...seat, sheetFrom: 'claim' };
  carry.took(stock, coin, 1e6);
  assert.equal(carry.room(stock, coin, 1e6), 1e6, 'a seat on no record is not weighed');
  assert.equal(carry.room({ sheetFrom: 'record', sheet: null }, coin, 7), 7, 'nor one with no sheet');
  assert.equal(pieceKg(coin, 400), 1, 'a purse weighs by its coins (guard)');
});

test(`carry ledger: a refusal reads the seat's record again ${LOOT_CARRY_REREAD_MS} ms later, once at a time, never for a seat that left`, async () => {
  const carry = new LootCarry();
  const seat = recordSeat(sheetOf());
  assert.equal(carry.refused({ sheetFrom: 'record', sheet: sheetOf() }, 0), false, 'a seat that cannot read sets none');
  assert.equal(carry.refused(seat, 1000), true);
  assert.equal(carry.refused(seat, 1500), false, 'one read waits at a time');
  assert.equal(carry.due(1000 + LOOT_CARRY_REREAD_MS - 1), 0, 'not yet');
  assert.equal(carry.due(1000 + LOOT_CARRY_REREAD_MS), 1);
  assert.equal(seat.reads, 1);
  assert.equal(carry.rereads.size, 0);
  assert.equal(carry.refused(seat, 5000), true, 'a later refusal reads again');
  seat.left = true;
  assert.equal(carry.due(Infinity), 0, 'a seat that left reads nothing');
  assert.equal(seat.reads, 1);
  const throwing = recordSeat(sheetOf());
  throwing.rereadRecord = () => {
    throw new Error('store down');
  };
  const failing = recordSeat(sheetOf());
  failing.rereadRecord = () => Promise.reject(new Error('store down'));
  carry.refused(throwing, 0);
  carry.refused(failing, 0);
  assert.equal(carry.due(Infinity), 2, 'a read that throws or fails is asked and let go');
  await new Promise((resolve) => setImmediate(resolve));
});

test('carry in the room: a full pack is refused for its weight and told so, the record read again; a pack with room is cut to it, and each grant weighs on the next take', { skip }, async () => {
  assert.ok(LOOT_REFUSALS.includes(LOOT_CARRY_WHY), 'a refusal the leave line counts');
  const { foes, clock } = await roomFoes(PARITY);
  const sheet = stockSheet();
  const limitCoins = packCoins(sheet) - weightInGPUnits(totalWeight(sheet.items ?? []));
  sheet.goldPieces = limitCoins;
  const seat = recordSeat(sheet);
  foes.loot.players = new Map([[seat.account, seat]]);
  for (const [i] of foes.foes.entries()) kill(foes, i, seat);
  // a pile whose first place is gold, and a bonus of the seat's own
  const pile = [...foes.loot.boxes.keys()].find((k) => k.startsWith('loot:') && RL.pieceCount(foes.loot._base(foes.loot.boxes.get(k)).items[0]) > 2);
  assert.ok(pile, 'a pile with a stack (guard)');
  const box = foes.loot.boxes.get(pile);
  seat.shadow.motor.pos = [...box.holder.pos];
  foes.loot.claim(seat, claimOf(foes, pile));
  const base = foes.loot._base(box);
  const full = RL.pieceCount(base.items[0]);
  const unitKg = pieceKg(base.items[0], 1);
  assert.ok(unitKg > 0, 'the stack weighs (guard)');
  // full: every place that weighs refused, the reason said, the record read a moment later
  const weighs = (/** @type {number} */ p) => weightInGPUnits(pieceKg(base.items[p], 1)) > 0;
  assert.ok(base.items.some((piece, p) => piece && !weighs(p)), 'a piece that weighs nothing (guard)');
  const all = base.items.map((piece, p) => take(seat, p, RL.pieceCount(piece)));
  const heavy = all.filter((claim) => weighs(claim.p));
  const refused = foes.loot.claim(seat, claimOf(foes, pile, { q: all }));
  assert.deepEqual(refused, all.map((claim) => [claim.id, weighs(claim.p) ? 0 : claim.n]), 'nothing that weighs lands in a full pack; what weighs nothing always does');
  assert.equal(foes.loot.refused[LOOT_CARRY_WHY], heavy.length);
  foes.loot.flush(foes.loot.players);
  const said = seat.sent.flatMap((frame) => readGsLoot(frame)?.n ?? []);
  assert.deepEqual(said.filter(([, why]) => why === LOOT_CARRY_WHY).map(([id]) => id), heavy.map((claim) => claim.id), 'each refusal told to the page');
  assert.equal(seat.reads, 0);
  clock.t += LOOT_CARRY_REREAD_MS;
  foes.loot.flush(foes.loot.players);
  assert.equal(seat.reads, 1, 'the record read again');
  // the read finds a lighter pack: room for two of the stack
  seat.sheet = Object.assign(Object.create(Object.getPrototypeOf(sheet)), sheet, { goldPieces: limitCoins - 2 * weightInGPUnits(unitKg) });
  const most = take(seat, 0, full);
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, pile, { q: [most] })), [[most.id, 2]], 'cut to what it can carry');
  const more = take(seat, 0, 1);
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, pile, { q: [more] })), [[more.id, 0]], 'the grant weighs on the next take');
  // a bonus of the seat's own is held to the same law
  let owned = null;
  for (const [canon, bonusBox] of foes.loot.boxes) {
    seat.shadow.motor.pos = [...bonusBox.holder.pos];
    foes.loot.claim(seat, claimOf(foes, canon));
    const pieces = bonusBox.bonus.get(seat.ci)?.pieces ?? [];
    const bp = pieces.findIndex((piece) => weightInGPUnits(pieceKg(piece, 1)) > 0);
    if (bp >= 0) {
      owned = { canon, pieces, bp };
      break;
    }
  }
  assert.ok(owned, 'a bonus piece that weighs (guard)');
  const ask = takeBonus(seat, owned.bp, owned.pieces, RL.pieceCount(owned.pieces[owned.bp]));
  const before = foes.loot.refused[LOOT_CARRY_WHY];
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, owned.canon, { bq: [ask] })), [[ask.id, 0]], 'a bonus piece past the limit');
  assert.equal(foes.loot.refused[LOOT_CARRY_WHY], before + 1);
});
