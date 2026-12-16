import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { PlayerMotor } from '../../src/player/motor.js';
import { loadGameFiles, dungeonLevel, createLevelSource } from '../../game-server/src/levels.js';
import { ActGate } from '../../game-server/src/acts.js';
import { markerActs } from '../../src/world/actionSystem.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
/** Two Daggerfall dungeons: a five-block cemetery and an eleven-block castle. */
const CEMETERY = 'dungeon:m131233';
const CASTLE = 'dungeon:m9570447';

test('levels: the server lays a dungeon out from the game files, its room key its own', { skip }, () => {
  for (const key of [CEMETERY, CASTLE]) {
    const level = dungeonLevel(files, key);
    assert.ok(level, key);
    assert.equal(level.roomKey, key);
    assert.ok(level.dungeon.blocks.length >= 5);
    const start = level.dungeon.startMarker;
    const down = level.collider.raycast([start.x, start.y + 0.5, start.z], [0, -1, 0], 4);
    assert.ok(down < 4, `${key}: a floor under the start marker`);
  }
});

test('levels: a body stood at the start marker comes to rest on the floor the server built', { skip }, () => {
  const level = dungeonLevel(files, CEMETERY);
  const start = level.dungeon.startMarker;
  const motor = new PlayerMotor(level.collider, { speed: 50, running: 30, swimming: 30 });
  motor.spawn(start.x, start.y, start.z);
  for (let i = 0; i < 60; i++) motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  assert.equal(motor.grounded, true);
  assert.ok(Math.abs(motor.pos[1] - start.y) < 2, 'it did not fall through');
});

test('levels: a key whose size is not the one the online world builds, an unknown id or a town builds nothing', { skip }, async () => {
  assert.equal(dungeonLevel(files, `${CEMETERY}.s`), null, 'the cemetery is built whole online');
  assert.equal(dungeonLevel(files, 'dungeon:m1'), null);
  const levelOf = createLevelSource(ARENA2);
  assert.equal(levelOf('town:m131233'), null);
  assert.equal((await levelOf('interior:m1.1'))?.field, true, 'a building of no Bay town is a room with no walls, as one past the Bay (interiors.js openBuilding)');
  assert.ok(levelOf(CEMETERY));
});

test('levels: the doors and platforms are the client build\'s, keyed alike, and a door opened by its records stands where the client\'s does', { skip }, () => {
  const client = dungeonLevel(files, CASTLE);
  const server = dungeonLevel(files, CASTLE);
  const doors = [...client.actions.objects.values()].filter((o) => o.kind === 'door');
  assert.ok(doors.length > 0, 'the castle has doors');
  assert.deepEqual([...server.actions.objects.keys()], [...client.actions.objects.keys()]);
  const door = doors.find((o) => !(o.currentLockValue > 0)) ?? doors[0];
  assert.ok(server.collider.bucketBoxes().some((b) => b.key === door.key), 'a closed door is a wall on the server');
  const sent = [];
  client.actions.onChanged = (records) => sent.push(...records);
  client.actions.toggleDoor(door, true);
  assert.ok(sent.length > 0, 'the open is a change record');
  server.actions.applyRemote(sent);
  for (let i = 0; i < 60; i++) {
    client.actions.update(0.05);
    server.actions.update(0.05);
  }
  const boxOf = (level) => level.collider.bucketBoxes().find((b) => b.key === door.key);
  assert.notDeepEqual(boxOf(server), boxOf(dungeonLevel(files, CASTLE)), 'it moved');
  assert.deepEqual(boxOf(server), boxOf(client));
});

