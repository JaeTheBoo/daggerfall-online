import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { PlayerMotor } from '../../src/player/motor.js';
import { trs, multiply } from '../../src/world/mat4.js';
import { buildInteriorContext } from '../../src/scenes/interiorContext.js';
import { encodeFrame, readInputBatch } from '../../src/net/gsWire.js';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { interiorLevel, interiorKeyParts } from '../../game-server/src/interiors.js';
import { MovementShadow, sameTurn } from '../../game-server/src/shadow.js';
import { layoutRoomKey } from '../../src/world/interior/interiorShared.js';
import { BUILDING_KEY_0 } from '../../src/systems/talk/talkTopics.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const ROOT = new URL('../../', import.meta.url);
const STATS = { speed: 50, running: 30, swimming: 30 };
/** Tigonus: in Daggerfall's own layout a jeweller's at block (1, 1), and in both town packs a farm at block (0, 2). */
const SHOP = 'interior:m56939654.65792';
const FARM = 'interior:m56939654.50332164';
/** Two houses an honest walk was once flagged in: both town packs. */
const PACK_HOUSES = ['interior:m56939654.50463244', 'interior:m56939654.50659852'];
/** The Dirty Fawn Pub by Wayrest: a town of one block, its first building the inn. Beautiful Villages stands the inn a
 *  quarter turn from Daggerfall's own layout, so a room read under the wrong packs puts every wall elsewhere. */
const PUB = 94567734;
const pubRoom = (/** @type {string|null} */ layout) => `interior:m${PUB}.${layoutRoomKey(BUILDING_KEY_0, layout)}`;

test('interiors: a building room names its town, the packs its town was laid out in, and its block and record', () => {
  assert.deepEqual(interiorKeyParts(FARM), { mapId: 56939654, vendors: ['beautiful-villages', 'beautiful-cities'], x: 0, y: 2, record: 4 });
  assert.deepEqual(interiorKeyParts(SHOP), { mapId: 56939654, vendors: [], x: 1, y: 1, record: 0 });
  assert.equal(interiorKeyParts(`${SHOP}.i0123456789abcdef.0123abcd`).record, 0, 'an instance is its public room\'s building');
  assert.equal(interiorKeyParts('dungeon:m131233'), null);
});

test('interiors: the first building of a town names the packs its page laid the town with, as every other does (mutants: the tag by division alone)', () => {
  const first = { mapId: PUB, x: 0, y: 0, record: 0 };
  assert.deepEqual(interiorKeyParts(pubRoom(null)), { ...first, vendors: [] });
  assert.deepEqual(interiorKeyParts(pubRoom('beautiful-villages@1.0.0')), { ...first, vendors: ['beautiful-villages'] });
  assert.deepEqual(interiorKeyParts(pubRoom('beautiful-cities@0.5.0')), { ...first, vendors: ['beautiful-cities'] });
  assert.deepEqual(interiorKeyParts(pubRoom('beautiful-villages+beautiful-cities')), { ...first, vendors: ['beautiful-villages', 'beautiful-cities'] });
});

test('interiors: an inn that is its town\'s first building stands as its page\'s layout turns it, so its walls and doors are the page\'s', { skip }, async () => {
  const villages = await interiorLevel(files, `${pubRoom('beautiful-villages@1.0.0')}.i0123456789abcdef.0123abcd`, ROOT);
  const classic = await interiorLevel(files, pubRoom(null), ROOT);
  assert.equal(villages.interior.block, 'TVRNAS05.RMB');
  assert.equal(classic.interior.block, 'TVRNAS05.RMB');
  assert.ok(sameTurn(villages.interior.turn, [0, 1, -1, 0]), `the packs' inn turned a quarter: ${villages.interior.turn}`);
  assert.ok(sameTurn(classic.interior.turn, [1, 0, 0, 1]), `Daggerfall's own inn unturned: ${classic.interior.turn}`);
});

test('interiors: a room is judged only while the client stands its building as the server does', () => {
  assert.equal(sameTurn([0, -1, 1, 0], [1e-16, -1, 1, 1e-16]), true);
  assert.equal(sameTurn([1, 0, 0, 1], [0, -1, 1, 0]), false);
  assert.equal(sameTurn(null, [1, 0, 0, 1]), false);
  assert.deepEqual(readInputBatch({ f: [], p: [0, 0, 0], o: [1, 0, 0, 1] }).turn, [1, 0, 0, 1]);
  assert.equal(readInputBatch({ f: [], p: [0, 0, 0], o: [1, 0, 0] }), null);
  assert.equal(readInputBatch({ f: [], p: [0, 0, 0], o: [5, 0, 0, 1] }), null);
});

