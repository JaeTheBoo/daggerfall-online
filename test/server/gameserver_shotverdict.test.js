// A seat's shot that meets a foe is answered to that seat with a verdict (game-server/src/shots.js _shotHit), as a
// melee blow is: the page's own arrow lands nothing on a foe the server rolls, and plays the hit from this. And the
// server marks the game files it built a room from, for a page to check its own against (levels.js fileMarksOf).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { readGsShot, readGsBlow, readGsFiles, readGsFilesDiffer, GS_MARKED_FILES } from '../../src/net/gsWire.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { stockSheet } from '../../game-server/src/character.js';
import { fileMarksOf } from '../../game-server/src/levels.js';
import { seatFrame, CLOSE_BAD_FRAME } from '../../game-server/src/seats.js';
import { skip, roomFoes, seatAt, REALM, CEMETERY } from './gsLootSeats.mjs';
import { walled } from './spellRoom.mjs';

const LONG_BOW = 130;
const ARROWS = 131;

/** A seat on its record that holds a long bow and a quiver, standing at `pos`, its eye 1.6 m up. */
function archer(pos) {
  const seat = seatAt(pos, { ci: REALM.ci });
  const motor = seat.shadow.motor;
  Object.assign(motor, { height: 1.8, crouching: false });
  Object.defineProperty(motor, 'eye', { get: () => [motor.pos[0], motor.pos[1] + 1.6, motor.pos[2]] });
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = 20;
  seat.sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items: [createWeapon(LONG_BOW, 0, () => 0.5), quiver] });
  seat.sheetFrom = 'record';
  return seat;
}
/** Shot `n` from the seat's eye at `at`, as the client frames it. */
function shotAt(n, seat, at) {
  const o = seat.shadow.motor.eye;
  const d = [at[0] - o[0], at[1] - o[1], at[2] - o[2]];
  const l = Math.hypot(...d);
  return readGsShot({ t: 'shot', n, o, d: d.map((v) => v / l), dr: 1000, w: [LONG_BOW, 0] });
}
/** The room's first foe alone at `at` in the walled room. */
function alone(foes, at) {
  const collider = walled();
  foes.level = { ...foes.level, collider };
  const f = foes.foes[0];
  for (const other of foes.foes) other.dead = other !== f;
  f.ai.collider = collider;
  f.ai.feet.splice(0, 3, ...at);
  f.trailN = 0;
  return f;
}
const fly = (foes, seat) => {
  for (let k = 0; k < 60 && foes.shots.flights.size; k++) foes.shots.step(0.05, [{ seat, feet: seat.shadow.motor.pos, height: 1.8 }]);
};
const blows = (seat) => seat.sent.filter((m) => m.t === 'blow');

test('shot verdict: a shaft that meets a foe is answered to its seat with the shot\'s number and what reached the foe\'s health; one that meets none is not', { skip }, async (t) => {
  let roll = 4;
  registerFormulaOverride('calculateAttackDamage', () => roll);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const { foes } = await roomFoes(CEMETERY);
  const f = alone(foes, [0, 0, -6]);
  foes.rolls = () => 0.1;
  f.entity.health = f.entity.maxHealth = 500;
  const seat = archer([0, 0, 0]);
  assert.ok(foes.shots.loose(seat, shotAt(7, seat, [0, 0.9, -6]), 1000), 'judged and flown');
  assert.deepEqual(blows(seat), [], 'nothing said while the shaft flies');
  fly(foes, seat);
  const [hit] = blows(seat);
  assert.deepEqual([hit.t, hit.i, hit.sh, hit.q, hit.no], ['blow', f.i, 7, undefined, undefined], 'named by its shot, not by a swing');
  assert.ok(hit.d > 0 && f.entity.health === 500 - hit.d, 'the damage that reached its health');
  assert.deepEqual(readGsBlow(hit), { i: f.i, d: hit.d, no: false, pz: false, q: null, sh: 7, sp: null }, 'as the page reads it');
  // a shaft whose roll lands nothing is a miss on the foe it met
  roll = 0;
  assert.ok(foes.shots.loose(seat, shotAt(8, seat, [0, 0.9, -6]), 3000));
  fly(foes, seat);
  assert.deepEqual([blows(seat).at(-1).d, blows(seat).at(-1).sh], [0, 8]);
  // a shaft into the wall meets no foe, and says nothing
  const said = blows(seat).length;
  assert.ok(foes.shots.loose(seat, shotAt(9, seat, [0, 0.9, 6]), 5000));
  fly(foes, seat);
  assert.equal(blows(seat).length, said);
  assert.deepEqual(readGsBlow({ t: 'blow', i: 0, d: 1, sh: 65535 }).sh, 65535);
  for (const sh of [0, 65536, 1.5, '1']) assert.equal(readGsBlow({ t: 'blow', i: 0, d: 1, sh }), null, JSON.stringify(sh));
});

