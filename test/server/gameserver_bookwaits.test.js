// A made spell cast in the room it was made in (game-server/src/bookWaits.js), and a Heal Fatigue's credit in the
// fatigue count's own unit (seatVitals.js healCast). The room read the character's record before the spell was made,
// so its cast waits while the record is read again; its page landed the heal at once, so the heal is credited at once.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RoomSpells } from '../../game-server/src/spells.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { BOOK_WAIT_MS, BOOK_WAITS_MAX } from '../../game-server/src/bookWaits.js';
import { stockSheet } from '../../game-server/src/character.js';
import { heldBook } from '../../game-server/src/spellBook.js';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { servedCasts, setServedCasts } from '../../src/systems/servedCasts.js';
import { readGsCast, readGsSpell } from '../../src/net/gsWire.js';
import { buildCustomSpell } from '../../src/systems/spell/spellMaker.js';
import { FATIGUE_MULTIPLIER } from '../../src/systems/statMods.js';

/** A made Heal Fatigue of 1 and 20 a level: 121 points at level 6. */
const REST = buildCustomSpell({
  slots: [{ type: 10, subType: 9, settings: { magnitudeBaseLow: 1, magnitudeBaseHigh: 1, magnitudeLevelBase: 20, magnitudeLevelHigh: 20, magnitudePerLevel: 1 } }],
  rangeType: 0,
  element: 4,
  name: 'Second Wind',
});
const HEALED = 121 * FATIGUE_MULTIPLIER;
/** A character of 180 fatigue (Strength 90, Endurance 90), as its page shows it. */
const MOST = 180 * FATIGUE_MULTIPLIER;
/** The page's `vit` report number `n`, showing `fatigue`. */
const report = (n, fatigue) => ({ n, w: 0, h: 100, hm: 100, m: 500, mm: 500, f: fatigue, fm: MOST, u: [], g: [], cv: null });