test('interiors: the server builds a building from the game files in its town\'s own layout, and nothing where that layout has no such building', { skip }, async () => {
  const farm = await interiorLevel(files, FARM, ROOT);
  assert.equal(farm.interior.block, 'WALLAA11.FARMAA02.RMB', 'the packs\' farm');
  const plain = await interiorLevel(files, 'interior:m56939654.516', ROOT);
  assert.equal(plain, null, 'Daggerfall\'s own block there is a wall with no fifth building');
  const shop = await interiorLevel(files, SHOP, ROOT);
  assert.equal(shop.interior.block, 'GEMSAL03.RMB');
  assert.equal((await interiorLevel(files, FARM, ROOT)).interior.block, farm.interior.block, 'and the packs again after the plain town');
  assert.ok(shop.enter.length > 0);
  const [x, y, z] = shop.enter[0];
  assert.ok(shop.collider.raycast([x, y + 0.5, z], [0, -1, 0], 4) < 4, 'a floor under the way in');
});

test('interiors: the server\'s room is the client\'s less the door\'s place - its doors keyed alike and standing alike', { skip }, async () => {
  const server = await interiorLevel(files, SHOP, ROOT);
  const turn = trs(0, 0, 0, 0, 0, 0);
  for (const [i, v] of [0, 2, 8, 10].entries()) turn[v] = server.interior.turn[i];
  const at = [1234.5, 67.25, -890.75];
  const block = server.interior.dfBlock;
  const client = await buildInteriorContext(files.models, block, block.index, 0, 0, 0, multiply(trs(...at, 0, 0, 0), turn), {});
  const doors = (level) => [...level.actions.objects.values()].filter((o) => o.kind === 'door');
  assert.equal(doors(server).length, 4);
  assert.deepEqual(doors(server).map((o) => o.key), doors(client).map((o) => o.key));
  const box = (level, key) => level.collider.bucketBoxes().find((b) => b.key === key);
  for (const o of doors(server)) {
    const s = box(server, o.key);
    const c = box(client, o.key);
    for (let k = 0; k < 3; k++) {
      assert.ok(Math.abs(c.min[k] - at[k] - s.min[k]) < 1e-3, `${o.key} min ${k}`);
      assert.ok(Math.abs(c.max[k] - at[k] - s.max[k]) < 1e-3, `${o.key} max ${k}`);
    }
  }
});

test('interiors: a house stands with its furniture, whatever a client says of it', { skip }, async () => {
  const house = await interiorLevel(files, PACK_HOUSES[1], ROOT);
  const pieces = () => house.collider.bucketBoxes().filter((b) => b.key.startsWith('base:')).length;
  assert.ok(pieces() > 0, 'its furniture is solid, as every client stands it');
  const shadow = new MovementShadow({ level: house, stats: STATS, report: () => {} });
  shadow.push(readInputBatch({ f: [], p: house.enter[0], anchor: true, o: house.interior.turn }));
  shadow.step(50);
  const before = pieces();
  const claim = readInputBatch({ f: [], p: house.enter[0], anchor: true, o: house.interior.turn, home: true });
  assert.ok(claim, 'a word the wire ignores, so the batch stands');
  shadow.push(claim);
  shadow.step(100);
  assert.equal(pieces(), before, 'saying it is a home takes nothing out');
});

test('interiors: a home listed by the account service takes out only the pieces its owner took out', { skip }, async () => {
  const house = await interiorLevel(files, PACK_HOUSES[1], ROOT);
  const solid = () => house.collider.bucketBoxes().filter((b) => b.key.startsWith('base:')).map((b) => b.key).sort();
  const all = solid();
  const out = all[0].slice('base:'.length);
  house.standHidden([out]);
  assert.deepEqual(solid(), all.slice(1), 'the one piece its owner took out');
  house.standHidden([]);
  assert.deepEqual(solid(), all, 'a list read again puts a piece back');
});

