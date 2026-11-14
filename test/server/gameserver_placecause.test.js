// What explains a long placement of a body in a dungeon or a building (game-server/src/placeCause.js), and the two
// laws a seat's shadow judges one by (shadow.js, GS_PLACES): the log mode, where a placement with a cause spends no
// banked jump and one with none is said, and `on`, where one with none is a warp, the first placement in a dungeon too.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readInputBatch, encodeFrame } from '../../src/net/gsWire.js';
import { ACTION_FLAGS } from '../../src/world/rdbLayout.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { MovementShadow, JUMP_BANK } from '../../game-server/src/shadow.js';
import { PlaceCauses, placeSpots, noteSavedPlaces, placeLawFromEnv, PLACE_LAWS, PLACE_LAW, PLACE_NEAR_M, PLACE_BELOW_M, STOOD_STEP_M, GRANT_MS } from '../../game-server/src/placeCause.js';
import { carryOut, carryIn } from '../../game-server/src/seatEvents.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { INTERIOR_MARKER } from '../../src/world/interior/interiorLayout.js';
import { recordStats } from '../../game-server/src/character.js';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { FieldBody, FIELD_PLACE_M, FIELD_SLACK_M, fieldMps } from '../../game-server/src/fieldBody.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
/** Mantellan Crux, a maze of teleporters. */
const CRUX = 'dungeon:m1001';
/** A shop of Daggerfall city (tools/lib/playStage.mjs SHOP). */
const SHOP = 'interior:m56939654.65792';
const ROOT = new URL('../../', import.meta.url);
const STATS = { speed: 50, running: 30, swimming: 30 };
const STILL = encodeFrame(1 / 60, { forward: 0, strafe: 0 }, 0, 0);

/** Each teleporter's far end in a level, in the room's frame, as the page's ActionSystem resolves it. */
function farEnds(level) {
  const out = [];
  for (const b of level.dungeon.blocks)
    for (const link of b.layout.actionLinks.values()) {
      if (link.action?.actionFlag !== ACTION_FLAGS.Teleport) continue;
      const e = b.layout.objectPositions.get(link.action.nextObject);
      if (e) out.push([e.x + b.originX, e.y, e.z + b.originZ]);
    }
  return out;
}

/** A point of a level far from every cause: the middle of its last block, at the way in's height. */
function deepOf(level) {
  const b = level.dungeon.blocks.at(-1);
  const p = [b.originX + 25.6, level.dungeon.startMarker.y, b.originZ + 25.6];
  assert.equal(new PlaceCauses({ level }).of(p, 0, 0), null, 'nothing explains it (guard)');
  return p;
}

/** A shadow on `level` under `law`, enforced, with what it flagged and sent and a way to send batches on its clock. */
function seated(level, law, { enforce = true } = {}) {
  const flags = [];
  const sent = [];
  const said = [];
  const shadow = new MovementShadow({ level, stats: STATS, report: (f) => flags.push(f.why), enforce, send: (f) => sent.push(f) });
  shadow.placeLaw = law;
  shadow.said = (line) => said.push(line);
  let now = 0;
  const say = (p, anchor = false, ms = 50) => {
    shadow.push(readInputBatch({ f: [STILL], p: [...p], ...(anchor ? { anchor: true } : {}), n: shadow.fixN }));
    shadow.step((now += ms));
  };
  return { shadow, flags, sent, said, say };
}

test('place: the law is log unless GS_PLACES says on, and nothing else is a law', () => {
  assert.deepEqual([...PLACE_LAWS], ['log', 'on']);
  assert.deepEqual([placeLawFromEnv(undefined), placeLawFromEnv(''), placeLawFromEnv('log'), placeLawFromEnv('on')], ['log', 'log', 'log', 'on']);
  assert.throws(() => placeLawFromEnv('bank'), /GS_PLACES must be one of log, on/);
  assert.equal(PLACE_LAW, 'log', 'as the beta runs');
});

