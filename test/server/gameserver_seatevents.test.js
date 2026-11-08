// What the game server sees a seat's character do (game-server/src/seatEvents.js), counted as the page counts it: a
// blow or a loose trains the weapon's skill and Critical Strike, a foe's attack in reach Dodging, a cast each effect's
// school, and the replayed body its jumps, runs and swims. Uses go at most once a second and all at once on a leave; a
// kill and a death go at once; a seat with no realm character counts nothing. Then the wiring: the room's step sends
// them, the shadow's replay counts them, and the rooms hand them to onEvent on this thread or from a room worker.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { openSeatEvents, tallyUse, tallySwing, tallyDodge, tallyCast, tallyMotion, sendUses, tellKill, tellDeath, USES_SEND_MS } from '../../game-server/src/seatEvents.js';
import { Room, RoomTable } from '../../game-server/src/rooms.js';
import { MovementShadow } from '../../game-server/src/shadow.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { stockSheet } from '../../game-server/src/character.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { SKILLS } from '../../src/systems/skills.js';
import { EFFECT_COST_TABLE, castSchool } from '../../src/systems/spellcost.js';
import { weaponSkillUsed } from '../../src/characters/weapons.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { ownEventValid } from '../../src/net/realm/ownedFields.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { encodeFrame, readInputBatch } from '../../src/net/gsWire.js';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';

const CI = `r${'c'.repeat(20)}`;

/** A seat of a realm character whose events land in `got`. */
function seated(got = []) {
  const seat = { account: 'acct-ann', name: 'Ann', ci: CI, sheet: stockSheet() };
  openSeatEvents(seat, (ev) => got.push(ev));
  return { seat, got };
}
const usesOf = (seat) => Object.fromEntries(seat.events.uses);
const templateFor = (skill) => {
  for (let i = 0; i < 1024; i++) if (weaponSkillUsed(i) === skill) return i;
  return -1;
};

test('seat events: a seat with no realm character, or a table with no feed, counts nothing', () => {
  const none = { ci: null };
  openSeatEvents(none, () => assert.fail('nothing goes'));
  assert.equal(none.events, null);
  const unfed = { ci: CI };
  openSeatEvents(unfed, null);
  assert.equal(unfed.events, null);
  for (const s of [none, unfed, null]) {
    tallyUse(s, SKILLS.Running);
    tallySwing(s, null);
    tallyDodge(s);
    tallyCast(s, { effects: [] });
    tallyMotion(s, { isRunning: true }, 1);
    sendUses(s, 0, true);
    tellKill(s, { t: 1, entity: { level: 1 } });
    tellDeath(s);
  }
});

test('seat events: a blow or a loose trains its weapon\'s skill and Critical Strike, bare hands Hand-to-Hand, and a foe\'s attack Dodging', () => {
  const { seat } = seated();
  const bow = { templateIndex: templateFor(SKILLS.Archery) };
  const sword = { templateIndex: templateFor(SKILLS.LongBlade) };
  assert.ok(bow.templateIndex >= 0 && sword.templateIndex >= 0);
  tallySwing(seat, null);
  tallySwing(seat, sword);
  tallySwing(seat, sword);
  tallySwing(seat, bow);
  tallyDodge(seat);
  assert.deepEqual(usesOf(seat), { [SKILLS.HandToHand]: 1, [SKILLS.CriticalStrike]: 4, [SKILLS.LongBlade]: 2, [SKILLS.Archery]: 1, [SKILLS.Dodging]: 1 });
});

test('seat events: a cast trains the school of each effect the cost table knows, and nothing for one it does not', () => {
  const { seat } = seated();
  const [type, subType] = Object.keys(EFFECT_COST_TABLE)[0].split(',').map(Number);
  const known = { type, subType };
  const spell = { name: 'Test', effects: [known, known, { type: -1, subType: 0 }, { type: 999, subType: 0 }] };
  tallyCast(seat, spell);
  assert.deepEqual(usesOf(seat), { [castSchool(seat.sheet, spell, known)]: 2 });
});

test('seat events: the replayed body trains Jumping each jump, Running each quarter second and Swimming each game minute', () => {
  const { seat } = seated();
  for (let i = 0; i < 10; i++) tallyMotion(seat, { isRunning: true }, 0.1);
  tallyMotion(seat, { jumped: true }, 1 / 60);
  tallyMotion(seat, { jumped: true, isRunning: true }, 0.05);
  const swimS = 1 / CLASSIC_MINUTES_PER_SECOND;
  tallyMotion(seat, { swimming: true }, swimS * 0.6);
  tallyMotion(seat, { swimming: true }, swimS * 0.6);
  tallyMotion(seat, { isRunning: true }, 0);
  assert.deepEqual(usesOf(seat), { [SKILLS.Running]: 4, [SKILLS.Jumping]: 2, [SKILLS.Swimming]: 1 }, '1.05 s of running is four quarters');
});

