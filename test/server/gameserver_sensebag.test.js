// The senses a server foe's brain hunts a seat with (game-server/src/seatSenses.js senseBag), and what hides the
// seat from it (game-server/src/seatConceal.js): only what the server itself landed, heard or reads in the record,
// never the record's own word of what stands on it. A blow the seat lands ends the normal powers, as on its page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openRoom, skip, CELL } from './spellSeats.mjs';
import { recipeOf } from '../../tools/lib/playStage.mjs';
import { senseBag } from '../../game-server/src/seatSenses.js';
import { concealOf, unveil, wornConcealments, hides } from '../../game-server/src/seatConceal.js';
import { SeatMagic } from '../../game-server/src/seatMagic.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { WORN_CONCEAL_BACK_ROUNDS } from '../../src/systems/enchantments.js';
import { SKILLS, skillValue } from '../../src/systems/skills.js';
import { isInvisible } from '../../src/systems/effects.js';

const INVISIBILITY = 6;
const used = (seat, skill) => seat.events.uses.get(skill) ?? 0;
/** A foe's brain as the bag reads and writes it: what it keeps of the seat it hunts. */
const brainOf = () => ({ ai: { detected: false, hasEncounteredPlayer: false, _lastStealthMinute: -1, wouldBeSpawned: false } });

async function roomWith(t, character) {
  const cell = await openRoom(CELL, { realm: true });
  t.after(() => cell.close());
  const ana = await cell.enter('Ana', { character });
  return { cell, room: cell.foes, seat: ana.seat, book: cell.foes.spells.book };
}

test('sense bag: a seat is hidden by the Invisibility the server judged and the bottle it heard, never by what its record says stands on it', { skip }, async (t) => {
  const { room, seat, book } = await roomWith(t, { spells: [INVISIBILITY], kit: { potions: { chameleonForm: 1 } } });
  const magic = room.spells.magic;
  let now = 1000;
  // the record's own word: an Invisibility its page saved on it hides nothing
  seat.sheet.activeEffects = [...(seat.sheet.activeEffects ?? []), { kind: 'invisTrue', roundsRemaining: 99 }];
  assert.equal(concealOf(room, seat, now++).invisible, false, 'the record’s word');
  // a self cast the server judged
  assert.ok(hides(book.get(INVISIBILITY).effects[0]));
  magic.selfCast(seat, book.get(INVISIBILITY), 10, now);
  assert.equal(concealOf(room, seat, now++).invisible, true, 'the cast it judged');
  // the seat's blow lands: the normal power ends
  unveil(room, seat, now);
  assert.equal(concealOf(room, seat, now++).invisible, false, 'a blow ends it');
  // a true power is no normal one: a blow leaves it
  const plain = book.get(INVISIBILITY);
  const truly = { ...plain, name: 'True Invisibility', effects: plain.effects.map((e) => ({ ...e, subType: 1 })) };
  magic.selfCast(seat, truly, 10, now);
  unveil(room, seat, now);
  assert.equal(concealOf(room, seat, now++).invisible, true, 'a true power stands through a blow');
  // a bottle the server heard: its pack held it
  assert.equal(magic.drank(seat, recipeOf('chameleonForm'), now), true);
  assert.equal(concealOf(room, seat, now++).blending, true, 'the bottle it heard');
  // the bag carries them, with the seat's own Stealth and pace
  seat.shadow.motor.movingLessThanHalfSpeed = true;
  const bag = senseBag(room, brainOf(), { seat }, 7, now);
  assert.deepEqual([bag.playerInvisible, bag.playerBlending, bag.playerShade], [true, true, false]);
  assert.deepEqual([bag.playerStealth, bag.movingLessThanHalfSpeed, bag.gameMinutes], [skillValue(seat.sheet, SKILLS.Stealth), true, 7]);
  assert.equal(bag.rolls, room.rolls, 'the room’s dice');
});

