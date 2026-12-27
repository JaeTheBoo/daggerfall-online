import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { SIM_TICK_MS } from '../../src/sim/index.js';
import { readGsHit, readGsHarm, encodeFrame, GS_FOE_OWNER, GS_FOES_MS, GS_FOES_MAX, GS_HIT_DMG_MAX } from '../../src/net/gsWire.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { stockSheet } from '../../game-server/src/character.js';
import { validFoeRecord, FOES_FULL_MS } from '../../src/net/wire.js';
import { appliedOwnerTm } from '../../src/net/ownerClock.js';
import { collectDungeonEnemies, dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { ENEMY_BASICS, enemyEntityType } from '../../src/characters/enemy/enemyBasics.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes, KILLED_BY_MS, SWING_BANK, SWING_FLOOR_S, TRAIL_TICKS, BLOW_TOLD_MS } from '../../game-server/src/foes.js';
import { SWING_PAIR_FLOOR_S } from '../../src/net/refereeUses.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem, unequipSlot, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { tacticsNow } from '../../src/ai/tacticsClock.js';
import { withTacticsScope, tokensOut, onTacticsBoards, LOCAL_TARGET, TACT } from '../../src/ai/tactics.js';
import { createGameServer, CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';
import { createGsFoesHost, layoutBlow, gsHitOf, servedRoll } from '../../src/scenes/gsFoesHost.js';
import { landBlow } from './landBlow.mjs';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };

/** The same rolls every run. */
function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** A body the server believes stands at `pos`. */
const seatAt = (pos, rid = 'seat0001') => ({ rid, sheet: null, shadow: { anchored: true, motor: { pos: [...pos] } } });

/** A floor 40 m square at y 0 and a wall across x = 3: a room to judge reach in. */
function walled() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const back = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: CEMETERY, buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...back] }] });
}

/** The cemetery's foes, stood at level 5. */
async function cemeteryFoes(rolls = seeded()) {
  const level = dungeonLevel(files, CEMETERY);
  const foes = new RoomFoes({ level, rolls });
  await foes.stand(5);
  return { level, foes };
}

/** A foe moved into the walled room at `at`, its trail cleared, for a blow to be judged against. */
function standIn(foes, f, at) {
  foes.level = { ...foes.level, collider: walled() };
  f.ai.feet[0] = at[0];
  f.ai.feet[1] = at[1];
  f.ai.feet[2] = at[2];
  f.trailN = 0;
}

test('gs wire: a hit names a layout foe, a kind and a bounded number, and anything else is refused', () => {
  assert.deepEqual(readGsHit({ t: 'hit', i: 3 }), { i: 3, kind: 'melee', dmg: 0 });
  assert.deepEqual(readGsHit({ t: 'hit', i: 0, kind: 'arrow', dmg: 1e9 }), { i: 0, kind: 'arrow', dmg: GS_HIT_DMG_MAX });
  for (const bad of [{ i: -1 }, { i: 1.5 }, { i: 1e6 }, { i: 0, kind: 'fall' }, { i: 0, dmg: -1 }, { i: 0, dmg: Infinity }, { i: '0' }, null]) assert.equal(readGsHit(bad), null, JSON.stringify(bad));
});

test('foes: the server stands the layout roster the client collects, by the same index and species', { skip }, async () => {
  const { level, foes } = await cemeteryFoes();
  const blocks = level.dungeon.blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.layout.waterLevel, originX: b.originX, originZ: b.originZ }));
  const list = collectDungeonEnemies(blocks, { ...dungeonPlace(level.location), dungeonType: level.location.mapTableData.dungeonType, playerLevel: 5, alternate: false });
  const stood = list.filter((e) => ENEMY_BASICS[e.mobileType]?.maleTexture && ['monster', 'class'].includes(enemyEntityType(e.mobileType)));
  assert.ok(stood.length > 5, 'the cemetery has foes');
  assert.deepEqual(foes.foes.map((f) => f.t), stood.map((e) => e.mobileType));
  assert.deepEqual(foes.foes.map((f) => f.i), stood.map((_, i) => i));
  assert.equal(foes.key, `dungeon:${dungeonPlace(level.location).locationId}`, 'keyed as the client keys its stream');
  const frame = foes.frame(0, true);
  assert.equal(frame.lc, foes.foes.length);
  for (const r of frame.f) assert.ok(validFoeRecord(r), `record ${r.i} is one the wire takes`);
  assert.ok(frame.f.every((r) => r.k >= 1 && r.h === r.k), 'every foe stands at full health, its maximum told');
});

test('foes: a foe hunts the body near it, names it as its target and swings at it', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const f = foes.foes.find((x) => x.ai.isHostile && x.attack && !x.attack.rangedAttack);
  const seat = seatAt([f.ai.feet[0] + 1.2, f.ai.feet[1], f.ai.feet[2]]);
  const players = new Map([['acct', seat]]);
  for (let t = 1; t <= 200 && f.a === 0; t++) foes.step(t * 50, players);
  assert.equal(f.target, seat);
  assert.ok(f.a > 0, 'it swung');
  assert.equal(foes.frame(10_000, true).f.find((r) => r.i === f.i).g, 'seat0001', 'the stream names whose blow it is');
  const empty = new Map();
  foes.step(10_050, empty);
  assert.equal(f.target, null, 'no body, no hunt');
});