test('place: a placement is caused by a spot of the room, a place the body stood, the save, its anchor, an order or a staff seat, and by nothing else', () => {
  const level = { roomKey: 'dungeon:m7', location: { dungeon: { recordElement: { header: { locationId: 77 } } } }, dungeon: { blocks: [{ originX: 0, originZ: 0, layout: { markers: [{ record: 10, x: 1, y: 0, z: 1 }, { record: 15, x: 40, y: 0, z: 40 }], actionLinks: new Map(), objectPositions: new Map() } }] } };
  const sheet = {};
  noteSavedPlaces(sheet, { position: [30, 0, 30], locationKey: 'dungeon:77', anchorPosition: { insideDungeon: true, local: [60, 0, 60] } });
  const carry = {};
  const c = new PlaceCauses({ level, carry, sheet });
  assert.equal(c.of([1.5, -2, 1], 0, 0), 'room', 'the start marker, on the floor under it');
  assert.equal(c.of([1, -PLACE_BELOW_M - 1, 1], 0, 0), null, 'too far under it');
  assert.equal(c.of([40, 0, 40], 0, 0), null, 'a foe\'s marker is no place a page puts a body');
  assert.equal(c.of([33, 0, 33], 0, 0), 'save', 'within a load\'s fall of the saved feet');
  assert.equal(c.of([60, 0, 61], 0, 0), 'anchor');
  assert.equal(c.of([80, 0, 80], 0, 0), null);
  // where the body stood is kept in the character's carries, and a seat after it has them
  c.stand([80, 0, 80]);
  assert.equal(c.of([80 + STOOD_STEP_M, 0, 80], 0, 0), 'stood');
  const again = new PlaceCauses({ level, carry: carryIn(carryOut({ ...carry, tally: {}, swing: { n: 0 }, jump: { n: 0 } })), sheet });
  assert.equal(again.of([80, 0, 80], 0, 0), 'stood', 'over a thread\'s edge too');
  // the run a batch made after it landed widens the reach
  assert.equal(c.of([1 + PLACE_NEAR_M + 1, 0, 1], 0, 0), null);
  assert.equal(c.of([1 + PLACE_NEAR_M + 1, 0, 1], 1.5, 0), 'room');
  // an order lands once, and not past its time
  c.grant([120, 0, 120], 0);
  assert.equal(c.of([120, 0, 120], 0, GRANT_MS + 1), null);
  c.grant([120, 0, 120], 0);
  assert.deepEqual([c.of([120, 0, 120], 0, 10), c.of([120, 0, 120], 0, 20)], ['ordered', null]);
  // a save of another dungeon explains nothing here; a staff seat's word explains anything
  const other = {};
  noteSavedPlaces(other, { position: [30, 0, 30], locationKey: 'dungeon:78' });
  assert.equal(new PlaceCauses({ level, sheet: other }).of([30, 0, 30], 0, 0), null);
  assert.equal(new PlaceCauses({ level, staff: true }).of([500, 0, 500], 0, 0), 'staff');
});

test('place: Mantellan Crux\'s spots hold every teleporter\'s far end and its way in', { skip }, () => {
  const level = dungeonLevel(files, CRUX, undefined, { reach: 'all' });
  const ends = farEnds(level);
  assert.ok(ends.length >= 10, `a maze: ${ends.length}`);
  const spots = placeSpots(level);
  for (const e of ends) assert.ok(spots.some((p) => p[0] === e[0] && p[1] === e[1] && p[2] === e[2]), String(e));
  const m = level.dungeon.startMarker;
  assert.equal(new PlaceCauses({ level }).of([m.x, m.y, m.z], 0, 0), 'room');
});

test('place: in the log mode a teleporter ride spends no banked jump, however many come; one with no cause spends the bank and is said', { skip }, () => {
  const level = dungeonLevel(files, CRUX, undefined, { reach: 'all' });
  const ends = farEnds(level);
  const m = level.dungeon.startMarker;
  const S = seated(level, 'log');
  S.say([m.x, m.y, m.z]);
  for (const e of ends.slice(0, JUMP_BANK + 4)) S.say(e, true, 1000);
  assert.deepEqual([S.flags, S.shadow.caused, S.shadow.jumps], [[], JUMP_BANK + 5, JUMP_BANK], 'the way in and each ride');
  // a warp to where no cause stands: the bank pays, and the line says it
  S.say(deepOf(level), true, 50);
  assert.deepEqual([S.flags, S.shadow.jumps, S.shadow.uncaused], [[], JUMP_BANK - 1, 1]);
  assert.match(S.said[0], /^placed with no cause the server knows [\d.]+ m at /);
});

test('place: under the law a first placement in a dungeon away from every cause is put back at the way in, and a jump with no cause at once', { skip }, () => {
  const level = dungeonLevel(files, CRUX, undefined, { reach: 'all' });
  const m = level.dungeon.startMarker;
  const deep = deepOf(level);
  const A = seated(level, 'on');
  A.say(deep);
  assert.deepEqual(A.flags, ['placed']);
  A.shadow.step(2000);
  const fix = A.sent.find((f) => f.t === 'fix');
  assert.deepEqual([fix.why, fix.p.map(Math.round)], ['placed', [m.x, m.y, m.z].map(Math.round)]);
  // its way in stands, and then a warp with no cause is put back, with no bank
  const B = seated(level, 'on');
  B.say([m.x, m.y, m.z]);
  assert.deepEqual(B.flags, []);
  B.say(deep, true);
  assert.deepEqual(B.flags, ['jump']);
  // and the teleporters stand however many come
  const C = seated(level, 'on');
  C.say([m.x, m.y, m.z]);
  for (const e of farEnds(level).slice(0, JUMP_BANK + 4)) C.say(e, true, 500);
  assert.deepEqual([C.flags, C.shadow.caused], [[], JUMP_BANK + 5]);
  // a place the server ordered, then back to it from the way in: where the body stood is a cause
  const D = seated(level, 'on');
  D.say([m.x, m.y, m.z]);
  D.shadow.causes.grant(deep, 0);
  D.say(deep, true);
  D.say(deep);
  D.say([m.x, m.y, m.z], true);
  D.say(deep, true);
  assert.deepEqual([D.flags, D.shadow.caused], [[], 4]);
});