test('sense bag: a worn piece that casts Invisibility hides the seat, a blow takes it down for its rounds, and a broken piece casts none', { skip }, async (t) => {
  const { room, seat, book } = await roomWith(t, { kit: { ring: INVISIBILITY } });
  assert.deepEqual(wornConcealments(seat.sheet, book), ['invisNormal']);
  const T = 10_000;
  assert.equal(concealOf(room, seat, T).invisible, true, 'the ring the record wears');
  unveil(room, seat, T + 1);
  const back = T + 1 + WORN_CONCEAL_BACK_ROUNDS * ROUND_MS;
  assert.equal(concealOf(room, seat, back - 1).invisible, false, 'down while its rounds run');
  assert.equal(concealOf(room, seat, back).invisible, true, 'up again after them');
  const ring = seat.sheet.items.find((it) => it?.name === 'Ring');
  ring.currentCondition = 0;
  assert.deepEqual(wornConcealments(seat.sheet, book), [], 'a broken ring casts nothing');
});

test('sense bag: the Stealth check counts once a minute across foes, a seat a brain turns to is one it has yet to detect, and a stock seat has no bag', { skip }, async (t) => {
  const { cell, room, seat } = await roomWith(t, {});
  const ben = (await cell.enter('Ben', {})).seat;
  const [one, two] = [brainOf(), brainOf()];
  const now = 5000;
  const was = used(seat, SKILLS.Stealth);
  senseBag(room, one, { seat }, 3, now).tallyStealth();
  senseBag(room, two, { seat }, 3, now).tallyStealth();
  assert.equal(used(seat, SKILLS.Stealth), was + 1, 'once in the minute, for both foes');
  senseBag(room, one, { seat }, 4, now + 1).tallyStealth();
  assert.equal(used(seat, SKILLS.Stealth), was + 2, 'once in the next');
  // the brain detected Ana; it turns to Ben, whom it has not detected, and back to Ana
  Object.assign(one.ai, { detected: true, hasEncounteredPlayer: true, _lastStealthMinute: 4, wouldBeSpawned: true });
  senseBag(room, one, { seat: ben }, 4, now + 2);
  assert.deepEqual([one.ai.detected, one.ai.hasEncounteredPlayer, one.ai._lastStealthMinute, one.ai.wouldBeSpawned], [false, false, -1, false], 'Ben is one it has yet to detect');
  senseBag(room, one, { seat }, 4, now + 3);
  assert.deepEqual([one.ai.detected, one.ai.hasEncounteredPlayer, one.ai._lastStealthMinute], [true, true, 4], 'and Ana one it still does');
  assert.equal(senseBag(room, brainOf(), { seat: { sheet: seat.sheet, stock: true } }, 4, now), null);
  assert.equal(senseBag(room, brainOf(), { seat: {} }, 4, now), null);
});

test('sense bag: a concealment the server judged goes with the character over a room’s edge, less the rounds the way took', { skip }, async (t) => {
  const { room, seat, book } = await roomWith(t, { spells: [INVISIBILITY] });
  const magic = room.spells.magic;
  magic.selfCast(seat, book.get(INVISIBILITY), 10, 1000);
  const rounds = magic.targetOf(seat).activeEffects.find((a) => a.kind === 'invisNormal').roundsRemaining;
  assert.ok(rounds > 1);
  magic.park(seat, 50_000);
  assert.equal(isInvisible(magic.targetOf(seat)), false, 'it stands in the room it left no more');
  assert.ok(seat.events.carry.wards.some((w) => w.kind === 'invisNormal'));
  const far = new SeatMagic({ rolls: () => 0.5, std: () => book, openedOf: () => 0, vitals: null, roundMs: ROUND_MS });
  assert.equal(far.arrive(seat, 50_000 + ROUND_MS, 0), 1);
  assert.deepEqual(far.targetOf(seat).activeEffects.filter((a) => a.kind === 'invisNormal').map((a) => a.roundsRemaining), [rounds - 1]);
});