test('foes: a melee blow must reach, have a clear line and come no quicker than a swing; one that does is rolled here', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const f = foes.foes[0];
  standIn(foes, f, [1.5, 0, 0]);
  const near = seatAt([0, 0, 0]);
  const far = seatAt([0, 0, 12], 'seat0002');
  const behind = seatAt([4, 0, 0], 'seat0003');
  assert.equal(foes.hit(far, { i: 0, kind: 'melee', dmg: 9999 }, 1000), null, 'out of reach');
  assert.equal(foes.hit(behind, { i: 0, kind: 'melee', dmg: 9999 }, 1000), null, 'through the wall');
  const health = f.entity.health;
  const landed = [];
  for (let k = 0; k < SWING_BANK; k++) landed.push(foes.hit(near, { i: 0, kind: 'melee', dmg: 9999 }, 1000));
  assert.ok(landed.every((d) => Number.isFinite(d) && d >= 0 && d < 9999), 'the client\'s number is not used');
  assert.equal(foes.hit(near, { i: 0, kind: 'melee', dmg: 0 }, 1000), null, 'a third swing at once is quicker than any');
  const later = foes.hit(near, { i: 0, kind: 'melee', dmg: 0 }, 1000 + SWING_FLOOR_S * 1000 + 1);
  assert.ok(Number.isFinite(later), 'one swing later it lands');
  assert.equal(f.entity.health, Math.max(0, health - landed[0] - landed[1] - later), 'the rolls came off its health');
  assert.match(foes.summary(near), /^3 blows landed, 1 refused \(1 for quicker than its swing\)$/);
  assert.match(foes.summary(far), /^0 blows landed, 1 refused \(1 for out of reach\)$/);
  assert.match(foes.summary(behind), /^0 blows landed, 1 refused \(1 for out of reach\)$/, 'a wall between is no reach');
  assert.equal(foes.hit(near, { i: 999, kind: 'melee' }, 2000), null, 'no such foe');
});

test('foes: a refused blow is counted by its reason and dated in the log; a blow on no standing foe is counted apart', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const said = [];
  foes.log = (line) => said.push(line);
  const f = foes.foes[0];
  standIn(foes, f, [1.5, 0, 0]);
  const far = { ...seatAt([0, 0, 12]), name: 'Far' };
  for (let k = 0; k < 3; k++) assert.equal(foes.hit(far, { i: 0, kind: 'melee' }, 1000 + k), null);
  const reachLine = (count) => `blows: Far in ${foes.key} refused a blow for out of reach, the foe 12.1 m from its body (${count} so far)`;
  assert.deepEqual(said, [reachLine(1)], 'the first is said at once, the next two not');
  foes.hit(far, { i: 0, kind: 'melee' }, 1000 + BLOW_TOLD_MS);
  assert.equal(said.at(-1), reachLine(4), 'a burst later is dated');
  const unplaced = { ...seatAt([1, 0, 0], 'seat0002'), name: 'New' };
  unplaced.shadow.anchored = false;
  foes.hit(unplaced, { i: 0, kind: 'melee' }, 1000);
  assert.match(foes.summary(unplaced), /^0 blows landed, 1 refused \(1 for no body placed yet\)$/);
  foes.hit(far, { i: 999, kind: 'melee' }, 2000);
  f.dead = true;
  f.killedMs = 1500;
  foes.hit(far, { i: 0, kind: 'melee' }, 3500);
  assert.deepEqual(said.slice(-2), [
    `blows: Far in ${foes.key} struck foe 999, which the server does not hold (1 so far)`,
    `blows: Far in ${foes.key} struck foe 0, which fell on the server 2.0 s ago (1 so far)`,
  ]);
  const words = '0 blows landed, 4 refused (4 for out of reach), 1 blows on a foe the server does not hold, 1 on a fallen foe';
  assert.equal(foes.summary(far), words, 'neither is a refusal');
});

test("foes: a pair's blows on one foe come at its flurry's pace, quicker than one weapon's", { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const f = foes.foes[0];
  standIn(foes, f, [1.5, 0, 0]);
  const pairSheet = stockSheet();
  const daggers = [createWeapon(WEAPONS.Dagger, 0, () => 0.5), createWeapon(WEAPONS.Dagger, 0, () => 0.5)];
  equipItem(pairSheet, daggers[0], EQUIP_SLOTS.RightHand);
  equipItem(pairSheet, daggers[1], EQUIP_SLOTS.LeftHand);
  const pair = { ...seatAt([0, 0, 0]), sheet: pairSheet };
  const one = seatAt([0, 0, 0.2], 'seat0002');
  for (const seat of [pair, one]) for (let k = 0; k < SWING_BANK; k++) foes.hit(seat, { i: 0, kind: 'melee', dmg: 0 }, 1000);
  const soon = 1000 + SWING_PAIR_FLOOR_S * 1000 + 1;
  assert.ok(Number.isFinite(foes.hit(pair, { i: 0, kind: 'melee', dmg: 0 }, soon)), "the pair's next blow lands");
  assert.equal(foes.hit(one, { i: 0, kind: 'melee', dmg: 0 }, soon), null, "one weapon's is too quick");
  // the second dagger put away on the same sheet, then taken up again
  unequipSlot(pairSheet, EQUIP_SLOTS.LeftHand);
  const third = soon + SWING_PAIR_FLOOR_S * 1000 + 1;
  assert.equal(foes.hit(pair, { i: 0, kind: 'melee', dmg: 0 }, third), null, 'the one dagger left is held to its own pace');
  equipItem(pairSheet, daggers[1], EQUIP_SLOTS.LeftHand);
  assert.ok(Number.isFinite(foes.hit(pair, { i: 0, kind: 'melee', dmg: 0 }, third + SWING_PAIR_FLOOR_S * 1000 + 1)), 'the pair again');
});

test('foes: a blow that reaches a foe where the client last saw it lands while the server\'s foe has moved on', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const f = foes.foes[0];
  standIn(foes, f, [1.5, 0, 0]);
  for (let k = 0; k < TRAIL_TICKS - 1; k++) {
    f.trail.set(f.ai.feet, (f.trailN++ % TRAIL_TICKS) * 3);
    f.ai.feet[2] -= 0.5;
  }
  assert.ok(Math.hypot(f.ai.feet[0], f.ai.feet[2]) > 4, 'the foe now stands past any reach');
  assert.ok(Number.isFinite(foes.hit(seatAt([0, 0, 0]), { i: 0, kind: 'melee' }, 1000)), 'its trail is in reach');
});