test('shot verdict: a shaft that lands says the critical strike and the backstab its roll told; one that lands nothing says neither', { skip }, async (t) => {
  let rolled = { d: 6, critical: true, backstab: true };
  registerFormulaOverride('calculateAttackDamage', (_attacker, _target, { notes }) => {
    Object.assign(notes, { critical: rolled.critical, backstab: rolled.backstab });
    return rolled.d;
  });
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const { foes } = await roomFoes(CEMETERY);
  const f = alone(foes, [0, 0, -6]);
  foes.rolls = () => 0.1;
  f.entity.health = f.entity.maxHealth = 500;
  const seat = archer([0, 0, 0]);
  assert.ok(foes.shots.loose(seat, shotAt(7, seat, [0, 0.9, -6]), 1000));
  fly(foes, seat);
  const hit = blows(seat).at(-1);
  assert.deepEqual([hit.sh, hit.d > 0, hit.cr, hit.bs], [7, true, 1, 1], 'a critical backstab, by its shot');
  assert.deepEqual([readGsBlow(hit).cr, readGsBlow(hit).bs], [true, true], 'as the page reads it');
  rolled = { d: 0, critical: true, backstab: false };
  assert.ok(foes.shots.loose(seat, shotAt(8, seat, [0, 0.9, -6]), 3000));
  fly(foes, seat);
  const miss = blows(seat).at(-1);
  assert.deepEqual([miss.sh, miss.d, 'cr' in miss, 'bs' in miss], [8, 0, false, false], 'a miss says neither');
});

test('file marks: the server marks each game file it builds a room from, tells a welcomed seat, and logs once a seat whose page plays on other files', { skip }, async () => {
  const arena2 = process.env.ARENA2_PATH;
  const marks = fileMarksOf(arena2);
  assert.deepEqual(marks.map((m) => m[0]), [...GS_MARKED_FILES], 'each marked file, in the wire\'s order');
  for (const [name, mark] of marks) {
    assert.equal(mark, createHash('sha256').update(readFileSync(join(arena2, name))).digest('hex').slice(0, 16), name);
  }
  assert.equal(fileMarksOf(arena2), marks, 'read once a thread');
  assert.equal(fileMarksOf(null), null, 'a server with no folder marks nothing');
  assert.deepEqual(fileMarksOf(join(arena2, 'no-such-folder')), [], 'and a folder without the files, none');
  assert.deepEqual(readGsFiles({ t: 'files', gf: marks }), marks, 'the page reads the frame');
  // the wire
  const mark = '0123456789abcdef';
  for (const bad of [null, {}, { gf: 'x' }, { gf: [['MAPS.BSA', 'XYZ']] }, { gf: [['SAVE.DAT', mark]] }, { gf: [['MAPS.BSA']] }, { gf: Array.from({ length: 6 }, () => ['MAPS.BSA', mark]) }]) {
    assert.equal(readGsFiles(bad), null, JSON.stringify(bad));
  }
  assert.deepEqual(readGsFilesDiffer({ t: 'gfx', f: ['MAGIC.DEF', 'MAPS.BSA'] }), ['MAGIC.DEF', 'MAPS.BSA']);
  for (const bad of [null, {}, { f: [] }, { f: ['SAVE.DAT'] }, { f: ['MAPS.BSA', 'MAPS.BSA'] }, { f: 'MAPS.BSA' }]) assert.equal(readGsFilesDiffer(bad), null, JSON.stringify(bad));
  // the seat's frame: logged once, and a malformed one closes the socket
  const lines = [];
  const closed = [];
  const seat = { name: 'Tester', roomKey: CEMETERY, left: false, log: (line) => lines.push(line), close: (code) => closed.push(code) };
  const rooms = { get: () => null };
  seatFrame(rooms, seat, JSON.stringify({ t: 'gfx', f: ['MAGIC.DEF', 'SPELLS.STD'] }));
  seatFrame(rooms, seat, JSON.stringify({ t: 'gfx', f: ['MAGIC.DEF'] }));
  assert.deepEqual(lines, [`files: Tester in ${CEMETERY} plays on game files that are not the server's: MAGIC.DEF, SPELLS.STD`]);
  seatFrame(rooms, seat, JSON.stringify({ t: 'gfx', f: ['SAVE.DAT'] }));
  assert.deepEqual(closed, [CLOSE_BAD_FRAME]);
});
