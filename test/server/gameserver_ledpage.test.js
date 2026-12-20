// The page and the game server together, over a building's room: the page's own pool (scenes/exteriorFoes.js) with
// its led host (scenes/gsLedHost.js) on one side, a real seat in a real room (game-server/src/seats.js, foes.js) on the
// other, each one's frames handed straight to the other. The page stands and steps the foe; the server holds its
// health, rolls the blow on it and the blow it lands. Nothing here is a stand-in but the socket and the player's body.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatPlayer, seatFrame, seatLeave } from '../../game-server/src/seats.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { createExteriorFoes } from '../../src/scenes/exteriorFoes.js';
import { createCityGuards } from '../../src/scenes/cityGuards.js';
import { PLAYER_TARGET } from '../../src/characters/enemy/enemyTargets.js';
import { createGsLedHost, LED_REPORT_MS } from '../../src/scenes/gsLedHost.js';
import { _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { audio } from '../../src/systems/audio.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const ROOT = new URL('../../', import.meta.url);
const SHOP = 'interior:m56939654.65792';
const ME = 'mac-0001';
/** Where the building stands on the page: the room's frame is the page's less this. */
const AT = [300, 4, -120];

function craftCfg() {
  const b = new Uint8Array(74);
  const v = new DataView(b.buffer);
  b[10] = 0x08;
  v.setUint16(52, 4, true);
  const attrs = [40, 50, 50, 85, 50, 50, 90, 55];
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, attrs[i], true);
  return b;
}
function craftMonsterBsa(records) {
  const dataLen = records.reduce((a, [, b]) => a + b.length, 0);
  const out = new Uint8Array(4 + dataLen + 18 * records.length);
  const v = new DataView(out.buffer);
  v.setInt16(0, records.length, true);
  v.setUint16(2, 0x0100, true);
  let pos = 4;
  for (const [, bytes] of records) {
    out.set(bytes, pos);
    pos += bytes.length;
  }
  for (const [name, bytes] of records) {
    for (let i = 0; i < name.length; i++) out[pos + i] = name.charCodeAt(i);
    v.setInt32(pos + 14, bytes.length, true);
    pos += 18;
  }
  return out;
}
const bsa = craftMonsterBsa([['ENEMY000.CFG', craftCfg()]]);
/** The watch's class, as the page reads it: CLASS18.CFG. */
function stubClassCfg() {
  const b = new Uint8Array(80);
  const v = new DataView(b.buffer);
  v.setUint16(52, 10, true);
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, 50, true);
  return b;
}
const stubTex = { getSize: () => ({ width: 64, height: 100 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 };
const playerEntity = () => ({
  level: 1, reflexes: 2, health: 500, maxHealth: 500, skills: new Array(40).fill(20), skillUses: new Array(40).fill(0), items: [], activeEffects: [],
  stats: { strength: 50, agility: 50, luck: 50, speed: 50, endurance: 50, willpower: 50, intelligence: 50, personality: 50 }, career: {}, isPlayer: true,
});
const poolRig = (extra = {}) => ({
  renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch: () => {}, textures: new Map() },
  collider: {
    raycast: () => Infinity, heightAt: () => 0, raycastHit: () => ({ dist: Infinity, normal: null }), sphereOverlaps: () => false,
    capsuleCast: () => ({ dist: Infinity, key: null }), sphereCast: () => ({ dist: Infinity, key: null }), move: (feet) => feet, groundNormal: () => [0, 1, 0],
  },
  fetchBytes: async (n) => {
    if (n === 'MONSTER.BSA') return bsa;
    if (n === 'CLASS18.CFG') return stubClassCfg();
    throw new Error(`no ${n} in this pin`);
  },
  getTexture: async () => stubTex,
  uploadRecordFrame: () => {},
  currentMinute: () => 0,
  currentPixelKey: () => '3,12',
  audio: null,
  rolls: () => 0.01,
  rand: () => 0.01,
  ...extra,
});
function weaponOver(reach) {
  return {
    strikingWeapon: { name: 'Saber', templateIndex: 120, material: 0, group: 'Weapons' },
    machine: { state: 2 },
    onAttackResult: () => {},
    resolveHit(live, _player, _canSee, _rolls, _back, _say, _poison, { served } = {}) {
      return reach.filter((f) => live.includes(f)).map((foe) => (served?.(foe) ? { foe, damage: 0, served: true } : { foe, damage: 9999 }));
    },
  };
}
function floorOf(level) {
  const box = level.collider.bounds();
  for (let dx = 0; dx <= 4; dx += 0.5) {
    for (const s of [1, -1]) {
      const at = floorLanding(level.collider, [(box.min[0] + box.max[0]) / 2 + s * dx, box.max[1], (box.min[2] + box.max[2]) / 2]);
      if (at) return at;
    }
  }
  return null;
}
const settle = () => new Promise((r) => setTimeout(r, 30));

test('led, both ends: a foe the page stands in a building is held by the server, which rolls the blow on it and the blow it lands, counts each drain that empties it for its page to stagger it, and calls its death', { skip }, async (t) => {
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = () => {};
  audio.playOneShot = () => {};
  t.after(() => Object.assign(audio, was));
  _resetServedSwings();
  const level = await interiorLevel(files, SHOP, ROOT, undefined, { foes: true });
  const spot = floorOf(level);
  const lines = [];
  const rooms = new RoomTable({ placeOf: () => level, log: (l) => lines.push(l) });
  let now = 1000;
  /** The server's frames, handed to the page as its socket would hand them. */
  let page = () => {};
  const heard = [];
  const conn = { send: (f) => (heard.push(f), page(f)), close: (_c, why) => lines.push(`closed: ${why}`), open: () => true };
  const seat = seatPlayer({ rooms, conn, roomKey: SHOP, who: { s: 'acct', n: 'Tester' }, hello: { tok: 't', id: ME }, log: (l) => lines.push(l), clock: () => now, foes: true });
  await seat.welcomed;
  const welcome = heard.find((f) => f.t === 'welcome');
  assert.deepEqual([welcome.foes, welcome.id], [true, ME], 'the building\'s room is served, and the seat answers to my relay id');
  // the player's body, where the server believes it: the middle of the shop's floor
  seat.shadow = { anchored: true, motor: { pos: [...spot], height: 1.8 }, yaw: 0, queue: [], level, step() {}, push() {}, act() {}, pick() {}, summary: () => 'a stood body', unsettled: false };
  const room = rooms.get(SHOP);
  await room.foes.ready;
  // the page: its own pool in the building, and the led host over the socket
  const hurt = [];
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe, onPlayerHurt: (d) => hurt.push(d) }));
  const sent = [];
  const host = createGsLedHost({ mode: 'interior' }, {
    send: (f) => (sent.push(f), seatFrame(rooms, seat, JSON.stringify(f)), true),
    selfId: () => ME, frameOf: () => ({ at: AT }), now: () => now, log: () => {},
  });
  t.after(() => host.stop());
  page = (f) => {
    if (f.t === 'stood') host.stood(f);
    else if (f.t === 'foes') host.foes(f.data);
    else if (f.t === 'blow') host.blow(f);
    else if (f.t === 'harm') host.harm(f);
  };
  const onPage = (p) => [p[0] + AT[0], p[1] + AT[1], p[2] + AT[2]];
  host.welcome(true, SHOP);
  // the pool steps a frame in the building, so the host knows it is the one standing foes here
  const senses = { candidates: () => [], playerEntity: pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };
  pool.update(0.001, onPage(spot), onPage([spot[0], spot[1] + 1.6, spot[2]]), senses);
  host.pump(now);
  // a rat stands on the page, a pace from the player: the server is asked, builds its own, and answers
  const me = onPage(spot);
  const rat = await pool.spawnFoe(0, onPage([spot[0] + 1, spot[1], spot[2]]), { feetGiven: true });
  rat.ai.isHostile = true;
  await settle();
  assert.equal(host.door.held(rat), true, lines.join('\n'));
  const theirs = room.foes.rest.get(rat._gs);
  assert.ok(theirs.led && theirs.asked && theirs.askN === sent.find((f) => f.t === 'stand').n);
  assert.ok(Math.abs(theirs.ai.feet[0] - (spot[0] + 1)) < 1e-6, 'in the room\'s frame, where the page stood it');
  // the room's stream reaches the page: the foe takes the health the server holds
  room.step((now += 50));
  room.step((now += 100));
  assert.deepEqual([rat.entity.health, rat.entity.maxHealth], [theirs.entity.health, theirs.entity.maxHealth]);
  // the page walks it closer and says so
  rat.ai.feet[0] = me[0] + 0.6;
  assert.equal(host.pump((now += LED_REPORT_MS)), 1);
  assert.ok(Math.abs(theirs.ai.feet[0] - (spot[0] + 0.6)) < 1e-6, 'the server believes where its page leads it');
  // its blow at me comes due: the page rolls nothing; the server's roll comes back and is what lands
  room.step((now += 600));
  pool.ledBlow(rat, null);
  const harm = heard.filter((f) => f.t === 'harm').at(-1);
  assert.ok(harm && harm.xs === 1 && harm.i === rat._gs && harm.far === undefined, JSON.stringify(harm));
  assert.deepEqual(hurt, harm.dmg > 0 ? [harm.dmg] : [], 'what reached me is the server\'s number');
  // my swing reaches it: the page's own 9,999 counts for nothing, and the server's number comes off its health here
  const before = rat.entity.health;
  room.step((now += 1500));
  pool.resolvePlayerHit(weaponOver([rat]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  const verdict = heard.filter((f) => f.t === 'blow').at(-1);
  assert.ok(verdict && verdict.xs === 1 && verdict.d < 9999 && !verdict.no, JSON.stringify(verdict));
  assert.equal(rat.entity.health, Math.max(0, before - verdict.d));
  assert.equal(rat.entity.health, theirs.entity.health, 'one health, the server\'s');
  // a seat's spell drains the server's foe to nothing: the server counts the drain on its record, and the page
  // staggers the brain it steps
  for (let frame = 0; frame < 30 && !rat.ai._tac; frame++) pool.update(0.05, me, [me[0], me[1] + 1.6, me[2]], senses);
  assert.ok(rat.ai._tac, 'its brain thinks on the page');
  room.foes.spells._sinks(theirs, seat, null, null).drainFatigue(1e6);
  assert.deepEqual([theirs.entity.fatigue, theirs.emptyDrains, theirs.ai._tac], [0, 1, undefined], 'the server holds its fatigue and steps no brain of it');
  room.step((now += 150));
  const told = heard.filter((f) => f.t === 'foes').flatMap((f) => f.data.x).filter((r) => r.i === rat._gs).at(-1);
  assert.equal(told?.xd, 1, 'its record counts the drain');
  assert.equal(rat.ai._tac.state, 'staggered', 'and the page staggers it');
  // the server calls its death: it is dead on the page, and the page's word takes its record down
  theirs.entity.health = 0.001;
  for (let k = 0; k < 40 && !theirs.dead; k++) {
    room.step((now += 1500));
    pool.resolvePlayerHit(weaponOver([rat]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  }
  assert.equal(theirs.dead, true);
  room.step((now += 150));
  assert.equal(rat.dead, true, 'the page\'s foe died by the server\'s word');
  host.pump((now += LED_REPORT_MS));
  assert.equal(room.foes.rest.size, 0, 'and the server forgot it');
  // a watchman in the same room, from the watch's own pool: the server builds a watchman of its own and holds him
  pe.crimeCommitted = 4;
  const guards = createCityGuards(poolRig({ playerEntity: pe, onPlayerHurt: (d) => hurt.push(d), currentMinute: () => 523530, say: () => {} }));
  guards.update(0.001, me, [me[0], me[1] + 1.7, me[2]]);
  host.pump((now += LED_REPORT_MS));
  await guards.spawnCityGuards(true, { playerFeet: me, playerFwd: [0, 0, 1], pool: [{ pos: onPage([spot[0] + 0.8, spot[1], spot[2]]), fwdYaw: 0, guard: true, disable: () => {} }] });
  await settle();
  const g = guards.guards[0];
  assert.equal(host.door.held(g), true, lines.join(' | '));
  const his = room.foes.rest.get(g._gs);
  assert.deepEqual([his.t, his.led], [g.mobileType, true], 'the server built a watchman');
  room.step((now += 150));
  room.step((now += 150));
  assert.equal(g.entity.health, his.entity.health, 'at the health the server holds');
  // his blow at me is asked, and the server's frame answers it
  const harms = heard.filter((f) => f.t === 'harm').length;
  Object.assign(g.ai, { update: () => {}, justEncountered: false, target: PLAYER_TARGET, inSight: true, detected: true, _dist: 0.2 });
  g.attack.update = () => {};
  g.mobile.doMeleeDamage = true;
  room.step((now += 700));
  guards.update(0.016, me, [me[0], me[1] + 1.7, me[2]]);
  assert.equal(heard.filter((f) => f.t === 'harm').length, harms + 1, 'one blow asked, one rolled');
  assert.equal(heard.filter((f) => f.t === 'harm').at(-1).i, g._gs);
  // my swing on him is the server's roll
  const his0 = g.entity.health;
  room.step((now += 1500));
  guards.resolvePlayerHit(weaponOver([g]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  const cut = heard.filter((f) => f.t === 'blow').at(-1);
  assert.ok(cut.i === g._gs && cut.d < 9999, JSON.stringify(cut));
  assert.equal(g.entity.health, Math.max(0, his0 - cut.d));
  seatLeave(rooms, seat, now, (l) => lines.push(l));
  assert.equal(lines.some((l) => /closed:/.test(l)), false, lines.join('\n'));
});