test('foes: a kill marks the foe dead and names its killer for as long as the client host does', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const f = foes.foes[0];
  standIn(foes, f, [1.5, 0, 0]);
  f.entity.health = 3;
  assert.equal(foes.hit(seatAt([0, 0, 0], 'killer01'), { i: 0, kind: 'arrow', dmg: 10 }, 1000), null, 'an arrow is the server\'s own shot, never a client\'s number');
  assert.equal(foes.hit(seatAt([0, 0, 0], 'killer01'), { i: 0, kind: 'spell', dmg: 10 }, 1000), null, 'a spell lands from its cast, never a client\'s number');
  assert.equal(landBlow(foes, seatAt([0, 0, 0], 'killer01'), 0, 10, 1000), 10);
  assert.equal(f.dead, true);
  const rec = (ms) => foes.frame(ms, true).f.find((r) => r.i === 0);
  assert.deepEqual([rec(1000).d, rec(1000).h, rec(1000).v, rec(1000).g], [1, 0, 'killer01', '']);
  assert.equal(rec(1000 + KILLED_BY_MS + 1).v, undefined);
  assert.equal(foes.hit(seatAt([0, 0, 0]), { i: 0, kind: 'melee' }, 6000), null, 'a corpse takes no blow');
  const client = /export const KILLED_BY_MS = (\d+);/.exec(readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8'));
  assert.equal(KILLED_BY_MS, Number(client?.[1]), 'the server names a killer as long as the client host does');
});

test('foes: a delta carries what changed; a full frame comes after a join and every FOES_FULL_MS', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const first = foes.due(0);
  assert.equal(first.lc, foes.foes.length, 'a seat joined: the first frame is full');
  assert.equal(foes.due(SIM_TICK_MS), null, 'not due on the next tick');
  assert.equal(foes.due(GS_FOES_MS), null, 'nothing changed');
  foes.foes[1].ai.feet[0] += 1;
  const delta = foes.due(GS_FOES_MS * 2);
  assert.deepEqual(delta.f.map((r) => r.i), [1]);
  assert.equal(delta.lc, undefined);
  assert.equal(delta.f[0].k, undefined, 'a maximum once told is not told again');
  assert.ok(delta.n > first.n);
  assert.equal(foes.due(FOES_FULL_MS).f.length, foes.foes.length);
  foes.owed = true;
  assert.equal(foes.due(FOES_FULL_MS + GS_FOES_MS).f.length, foes.foes.length, 'a join is owed a full frame');
});

test('foes: the stream keeps every other tick when the clock stamps a tick a hair early', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const jitter = [0, -0.4, 0.3, -0.1, 0.6, -0.7, 0.2, 0, -0.3, 0.5];
  const sent = [];
  for (let k = 0; k < 60; k++) {
    const nowMs = k * SIM_TICK_MS + jitter[k % jitter.length];
    foes.foes[1].ai.feet[0] += 1;
    if (foes.due(nowMs)) sent.push(nowMs);
  }
  const gaps = sent.slice(1).map((ms, i) => ms - sent[i]);
  assert.ok(gaps.length >= 25, 'a frame every other tick');
  for (const gap of gaps) {
    assert.ok(Math.abs(gap - GS_FOES_MS) < SIM_TICK_MS / 2, `a gap of ${gap} ms is not every other tick`);
  }
});

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

/** A seat on a server run with or without foes, in the cemetery: its socket, the frames it got and its close. */
async function joined(foes, t, opts = {}) {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), log: () => {}, foes, ...opts });
  t.after(() => gs.close());
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  // A busy machine can open the socket before an await returns, so every listener goes on
  // before the next await, and a close before the welcome fails the test instead of hanging it.
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  const frames = [];
  const closed = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcomed = new Promise((resolve, reject) => {
    ws.on('message', (d) => {
      const m = JSON.parse(String(d));
      frames.push(m);
      if (m.t === 'welcome') resolve(m);
    });
    closed.then((code) => reject(new Error(`the socket closed with ${code} before the welcome`)));
  });
  ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, id: 'relay0001' })));
  return { gs, ws, frames, closed, welcome: await welcomed };
}

const until = async (ok, ms = 3000) => {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((r) => setTimeout(r, 20));
  }
  return ok();
};

test('game server: with foes on, the welcome says so, the foes stream, and a blow by the room\'s foe lands there', { skip }, async (t) => {
  const { gs, ws, frames, closed, welcome } = await joined(true, t);
  assert.equal(welcome.foes, true);
  const room = gs.rooms.get(CEMETERY);
  const seat = room.players.get('acct-one');
  assert.equal(seat.rid, 'relay0001', 'the hello names the seat in the stream');
  await room.foes.ready;
  const f = room.foes.foes[0];
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [f.ai.feet[0] + 1, f.ai.feet[1], f.ai.feet[2]], w: null, anchor: true, free: true, a: 0 }));
  assert.ok(await until(() => frames.some((m) => m.t === 'foes' && m.data.lc === room.foes.foes.length)), 'a full foes frame came');
  assert.ok(await until(() => seat.shadow?.anchored), 'the body stands');
  const stream = frames.find((m) => m.t === 'foes');
  assert.equal(stream.data.k, room.foes.key);
  assert.ok(Number.isInteger(stream.data.tm), 'it says when its foes stood so');
  standIn(room.foes, f, [seat.shadow.motor.pos[0] + 1.5, seat.shadow.motor.pos[1], seat.shadow.motor.pos[2]]);
  ws.send(JSON.stringify({ t: 'hit', i: 0, kind: 'melee' }));
  assert.ok(await until(() => /^1 blows landed/.test(room.foes.summary(seat))), room.foes.summary(seat));
  ws.send(JSON.stringify({ t: 'hit', i: 0, kind: 'fall' }));
  assert.equal(await closed, CLOSE_BAD_FRAME);
});

