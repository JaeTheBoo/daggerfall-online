// A served room's calm foes through the page's hosts: the dungeon lands each accepted record of the game server's
// lane on its puppet (dungeonContext.js applyFoeRecord, scenes/gsCalm.js calmPuppet), so a calm layout foe, surplus
// foe and rest encounter each stand down; a refused frame and another host's stream change nothing; a hand-back
// spends the puppet's first-meeting edge; the `calm` frame prints its line; and the hand rides the `in` frame.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import { validFoeRecord } from '../../src/net/wire.js';
import { GS_FOE_OWNER } from '../../src/net/gsWire.js';
import { calmPuppet, handBackCalm, calmLine } from '../../src/scenes/gsCalm.js';
import { getTargets } from '../../src/characters/enemy/enemyTargets.js';
import { registerPresenter } from '../../src/systems/notify.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { HOST_LAYOUT_STATE, hostLayoutSource } from '../hostLayoutSource.mjs';

const D = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
const AST = acorn.parse(D, { ecmaVersion: 'latest', sourceType: 'module' });
/** The source of the dungeon's function `name`, to mount on a scope of its own. */
function fnSrc(name) {
  let hit = null;
  (function walk(n) {
    if (!n || typeof n.type !== 'string' || hit) return;
    if (n.type === 'FunctionDeclaration' && n.id?.name === name) {
      hit = n;
      return;
    }
    for (const v of Object.values(n)) {
      if (Array.isArray(v)) v.forEach(walk);
      else if (v && typeof v.type === 'string') walk(v);
    }
  })(AST);
  assert.ok(hit, `dungeonContext.js has function ${name}`);
  return D.slice(hit.start, hit.end);
}
const scoped = (state) =>
  new Proxy(state, {
    has: (t, k) => k !== '__s',
    get: (t, k) => (k === Symbol.unscopables ? undefined : k in t ? t[k] : globalThis[k]),
    set: (t, k, v) => {
      t[k] = v;
      return true;
    },
  });
const mount = (body, state) => new Function('__s', `with (__s) { ${body} }`)(scoped(state));

const KEY = 'dungeon:4242';
const ORC = 7;
/** A puppet the dungeon stands, hostile, near the player. */
const puppet = (over = {}) => ({ mobileType: ORC, dead: false, entity: { team: 'PlayerEnemy', health: 10 }, ai: { feet: [0, 0, 2], yaw: 0, isHostile: true }, ...over });

/** The dungeon's stream door on a pool of two layout puppets, a surplus puppet at 5 and a rest encounter numbered 1. */
function dungeon(from = GS_FOE_OWNER) {
  const layout = [puppet(), puppet()];
  const surplus = puppet();
  const encounter = puppet({ _encId: 1 });
  encounter.ai.wouldBeSpawned = true;
  const state = {
    ...HOST_LAYOUT_STATE,
    validFoeRecord,
    calmPuppet,
    handBackCalm,
    GS_FOE_OWNER,
    foes: [...layout, surplus, encounter],
    _layoutFoes: 2,
    _authority: false,
    _foesFrom: from,
    _foesSeqIn: -1,
    _locationKey: KEY,
    _keyMismatchSaid: false,
    _sharedById: new Map([[1, encounter]]),
    _sharedPending: new Map(),
    _sharedSeq: 0,
    SHARED_FOES_MAX: 64,
    XF_WHOLE: 1,
    XF_STANDING: 2,
    readTraitWire() {},
    freeCorpse() {},
    dropCandidate() {},
    renderer: { destroyBillboardBatch() {} },
    traitsAuthority() {},
    roomTakeSeat() {},
    opts: {},
    console: { warn() {}, error() {} },
  };
  const functions = ['applyFoesFrame', 'applyFoeRecord', 'applySharedRecords', 'setAuthority'].map(fnSrc).join('\n');
  const door = mount(`${functions}\n${hostLayoutSource(D)}\nreturn { applyFoesFrame, setAuthority, surplus: _surplus };`, state);
  door.surplus.set(5, surplus);
  return { state, door, layout, surplus, encounter };
}
const calmFrame = (n, k = KEY) => ({ k, n, f: [{ i: 0, pc: 1 }, { i: 1 }, { i: 5, pc: 1 }], x: [{ i: 1, pc: 1 }] });

test('calm: a game server frame with `pc` stands down each puppet it names - a layout foe, a surplus foe and a rest encounter - and a record without it turns back only those', () => {
  const { door, layout, surplus, encounter } = dungeon();
  const passive = layout[1];
  passive.ai.isHostile = false;
  assert.equal(door.applyFoesFrame(calmFrame(1), GS_FOE_OWNER), true);
  assert.deepEqual([layout[0].ai.isHostile, surplus.ai.isHostile, encounter.ai.isHostile], [false, false, false]);
  assert.equal(passive.ai.isHostile, false);
  door.applyFoesFrame({ k: KEY, n: 2, f: [{ i: 0 }, { i: 1 }, { i: 5 }], x: [{ i: 1 }] }, GS_FOE_OWNER);
  assert.deepEqual([layout[0].ai.isHostile, surplus.ai.isHostile, encounter.ai.isHostile], [true, true, true], 'woken by the server, each fights again');
  assert.equal(passive.ai.isHostile, false, 'a puppet the stream never calmed keeps its own word');
  assert.deepEqual(validFoeRecord({ i: 0, pc: 1 }), { i: 0, pc: 1 }, 'the wire keeps the word');
  assert.equal(validFoeRecord({ i: 0, pc: 2 }), null);
});