test('levels: a torch that works a lever is on the server, and its press from the torch opens the far platforms', { skip }, () => {
  // Shedungent: block S0000060's torches 10819 and 14012 each drop the ramp to the Unicorn Horn (10971 -> 10913 -> 10855)
  const SHEDUNGENT = 'dungeon:m728811286';
  const client = dungeonLevel(files, SHEDUNGENT);
  const server = dungeonLevel(files, SHEDUNGENT);
  assert.deepEqual([...server.actions.objects.keys()], [...client.actions.objects.keys()]);
  assert.equal(server.actions.objects.get('act:2:14012')?.kind, 'moveFlat', 'the torch is a lever the server knows');
  assert.equal(server.actions.objects.get('act:2:10819')?.kind, 'moveFlat');
  const sent = [];
  client.actions.onChanged = (records) => sent.push(...records);
  client.actions.activate('act:2:14012');
  const platforms = ['act:2:10971', 'act:2:10913', 'act:2:10855'];
  assert.deepEqual(platforms.filter((k) => !sent.some((r) => r.key === k)), [], 'the press moves all three');
  assert.ok(sent.findIndex((r) => r.key === 'act:2:14012') > sent.findIndex((r) => r.key === 'act:2:10971'), 'the torch is listed last');
  // where a player stood to press it, 16 to 26 m from the platforms
  const { admitted, refused } = new ActGate(server.actions).admit(sent, { at: [-9.69, 32, 70.62], sole: false, nowMs: 0 });
  assert.deepEqual(refused, []);
  server.actions.applyRemote(admitted);
  for (const k of platforms) assert.equal(server.actions.objects.get(k).state, 'forward', k);
  for (let i = 0; i < 400; i++) {
    client.actions.update(0.05);
    server.actions.update(0.05);
  }
  for (const k of [...platforms, 'act:2:14012']) {
    const [s, c] = [server, client].map((l) => l.actions.objects.get(k));
    assert.equal(s.state, 'end', `${k} settles`);
    assert.deepEqual([...(s.pos ?? s.matrix)], [...(c.pos ?? c.matrix)], `${k} where the page's stands`);
  }
});

test('levels: the Benefactor\'s riddle answered in the Mantellan Crux opens the trap door far below it', { skip }, () => {
  // block S0000001: the Benefactor (flat 32772, TEXT.RSC 5423) is a Direct relay whose answer sets off the trap door 14357
  const CRUX = 'dungeon:m1001';
  const client = dungeonLevel(files, CRUX);
  const server = dungeonLevel(files, CRUX);
  const benefactor = client.actions.objects.get('act:1:32772');
  assert.equal(client.actions.nextOf(benefactor)?.key, 'act:1:14357');
  const sent = [];
  client.actions.onChanged = (records) => sent.push(...records);
  let answer = null;
  client.actions.onShowTextInput = (id, submit) => {
    assert.equal(id, 5423);
    answer = submit;
  };
  client.actions.receive(benefactor, 'Direct');
  answer('nobody');
  assert.deepEqual(sent, [], 'the press and a wrong answer change nothing');
  answer('Benefactor');
  assert.deepEqual(sent.map((r) => [r.key, r.state]), [['act:1:14357', 'forward']]);
  // where a player stood at the Benefactor on live, 36 m from the trap door
  const gate = (at) => new ActGate(server.actions).admit(sent, { at, sole: false, nowMs: 0 });
  const { admitted, refused } = gate([-35.17, 32, 29.35]);
  assert.deepEqual(refused, []);
  assert.deepEqual(admitted, sent);
  assert.ok(gate([-35.17, 32, 0]).refused[0].metres > 30, 'a body out of the Benefactor\'s reach still opens nothing');
});

test('levels: every acting flat and marker stands on the server, an enemy marker\'s excepted', { skip }, () => {
  let flats = 0;
  let markers = 0;
  for (const key of [CASTLE, 'dungeon:m728811286']) {
    const { dungeon, actions } = dungeonLevel(files, key);
    for (const [bi, b] of dungeon.blocks.entries()) {
      for (const f of b.layout.flats.filter((f) => f.action)) {
        flats++;
        assert.ok(actions.objects.has(`act:${bi}:${f.position}`), `${key} flat ${bi}:${f.position}`);
      }
      for (const m of b.layout.markers.filter((m) => m.action)) {
        if (markerActs(m)) markers++;
        assert.equal(actions.objects.has(`act:${bi}:${m.position}`), markerActs(m), `${key} marker ${bi}:${m.position}`);
      }
    }
  }
  assert.ok(flats > 0 && markers > 0, `${flats} flats and ${markers} markers act in the two`);
});

test('levels: an enemy marker\'s action never runs, as DFU sets the marker inactive', () => {
  const action = { actionFlag: 1 };
  assert.equal(markerActs({ record: 15, action }), false);
  assert.equal(markerActs({ record: 16, action }), false);
  assert.equal(markerActs({ record: 10, action }), true);
  assert.equal(markerActs({ record: 10, action: null }), false);
});

test('levels: the water surface is the block the point stands in, none where the block is dry', { skip }, () => {
  const level = dungeonLevel(files, CASTLE);
  for (const b of level.dungeon.blocks) {
    const surf = level.waterSurfaceYAt(b.originX + 1, b.originZ + 1);
    if (b.layout.waterLevel === 10000) assert.equal(surf, null);
    else assert.ok(Number.isFinite(surf));
  }
  assert.equal(level.waterSurfaceYAt(-1e6, -1e6), null, 'outside every block');
});