test('game server: a room worker builds the dungeon, stands its foes and streams them', { skip }, async (t) => {
  const { gs, ws, frames, closed, welcome } = await joined(true, t, { workers: 1, setup: { arena2: ARENA2 } });
  assert.equal(gs.rooms, null, 'the room lives on the worker');
  assert.equal(welcome.foes, true);
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [0, 0, 0], w: null, anchor: true, free: true, a: 0 }));
  assert.ok(await until(() => frames.some((m) => m.t === 'foes' && m.data.lc > 0), 15_000), 'a full foes frame came from the worker');
  const full = frames.find((m) => m.t === 'foes' && m.data.lc > 0).data;
  assert.equal(full.f.length, full.lc);
  assert.ok(full.f.every((r) => validFoeRecord(r)));
  ws.send(JSON.stringify({ t: 'hit', i: -1 }));
  assert.equal(await closed, CLOSE_BAD_FRAME, 'the worker reads the hit and closes a malformed one');
});

test('game server: without foes on, the welcome says nothing of them and a hit is no frame it reads', { skip }, async (t) => {
  const { gs, ws, frames, welcome } = await joined(false, t);
  assert.equal(welcome.foes, undefined);
  ws.send(JSON.stringify({ t: 'hit', i: 0 }));
  await new Promise((r) => setTimeout(r, 200));
  assert.equal(gs.rooms.get(CEMETERY).foes, null);
  assert.equal(ws.readyState, ws.OPEN);
  assert.ok(!frames.some((m) => m.t === 'foes'));
});

test('client host: while the server runs the foes, the dungeon yields them, takes only the server\'s stream and sends it the blows', () => {
  const applied = [];
  const authority = [];
  const modes = {
    mode: 'dungeon',
    setDungeonAuthority: (on) => authority.push(on),
    applyDungeonFoes: (id, data) => {
      applied.push([id, data.n, appliedOwnerTm()]);
      return true;
    },
  };
  const relay = [];
  const session = { sendHit: (d) => relay.push(d) && true };
  const sent = [];
  let up = true;
  const host = createGsFoesHost(() => session, modes, { send: (f) => up && sent.push(f) > 0, log: () => {} });
  host.route(session);
  modes.setDungeonAuthority(true);
  assert.deepEqual(authority, [true], 'off until the welcome, the seat decides');
  host.welcome(true);
  modes.setDungeonAuthority(true);
  assert.deepEqual(authority.slice(-2), [false, false], 'on, this client never steps the layout foes');
  assert.equal(modes.applyDungeonFoes('relay0002', { n: 1, f: [] }), false, 'a relay host\'s stream is refused');
  assert.equal(host.apply({ n: 2, f: [], tm: 1234 }), true);
  assert.deepEqual(applied, [[GS_FOE_OWNER, 2, 1234]], 'the server\'s stream stands, its clock in hand');
  assert.equal(session.sendHit({ i: 4, dmg: 12, kind: 'melee', p: [1, 2, 3] }), true);
  assert.equal(session.sendHit({ i: 5, dmg: 7, kind: 'arrow', ar: 1 }), true, 'an arrow\'s blow is taken, so it waits for no retry');
  assert.equal(session.sendHit({ i: 6, dmg: 5, kind: 'spell' }), true, 'a spell\'s blow is taken too: its cast went up');
  assert.deepEqual(sent, [{ t: 'hit', i: 4, kind: 'melee' }], 'a melee blow names its foe alone, and the arrow and the spell go nowhere');
  assert.equal(session.sendHit({ i: 2, xs: 1, dmg: 3, kind: 'melee' }), true);
  assert.deepEqual(sent.at(-1), { t: 'hit', i: 2, kind: 'melee', xs: 1 }, 'a rest encounter\'s blow goes to the server, by the room\'s number for it');
  session.sendHit({ own: 1, to: 'relay0003', i: 0, dmg: 3, kind: 'melee' });
  assert.equal(relay.length, 1, 'an owned foe\'s blow still goes to the relay');
  up = false;
  assert.equal(session.sendHit({ i: 4, kind: 'melee' }), false, 'a socket down holds the blow for its queue');
  host.stop();
  modes.setDungeonAuthority(true);
  assert.equal(authority.at(-1), true, 'stopped, the seat decides again');
  assert.equal(host.apply({ n: 3, f: [] }), false);
  session.sendHit({ i: 4, kind: 'melee' });
  assert.equal(relay.length, 2);
});

test('client host: only a layout blow of a kind the server takes goes to it', () => {
  assert.equal(layoutBlow({ i: 0, kind: 'melee' }), true);
  for (const d of [{ i: 0, xs: 1 }, { i: 0, own: 1 }, { i: 0, nv: 1 }, { i: 0, al: 1 }, { i: 0, fb: 1 }, { i: 0, cs: 1 }, { i: -1 }, { i: 1.5 }, null]) assert.equal(layoutBlow(d), false, JSON.stringify(d));
  assert.equal(gsHitOf({ i: 0, kind: 'trap' }), null);
  assert.deepEqual(gsHitOf({ i: 1, kind: 'spell', dmg: Infinity }), { t: 'hit', i: 1, kind: 'spell', dmg: 0 });
  assert.deepEqual(gsHitOf({ i: 1, kind: 'spell', dmg: 1e9 }), { t: 'hit', i: 1, kind: 'spell', dmg: GS_HIT_DMG_MAX });
});