test('calm: a refused frame calms nothing - a stale count, another dungeon\'s key - and neither does another host\'s stream', () => {
  const { door, layout, surplus, encounter } = dungeon();
  door.applyFoesFrame({ k: KEY, n: 9, f: [] }, GS_FOE_OWNER);
  assert.equal(door.applyFoesFrame(calmFrame(3), GS_FOE_OWNER), false, 'stale');
  assert.equal(door.applyFoesFrame(calmFrame(10, 'dungeon:7'), GS_FOE_OWNER), false, 'another dungeon');
  assert.deepEqual([layout[0].ai.isHostile, surplus.ai.isHostile, encounter.ai.isHostile], [true, true, true]);
  const relay = dungeon('peer-host');
  assert.equal(relay.door.applyFoesFrame(calmFrame(1), 'peer-host'), true);
  assert.deepEqual([relay.layout[0].ai.isHostile, relay.surplus.ai.isHostile, relay.encounter.ai.isHostile], [true, true, true], 'a client host rolls its own tongue');
});

test("calm: my companion beside a calm encounter picks no target there, so it strikes none and sends no `ally` frame", () => {
  const { door, encounter } = dungeon();
  const companion = { companion: 'boat:1:Ann', entity: { team: 'PlayerAlly', mobileTeam: 'PlayerAlly' }, ai: { feet: [0, 0, 0], isHostile: true, yaw: 0, height: 1.8, collider: { raycast: () => null } } };
  const pick = () => getTargets(companion, [companion, encounter], [0, 0, -1], { infighting: false }).target;
  assert.equal(pick(), encounter, 'a hostile encounter is his to fight');
  door.applyFoesFrame(calmFrame(1), GS_FOE_OWNER);
  assert.equal(pick(), null, 'a calm one is not, so no blow wakes the room');
});

test("calm: the dungeon taking its foes back from the game server spends each puppet's first-meeting edge, and from a client host keeps it", () => {
  const { door, state, layout, encounter } = dungeon();
  layout[0].ai.justEncountered = true;
  encounter.ai.justEncountered = true;
  door.setAuthority(true);
  assert.equal(state._authority, true);
  assert.deepEqual([layout[0].ai.justEncountered, encounter.ai.justEncountered], [false, false], 'the server rolled where its foe met the seat');
  const relay = dungeon('peer-host');
  relay.layout[0].ai.justEncountered = true;
  relay.door.setAuthority(true);
  assert.equal(relay.layout[0].ai.justEncountered, true, 'a client host rolls the joiner none, so its first live frame does');
});

const floor = () => colliderOfPlace({ v: 1, room: KEY, buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });
class FakeSocket {
  static last = null;
  constructor() {
    this.sent = [];
    FakeSocket.last = this;
  }
  send(s) {
    this.sent.push(JSON.parse(s));
  }
  close() {}
}

test('calm: the shadow host prints a `calm` frame\'s line, and its `in` frame carries the hand sheathed (`h: 1`) and none drawn', async () => {
  const lines = [];
  const unregister = registerPresenter({ hudText: (l) => lines.push(l) > 0 });
  try {
    const motor = new PlayerMotor(floor(), { speed: 50, running: 30, swimming: 30 });
    motor.spawn(0, 0, 0);
    const hand = { sheathed: false };
    const modes = { mode: 'dungeon', dungeonCtx: { foes: [], weaponRig: () => ({ playerWeapon: hand }), actions: { collectSaveData: () => [] } }, setDungeonAuthority() {}, applyDungeonFoes: () => true };
    let clock = 0;
    const session = { room: 'dungeon:m4242', mintToken: async () => 'tok' };
    createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log() {} });
    motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
    await new Promise((r) => setImmediate(r));
    const sock = FakeSocket.last;
    sock.onopen();
    const hear = (frame) => sock.onmessage({ data: JSON.stringify(frame) });
    hear({ t: 'welcome', stats: { speed: 50, running: 30, swimming: 30 }, foes: true });
    hear({ t: 'calm', i: 3, m: ORC, s: 24 });
    assert.deepEqual(lines, [calmLine(ORC, 24)]);
    const tick = () => {
      clock += 100;
      motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
    };
    const ins = () => sock.sent.filter((f) => f.t === 'in');
    hand.sheathed = true;
    tick();
    assert.equal(ins().at(-1).h, 1, 'sheathed');
    hand.sheathed = false;
    tick();
    assert.equal(ins().at(-1).h, undefined, 'drawn');
  } finally {
    unregister();
  }
});