test('interiors: an honest walk in a building raises no flag, a walk through its wall does, and a client saying it stands the building otherwise is flagged and judged all the same', { skip }, async () => {
  const level = await interiorLevel(files, SHOP, ROOT);
  const [x, y, z] = level.enter[0];
  const walk = (motorOf, turn, steps = 120, yaw = 0) => {
    const client = new PlayerMotor(level.collider, STATS);
    client.spawn(x, y, z);
    for (let i = 0; i < 30; i++) client.update(1 / 60, { forward: 0, strafe: 0 }, 0);
    const shadow = new MovementShadow({ level, stats: STATS, report: () => {} });
    let now = 0;
    shadow.push(readInputBatch({ f: [], p: [...client.pos], anchor: true, o: turn }));
    shadow.step((now += 50));
    for (let b = 0; b < steps / 3; b++) {
      const f = [];
      for (let i = 0; i < 3; i++) {
        motorOf(client, yaw);
        f.push(encodeFrame(1 / 60, { forward: 1, strafe: 0 }, yaw, 0));
      }
      shadow.push(readInputBatch({ f, p: [...client.pos] }));
      shadow.step((now += 50));
    }
    return shadow;
  };
  const honest = (m, yaw) => m.update(1 / 60, { forward: 1, strafe: 0 }, yaw);
  const ghost = (m, yaw) => {
    m.pos[0] += Math.sin(yaw) * 0.2;
    m.pos[2] -= Math.cos(yaw) * 0.2;
  };
  for (const yaw of [0, Math.PI / 2, Math.PI, -Math.PI / 2]) {
    const shadow = walk(honest, level.interior.turn, 240, yaw);
    assert.equal(shadow.flags, 0, `yaw ${yaw}`);
    assert.ok(shadow.judged >= 70, `yaw ${yaw}: judged, not only anchored`);
    assert.match(shadow.summary(), /batches judged, 0 free, 0 anchored, 0 flags, building stood alike$/);
  }
  assert.ok(walk(ghost, level.interior.turn).flags > 0, 'through the walls');
  const otherwise = walk(ghost, [1, 0, 0, 1].map((v, i) => (level.interior.turn[i] === v ? -v || 1 : v)));
  assert.ok(otherwise.flags > 1, 'flagged for it, and for the walls');
  assert.ok(otherwise.judged > 0, 'its word does not take it out of judgement');
  assert.match(otherwise.summary(), /building stood otherwise$/);
});


/** A body walking a house as the client builds it, every way and into everything, judged by the server's room. */
async function roamHouse(key, move) {
  const server = await interiorLevel(files, key, ROOT);
  const turn = trs(0, 0, 0, 0, 0, 0);
  for (const [i, v] of [0, 2, 8, 10].entries()) turn[v] = server.interior.turn[i];
  const client = await buildInteriorContext(files.models, server.interior.dfBlock, server.interior.dfBlock.index, interiorKeyParts(key).record, 0, 0, turn, {});
  const body = new PlayerMotor(client.collider, STATS);
  const [x, y, z] = server.enter[0];
  body.spawn(x, y, z);
  for (let i = 0; i < 30; i++) body.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  const why = [];
  const shadow = new MovementShadow({ level: server, stats: STATS, report: (f) => why.push(f.why) });
  let now = 0;
  shadow.push(readInputBatch({ f: [], p: [...body.pos], anchor: true, o: server.interior.turn }));
  shadow.step((now += 50));
  for (let b = 0; b < 600; b++) {
    const yaw = Math.floor(b / 20) * 2.399;
    const run = b % 40 < 20;
    const f = [];
    for (let i = 0; i < 3; i++) {
      const jump = b % 16 === 0 && i === 0;
      move(body, yaw, run, jump);
      f.push(encodeFrame(1 / 60, { forward: 1, strafe: 0, run, jump }, yaw, 0));
    }
    shadow.push(readInputBatch({ f, p: [...body.pos] }));
    shadow.step((now += 50));
  }
  return { shadow, why };
}

test('interiors: an honest walk round a house\'s furniture raises no flag', { skip }, async () => {
  for (const key of PACK_HOUSES) {
    const { shadow, why } = await roamHouse(key, (m, yaw, run, jump) => m.update(1 / 60, { forward: 1, strafe: 0, run, jump }, yaw));
    assert.equal(shadow.flags, 0, `${key}: ${why.join(', ')}`);
    assert.ok(shadow.judged > 500, `${key}: judged`);
  }
});

test('interiors: a house\'s walls still hold - a body walking through them at a walk is flagged for the wall', { skip }, async () => {
  for (const key of PACK_HOUSES) {
    const { why } = await roamHouse(key, (m, yaw) => {
      m.pos[0] += Math.sin(yaw) * 0.04;
      m.pos[2] -= Math.cos(yaw) * 0.04;
    });
    assert.ok(why.includes('wall'), `${key}: ${why.join(', ')}`);
  }
});