test('gs wire: a harm names a foe and a bounded number, with at most three bounded monster hits, a poison the wire knows and a body part', () => {
  assert.deepEqual(readGsHarm({ t: 'harm', i: 2, dmg: 7 }), { i: 2, dmg: 7, far: false, mh: [], pt: null, bp: -1 });
  assert.deepEqual(readGsHarm({ t: 'harm', i: 0, dmg: 0, far: 1 }), { i: 0, dmg: 0, far: true, mh: [], pt: null, bp: -1 });
  assert.deepEqual(readGsHarm({ t: 'harm', i: 1, dmg: 1e9, mh: [4, 1e9], pt: 130, bp: 6 }), { i: 1, dmg: GS_HIT_DMG_MAX, far: false, mh: [4, GS_HIT_DMG_MAX], pt: 130, bp: 6 });
  const bad = [null, 3, { i: -1, dmg: 1 }, { i: 1.5, dmg: 1 }, { i: GS_FOES_MAX, dmg: 1 }, { i: '0', dmg: 1 }, { i: 0 }, { i: 0, dmg: -1 }, { i: 0, dmg: NaN },
    { i: 0, dmg: 1, mh: 4 }, { i: 0, dmg: 1, mh: [0] }, { i: 0, dmg: 1, mh: [Infinity] }, { i: 0, dmg: 1, mh: [1, 1, 1, 1] }, { i: 0, dmg: 1, pt: 5 }, { i: 0, dmg: 1, pt: '130' },
    { i: 0, dmg: 1, bp: -1 }, { i: 0, dmg: 1, bp: 7 }, { i: 0, dmg: 1, bp: 1.5 }, { i: 0, dmg: 1, bp: '3' }];
  for (const frame of bad) assert.equal(readGsHarm(frame), null, JSON.stringify(frame));
});

/** The formula pinned to `dmg`, each blow it rolls kept with what it was handed; it sets off the `riders` given. */
function pinnedRoll(t, dmg, { riders = null } = {}) {
  const rolled = [];
  registerFormulaOverride('calculateAttackDamage', (attacker, target, opts) => {
    rolled.push({ attacker, target, opts });
    if (riders?.mh) for (const hit of riders.mh) opts.onMonsterHit?.(attacker, target, hit);
    if (riders?.pt != null) opts.onInflictPoison?.(attacker, target, riders.pt);
    return dmg;
  });
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  return rolled;
}

/** The foe at index 0 alone in the walled room at `at`, sensing the body it hunts `dist` m off and in sight. */
async function loneFoe(at, dist) {
  const { foes } = await cemeteryFoes();
  for (const other of foes.foes) other.dead = other !== foes.foes[0];
  const f = foes.foes[0];
  standIn(foes, f, at);
  f.ai._dist = dist;
  f.ai.inSight = true;
  f.ai._blowVerdict = null;
  f.ai._blowMult = undefined;
  return { foes, f };
}

test('foes: a foe\'s blow that reaches the seat is rolled from that seat\'s sheet, weighed here, and told to that seat alone', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 10, { riders: { mh: [4], pt: 130 } });
  const { foes, f } = await loneFoe([0.2, 0, 0], 0.2);
  const seat = { ...seatAt([0, 0, 0]), account: 'acct-a', sheet: stockSheet() };
  const sent = [];
  seat.send = (frame) => sent.push(frame);
  const harm = foes.blow(f, seat, 1000);
  const { ev, ...told } = sent[0];
  assert.deepEqual([sent.length, told], [1, { t: 'harm', i: 0, dmg: 10, mh: [4], pt: 130, w: 1 }], 'one frame, the server\'s roll and the riders it set off, and the word of the seat\'s count it took');
  assert.ok(Number.isInteger(ev) && ev >= 0 && ev <= 0xffffffff, 'with the seed its door rolls on');
  assert.equal(harm, sent[0]);
  assert.equal(rolled.length, 1);
  assert.equal(rolled[0].attacker, f.entity);
  assert.equal(rolled[0].target, seat.sheet, 'the seat\'s own sheet takes the blow');
  assert.equal(rolled[0].opts.rolls, foes.rolls, 'on the room\'s rolls');
  assert.deepEqual(readGsHarm(harm), { i: 0, dmg: 10, far: false, mh: [4], pt: 130, bp: -1, w: 1, ev }, 'and the client reads it whole');
  f.entity.groupSize = 4;
  assert.equal(foes.blow(f, { ...seat, send: () => {} }, 1100).dmg, 13, 'a foe that stands for a group of four strikes as if they all fought it');
  f.entity.groupSize = 1;
  const other = { ...seatAt([0, 0, 0], 'seat0002'), account: 'acct-b' };
  assert.equal(landBlow(foes, seat, 0, 1, 2000), 1);
  assert.equal(landBlow(foes, other, 0, 1, 2000), 1);
  assert.equal(foes.blow(f, seat, 2100).dmg, 11, 'two players fight it: its blow weighs 1.1 of the roll');
  f.ai._blowMult = 1.5;
  assert.equal(foes.blow(f, seat, 2200).dmg, 17, 'and a telegraphed blow its shape\'s weight, once');
  assert.equal(foes.blow(f, seat, 2300).dmg, 11, 'the weight spent');
  const fresh = { ...seatAt([0, 0, 0], 'seat0003') };
  foes.blow(f, fresh, 2400);
  assert.equal(rolled.at(-1).target, fresh.sheet, 'a seat with no sheet yet is struck on the stock one');
  assert.equal(fresh.sheet.peer, true);
});