/** A seat on its record, whose book holds `spells` as the server casts from it. */
function seatOf(spells) {
  const sheet = Object.assign(stockSheet(), { level: 6, maxHealth: 100, health: 100, magicka: 500, maxMagicka: 500, items: [] });
  sheet.stats = { ...sheet.stats, strength: 90, endurance: 90 };
  sheet.spells = heldBook(spells, null, sheet).book;
  const sent = [];
  return { account: 'acct-a', ci: 'r1', name: 'A', rid: 'relay-a', sheet, sheetFrom: 'record', level: 6, sent, send: (frame) => sent.push(frame), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
}

/** A building's room that counts every pool (GS_VITALS=all), with the seat joined at full and then winded. */
function roomWith(seat) {
  const room = { key: 'interior:test', nowMs: 0, log() {}, foes: [], rest: new Map(), bodies: [], sees: () => true };
  room.vitals = new RoomVitals(room, { mode: 'all' });
  room.spells = new RoomSpells(room);
  room.vitals.join(seat, { vt: true, signed: 6 }, 0);
  room.vitals.report(seat, report(1, MOST), 1000);
  room.vitals.report(seat, report(2, 30 * FATIGUE_MULTIPLIER), 2000);
  return room;
}

/** The page's cast frame for `spell` from a book of `spells`, as the server reads it. */
function castFrame(spell, spells = [spell]) {
  const entity = { health: 100, maxHealth: 100, magicka: 500, maxMagicka: 500, spells, items: [] };
  const up = [];
  const magic = createGsMagicHost({ mode: 'interior' }, { live: () => true, send: (frame) => up.push(frame) > 0, entity });
  try {
    assert.equal(servedCasts().cast(spell, [0, 1.6, 0], [0, 0, 1], false, false, { cost: 10 }), true);
  } finally {
    magic.stop();
    setServedCasts(null);
  }
  return readGsCast(up[0]);
}

const words = (seat) => seat.sent.filter((frame) => frame.t === 'spell').map(readGsSpell);
const cuts = (seat) => seat.sent.filter((frame) => frame.t === 'vit');

test('a Heal Fatigue the server judged credits fatigue at FATIGUE_MULTIPLIER a point, so its page\'s rise stands', () => {
  const seat = seatOf([REST]);
  const room = roomWith(seat);
  const before = seat.vitals.f.credit;
  const out = room.spells.cast(seat, castFrame(REST), 2900);
  assert.equal(out?.refused, undefined, JSON.stringify(out));
  assert.equal(seat.vitals.f.credit - before, HEALED, 'the 121 points its page lands, in the count\'s own unit');
  room.vitals.report(seat, report(3, 30 * FATIGUE_MULTIPLIER + HEALED), 3000);
  assert.deepEqual(cuts(seat), [], 'nothing is taken back');
});

test('a spell made since the room read the record: its cast waits while the record is read again, and stands on the new book', async () => {
  const seat = seatOf([]);
  const room = roomWith(seat);
  let asks = 0;
  let land = () => {};
  seat.wear = {
    reread: () => {
      asks++;
      return new Promise((resolve) => (land = () => resolve((seat.sheet.spells = heldBook([REST], null, seat.sheet).book))));
    },
  };
  const out = room.spells.cast(seat, castFrame(REST), 2900);
  assert.deepEqual(out, { held: true });
  assert.equal(asks, 1, 'the record is asked for again');
  assert.deepEqual(words(seat), [], 'no word goes while the cast waits');
  // the page landed the heal at once, and its report comes before the read: the heal was credited as the cast waited
  room.vitals.report(seat, report(3, 30 * FATIGUE_MULTIPLIER + HEALED), 3000);
  assert.deepEqual(cuts(seat), [], 'the heal it reports stands while the cast waits');
  room.spells.waits.step(3050);
  assert.deepEqual(words(seat), [], 'still waiting for the read');
  land();
  await Promise.resolve();
  const credit = seat.vitals.f.credit;
  room.spells.waits.step(3100);
  const [word] = words(seat);
  assert.ok(word && !word.no && word.c > 0, `judged on the new book and paid for: ${JSON.stringify(word)}`);
  assert.equal(seat.vitals.f.credit, credit, 'its heal is not credited a second time');
  assert.equal(room.spells.waits.size, 0);
  assert.match(room.spells.summary(seat), /1 casts, 0 landed, 0 refused, 1 waited for the record read again$/);
});

test('a cast whose record never comes to hold its spell is refused past BOOK_WAIT_MS, and the heal credited ahead is taken back', () => {
  const seat = seatOf([]);
  const room = roomWith(seat);
  seat.wear = { reread: () => Promise.resolve(false) };
  const at = 2900;
  assert.deepEqual(room.spells.cast(seat, castFrame(REST), at), { held: true });
  room.vitals.report(seat, report(3, 30 * FATIGUE_MULTIPLIER + HEALED), 3000);
  const shown = seat.vitals.f.v;
  room.spells.waits.step(at + BOOK_WAIT_MS - 1);
  assert.deepEqual(words(seat), []);
  room.spells.waits.step(at + BOOK_WAIT_MS);
  const [word] = words(seat);
  assert.ok(word?.no, `refused at last: ${JSON.stringify(word)}`);
  assert.equal(seat.vitals.f.credit, 0, 'the heal comes off the credit first');
  const [cut] = cuts(seat);
  assert.ok(cut?.cf > 0 && seat.vitals.f.v === shown - cut.cf, `and what the credit lacked off the page: ${JSON.stringify(cut)}`);
});

test('a seat that leaves with a cast waiting has it judged first: its leave line counts the refusal, and its count keeps no heal it was refused', () => {
  const seat = seatOf([]);
  const room = roomWith(seat);
  seat.wear = { reread: () => Promise.resolve(false) };
  const before = seat.vitals.f.credit;
  assert.deepEqual(room.spells.cast(seat, castFrame(REST), 2900), { held: true });
  assert.ok(seat.vitals.f.credit > before, 'credited as it waits');
  seat.left = true;
  room.spells.waits.left(seat, 3000);
  assert.ok(words(seat)[0]?.no, 'refused as it leaves');
  assert.equal(seat.vitals.f.credit, before, 'its heal taken back');
  assert.match(room.spells.summary(seat), /0 casts, 0 landed, 1 refused, 1 waited for the record read again$/);
  assert.equal(room.spells.waits.size, 0);
});

test('a seat whose record cannot be read again, or with too many casts waiting, is refused at once as before', () => {
  const unread = seatOf([]);
  const room = roomWith(unread);
  room.spells.cast(unread, castFrame(REST), 2900);
  assert.ok(words(unread)[0]?.no, 'no read to wait on');

  const busy = seatOf([]);
  const busyRoom = roomWith(busy);
  busy.wear = { reread: () => Promise.resolve(false) };
  for (let i = 0; i < BOOK_WAITS_MAX; i++) assert.deepEqual(busyRoom.spells.cast(busy, castFrame(REST), 2900 + i), { held: true });
  busyRoom.spells.cast(busy, castFrame(REST), 2900 + BOOK_WAITS_MAX);
  assert.ok(words(busy)[0]?.no, 'one past the most that wait');
});

test('a carried spell the spell maker could not make credits nothing ahead: the server waits for the record', () => {
  const seat = seatOf([]);
  const room = roomWith(seat);
  seat.wear = { reread: () => Promise.resolve(false) };
  const greedy = { ...REST, effects: [{ ...REST.effects[0], magnitudeLevelBase: 5000, magnitudeLevelHigh: 5000 }, ...REST.effects.slice(1)] };
  const before = seat.vitals.f.credit;
  const cast = castFrame(greedy);
  assert.ok(cast, 'the frame reads');
  assert.deepEqual(room.spells.cast(seat, cast, 2900), { held: true });
  assert.equal(seat.vitals.f.credit, before, 'nothing credited ahead');
});
