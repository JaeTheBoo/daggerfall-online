// A held foe's body at a room's edge and at a join again, on the page (scenes/gsLedHost.js, scenes/gsBodyHost.js,
// scenes/corpseMarker.js). A body the server keeps in the cell behind, for a mate who fought there, lay shut a
// step away and said nothing. A foe the server felled as the socket closed stood again on the page: the server now
// answers the page's ask with the body, and the page's copy falls by its record.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ledRig, ME, ROOM } from './ledPoolRig.mjs';
import { LED_REPORT_MS } from '../../src/scenes/gsLedHost.js';
import { baseSignature } from '../../src/systems/roomLoot.js';
import { GS_REFUSED_TEXT } from '../../src/net/gsLootLane.js';
import { openCorpseLoot } from '../../src/scenes/corpseMarker.js';
import { GS_BODY_AWAY_TEXT } from '../../src/systems/gsWords.js';
import { bodyPlaceRow, bodyPlaceTold, BODY_PLACE_MOVED_M } from '../../src/scenes/gsBodyPlace.js';

const CELL = 'world:3,4';
const EAST = 'world:4,4';
const DAGGER = { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 };
const G = 7;

/** A lane that holds what the server said of each body, and the server's list and word of body `i`. */
function laneOf() {
  const lane = { key: CELL, bases: new Map(), bonus: new Map(), uids: new Map(), whys: new Map(), refusedText: (id) => GS_REFUSED_TEXT.get(lane.whys.get(id) ?? '') ?? null };
  return lane;
}
const serve = (R, lane, i, items) => {
  lane.bases.set(`enc:${i}`, { g: G, h: baseSignature(items), items: items.map((it) => ({ ...it })), full: items.map((it) => it.stackCount ?? null) });
  R.host.loot({ l: [{ k: `enc:${i}`, g: G, lv: 2, tm: 55, s: [], si: [] }], n: [] });
};
const press = (f, said) => openCorpseLoot(f, { playerEntity: { items: [] }, say: (line) => said.push(line), openWindow: () => said.push('a window') });
/** The page's frames until its next report has gone. */
const report = (R) => R.step(R.clock.now + LED_REPORT_MS + 1);

test('held foes: a body the server keeps in the cell behind says where to search it from, stays a target, and takes its list again back in its cell', async (t) => {
  const lane = laneOf();
  const R = ledRig(t, { room: CELL, host: { lootLane: () => lane } });
  const rat = await R.heldFoe({ health: 30 });
  R.swing(rat, 30);
  assert.equal(rat.dead, true);
  R.host.foes({ x: [{ i: 1, h: 0, d: 1 }] });
  serve(R, lane, 1, [DAGGER]);
  assert.deepEqual([rat.entity.items.map((it) => it.name), rat.corpseDisabled === true], [['Dagger'], false], 'the server’s list lies on the body');
  // over the cell's edge: the body is set aside, shut, and asked for in the new cell
  R.host.welcome(true, EAST);
  assert.deepEqual([rat.entity.items.length, rat.corpseDisabled, rat._gsCarry], [0, true, true]);
  report(R);
  const ask = R.last('stand');
  assert.deepEqual([ask.cy, ask.ld], [1, 1], 'asked for as a body');
  // a mate who fought for it stands by it, so the server keeps it where it lies: this cell has none of it
  R.host.stood({ t: 'stood', n: ask.n, no: 1 });
  assert.deepEqual([rat.entity._gsAway, rat.corpseDisabled], [true, false], 'it is a target again, and holds nothing here');
  const said = [];
  press(rat, said);
  press(rat, said);
  assert.deepEqual(said, [GS_BODY_AWAY_TEXT, GS_BODY_AWAY_TEXT], 'each press says where it is searched from');
  assert.equal(rat.corpseDisabled, false, 'and it is not shut by the press, as an emptied body is');
  const asks = R.sent.filter((f) => f.t === 'stand').length;
  report(R);
  assert.equal(R.sent.filter((f) => f.t === 'stand').length, asks, 'this cell is asked for it no more');
  // back over the edge: the cell it fell in has it, and its list is laid on it again
  R.host.welcome(true, CELL);
  report(R);
  const back = R.last('stand');
  assert.equal(back.cy, 1);
  R.host.stood({ t: 'stood', n: back.n, i: 9 });
  report(R);
  serve(R, lane, 9, [DAGGER]);
  assert.deepEqual([rat.entity._gsAway, rat.entity.items.map((it) => it.name), rat._gsBody], [false, ['Dagger'], 'enc:9']);
  press(rat, said);
  assert.equal(said.at(-1), 'a window');
  assert.ok(GS_BODY_AWAY_TEXT.split(/\s+/).length <= 25);
});

