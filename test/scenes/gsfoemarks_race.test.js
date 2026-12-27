// The room's marks off the game server's stream (scenes/gsFoeMarks.js) rebuild a live foe, and the rebuild awaits its
// art. A foes frame that kills the foe during that await must win: the new body is dropped, nothing lands on it, and
// the old body stays dead with its corpse and its loot. Mounted, not matched: the dungeon's own buildFoeAt, retypeFoe,
// setFoeDead and its rebuildFoe door, sliced out of dungeonContext.js, over stubs for the art, the careers and the
// renderer (test/scenes/rpt1026_progress_peersummon.test.js's harness).
import { KILL_DOORS } from '../killDoors.mjs';
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import { validFoeRecord, FOE_HEALTH_MAX, FOE_LEVEL_MAX, FOES_FRAME_MAX, CELL_FRAME_RECORDS_MAX } from '../../src/net/wire.js';
import { ENEMY_BASICS, enemyEntityType, isClassEnemyId } from '../../src/characters/enemy/enemyBasics.js';
import { MobileUnit } from '../../src/characters/mobile/mobileUnit.js';
import { enemyHierarchyOrder, layoutFoeYawDeg } from '../../src/characters/dungeonEnemies.js';
import { eliteLootOptions, lootPlace } from '../../src/scenes/roomBaseRoll.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { effectiveLevel } from '../../src/systems/mentorMode.js';
import { applyChampion } from '../../src/systems/champions.js';
import { standInDungeon } from '../../src/systems/dungeon/dungeonFoeStand.js';
import { wearDungeonMarks } from '../../src/systems/dungeon/foeMarks.js';
import { freeLodgedFeet } from '../../src/characters/foeSpacing.js';
import { foeSeed, applyWireLook } from '../../src/characters/foeBodies.js';
import { strikeTraits, traitWire, traitWireKey, readTraitWire, traitsAuthority, traitsFrame } from '../../src/scenes/foeTraitsHost.js';
import { bossClockS } from '../../src/systems/bossTraits.js';
import { ROOM_LOOT_OFF } from '../roomLootOff.mjs';
import { setupFoeLook } from '../../src/characters/enemy/foeLook.js';
import { adoptGsMarks } from '../../src/scenes/gsFoeMarks.js';

const S = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
const AST = acorn.parse(S, { ecmaVersion: 'latest', sourceType: 'module' });
function find(pred) {
  let hit = null;
  (function walk(n) {
    if (!n || typeof n.type !== 'string' || hit) return;
    if (pred(n)) return void (hit = n);
    for (const k of Object.keys(n)) {
      const v = n[k];
      if (Array.isArray(v)) v.forEach(walk);
      else if (v && typeof v.type === 'string') walk(v);
    }
  })(AST);
  return hit;
}
const fnSrc = (name) => {
  const n = find((x) => x.type === 'FunctionDeclaration' && x.id?.name === name);
  assert.ok(n, `dungeonContext.js has function ${name}`);
  return S.slice(n.start, n.end);
};
const declSrc = (name) => {
  const n = find((x) => x.type === 'VariableDeclaration' && x.declarations.some((d) => d.id?.name === name));
  assert.ok(n, `dungeonContext.js declares ${name}`);
  return S.slice(n.start, n.end);
};
/** The value of the dungeon api's own hook `prop`. */
const apiHook = (prop) => {
  const api = find((x) => x.type === 'VariableDeclarator' && x.id?.name === 'api' && x.init?.type === 'ObjectExpression');
  const p = api?.init.properties.find((q) => q.key?.name === prop);
  assert.ok(p, `the dungeon's api hands ${prop}`);
  return S.slice(p.value.start, p.value.end);
};
const FREE = { effectiveLevel, applyChampion, wearDungeonMarks, standInDungeon, applyProgressionScalingTo: () => {}, grantEliteLoot: () => {} };
const scoped = (state) =>
  new Proxy(state, {
    has: (t, k) => k !== '__s',
    get: (t, k) => (k === Symbol.unscopables ? undefined : k in t ? t[k] : k in FREE ? FREE[k] : globalThis[k]),
    set: (t, k, v) => {
      t[k] = v;
      return true;
    },
  });
const mount = (body, state) => new Function('__s', `with (__s) { ${body} }`)(scoped(state));
const settle = async () => {
  for (let i = 0; i < 25; i++) await new Promise((r) => setTimeout(r, 0));
};

const FNS = ['fitMaxima', 'buildFoeAt', 'applySpawnAlliance', 'eliteLootOpts', 'dropCandidate', 'freeCorpse', 'retypeFoe', 'setFoeDead', 'takeRoomPlace'];
const CTX_BODY = `
  ${declSrc('canStandFoe')}
  ${FNS.map(fnSrc).join('\n')}
  return { buildFoeAt, setFoeDead, rebuildFoe: ${apiHook('rebuildFoe')} };
`;

