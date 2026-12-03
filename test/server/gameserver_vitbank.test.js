// GS_VIT_BANK=off (game-server/src/seatVitals.js BANK_MODES): a count keeps no bank no cause filled, so its credit pays
// only a rise a cause the server knows explains. A page that writes its own health or magicka back up after a loss is
// cut to the count, as an honest twin with the same loss stands; a round's heal, a potion the record holds and a rest
// the server saw still pay. Under `on`, the bank of a quarter of the most pays any rise and refills at a steady rate.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RoomVitals, VIT_PVE, BANK_MODES } from '../../game-server/src/seatVitals.js';
import { bankFromEnv } from '../../game-server/src/gameServer.js';
import { stockSheet } from '../../game-server/src/character.js';
import { DECLARE, potionHealAt, PVP_VITALS } from '../../src/net/wild/pvpVitals.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { SPAWNER_ARMS } from '../../src/systems/encounters.js';

/** A room counting under `mode` with the bank `bank`, and a foe beside the origin: no rest pays there. */
function roomOf({ mode = 'enforce', bank = 'off', calm = false } = {}) {
  const lines = [];
  const foes = calm ? [] : [{ dead: false, ai: { isHostile: true, feet: [1, 0, 0] } }];
  const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes, rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode, bank });
  return { room, vitals: room.vitals, lines };
}
/** A seat on its record: 400 health, 300 magicka, at the origin. */
function seatOf({ ci = 'r1', items = [] } = {}) {
  const sheet = Object.assign(stockSheet(), { level: 5, maxHealth: 400, health: 400, maxMagicka: 300, magicka: 300, items });
  const sent = [];
  return { account: `acct-${ci}`, ci, name: ci, rid: `relay-${ci}`, sheet, sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
}
const vit = (n, w, h, extra = {}) => ({ n, w, h, hm: 400, m: null, mm: null, f: null, fm: null, u: [], g: [], ...extra });
const cuts = (seat) => seat.sent.filter((f) => f.t === 'vit' && f.c).reduce((a, f) => a + f.c, 0);
const bottle = (name, n = 1) => ({ group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle, stackCount: n, potionRecipeKey: potionRecipeKey(POTION_RECIPES.find((r) => r.name === name).ingredients) });

/** A page that falls to 100 and then writes its health back to full each report for 30 s, beside a twin that falls
 *  as far and writes nothing; answers both counts. */
function writes(bank) {
  const { vitals } = roomOf({ bank });
  const [cheat, twin] = [seatOf({ ci: 'cheat' }), seatOf({ ci: 'twin' })];
  for (const s of [cheat, twin]) vitals.join(s, { vt: true, signed: 5 }, 0);
  let n = 0;
  for (const s of [cheat, twin]) vitals.report(s, vit(++n, 0, 100), 1000);
  for (let t = 1250; t <= 31_000; t += 250) {
    vitals.report(cheat, vit(++n, cheat.sent.filter((f) => f.t === 'vit').length, 400), t);
    vitals.report(twin, vit(++n, 0, 100), t);
  }
  return [cheat.vitals.hp, twin.vitals.hp, cheat];
}

test('vit bank: GS_VIT_BANK reads on unless told off, and stops the start on another word', () => {
  assert.deepEqual(BANK_MODES, ['on', 'off']);
  assert.deepEqual([bankFromEnv(undefined), bankFromEnv(''), bankFromEnv('on'), bankFromEnv('off')], ['on', 'on', 'on', 'off']);
  assert.throws(() => bankFromEnv('none'), /GS_VIT_BANK/);
  assert.deepEqual([roomOf({ bank: 'on' }).vitals.bankShare, roomOf().vitals.bankShare], [VIT_PVE.bank, 0]);
});

test('vit bank: a page that writes its health full after a fall is cut to its honest twin’s count with no bank; the bank pays it a quarter and its refill (mutants: the bank share, its refill)', () => {
  const [cheat, twin, seat] = writes('off');
  assert.equal(twin, 100, 'the twin fell to 100 and nothing raised it');
  assert.equal(cheat, twin, 'no cause the server knows raised the writer');
  assert.ok(cuts(seat) >= 300, `each write is cut: ${cuts(seat)}`);
  const [banked, twin2] = writes('on');
  assert.ok(banked >= twin2 + 400 * VIT_PVE.bank, `the bank paid ${banked - twin2}`);
});

test('vit bank: with no bank a count joins with no credit, and a stand at full banks no round heal for later (mutants: the join’s credit, the lack)', () => {
  const { vitals } = roomOf();
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  assert.equal(seat.vitals.credit, 0);
  // a Regenerate the server rolled, running a minute while the count stands full: its page heals nothing then
  Object.assign(seat.vitals, { regenTo: 60_000, regenPerS: 5 });
  vitals.report(seat, vit(1, 0, 400), 59_000);
  assert.equal(seat.vitals.credit, 0, 'nothing banked while full');
  vitals.report(seat, vit(2, 0, 200), 59_100);
  vitals.report(seat, vit(3, 0, 400), 59_350);
  assert.ok(seat.vitals.hp < 210, `only the quarter second of Regenerate since the fall pays: ${seat.vitals.hp}`);
  // under `on` the same minute banks what the Regenerate gave
  const on = roomOf({ bank: 'on' });
  const s2 = seatOf();
  on.vitals.join(s2, { vt: true, signed: 5 }, 0);
  Object.assign(s2.vitals, { regenTo: 60_000, regenPerS: 5 });
  on.vitals.report(s2, vit(1, 0, 400), 59_000);
  assert.ok(s2.vitals.credit > 200, `the bank kept ${s2.vitals.credit}`);
});

test('vit bank: with no bank a cause the server knows still pays - a running Regenerate after the fall, a potion the record holds, a rest it saw (mutants: the lack)', () => {
  const { vitals } = roomOf();
  const seat = seatOf({ items: [bottle('healing', 1)] });
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 100), 1000);
  Object.assign(seat.vitals, { regenTo: 11_000, regenPerS: 5 });
  // the page's Regenerate heals 5 a second for ten seconds
  let n = 1;
  for (let t = 1250; t <= 11_000; t += 250) vitals.report(seat, vit(++n, 0, 100 + ((t - 1000) / 1000) * 5), t);
  assert.ok(seat.vitals.hp >= 149, `the Regenerate's 50 kept: ${seat.vitals.hp}`);
  assert.equal(cuts(seat), 0);
  const was = seat.vitals.hp;
  vitals.report(seat, vit(++n, 0, was + potionHealAt(5), { u: [DECLARE.hpPotion] }), 12_000);
  assert.equal(seat.vitals.hp, was + potionHealAt(5), 'the potion the record holds');
  const rest = roomOf({ calm: true });
  const r = seatOf();
  rest.vitals.join(r, { vt: true, signed: 5 }, 0);
  rest.vitals.report(r, vit(1, 0, 100), 1000);
  rest.vitals.report(r, vit(2, 0, 400), 1000 + 3600 * 1000);
  assert.ok(r.vitals.hp > 100 && cuts(r) < 300, `an hour standing calm is a rest it may have had: ${r.vitals.hp}`);
  assert.ok(SPAWNER_ARMS.dungeonRest, 'the rest arm the room reads');
});

