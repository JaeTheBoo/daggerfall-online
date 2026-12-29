// The game server stands a dead layout foe again when the dungeon's respawn rule says so, through the sweep a client
// that holds the dungeon's authority runs, and a client stands the server's foe again as it stands a room host's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import { validFoeRecord, RESPAWN_MS } from '../../src/net/wire.js';
import { appliedOwnerTm } from '../../src/net/ownerClock.js';
import { isClassEnemyId } from '../../src/characters/enemy/enemyBasics.js';
import { CYRODIIL_REGION } from '../../src/formats/mapsTables.js';
import { readTraitWire } from '../../src/scenes/foeTraitsHost.js';
import { createGsFoesHost } from '../../src/scenes/gsFoesHost.js';
import { calmPuppet, handBackCalm } from '../../src/scenes/gsCalm.js';
import { sweepRespawns, dungeonRespawnMsAt, RESPAWN_BURST, RESPAWN_SWEEP_S, DUNGEON_RESPAWN_MS, ELITE_DUNGEON_RESPAWN_MS } from '../../src/systems/dungeon/dungeonRespawn.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { landBlow } from './landBlow.mjs';
import { KILL_DOORS } from '../killDoors.mjs';
import { ROOM_LOOT_OFF } from '../roomLootOff.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const NOBODY = new Map();
const SWEEP_MS = RESPAWN_SWEEP_S * 1000;

/** The same rolls every run. */
function seeded(seed = 7) {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 2 ** 32;
  };
}

/** The cemetery's foes, stood at level 5. */
async function cemeteryFoes() {
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls: seeded() });
  await foes.stand(5);
  return foes;
}

/** The foe at `index` killed at `nowMs` by a blow of 10 the room lands for seat `rid`. */
function kill(foes, index, nowMs, rid = 'killer01') {
  foes.foes[index].entity.health = 1;
  const seat = { rid, sheet: null, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  assert.equal(landBlow(foes, seat, index, 10, nowMs), 10);
  assert.equal(foes.foes[index].dead, true);
}

const until = async (ok, ms = 3000) => {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((resolve) => setTimeout(resolve, 10));
  }
  return ok();
};

test('respawn: one sweep starts at most RESPAWN_BURST rebuilds, of the dead layout foes the rule names, and a refusal starts none', () => {
  assert.equal(RESPAWN_BURST, 4);
  assert.equal(RESPAWN_SWEEP_S, 1, 'a sweep a second');
  const foes = Array.from({ length: 9 }, (_, i) => ({ dead: i !== 1, due: i !== 2 }));
  const started = [];
  const standAgain = (i) => i !== 3 && started.push(i) > 0;
  assert.equal(sweepRespawns(foes, 8, (foe) => foe.due, standAgain), 4);
  assert.deepEqual(started, [0, 4, 5, 6], 'one alive, one not due and one refused are passed over');
  for (const i of started) foes[i].dead = false;
  assert.equal(sweepRespawns(foes, 8, (foe) => foe.due, standAgain), 1);
  assert.deepEqual(started.slice(4), [7], 'the next sweep takes the rest, and none past the layout');
  assert.equal(sweepRespawns([], 8, () => true, () => true), 0);
});

test('respawn: a dungeon location\'s respawn time is its tier\'s, and the zone\'s past the Bay', () => {
  assert.equal(dungeonRespawnMsAt({ hasDungeon: true }), DUNGEON_RESPAWN_MS);
  assert.equal(dungeonRespawnMsAt({ hasDungeon: true, elite: true }), ELITE_DUNGEON_RESPAWN_MS);
  assert.equal(dungeonRespawnMsAt({ hasDungeon: true, superTier: true }), RESPAWN_MS);
  assert.equal(dungeonRespawnMsAt({ hasDungeon: true, regionIndex: CYRODIIL_REGION, elite: true }, { wild: true }), RESPAWN_MS);
  assert.equal(dungeonRespawnMsAt(null), DUNGEON_RESPAWN_MS);
});