test('foes: a blow that does not reach the seat is a miss frame, rolled for nobody; no body or a dead foe sends nothing', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 10);
  const { foes, f } = await loneFoe([0, 0, 12], 12);
  const seat = seatAt([0, 0, 0]);
  const sent = [];
  seat.send = (frame) => sent.push(frame);
  assert.deepEqual(foes.blow(f, seat, 1000), { t: 'harm', i: 0, dmg: 0, far: 1 });
  assert.deepEqual(sent, [{ t: 'harm', i: 0, dmg: 0, far: 1 }]);
  assert.equal(rolled.length, 0, 'no roll for a swing that did not reach');
  f.ai._dist = 0.2;
  f.ai.inSight = false;
  assert.equal(foes.blow(f, seat, 1100).far, 1, 'nor for one it could not see');
  const unseated = { rid: 'seat0002', send: (frame) => sent.push(frame), shadow: { anchored: false, motor: { pos: [0, 0, 0] } } };
  assert.equal(foes.blow(f, unseated, 1200), null, 'a seat with no standing body');
  f.dead = true;
  f.ai.inSight = true;
  assert.equal(foes.blow(f, seat, 1300), null, 'a corpse swings at nobody');
  assert.equal(sent.length, 2);
});

test('foes: stepped, a foe\'s sprite reaches its damage frame and each one is one blow at the seat it hunts, the other seat told nothing', { skip }, async (t) => {
  pinnedRoll(t, 6);
  const { foes } = await cemeteryFoes();
  const f = foes.foes.find((x) => x.ai.isHostile && x.attack && !x.attack.rangedAttack);
  for (const other of foes.foes) other.dead = other !== f;
  const near = seatAt([f.ai.feet[0] + 1.2, f.ai.feet[1], f.ai.feet[2]]);
  const away = seatAt([f.ai.feet[0] + 60, f.ai.feet[1], f.ai.feet[2]], 'seat0002');
  const toNear = [];
  const toAway = [];
  near.send = (frame) => toNear.push(frame);
  away.send = (frame) => toAway.push(frame);
  let marks = 0;
  const update = f.mobile.update.bind(f.mobile);
  f.mobile.update = (...args) => {
    update(...args);
    if (f.mobile.doMeleeDamage) marks++;
  };
  const players = new Map([['a', near], ['b', away]]);
  for (let tick = 1; tick <= 600 && toNear.filter((frame) => !frame.far).length < 2; tick++) foes.step(tick * 50, players);
  assert.ok(toNear.some((frame) => !frame.far && frame.dmg >= 1), 'a blow reached and landed the server\'s roll');
  assert.equal(toNear.length, marks, 'one frame for each damage frame');
  assert.ok(marks <= f.swings, 'and no more than one for each swing');
  assert.ok(toNear.every((frame) => frame.t === 'harm' && frame.i === f.i && readGsHarm(frame)), 'each a frame the client reads');
  assert.deepEqual(toAway, [], 'the seat it does not hunt hears nothing');
  assert.equal(f.mobile.doMeleeDamage, false, 'the damage latch is spent');
});

test('game server: a foe\'s blow at a seat goes down that seat\'s socket as a harm frame', { skip }, async (t) => {
  const { gs, ws, frames } = await joined(true, t);
  const room = gs.rooms.get(CEMETERY);
  const seat = room.players.get('acct-one');
  await room.foes.ready;
  const f = room.foes.foes[0];
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [f.ai.feet[0] + 1, f.ai.feet[1], f.ai.feet[2]], w: null, anchor: true, free: true, a: 0 }));
  assert.ok(await until(() => seat.shadow?.anchored), 'the body stands');
  f.ai._dist = 50;
  room.foes.blow(f, seat);
  assert.ok(await until(() => frames.some((m) => m.t === 'harm')), 'the frame came');
  assert.deepEqual(frames.find((m) => m.t === 'harm'), { t: 'harm', i: 0, dmg: 0, far: 1 });
});

test('client host: a harm frame goes to the dungeon\'s door while the server runs the foes in a dungeon, and a malformed one nowhere', () => {
  const landed = [];
  const modes = { mode: 'dungeon', dungeonCtx: { servedFoeBlow: (harm) => landed.push(harm) > 0 }, setDungeonAuthority() {}, applyDungeonFoes: () => true };
  const host = createGsFoesHost(() => null, modes, { send: () => true, log: () => {} });
  assert.equal(host.harm({ t: 'harm', i: 0, dmg: 5 }), false, 'before the welcome');
  host.welcome(true);
  assert.equal(host.harm({ t: 'harm', i: 0, dmg: 5, mh: [2], pt: 130 }), true);
  assert.deepEqual(landed, [{ i: 0, dmg: 5, far: false, mh: [2], pt: 130, bp: -1 }], 'read, then landed');
  assert.equal(host.harm({ t: 'harm', i: -1, dmg: 5 }), false, 'a malformed frame');
  modes.mode = 'exterior';
  assert.equal(host.harm({ t: 'harm', i: 0, dmg: 5 }), false, 'out of the dungeon');
  modes.mode = 'dungeon';
  modes.dungeonCtx = null;
  assert.equal(host.harm({ t: 'harm', i: 0, dmg: 5 }), false, 'no dungeon built yet');
  host.stop();
  modes.dungeonCtx = { servedFoeBlow: (harm) => landed.push(harm) > 0 };
  assert.equal(host.harm({ t: 'harm', i: 0, dmg: 5 }), false, 'stopped');
  assert.equal(landed.length, 1);
});

test('client host: the served roll answers the server\'s number and sets off the riders the server\'s roll set off', () => {
  const fired = [];
  const roll = servedRoll({ i: 0, dmg: 9, far: false, mh: [3, 2], pt: 131 });
  const opts = { onMonsterHit: (a, b, hit) => fired.push(['hit', a, b, hit]), onInflictPoison: (a, b, pt) => fired.push(['dose', a, b, pt]) };
  assert.equal(roll.calculateAttackDamage('foe', 'me', opts), 9);
  assert.deepEqual(fired, [['hit', 'foe', 'me', 3], ['hit', 'foe', 'me', 2], ['dose', 'foe', 'me', 131]]);
  assert.equal(servedRoll({ i: 0, dmg: 0, far: false, mh: [], pt: null }).calculateAttackDamage('foe', 'me'), 0, 'no riders, none handed');
});