test('vit bank: with no bank a potion past the record’s count is never credited, and one the record gained on a reread is (mutants: the free interval, the reread)', () => {
  const { vitals, lines } = roomOf();
  const seat = seatOf({ items: [bottle('healing', 1)] });
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 100), 1000);
  vitals.report(seat, vit(2, 0, 100 + potionHealAt(5), { u: [DECLARE.hpPotion] }), 2000);
  assert.equal(seat.vitals.hp, 100 + potionHealAt(5));
  vitals.report(seat, vit(3, 0, 100), 3000);
  // a potion its record does not hold, long after the potion clock
  vitals.report(seat, vit(4, 0, 100 + potionHealAt(5), { u: [DECLARE.hpPotion] }), 3000 + PVP_VITALS.potionMs * 2);
  assert.equal(seat.vitals.hp, 100, 'none past the count');
  assert.ok(lines.some((l) => l.includes('drank past the 1 potions its record holds')));
  // the record read again holds a potion bought since
  seat.sheet = { ...seat.sheet, items: [bottle('healing', 2)] };
  vitals.report(seat, vit(5, seat.sent.filter((f) => f.t === 'vit').length, 100 + potionHealAt(5), { u: [DECLARE.hpPotion] }), 4000 + PVP_VITALS.potionMs * 2);
  assert.equal(seat.vitals.hp, 100 + potionHealAt(5), 'the potion bought since is the record’s');
  // under `on` the free one an interval stands
  const on = roomOf({ bank: 'on' });
  const s2 = seatOf();
  on.vitals.join(s2, { vt: true, signed: 5 }, 0);
  on.vitals.report(s2, vit(1, 0, 100), 1000);
  s2.vitals.credit = 0;
  on.vitals.report(s2, vit(2, 0, 100 + potionHealAt(5), { u: [DECLARE.hpPotion] }), 1000 + PVP_VITALS.potionMs);
  assert.equal(s2.vitals.hp, 100 + potionHealAt(5));
});

test('vit bank: a count carried in from another room keeps no bank with none, and refills one under `on` (mutants: the carry’s share)', () => {
  const carried = (bank) => {
    const { vitals } = roomOf({ bank });
    const seat = seatOf();
    const at = Date.now() - 600_000;
    seat.events = { carry: { vit: { at, room: 'dungeon:else', hp: 100, dead: false, credit: 0, creditAt: at, max: 400 } } };
    vitals.join(seat, { vt: true, signed: 5 }, 0);
    return seat.vitals;
  };
  const off = carried('off');
  assert.deepEqual([off.hp, off.credit], [100, 0], 'ten minutes away bank nothing');
  assert.ok(carried('on').credit >= 400 * VIT_PVE.bank * 0.99, 'the bank refilled while away');
});

test('vit bank: under GS_VITALS=all with no bank a page that writes its magicka full is cut to what it spent; the bank pays it a quarter (mutants: the pools’ share)', () => {
  const pool = (bank) => {
    const { vitals } = roomOf({ mode: 'all', bank });
    const seat = seatOf();
    vitals.join(seat, { vt: true, signed: 5 }, 0);
    let n = 0;
    vitals.report(seat, vit(++n, 0, 400, { m: 300, mm: 300 }), 500);
    vitals.report(seat, vit(++n, 0, 400, { m: 60, mm: 300 }), 1000);
    for (let t = 1250; t <= 31_000; t += 250) vitals.report(seat, vit(++n, seat.sent.filter((f) => f.t === 'vit').length, 400, { m: 300, mm: 300 }), t);
    return seat.vitals.m.v;
  };
  const off = pool('off');
  assert.ok(off <= 61, `nothing the server knows refilled it: ${off}`);
  assert.ok(pool('on') >= off + 300 * VIT_PVE.bank, 'the bank paid a quarter');
});