test('respawn: the server stands a killed foe again once the dungeon\'s respawn time has passed, not before: new, at full health, on its marker, with a clean record', { skip }, async () => {
  const foes = await cemeteryFoes();
  assert.equal(foes.respawnMs, DUNGEON_RESPAWN_MS, 'the cemetery is a regular dungeon');
  const old = foes.foes[0];
  const home = [...old.ai.feet];
  const yaw = old.ai.yaw;
  foes.step(1000, NOBODY);
  kill(foes, 0, 1000);
  assert.equal(foes.frame(1000, true).f[0].v, 'killer01');
  const due = 1000 + foes.respawnMs;
  foes.step(due - 1, NOBODY);
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(foes.foes[0], old, 'a millisecond short, the body lies');
  assert.equal(foes.frame(due - 1, true).f[0].d, 1);
  foes.step(due - 1 + SWEEP_MS / 2, NOBODY);
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(foes.foes[0], old, 'due, but the sweep runs once a second');
  foes.step(due - 1 + SWEEP_MS, NOBODY);
  assert.ok(await until(() => foes.foes[0] !== old), 'the next sweep stands it again');
  const fresh = foes.foes[0];
  assert.deepEqual([fresh.i, fresh.t, fresh.gender, fresh.src], [0, old.t, old.gender, old.src], 'the same index, species, gender and layout record');
  assert.equal(fresh.dead, false);
  assert.ok(fresh.entity.health >= 1 && fresh.entity.health === fresh.entity.maxHealth, 'a new entity at full health');
  assert.notEqual(fresh.entity, old.entity);
  assert.equal(fresh.entity.level, old.entity.level, 'at the room\'s level');
  assert.deepEqual([...fresh.ai.feet], home, 'on its marker');
  assert.equal(fresh.ai.yaw, yaw);
  assert.equal(fresh.ai.isHostile, old.src.reaction !== 'passive', 'its layout\'s hostility');
  assert.deepEqual([fresh.killedBy, fresh.by, fresh.target, fresh.trailN, fresh.a, fresh.sent], [null, null, null, 0, 0, null], 'no killer, no trail, nothing sent');
  const said = foes.frame(due - 1 + SWEEP_MS);
  const record = said.f.find((r) => r.i === 0);
  assert.ok(record, 'the next frame announces it');
  assert.ok(validFoeRecord(record));
  assert.deepEqual([record.d, record.h, record.k, record.v, record.g], [0, fresh.entity.maxHealth, fresh.entity.maxHealth, undefined, '']);
  assert.deepEqual(record.f, home.map((v) => Math.round(v * 100) / 100));
  assert.equal(landBlow(foes, { rid: 'seat0002', sheet: null, shadow: null }, 0, 1, due + SWEEP_MS), 1, 'it takes blows again');
});

test('respawn: a room cleared at once comes back RESPAWN_BURST foes a sweep', { skip }, async () => {
  const foes = await cemeteryFoes();
  const killed = [0, 1, 2, 3, 4, 5];
  const old = killed.map((i) => foes.foes[i]);
  killed.forEach((i, n) => kill(foes, i, 1000, `killer0${n}`));
  const due = 1000 + foes.respawnMs;
  foes.step(due, NOBODY);
  assert.ok(await until(() => killed.filter((i) => foes.foes[i] !== old[i]).length === RESPAWN_BURST));
  await new Promise((resolve) => setTimeout(resolve, 50));
  assert.deepEqual(killed.filter((i) => foes.foes[i].dead), [4, 5], 'the first four, in index order');
  foes.step(due + SWEEP_MS, NOBODY);
  assert.ok(await until(() => killed.every((i) => !foes.foes[i].dead)), 'the rest on the next sweep');
});

const DC = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
const AST = acorn.parse(DC, { ecmaVersion: 'latest', sourceType: 'module' });

/** The source of the dungeon host's function `name`. */
function fnSrc(name) {
  const stack = [AST];
  while (stack.length) {
    const node = stack.pop();
    if (node.type === 'FunctionDeclaration' && node.id?.name === name) return DC.slice(node.start, node.end);
    for (const value of Object.values(node)) {
      if (Array.isArray(value)) for (const child of value) if (child && typeof child.type === 'string') stack.push(child);
      if (value && typeof value.type === 'string') stack.push(value);
    }
  }
  throw new Error(`dungeonContext.js has no function ${name}`);
}

const scoped = (state) =>
  new Proxy(state, {
    has: (_, key) => key !== '__s',
    get: (target, key) => (key === Symbol.unscopables ? undefined : key in target ? target[key] : globalThis[key]),
    set: (target, key, value) => {
      target[key] = value;
      return true;
    },
  });

/** A puppet of a streamed foe, as the dungeon build leaves one before its first record. */
const puppet = (mobileType, gender) => ({ mobileType, gender, dead: false, ai: { feet: [0, 0, 0], yaw: 0 }, entity: { health: 1, maxHealth: 1 } });