/** One dungeon's foe half, HEAD's statements over stubs. Its art waits while held (`hold`, which answers the release). */
function context() {
  let batchN = 0;
  const freed = [];
  const forgot = [];
  let held = null;
  const pe = { level: 5, reflexes: 2, gender: 'male', items: [], stats: {}, skills: new Array(40).fill(50) };
  const state = {
    ...ROOM_LOOT_OFF,
    forgetRoomContainer: (k) => forgot.push(k),
    foeSeed,
    applyWireLook,
    strikeTraits,
    traitWire,
    traitWireKey,
    readTraitWire,
    traitsAuthority,
    traitsFrame,
    bossClockS,
    console: { error: (...a) => assert.fail(a.join(' ')), warn: () => {}, info: () => {} },
    ENEMY_BASICS,
    enemyEntityType,
    isClassEnemyId,
    setupFoeLook,
    MobileUnit,
    enemyHierarchyOrder,
    layoutFoeYawDeg,
    eliteLootOptions,
    _lootPlace: lootPlace({ location: {} }),
    validFoeRecord,
    FOE_HEALTH_MAX,
    FOE_LEVEL_MAX,
    FOES_FRAME_MAX,
    CELL_FRAME_RECORDS_MAX,
    foes: [],
    _layoutFoes: 0,
    _layoutStood: true,
    _spawnUid: 0,
    _ctxDead: false,
    _authority: false,
    _locationKey: 'dungeon:7',
    _retyping: new Set(),
    _lootSeen: new Set(),
    _lootAt: new Map(),
    _sharedById: new Map(),
    flatGroups: new Map(),
    billboardBatches: [],
    flatAnims: { remove: () => {} },
    lastPlayerFeet: [0, 0, 0],
    _motorYaw: 0,
    collider: {},
    dfLocation: null,
    dungeon: { blocks: [] },
    opts: { selfId: () => 'me', questShare: () => null, onEnemySpawn: () => {} },
    renderer: { createBillboardBatch: () => ({ id: ++batchN }), destroyBillboardBatch: (b) => freed.push(b) },
    foeDeps: {
      floorLanding: (c, p) => [p[0], p[1] - 0.2, p[2]],
      loadEnemyCareer: async () => ({}),
      makeEnemyEntity: (t, b) => ({ health: 30, maxHealth: 30, items: [], team: b.team ?? null, level: 5 }),
      playerEntity: pe,
      EnemyAI: class {
        constructor(c, pos, yaw) {
          this.feet = [...pos];
          this.yaw = yaw;
          this.target = null;
        }
      },
      EnhancedEnemyAI: class {},
      EnemyAttack: class {},
      fetchBytes: async () => new Uint8Array(0),
    },
    getTexture: async () => {
      if (held) await held;
      return { getFrameCount: () => 1 };
    },
    idleSpriteHeight: () => 1.8,
    feetFromCentre: (p) => p,
    enemyControllerHeight: () => 1.8,
    waterSurfaceYAt: () => null,
    isActionDoor: () => false,
    hasBowAttack: () => false,
    getPref: () => false,
    enhancedNav: {},
    liveStat: () => 50,
    spawnEnemyLoot: () => {},
    asCandidate: (r) => r,
    assignFoeSpells: () => {},
    registerFoeDoor: () => {},
    damageFoe: () => {},
    renownFoeCarry: () => {},
    renownFoeRevived: () => {},
    ...KILL_DOORS,
    spawnCorpse: (f) => {
      f.corpse = true;
      f.corpseBatch = { id: ++batchN, corpse: true };
    },
    playerEntity: pe,
    _wallNow: () => 1000,
    _sharedFoe: () => false,
    fightN: () => 1,
    freeLodgedFeet,
    sharedClockOn: () => false,
    ambushNight: () => false,
    performance: { now: () => 0 },
  };
  const api = mount(CTX_BODY, state);
  const hold = () => {
    let open;
    held = new Promise((r) => (open = r));
    return () => {
      held = null;
      open();
    };
  };
  return { state, api, freed, forgot, hold };
}

/** A dungeon with one live layout rat, and the room's frame that names it an elite. */
async function oneRat() {
  const c = context();
  const old = await c.api.buildFoeAt({ mobileType: MOBILE_TYPES.Rat, gender: 'male', x: 3, y: 0, z: 3, spawnDistanceType: 0, loadID: 1 }, false);
  c.state._layoutFoes = 1;
  assert.ok(old && c.state.foes[0] === old && !old.dead && old.batch, 'the rat stands (guard)');
  return { ...c, old, frame: { k: 'dungeon:7', f: [{ i: 0, t: old.mobileType, z: 1 }] } };
}

test('gs marks: a foe the stream kills while its marked body builds keeps its old body, dead, with its corpse and its loot, and nothing lands', async () => {
  const { state, api, freed, forgot, hold, old, frame } = await oneRat();
  const batch = old.batch;
  const open = hold();
  const landed = [];
  assert.deepEqual(adoptGsMarks({ foes: state.foes, rebuildFoe: api.rebuildFoe }, frame, (r) => landed.push(r)), [0]);
  await settle();
  assert.ok(state._retyping.has(0), 'the rebuild awaits its art (guard)');
  state._lootSeen.add('corpse:0');
  api.setFoeDead(old, true);
  open();
  await settle();
  assert.equal(state.foes[0], old, 'the old body still stands in its place');
  assert.ok(old.dead && old.corpse && old.corpseBatch, 'dead, its corpse drawn');
  assert.ok(old.batch === batch && !freed.includes(batch), 'its own batch kept');
  assert.ok(state._lootSeen.has('corpse:0') && !forgot.includes('corpse:0'), "its body's loot kept");
  assert.equal(freed.length, 1, "the new body's batch freed");
  assert.deepEqual(landed, [], 'and the stale live record lands nowhere');
  assert.equal(state._retyping.has(0), false);
  assert.equal(old.src.eliteFoe, true, "the record keeps the room's marks, for the body's loot and the next rebuild");
});

test("gs marks: with no kill while it builds, the marked body stands in the old one's place and its record lands", async () => {
  const { state, api, freed, hold, old, frame } = await oneRat();
  const batch = old.batch;
  const open = hold();
  const landed = [];
  adoptGsMarks({ foes: state.foes, rebuildFoe: api.rebuildFoe }, frame, (r) => landed.push(r.i));
  await settle();
  open();
  await settle();
  assert.ok(state.foes[0] !== old && !state.foes[0].dead, 'a new live body at the index');
  assert.ok(old.dead && freed.includes(batch), 'the old one freed');
  assert.deepEqual(landed, [0]);
});
