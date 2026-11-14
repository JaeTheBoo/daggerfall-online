import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { PlayerMotor } from '../../src/player/motor.js';
import { loadGameFiles, dungeonLevel, createLevelSource } from '../../game-server/src/levels.js';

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

test('levels: the water surface is the block the point stands in, none where the block is dry', { skip }, () => {
  const level = dungeonLevel(files, CASTLE);
  for (const b of level.dungeon.blocks) {
    const surf = level.waterSurfaceYAt(b.originX + 1, b.originZ + 1);
    if (b.layout.waterLevel === 10000) assert.equal(surf, null);
    else assert.ok(Number.isFinite(surf));
  }
  assert.equal(level.waterSurfaceYAt(-1e6, -1e6), null, 'outside every block');
});