/** A client in the dungeon with the server's roster: its stream doors, mounted from the dungeon host. */
function client(roster, locationKey) {
  const rebuilt = [];
  const state = {
    ...ROOM_LOOT_OFF,
    calmPuppet,
    handBackCalm,
    foes: roster.map((foe) => puppet(foe.t, foe.gender)),
    _layoutFoes: roster.length,
    _retyping: new Set(),
    _retypeFails: new Map(),
    RETYPE_TRIES: 3,
    _authority: false,
    _foesFrom: null,
    _foesSeqIn: -1,
    _locationKey: locationKey,
    _keyMismatchSaid: false,
    _sharedById: new Map(),
    _surplus: new Map(),
    _surplusPending: new Map(),
    clearSurplus: () => {},
    hideBeyondHostLayout: () => {},
    surplusRecord: () => {},
    dropSurplus: () => {},
    applySharedRecords: () => {},
    validFoeRecord,
    appliedOwnerTm,
    isClassEnemyId,
    readTraitWire,
    hudText: { add: () => {} },
    opts: { selfId: () => 'relay0009' },
    ...KILL_DOORS,
    deathLuck: () => ({}),
    rollCorpseKit: () => {},
    addCorpseFood: () => {},
    stampWonWeapons: () => {},
    dropFoeCard: () => {},
    capFoeLoot: () => {},
    lootLuck: () => 50, liveStat: () => 50,
    playerEntity: { isPlayer: true, items: [] },
    setFoeDead: (foe, dead) => {
      foe.dead = dead;
    },
    retypeFoe: async (i, mobileType, gender) => {
      rebuilt.push([i, mobileType, gender]);
      state.foes[i] = puppet(mobileType, gender);
      return true;
    },
  };
  const body = `${fnSrc('applyFoeRecord')} ${fnSrc('applyFoesFrame')} ${fnSrc('applyFoes')} return { applyFoes };`;
  const doors = new Function('__s', `with (__s) { ${body} }`)(scoped(state));
  return { state, rebuilt, applyFoes: doors.applyFoes };
}

test('respawn: a client stands the server\'s foe again on its record going from dead to alive, as it stands a room host\'s', { skip }, async () => {
  const foes = await cemeteryFoes();
  const old = foes.foes[0];
  const wire = (frame) => JSON.parse(JSON.stringify(frame));
  const frames = [wire(foes.frame(0, true))];
  foes.step(1000, NOBODY);
  kill(foes, 0, 1000);
  frames.push(wire(foes.frame(1000)));
  const due = 1000 + foes.respawnMs;
  foes.step(due, NOBODY);
  assert.ok(await until(() => foes.foes[0] !== old));
  frames.push(wire(foes.frame(due)));
  const fresh = foes.foes[0];

  const served = client(foes.foes, foes.key);
  const modes = { mode: 'dungeon', setDungeonAuthority: () => {}, applyDungeonFoes: (id, data) => served.applyFoes(data, id) };
  const gs = createGsFoesHost(() => null, modes, { send: () => true, log: () => {} });
  gs.welcome(true);
  const hosted = client(foes.foes, foes.key);
  const sides = [
    [served, (frame) => gs.apply(frame)],
    [hosted, (frame) => hosted.applyFoes(frame, 'relay0002')],
  ];
  for (const [side, apply] of sides) {
    assert.equal(apply(frames[0]), true);
    assert.equal(apply(frames[1]), true);
    assert.equal(side.state.foes[0].dead, true, 'the kill lays the puppet down');
    assert.equal(apply(frames[2]), true);
    assert.ok(await until(() => side.state.foes[0].dead === false), 'the record going alive stands it again');
    assert.deepEqual(side.rebuilt, [[0, fresh.t, fresh.gender]], 'rebuilt once, as its own species and gender');
    const stood = side.state.foes[0];
    assert.deepEqual([stood.entity.health, stood.entity.maxHealth], [fresh.entity.maxHealth, fresh.entity.maxHealth], 'at the server\'s full health');
    assert.deepEqual(stood._pup.feet, frames[2].f.find((r) => r.i === 0).f, 'where the server stands it');
  }
  assert.equal(served.state._foesFrom, 'gs', 'the server\'s stream');
  assert.equal(hosted.state._foesFrom, 'relay0002', 'a room host\'s stream');
});
