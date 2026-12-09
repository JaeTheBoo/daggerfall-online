// What the game server's log says of a cell's body held to its pace, and of a staff word that claims nothing. A batch
// past the pace is said with what explains it (game-server/src/fieldBody.js _pastSaid), and batches the network let
// go together are judged by their own frames' time (_journeyReach). The page says god only as it changes
// (src/characters/playerEntity.js setStaffPowers), and the server logs no god said off (seatVitals.js staffWord).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FieldBody, FIELD_SAY_MS, FIELD_SLACK_M } from '../../game-server/src/fieldBody.js';
import { PlaceCauses } from '../../game-server/src/placeCause.js';
import { stockSheet } from '../../game-server/src/character.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { setStaffPowers, setStaffListener, staffPowers } from '../../src/characters/playerEntity.js';

const CELL = 'world:12,27';
/** A spot of the Bay's cell, and one past the Bay, in the room's frame. */
const BAY = [10_000, 0, 21_800];
const PAST_BAY = [-100_000, 0, 50];

/**
 * A cell's body under the pace law `law` and the placement law `place`, standing at `at`, whose journey's line `on`
 * says it is on. Its log's lines are `lines`.
 * @param {{ law?: string, place?: string, on?: boolean, at?: number[] }} [o]
 */
function body({ law = 'journey', place = 'log', on = true, at = BAY } = {}) {
  const b = /** @type {FieldBody & { t: number }} */ (new FieldBody({ level: { roomKey: CELL, field: true } }));
  /** @type {string[]} */
  const lines = [];
  const sheet = stockSheet();
  Object.assign(b, { cellPace: law, placeLaw: place, sheetOf: () => sheet, tripOn: () => on, tripOf: () => 1, said: (/** @type {string} */ l) => lines.push(l) });
  b.causes = new PlaceCauses({ level: { roomKey: CELL, field: true }, room: CELL, carry: {} });
  b.t = 1000;
  b.push({ frames: [[0.05, 0, 0, 1, 0, 0]], pos: [...at], anchor: true, at: b.t });
  b.step(b.t);
  return { b, lines };
}

/**
 * The page moves the body `dx` metres on along x from where it last said, `ms` after its last batch, in frames that
 * cover `frameMs`.
 * @param {FieldBody & { t: number }} b @param {number} dx @param {number} ms
 * @param {{ frameMs?: number, anchor?: boolean, free?: boolean }} [o]
 */
function batch(b, dx, ms, { frameMs = ms, anchor = false, free = false } = {}) {
  b.t += ms;
  const pos = [b.told.pos[0] + dx, b.told.pos[1], b.told.pos[2]];
  b.push({ frames: [[frameMs / 1000, 0, 0, 1, 0, 0]], pos, anchor, free, at: b.t });
  b.step(b.t);
}

/** The most the journey's law lets the body cover in the `ms` after its last batch. @param {FieldBody & { t: number }} b @param {number} ms */
const allowed = (b, ms) => (b.mps(b.t + ms) * ms) / 1000 + FIELD_SLACK_M;

test('past the pace: a batch held is said with how far it went and was let, the time since the batch before and what its frames cover, once in FIELD_SAY_MS with the count so far', () => {
  for (const at of [BAY, PAST_BAY]) {
    const { b, lines } = body({ at });
    batch(b, 1, 100);
    assert.deepEqual(lines, [], `a batch within the pace is said nothing at ${at}`);
    const most = allowed(b, 100);
    batch(b, most + 40, 100, { frameMs: 50 });
    assert.deepEqual(lines, [`past the pace: ${(most + 40).toFixed(1)} m with ${most.toFixed(1)} m allowed, 100 ms after the batch before, its frames 50 ms, stepped on its journey, 1 so far`], `at ${at}`);
    // another within FIELD_SAY_MS is counted, and said only with the next past it
    batch(b, allowed(b, 2000) + 40, 2000);
    assert.equal(lines.length, 1);
    batch(b, allowed(b, FIELD_SAY_MS - 2000) + 40, FIELD_SAY_MS - 2000);
    assert.equal(lines.length, 2);
    assert.match(lines[1], /, stepped on its journey, 3 so far$/);
    assert.match(b.summary(), /, 3 past the pace/);
  }
});