test('foes: stepped by the thread\'s room table, a foe\'s brain keeps time and the foe swings again and again at the seat it hunts', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const f = foes.foes.find((x) => x.ai.isHostile && x.attack && !x.attack.rangedAttack);
  for (const other of foes.foes) other.dead = other !== f;
  const seat = { ...seatAt([f.ai.feet[0] + 1.2, f.ai.feet[1], f.ai.feet[2]]), account: 'acct-a', sheet: stockSheet() };
  seat.shadow.step = () => {};
  const frames = [];
  seat.send = (frame) => frames.push(frame);
  const table = new RoomTable();
  table.join(CEMETERY, seat).foes = foes;
  const from = tacticsNow();
  for (let tick = 1; tick <= 400; tick++) table.step(tick * 50);
  assert.ok(f.swings >= 4, `it swung ${f.swings} times in 20 s`);
  assert.ok(Math.abs(tacticsNow() - from - 20) < 1e-6, 'the brain\'s clock ran with the ticks, a tick\'s step each');
  const harms = frames.filter((frame) => frame.t === 'harm');
  assert.ok(harms.filter((frame) => !frame.far).length >= 3, 'and its blows kept reaching the seat');
  assert.ok(harms.every((frame) => readGsHarm(frame)), 'each a frame the client reads');
});

const CLASS_ROOM = 'dungeon:m187853213';

test('foes: a class foe stands in its kit as the client stands it, and on the real formula its blows land on the stock sheet', { skip }, async () => {
  const foes = new RoomFoes({ level: dungeonLevel(files, CLASS_ROOM), rolls: seeded() });
  await foes.stand(12);
  const classes = foes.foes.filter((f) => f.entity.isClass);
  assert.ok(classes.length > 5, 'the room has class foes');
  const seat = { ...seatAt([0, 0, 0]), sheet: stockSheet() };
  let n = 0;
  let landed = 0;
  for (const f of classes) {
    for (let k = 0; k < 20; k++) {
      seat.shadow.motor.pos = [...f.ai.feet];
      f.ai._dist = 0.2;
      f.ai.inSight = true;
      const harm = foes.blow(f, seat, 1000 + k);
      n++;
      if (harm.dmg > 0) landed++;
      assert.ok(readGsHarm(harm), 'a frame the client reads');
    }
  }
  assert.ok(landed / n > 0.2, `${landed} of ${n} blows landed`);
  assert.ok(classes.every((f) => f.entity.weapon), 'each holds its weapon');
  assert.ok(classes.every((f) => Array.isArray(f.entity.armorValues)), 'and wears its armour');
  const f = classes[0];
  f.entity.weapon.poisonType = 130;
  seat.shadow.motor.pos = [...f.ai.feet];
  let dosed = null;
  for (let k = 0; k < 50 && !dosed; k++) {
    f.ai._dist = 0.2;
    f.ai.inSight = true;
    const harm = foes.blow(f, seat, 2000 + k);
    if (harm.dmg > 0) dosed = harm;
  }
  assert.equal(dosed?.pt, 130, 'a poisoned blade\'s first wound carries its poison down');
  assert.ok(dosed.bp >= 0, 'and the body part it found');
  assert.equal(f.entity.weapon.poisonType, -1, 'the dose spent on the server');
});

/** A seat the room table holds at `pos`, its movement not replayed. */
function tableSeat(n, pos) {
  const seat = { ...seatAt(pos, `seat000${n}`), account: `acct-${n}`, sheet: stockSheet(), send() {} };
  seat.shadow.step = () => {};
  return seat;
}

/** The giant bat's mobile id: a hostile melee foe that finds its seat at once. */
const GIANT_BAT = 3;

/**
 * A fresh cemetery's foes all dead but a giant bat stood at each of `spots` in the walled room, built by the
 * roster's own build in the first places, so the boards' tests ride no roster's species.
 */
async function fightersAt(spots) {
  const { foes } = await cemeteryFoes();
  for (const f of foes.foes) f.dead = true;
  const fighters = [];
  for (const [k, at] of spots.entries()) {
    const f = await foes._build({ mobileType: GIANT_BAT, gender: 'unspecified', x: at[0], y: at[1], z: at[2], spawnDistanceType: 0 }, 5);
    f.i = k;
    foes.foes[k] = f;
    fighters.push(f);
    standIn(foes, f, at);
  }
  return { foes, fighters };
}

/** Melee tokens out on a seat's own board. */
const seatTokens = (seat) => withTacticsScope(seat, () => tokensOut(LOCAL_TARGET, 'melee'));
/** Melee tokens out on every board: the seats' own and the brain's own, the one a client reads. */
const tokensEverywhere = (seats) => seats.reduce((n, seat) => n + seatTokens(seat), tokensOut(LOCAL_TARGET, 'melee'));

test('foes: each seat rations its own melee tokens, as each player has on a client host, so two seats in one room each have two foes on a token at once', { skip }, async () => {
  const { foes, fighters } = await fightersAt([[-12, 0, -6], [-10, 0, -6], [-12, 0, 6], [-10, 0, 6]]);
  const seats = [tableSeat(1, [-12, 0, -12]), tableSeat(2, [-12, 0, 12])];
  const table = new RoomTable();
  for (const seat of seats) table.join(CEMETERY, seat).foes = foes;
  let most = 0;
  for (let tick = 1; tick <= 40 && most < 4; tick++) {
    table.step(tick * 50);
    for (const seat of seats) assert.ok(seatTokens(seat) <= TACT.MELEE_TOKENS, 'a seat\'s cap holds');
    most = Math.max(most, tokensEverywhere(seats));
  }
  assert.equal(most, 4, 'four tokens out at once, where one board had two');
  assert.deepEqual(seats.map(seatTokens), [2, 2], 'two on each seat\'s own board');
  assert.deepEqual(seats.map((seat) => fighters.filter((f) => f.target === seat).length), [2, 2], 'each foe on the seat it hunts');
  assert.equal(tokensOut(LOCAL_TARGET, 'melee'), 0, 'and the brain\'s own board held none');
});