test('seat events: uses go at most once a second, gathered, and at once when the seat leaves; a kill and a death go at once', () => {
  const { seat, got } = seated();
  tallyUse(seat, SKILLS.Running, 3);
  sendUses(seat, 1000);
  tallyUse(seat, SKILLS.Running, 2);
  tallyUse(seat, SKILLS.Dodging);
  sendUses(seat, 1000 + USES_SEND_MS - 1);
  assert.equal(got.length, 1, 'not again within the second');
  sendUses(seat, 1000 + USES_SEND_MS);
  sendUses(seat, 5000);
  tallyUse(seat, SKILLS.Jumping);
  sendUses(seat, 5001, true);
  tellKill(seat, { t: 7, entity: { level: 4.6 } });
  tellKill(seat, { t: -2, entity: {} });
  tellDeath(seat);
  assert.deepEqual(got, [
    { ci: CI, k: 'use', u: { [SKILLS.Running]: 3 } },
    { ci: CI, k: 'use', u: { [SKILLS.Running]: 2, [SKILLS.Dodging]: 1 } },
    { ci: CI, k: 'use', u: { [SKILLS.Jumping]: 1 } },
    { ci: CI, k: 'kill', t: 7, l: 4 },
    { ci: CI, k: 'kill', t: 0, l: 0 },
    { ci: CI, k: 'death' },
  ]);
  assert.ok(got.every(ownEventValid), 'each one the home applies');
});

test('seat events: the room\'s step sends each seat\'s uses, and the shadow\'s replay counts a run and a jump', () => {
  const quad = (x0, z0, x1, z1, y) => [x0, y, z0, x1, y, z0, x1, y, z1, x0, y, z0, x1, y, z1, x0, y, z1];
  const collider = colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'floor', tris: quad(-60, -60, 60, 60, 0) }] });
  const { seat, got } = seated();
  const stats = { speed: 50, running: 30, swimming: 30 };
  seat.shadow = new MovementShadow({ level: { collider }, stats, report: () => {}, moved: (m, dt) => tallyMotion(seat, m, dt) });
  const room = new Room('dungeon:m1');
  room.players.set(seat.account, seat);
  const client = new PlayerMotor(collider, stats);
  client.spawn(0, 0, 0);
  for (let i = 0; i < 30; i++) client.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  seat.shadow.push(readInputBatch({ f: [], p: [...client.pos], anchor: true, a: client._acc }));
  let now = 0;
  room.step((now += 50));
  let jumps = 0;
  for (let b = 0; b < 40; b++) {
    const f = [];
    const j = [];
    for (let i = 0; i < 3; i++) {
      const input = { forward: 1, strafe: 0, run: true, jump: b === 20 && i === 0 };
      client.update(1 / 60, input, 0, 0);
      if (client.jumped) {
        j.push(f.length);
        jumps++;
      }
      f.push(encodeFrame(1 / 60, input, 0, 0));
    }
    seat.shadow.push(readInputBatch({ f, p: [...client.pos], j }));
    room.step((now += 50));
  }
  sendUses(seat, now, true);
  const total = (skill) => got.reduce((n, ev) => n + (ev.u?.[skill] ?? 0), 0);
  assert.ok(got.length >= 2, 'sent along the way, not only at the end');
  assert.ok(total(SKILLS.Running) >= 6 && total(SKILLS.Running) <= 8, `two seconds of running: ${total(SKILLS.Running)}`);
  assert.equal(jumps, 1);
  assert.equal(total(SKILLS.Jumping), 1);
});

test('seat events: the rooms hand each event to onEvent - on this thread, and from a room worker with its frames', async (t) => {
  assert.equal(new RoomTable().onEvent, null, 'with none, no seat counts');
  const got = [];
  const onEvent = (ev) => got.push(ev);
  const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const publicKey = await importPublicKeyB64(raw, { subtle: globalThis.crypto.subtle });
  const local = await createGameServer({ port: 0, publicKey, log: () => {}, onEvent });
  t.after(() => local.close());
  assert.equal(local.rooms.onEvent, onEvent);
  const dir = mkdtempSync(join(tmpdir(), 'gs-events-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const pooled = await createGameServer({ port: 0, publicKey, workers: 1, setup: { places: dir }, log: () => {}, onEvent });
  t.after(() => pooled.close());
  const two = [{ ci: CI, k: 'death' }, { ci: CI, k: 'kill', t: 1, l: 2 }];
  pooled.pool.workers[0].emit('message', { q: [], logs: [], evs: two });
  pooled.pool.workers[0].emit('message', { q: [], logs: [] });
  assert.deepEqual(got, two, 'from a worker, in its order');
});