test('place: a building’s spots hold its door landings, beds and ladders', { skip }, async () => {
  const level = await interiorLevel(files, SHOP, ROOT);
  const kinds = new Set([INTERIOR_MARKER.ENTER, INTERIOR_MARKER.REST, INTERIOR_MARKER.LADDER_BOTTOM, INTERIOR_MARKER.LADDER_TOP]);
  const marks = (level.markers ?? []).filter((mk) => kinds.has(mk.type));
  assert.ok(marks.length > 0, 'the building says where a body is put (guard)');
  const spots = placeSpots(level);
  for (const mk of marks) assert.ok(spots.some((p) => p[0] === mk.x && p[1] === mk.y && p[2] === mk.z), JSON.stringify(mk));
  assert.equal(new PlaceCauses({ level }).of([marks[0].x, marks[0].y + 0.1, marks[0].z], 0, 0), 'room');
  // a shop has no bed or ladder: a building that has them is put at each, and at no marker of another kind
  const inn = { roomKey: 'interior:m1.2', markers: [{ type: INTERIOR_MARKER.REST, x: 4, y: 0, z: 4 }, { type: INTERIOR_MARKER.LADDER_TOP, x: 20, y: 6, z: 4 }, { type: 0, x: 40, y: 0, z: 4 }] };
  const c = new PlaceCauses({ level: inn });
  assert.deepEqual([c.of([4, 0, 4], 0, 0), c.of([20, 6, 4], 0, 0), c.of([40, 0, 4], 0, 0)], ['room', 'room', null]);
});

test('place: a record restored from a save keeps the feet it was saved at in this dungeon, and its anchor', { skip }, async () => {
  const level = dungeonLevel(files, CRUX, undefined, { reach: 'all' });
  const deep = deepOf(level);
  const snap = JSON.parse(await characterSave(ARENA2, { name: 'Saver' }));
  snap.position = deep;
  snap.locationKey = `dungeon:${level.location.dungeon.recordElement.header.locationId}`;
  snap.anchorPosition = { insideDungeon: true, local: [deep[0], deep[1], deep[2] + 30] };
  const { sheet } = await recordStats(JSON.stringify(snap), { arena2: ARENA2 });
  const c = new PlaceCauses({ level, sheet });
  assert.deepEqual([c.of(deep, 0, 0), c.of([deep[0], deep[1], deep[2] + 30], 0, 0)], ['save', 'anchor']);
});

test('place: in a cell a placement past a few metres is asked its cause; one with none is said and stands under the log law, and under the law is held to the pace', () => {
  const level = { roomKey: 'world:12,27' };
  const batch = (x, at) => ({ frames: [[0.05, 0, 0, 1, 0, 0]], pos: [x, 0, 0], anchor: true, at });
  const body = (law) => {
    const b = new FieldBody({ level });
    b.causes = new PlaceCauses({ level, carry: {} });
    b.placeLaw = law;
    b.said = (line) => b.lines.push(line);
    b.lines = [];
    const put = (x, at) => {
      b.push(batch(x, at));
      b.step(at);
    };
    return { b, put };
  };
  const L = body('log');
  L.put(10_000, 1000);
  L.put(10_000 + FIELD_PLACE_M, 1050);
  assert.deepEqual([L.b.caused, L.b.uncaused], [0, 0], 'the first word and a short placement are not asked');
  L.put(20_000, 1100);
  assert.deepEqual([L.b.motor.pos[0], L.b.uncaused, L.b.far], [20_000, 1, 0], 'one with none stands');
  assert.match(L.b.lines[0], /^placed with no cause the server knows 9990\.0 m at 20000\.0,0\.0,0\.0$/);
  L.put(10_000, 1150);
  assert.deepEqual([L.b.motor.pos[0], L.b.caused], [10_000, 1], 'back where it stood');
  const O = body('on');
  O.put(10_000, 1000);
  O.put(20_000, 1100);
  assert.deepEqual([O.b.uncaused, O.b.far], [1, 1]);
  assert.ok(Math.abs(O.b.motor.pos[0] - (10_000 + fieldMps(null, level.roomKey) * 0.1 + FIELD_SLACK_M)) < 1e-6, String(O.b.motor.pos[0]));
});