test('how far a batch may go: batches the network let go together are judged by the time their own frames cover, as far as the clock gave it, and a journey step the same; a body past its pace is still held', () => {
  for (const at of [BAY, PAST_BAY]) {
    const { b, lines } = body({ at });
    batch(b, 1, 100);
    // as a beta journey sent them: the network held three steps 300 ms, then let them go at once
    b.t += 300;
    b.step(b.t);
    for (let i = 0; i < 3; i++) batch(b, 5.2, 0, { frameMs: 87 });
    assert.deepEqual([b.far, lines, b.motor.pos[0]], [0, [], b.told.pos[0]], `nothing held at ${at}`);
    // frames that claim more time than the clock gave count only what it gave
    const gave = b.bank;
    batch(b, b.mps(b.t) * 2, 0, { frameMs: 2000 });
    assert.equal(b.far, 1);
    assert.match(lines[0], new RegExp(`with ${(b.mps(b.t) * gave + FIELD_SLACK_M).toFixed(1)} m allowed, 0 ms after the batch before, its frames 2000 ms`));
    // a long placement on its journey's line, let go with the step before it, is a step of the journey
    const trip = body({ at });
    batch(trip.b, 1, 100);
    batch(trip.b, 25, 0, { frameMs: 100, anchor: true });
    assert.deepEqual([trip.b.caused, trip.b.uncaused, trip.lines], [1, 0, []]);
  }
});

test('past the pace: the line names what moved the batch - a way the server does not model, or a placement on or off its journey', () => {
  for (const at of [BAY, PAST_BAY]) {
    const free = body({ at, on: false });
    batch(free.b, allowed(free.b, 100) + 40, 100, { free: true });
    assert.match(free.lines[0], /, its frames 100 ms, free, 1 so far$/, `at ${at}`);
    // a long placement with no cause is held to the pace under GS_PLACES=on, and said both ways
    for (const on of [false, true]) {
      const placed = body({ at, on, place: 'on' });
      batch(placed.b, allowed(placed.b, 100) + 40, 100, { anchor: true });
      assert.equal(placed.lines.length, 2, placed.lines.join(' | '));
      assert.match(placed.lines[0], /^placed with no cause the server knows /);
      assert.match(placed.lines[1], new RegExp(`, its frames 100 ms, placed${on ? ' on its journey' : ''}, 1 so far$`));
    }
  }
  // the own law holds a batch to the character's own pace, and says it the same way
  const own = body({ law: 'own', at: PAST_BAY });
  batch(own.b, 10_000, 100);
  assert.match(own.lines.at(-1) ?? '', /^past the pace: 10000\.0 m with [\d.]+ m allowed, 100 ms after the batch before, its frames 100 ms, stepped on its journey, 1 so far$/);
});

test('a staff word: a seat that is not staff is logged once for a word that claims something, never for god said off; a staff seat is heard', () => {
  /** @type {string[]} */
  const lines = [];
  const room = { log: (/** @type {string} */ l) => lines.push(l), key: CELL, nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  const vitals = new RoomVitals(room, { mode: 'enforce' });
  const seat = (/** @type {string} */ name, /** @type {boolean} */ staff) => ({ account: name, ci: 'r1', name, staff, level: 5, sheet: stockSheet() });
  const ann = seat('Ann', false);
  for (let i = 0; i < 3; i++) assert.equal(vitals.staffWord(ann, { k: 'god', on: false }, 0), false);
  assert.deepEqual(lines, [], 'god said off claims nothing');
  assert.equal(vitals.staffWord(ann, { k: 'god', on: true }, 0), false);
  vitals.staffWord(ann, { k: 'heal' }, 0);
  assert.deepEqual(lines, [`vitals: Ann in ${CELL} said a staff word (god) with no staff glyph on its token`], 'god said on is a claim, logged once');
  const bo = seat('Bo', false);
  vitals.staffWord(bo, { k: 'god', on: false }, 0);
  vitals.staffWord(bo, { k: 'heal' }, 0);
  assert.equal(lines.at(-1), `vitals: Bo in ${CELL} said a staff word (heal) with no staff glyph on its token`);
  const cy = seat('Cy', true);
  assert.equal(vitals.staffWord(cy, { k: 'god', on: true }, 0), true);
  assert.equal(vitals.ledger(cy, 0).god, true, 'a staff seat is heard');
  assert.equal(lines.length, 2);
});

test('the page says god only as it changes: a page that is not staff, setting it off at each token it is issued, says nothing', (t) => {
  setStaffPowers({ god: false });
  /** @type {any[]} */
  const words = [];
  setStaffListener((/** @type {any} */ w) => words.push(w));
  t.after(() => {
    setStaffPowers({ god: false });
    setStaffListener(null);
  });
  // as the world host does for a page whose token names it no staff
  setStaffPowers({ god: false, fly: false, noclip: false });
  setStaffPowers({ god: false, fly: false, noclip: false });
  assert.deepEqual(words, []);
  setStaffPowers({ god: true });
  setStaffPowers({ god: true });
  setStaffPowers({ god: /** @type {any} */ ('yes') });
  assert.deepEqual([words, staffPowers().god], [[{ k: 'god', on: true }], true]);
  setStaffPowers({ god: false });
  assert.deepEqual(words, [
    { k: 'god', on: true },
    { k: 'god', on: false },
  ]);
});