test('foes: the rooms on one thread never share a board, so no foe in one room waits on the tokens of another', { skip }, async () => {
  const spots = [[-12, 0, -6], [-10, 0, -6]];
  const rooms = [await fightersAt(spots), await fightersAt(spots)];
  const seats = [tableSeat(1, [-12, 0, -12]), tableSeat(2, [-12, 0, -12])];
  const table = new RoomTable();
  table.join(CEMETERY, seats[0]).foes = rooms[0].foes;
  table.join(CLASS_ROOM, seats[1]).foes = rooms[1].foes;
  const fighters = rooms.flatMap((room) => room.fighters);
  const waited = fighters.map(() => 0);
  let most = 0;
  // The first two seconds: each foe waits only until it finds its seat
  for (let tick = 1; tick <= 40; tick++) {
    table.step(tick * 50);
    most = Math.max(most, tokensEverywhere(seats));
    fighters.forEach((f, k) => (waited[k] += f.ai._tac?.state === 'wait' ? 1 : 0));
  }
  assert.equal(most, 4, 'four tokens out at once, two in each room');
  assert.ok(Math.max(...waited) <= 10, `the foes waited ${waited.join(', ')} ticks`);
});

test('foes: a foe that turns to another seat, or dies, gives back its place on the old seat\'s board at once', { skip }, async () => {
  const { foes, fighters: [first, mate] } = await fightersAt([[-12, 0, -6], [-10, 0, -6]]);
  const a = tableSeat(1, [-12, 0, -12]);
  const table = new RoomTable();
  table.join(CEMETERY, a).foes = foes;
  let tick = 0;
  const run = (n) => {
    for (const end = tick + n; tick < end; ) table.step(++tick * 50);
  };
  const onA = (f) => withTacticsScope(a, () => onTacticsBoards(f.ai));
  run(40);
  assert.ok(onA(first) && onA(mate), 'both fight the first seat, on its board');
  const b = tableSeat(2, [-12, 0, 0]);
  table.join(CEMETERY, b);
  landBlow(foes, b, first.i, 1, tick * 50);
  run(1);
  assert.equal(first.target, b, 'struck by the second seat, it hunts that one');
  assert.ok(!onA(first), 'and its place on the first seat\'s board is gone, though its brain stays fresh');
  assert.ok(onA(mate), 'its mate keeps its own');
  landBlow(foes, a, mate.i, 1e6, tick * 50);
  assert.ok(mate.dead, 'the mate dies');
  assert.ok(!onA(mate), 'and its place goes with it, not a tick later');
  run(20);
  assert.ok(withTacticsScope(b, () => onTacticsBoards(first.ai)), 'the turned foe fights on the second seat\'s board');
});

test('rooms: a room whose step throws is told of once a while, and the thread\'s other rooms step on', () => {
  const lines = [];
  const table = new RoomTable({ log: (line) => lines.push(line) });
  const player = (account) => ({ account, name: account, send() {}, close() {} });
  table.join(CEMETERY, player('acct-1'));
  table.join(CLASS_ROOM, player('acct-2'));
  // every other tick, so never the run of throws that lets a room go (gameserver_roomfail.test.js)
  let n = 0;
  table.get(CEMETERY).step = () => {
    if (n++ % 2 === 0) throw new Error('a broken bow');
  };
  for (let tick = 1; tick <= 400; tick++) table.step(tick * 50);
  assert.equal(table.get(CLASS_ROOM).tick, 400, 'the other room stepped every tick');
  assert.equal(lines.length, 2, 'once at the first throw, and once ten seconds on');
  assert.match(lines[0], /^room: dungeon:m131233 threw in its step \(1 since it last said\): Error: a broken bow/);
  assert.match(lines[1], /\(100 since it last said\)/);
});

test('rooms: a room whose drop throws is let go and told of, holds no fault, keeps nothing - nor the keep it was built from - and the thread\'s other rooms step on', () => {
  const lines = [];
  const handed = [];
  const table = new RoomTable({ log: (line) => lines.push(line), emptyKeepMs: 100, onKeep: (key, kept) => handed.push([key, kept]) });
  const player = (account) => ({ account, name: account, send() {}, close() {} });
  const before = { level: 5, until: Date.now() + 3_600_000, dead: [], boxes: [] };
  table.offer(CEMETERY, before);
  const gone = player('acct-1');
  assert.equal(table.join(CEMETERY, gone).kept, before, 'built from a keep (guard)');
  table.join(CLASS_ROOM, player('acct-2'));
  Object.defineProperty(table.get(CEMETERY), 'foes', {
    get() {
      throw new Error('a broken keep');
    },
  });
  // It left long ago, so its first step is its drop.
  table.leave(CEMETERY, gone, -1000);
  for (let tick = 1; tick <= 10; tick++) table.step(tick * 50);
  assert.equal(table.get(CEMETERY), null, 'the room is let go');
  assert.equal(table.faults.size, 0, 'and keeps no count');
  assert.equal(table.get(CLASS_ROOM).tick, 10, 'the other room stepped every tick');
  assert.equal(lines.length, 1);
  assert.match(lines[0], /^room: dungeon:m131233 kept nothing, its drop threw: Error: a broken keep/);
  assert.deepEqual(handed, [[CEMETERY, null]], 'the main thread is told to let its keep go');
  assert.equal(table.kept.get(CEMETERY), null, 'and the table lets its own go');
  assert.equal(table.join(CEMETERY, player('acct-3')).kept, null, 'so the next build stands fresh, not on the loot from before the takes since');
});