test('held foes: a body a building has none of is not said to lie over an edge', async (t) => {
  const lane = { ...laneOf(), key: ROOM };
  const R = ledRig(t, { host: { lootLane: () => lane } });
  const rat = await R.heldFoe({ health: 30 });
  R.swing(rat, 30);
  R.host.foes({ x: [{ i: 1, h: 0, d: 1 }] });
  R.host.welcome(true, ROOM);
  report(R);
  R.host.stood({ t: 'stood', n: R.last('stand').n, no: 1 });
  assert.deepEqual([rat.entity._gsAway === true, rat.corpseDisabled], [false, true], 'it stays shut, as it did');
});

test('held foes: a foe the server felled as the socket closed is answered as its body, and the page’s copy falls by its record', async (t) => {
  for (const [v, kills] of [[ME, ['melee']], [undefined, []]]) {
    const lane = laneOf();
    const R = ledRig(t, { room: CELL, host: { lootLane: () => lane } });
    const rat = await R.heldFoe({ health: 30 });
    // the socket closed and opened again: the page still shows its foe standing, and asks for it so
    R.host.welcome(true, CELL);
    report(R);
    const ask = R.last('stand');
    assert.deepEqual([rat.dead, ask.cy], [false, undefined]);
    R.host.stood({ t: 'stood', n: ask.n, i: 4 });
    R.host.foes({ x: [{ i: 4, ld: 1, an: ask.n, ao: ME, h: 0, d: 1, ...(v ? { v } : {}) }] });
    assert.equal(rat.dead, true, 'the dead foe is dead here too');
    assert.deepEqual(R.kills, kills, 'its own kill where the record names it');
    assert.equal(rat._gsBody, 'enc:4', 'and its body waits on the server’s list');
    serve(R, lane, 4, [DAGGER]);
    assert.deepEqual(rat.entity.items.map((it) => it.name), ['Dagger']);
    R.host.stop();
  }
});

test('held foes: my body’s place goes to the server in the report once the corpse lies, and again only when it moves', async (t) => {
  const lane = laneOf();
  const R = ledRig(t, { room: CELL, host: { lootLane: () => lane } });
  const rat = await R.heldFoe({ health: 30 });
  R.swing(rat, 30);
  R.host.foes({ x: [{ i: 1, h: 0, d: 1 }] });
  serve(R, lane, 1, [DAGGER]);
  for (let k = 0; k < 20 && !rat.corpseMarker; k++) await new Promise((resolve) => setTimeout(resolve, 5));
  assert.ok(rat.corpseMarker, 'the page laid the corpse');
  const rowsFor = () => R.sent.filter((frame) => frame.t === 'led').flatMap((frame) => frame.f.filter((row) => row[0] === 1));
  const before = rowsFor().length;
  report(R);
  const told = rowsFor().slice(before);
  assert.deepEqual(told.map((row) => row.slice(1, 4)), [rat.corpseMarker.pos], 'the corpse’s ground, in the room’s frame');
  report(R);
  assert.equal(rowsFor().length, before + 1, 'a body that lies still is told once');
  rat.corpseMarker.pos = [rat.corpseMarker.pos[0] + BODY_PLACE_MOVED_M / 2, rat.corpseMarker.pos[1], rat.corpseMarker.pos[2]];
  report(R);
  assert.equal(rowsFor().length, before + 1, 'nor for a nudge');
  rat.corpseMarker.pos = [rat.corpseMarker.pos[0] + 1, rat.corpseMarker.pos[1], rat.corpseMarker.pos[2]];
  report(R);
  assert.deepEqual(rowsFor().at(-1).slice(1, 4), rat.corpseMarker.pos, 'a body that moved is told again');
});

test('held foes: no body’s row before the corpse lies, and none for a page that cannot say where the room is', () => {
  const inRoom = (place) => [place[0] - 100, place[1], place[2] - 200];
  const foe = { ai: { yaw: 1.5 }, corpseMarker: null };
  assert.equal(bodyPlaceRow(3, foe, inRoom), null, 'no corpse yet');
  foe.corpseMarker = { pos: [110, 0, 210] };
  assert.equal(bodyPlaceRow(3, foe, () => null), null, 'no frame for the room');
  const row = bodyPlaceRow(3, foe, inRoom);
  assert.deepEqual(row, [3, 10, 0, 10, 1.5], 'a standing foe’s shape, so an older server passes it by');
  assert.deepEqual(bodyPlaceRow(3, foe, inRoom), row, 'told again until its frame went');
  bodyPlaceTold(foe, row);
  assert.equal(bodyPlaceRow(3, foe, inRoom), null);
});
