// The director: its rounds, how far a fight is heard, the respawn's watch - and the part driving real motors.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { EnemyAI } from '../../../src/characters/enemy/enemyMotor.js';
import { Collider } from '../../../src/player/collider.js';
import { RDB_SIDE, blockIndexAt } from '../../../src/world/rdbLayout.js';
import {
  patrolRoutes,
  mayPatrol,
  walkLength,
  noiseReaches,
  respawnWatched,
  DIRECTOR_PREF,
  PATROLS_PER_BLOCK,
  NOISE_PATH_M,
  NOISE_OPEN_M,
  PATROL_PACE,
  WAKE_WALK_S,
  RESPAWN_WATCH_M,
  RESPAWN_SIGHT_M,
} from '../../../src/systems/dungeon/directorLaw.js';
import { directorPart } from '../../../src/scenes/dungeon/directorPart.js';
import { arenaFloorLocation } from '../../../src/world/arena/arenaFloor.js';
import { GATE_ARENA_LOCATION_ID } from '../../../src/world/gate/gateArena.js';
import { trianglesToColliders } from '../../../src/ai/triRaster.js';
import { buildNav, buildCompact, buildRegions, buildContours, buildPolyMesh, buildPolyMeshDetail, AGENT } from '../../../src/ai/nav/navmesh.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { FEATURES } from '../../../src/systems/features.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const plan = { id: { mapId: 1234567, locationId: 4321 } };
const BLOCKS = [0, 1].map((i) => ({ name: `N000000${i}.RDB`, originX: i * RDB_SIDE, originZ: 0 }));
const rec = (x, z, extra = {}) => ({ x, y: 0, z, mobileType: 3, reaction: 'hostile', ...extra });

test('a round is for a hostile random-marker foe of the layout - no fixed, passive, allied, copied, quest or heart foe', () => {
  assert.equal(mayPatrol(rec(1, 1)), true);
  for (const extra of [{ fixed: true }, { reaction: 'passive' }, { allied: true }, { eliteCopy: true }, { heartGuardian: true }, { questSpawn: true }]) {
    assert.equal(mayPatrol(rec(1, 1, extra)), false, JSON.stringify(extra));
  }
});

test('the rounds: at most two a block, each on its block\'s lane, from its marker to nearby markers on its floor', () => {
  const records = [rec(5, 5), rec(15, 5), rec(25, 5), rec(5, 30), rec(8, 8, { y: 9 }), rec(60, 5), rec(70, 5), rec(80, 5), rec(5, 6, { fixed: true })];
  const routes = patrolRoutes(plan, records, BLOCKS);
  assert.deepEqual(routes, patrolRoutes(plan, records, BLOCKS), 'the same on every client');
  for (const bi of [0, 1]) assert.ok(routes.filter((r) => blockIndexAt(BLOCKS, records[r.foe].x, records[r.foe].z) === bi).length <= PATROLS_PER_BLOCK);
  for (const { foe, route } of routes) {
    assert.deepEqual(route[0], [records[foe].x, records[foe].y, records[foe].z], 'it sets out from its own marker');
    assert.ok(route.length >= 2 && route.length <= 3);
    for (const p of route.slice(1)) {
      assert.ok(Math.hypot(p[0] - route[0][0], p[2] - route[0][2]) <= 25, 'a near marker');
      assert.ok(Math.abs(p[1] - route[0][1]) <= 2.5, 'on its floor');
    }
    assert.ok(mayPatrol(records[foe]));
  }
  assert.notDeepEqual(patrolRoutes({ id: { mapId: 7, locationId: 8 } }, records, BLOCKS).map((r) => r.foe), routes.map((r) => r.foe).concat(['x']), 'another dungeon draws again');
  assert.deepEqual(patrolRoutes(plan, [rec(5, 5)], BLOCKS), [], 'no marker near: no round');
});

test('a fight is heard by the walk, not through rock: the path\'s length, its floor, and open air with no navmesh', () => {
  assert.equal(walkLength([0, 0, 0], [[3, 0, 4], [3, 0, 10]]), 11);
  assert.equal(walkLength([0, 0, 0], null), Infinity);
  const straight = (a, b) => [b];
  assert.equal(noiseReaches([0, 0, 0], [10, 0, 0], { pathTo: straight }), true);
  assert.equal(noiseReaches([0, 0, 0], [10, 0, 0], { pathTo: () => [[0, 0, 15], [10, 0, 15], [10, 0, 0]] }), false, `a walk past ${NOISE_PATH_M} m`);
  assert.equal(noiseReaches([0, 0, 0], [10, 0, 0], { pathTo: () => null }), false, 'no way there');
  assert.equal(noiseReaches([0, 0, 0], [10, 7, 0], { pathTo: straight }), false, 'another floor');
  assert.equal(noiseReaches([0, 0, 0], [21, 0, 0], { pathTo: straight }), false, 'beyond the straight line');
  assert.equal(noiseReaches([0, 0, 0], [10, 0, 0], { openAir: () => true }), true, 'no navmesh: through open air');
  assert.equal(noiseReaches([0, 0, 0], [10, 0, 0], { openAir: () => false }), false, 'no navmesh: never through a wall');
  assert.equal(noiseReaches([0, 0, 0], [NOISE_OPEN_M + 1, 0, 0], { openAir: () => true }), false);
});

test('the respawn\'s watch: a player in the marker\'s block, or with a clear line to it, near enough', () => {
  const marker = [45, 0, 10];
  assert.equal(respawnWatched(marker, [[30, 0, 30]], BLOCKS), true, 'the same block');
  assert.equal(respawnWatched(marker, [[RDB_SIDE + 5, 0, 10]], BLOCKS), false, 'the next block, no line');
  assert.equal(respawnWatched(marker, [[RDB_SIDE + 5, 0, 10]], BLOCKS, () => true), true, 'the next block, in sight');
  assert.equal(respawnWatched(marker, [[200, 0, 10]], BLOCKS, () => true), false, 'too far');
  assert.equal(respawnWatched(marker, [[45 + RESPAWN_WATCH_M + 30, 0, 10]], BLOCKS, () => true), true, 'past the block\'s reach, a clear line still holds it');
  assert.equal(respawnWatched(marker, [[45 + RESPAWN_SIGHT_M + 1, 0, 10]], BLOCKS, () => true), false, 'past sight, it comes back');
  assert.equal(respawnWatched([10, 0, 10], [[10 + RESPAWN_WATCH_M + 1, 0, 10]], [{ originX: 0, originZ: 0, name: 'N0000001.RDB' }, { originX: RDB_SIDE, originZ: 0, name: 'N0000002.RDB' }]), false);
  assert.equal(respawnWatched(marker, [], BLOCKS), false);
});

/** A dungeon floor 120 m by 60 m, the api's doors the part reads, and foes on real motors. `peers` the room's others
 *  ({ id, feet }), counted as they are read; `layoutFoes` the layout's run; `navMesh` a baked one. */
function room(specs, { authority = true, peers = [], layoutFoes = null, navMesh = null, location = { hasDungeon: true } } = {}) {
  const c = new Collider(() => -100);
  c.addMesh('dungeon', new Float32Array([-5, 0, -30, 115, 0, -30, 115, 0, 30, -5, 0, 30]), new Uint32Array([0, 1, 2, 0, 2, 3]), [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  const foes = specs.map(([x, y, z, extra = {}]) => ({
    src: { x, y, z, mobileType: 3, reaction: 'hostile', ...extra },
    mobileType: 3,
    entity: { health: 30 },
    dead: false,
    ai: new EnemyAI(c, [x, y, z], 0, { liveSpeed: 50, rolls: () => 0.5 }),
  }));
  const api = { foes, collider: c, isAuthority: () => authority, navMesh: () => navMesh, isPuppetFoe: (f) => !!f.puppet };
  const reads = { peers: 0 };
  const ctx = {
    api,
    location,
    blocks: [{ name: 'N0000001.RDB', originX: -5, originZ: -30 }, { name: 'N0000002.RDB', originX: -5 + RDB_SIDE, originZ: -30 }],
    peers: () => (reads.peers++, peers),
    layoutFoes: layoutFoes == null ? undefined : () => layoutFoes,
  };
  const part = directorPart({ plan, ctx });
  return { part, foes, api, reads };
}

test('the director: a blow is heard by the idle foes it reaches, who walk to look; the far, the other floor and the busy are not', () => {
  setPref(DIRECTOR_PREF, true);
  const r = room([[0, 0, 0], [8, 0, 0], [40, 0, 0], [6, 9, 0], [5, 0, 5]]);
  r.foes[4].ai.detected = true;
  const player = [100, 0, 0];
  r.part.frame(0.1, player);
  r.foes[0].entity.health = 20;
  r.part.frame(0.1, player);
  assert.deepEqual(r.foes[1].ai.walkGoal, [0, 0, 0], 'the near foe comes to look');
  assert.equal(r.foes[1].ai._pace, 1);
  assert.ok(r.foes[2].ai.walkGoal == null, 'beyond the noise\'s reach');
  assert.ok(r.foes[3].ai.walkGoal == null, 'another floor');
  assert.ok(r.foes[4].ai.walkGoal == null, 'one already hunting is not sent');
  assert.ok(r.foes[0].ai.walkGoal == null, 'the one struck is not sent to itself');
  // the walk ends when the foe comes on the player in the open, at its next look
  r.part.frame(0.3, [10, 0, 0]);
  assert.ok(r.foes[1].ai.walkGoal == null, 'the player near and in the open: its own senses decide');
});

test('the director: a walk that goes on too long ends; a foe that was struck stops walking', () => {
  setPref(DIRECTOR_PREF, true);
  const r = room([[0, 0, 0], [8, 0, 0], [10, 0, 2]]);
  const player = [100, 0, 0];
  r.part.frame(0.1, player);
  r.foes[0].entity.health = 10;
  r.part.frame(0.1, player);
  assert.ok(r.foes[1].ai.walkGoal && r.foes[2].ai.walkGoal);
  r.foes[2].entity.health = 25;
  r.part.frame(0.1, player);
  assert.ok(r.foes[2].ai.walkGoal == null, 'struck on the way: it stops and fights');
  r.part.frame(WAKE_WALK_S + 1, player);
  assert.ok(r.foes[1].ai.walkGoal == null, 'and a walk that never arrives gives up');
});

test('the director: a patrol near the player sets out at its pace and walks its round, leg by leg', () => {
  setPref(DIRECTOR_PREF, true);
  const r = room([[0, 0, 0], [12, 0, 0], [20, 0, 4]]);
  const player = [30, 0, 20];
  r.part.frame(0.1, player);
  const { routes, walks } = r.part.state();
  assert.ok(routes.length >= 1);
  const { foe, route } = routes[0];
  assert.deepEqual(walks, routes.map((x) => [x.foe, 'patrol']));
  assert.deepEqual(r.foes[foe].ai.walkGoal, route[1]);
  assert.equal(r.foes[foe].ai._pace, PATROL_PACE);
  // arrived: the next leg
  r.foes[foe].ai.walkGoal = null;
  r.foes[foe].ai.walkArrived = true;
  r.part.frame(0.1, player);
  assert.deepEqual(r.foes[foe].ai.walkGoal, route[2 % route.length]);
  // too far from any player: no round sets out
  const far = room([[0, 0, 0], [12, 0, 0]]);
  far.part.frame(0.1, [110, 0, 25]);
  far.part.frame(0.1, [110, 0, 25]);
  assert.ok(far.foes.every((f) => f.ai.walkGoal == null || Math.hypot(f.ai.feet[0] - 110, f.ai.feet[2] - 25) <= 40));
});

test('the director runs only where the foes are run, never moves a puppet, holds a watched respawn and lets go of its walks', () => {
  setPref(DIRECTOR_PREF, true);
  const off = room([[0, 0, 0], [8, 0, 0]], { authority: false });
  off.part.frame(0.1, [100, 0, 0]);
  off.foes[0].entity.health = 10;
  off.part.frame(0.1, [100, 0, 0]);
  assert.ok(off.foes[1].ai.walkGoal == null, 'a joiner\'s puppets are the host\'s to move');
  const p = room([[0, 0, 0], [8, 0, 0, {}]]);
  p.foes[1].puppet = true;
  p.part.frame(0.1, [100, 0, 0]);
  p.foes[0].entity.health = 10;
  p.part.frame(0.1, [100, 0, 0]);
  assert.ok(p.foes[1].ai.walkGoal == null, "a puppet is the host's to move");
  const w = room([[0, 0, 0], [8, 0, 0]]);
  w.part.frame(0.1, [20, 0, 0]);
  assert.equal(w.part.respawnHeld(w.foes[0]), true, 'the player in its block');
  w.part.frame(0.1, [20, 0, 0]);
  w.foes[0].entity.health = 1;
  w.part.frame(0.1, [100, 0, 0]);
  w.part.destroy();
  assert.ok(w.foes.every((f) => f.ai.walkGoal == null), 'torn down: every walk it started ends');
  setPref(DIRECTOR_PREF, false);
  assert.equal(w.part.respawnHeld(w.foes[0]), false, 'switched off: the respawn law alone');
  setPref(DIRECTOR_PREF, true);
});

test('the director: a round never sets out under a player\'s eyes, and a foe that saw one rests from its rounds', () => {
  setPref(DIRECTOR_PREF, true);
  const r = room([[0, 0, 0], [12, 0, 0], [20, 0, 4]]);
  r.part.frame(0.1, [30, 0, 20]);
  const { foe, route } = r.part.state().routes[0];
  const mob = r.foes[foe];
  assert.ok(mob.ai.walkGoal, 'it set out');
  // the player steps into the open beside it: the walk ends, and its rounds rest
  const by = [mob.ai.feet[0] + 3, 0, mob.ai.feet[2]];
  r.part.frame(0.3, by);
  assert.equal(mob.ai.walkGoal, null, 'its own senses have it');
  for (let t = 0; t < 8; t++) r.part.frame(0.5, [30, 0, 20]);
  assert.equal(mob.ai.walkGoal, null, 'it does not set out again at once');
  for (let t = 0; t < 14; t++) r.part.frame(0.5, [30, 0, 20]);
  assert.deepEqual(mob.ai.walkGoal, route[1], 'rested, it walks its round again');
  // a patrol a player stands beside does not set out at all
  const s = room([[0, 0, 0], [12, 0, 0], [20, 0, 4]]);
  assert.equal(s.part.state().routes, null, 'no rounds before the first frame');
  const watched = patrolRoutes(plan, s.foes.map((f) => f.src), [{ name: 'N0000001.RDB', originX: -5, originZ: -30 }, { name: 'N0000002.RDB', originX: -5 + RDB_SIDE, originZ: -30 }])[0].foe;
  s.part.frame(0.1, [s.foes[watched].ai.feet[0] + 2, 0, s.foes[watched].ai.feet[2]]);
  assert.ok(s.foes[watched].ai.walkGoal == null, 'a player beside it: it stays');
  assert.ok(!s.part.state().walks.some(([i]) => i === watched));
});

test('the director watches every player: a peer in sight ends a walk, a peer wakes the rounds near them, and the room is read twice a second', () => {
  setPref(DIRECTOR_PREF, true);
  const peer = { id: 'p2', feet: [100, 0, 0] };
  const r = room([[0, 0, 0], [8, 0, 0]], { peers: [peer] });
  const far = [100, 0, 25];
  r.part.frame(0.1, far);
  r.foes[0].entity.health = 20;
  r.part.frame(0.1, far);
  assert.ok(r.foes[1].ai.walkGoal, 'it comes to look');
  peer.feet = [10, 0, 0];
  r.part.frame(0.5, far);
  assert.equal(r.foes[1].ai.walkGoal, null, 'the other player, near and in the open: its senses decide');
  // rounds wake near a peer, with this machine's player far away
  const q = room([[0, 0, 0], [12, 0, 0], [20, 0, 4]], { peers: [{ id: 'p2', feet: [30, 0, 20] }] });
  q.part.frame(0.1, [110, 0, -25]);
  assert.ok(q.part.state().walks.length >= 1, 'a patrol near the other player sets out');
  const before = q.reads.peers;
  for (let t = 0; t < 30; t++) q.part.frame(1 / 60, [110, 0, -25]);
  assert.ok(q.reads.peers - before <= 2, `half a second of frames reads the room at most twice (${q.reads.peers - before})`);
  assert.equal(q.part.respawnHeld({ src: { x: 30, y: 0, z: 18 } }), true, 'the other player holds a respawn they would watch');
});

test('the director\'s rounds are the layout\'s run alone; a made level and the arena have no director', () => {
  setPref(DIRECTOR_PREF, true);
  const r = room([[0, 0, 0], [12, 0, 0], [20, 0, 4], [6, 0, 2], [14, 0, -3]], { layoutFoes: 3 });
  r.part.frame(0.1, [30, 0, 20]);
  assert.ok(r.part.state().routes.length >= 1);
  assert.ok(r.part.state().routes.every(({ foe }) => foe < 3), 'a foe past the run walks no round');
  assert.ok(r.part.state().routes.every(({ route }) => route.every((p) => p[0] !== 6 && p[0] !== 14)), 'nor is a stop on one');
  assert.deepEqual(r.part.state().routes, patrolRoutes(plan, r.foes.slice(0, 3).map((f) => f.src), [{ name: 'N0000001.RDB', originX: -5, originZ: -30 }, { name: 'N0000002.RDB', originX: -5 + RDB_SIDE, originZ: -30 }]));
  const api = { foes: [] };
  assert.equal(directorPart({ plan, ctx: { api, blocks: [], location: arenaFloorLocation() } }), null, 'the arena');
  const court = { gate: 1, dungeon: { recordElement: { header: { locationId: GATE_ARENA_LOCATION_ID } } } };
  assert.equal(directorPart({ plan, ctx: { api, blocks: [], location: court } }), null, 'the Burning Court, a made level');
  assert.ok(directorPart({ plan, ctx: { api, blocks: [], location: { hasDungeon: true } } }), 'a dungeon has one');
});

test('a fight\'s noise solves at most eight paths a frame, for the nearest foes first', () => {
  setPref(DIRECTOR_PREF, true);
  const P = [],
    I = [];
  P.push(-5, 0, -30, 115, 0, -30, 115, 0, 30, -5, 0, 30);
  I.push(0, 2, 1, 0, 3, 2);
  const cols = trianglesToColliders(P, I, { cs: AGENT.cs });
  const chf = buildCompact(buildNav(cols, AGENT), AGENT);
  buildRegions(chf, { anchor: { x: 0, z: 0 } });
  buildContours(chf);
  buildPolyMesh(chf);
  buildPolyMeshDetail(chf, cols);
  const specs = [[0, 0, 0]];
  for (let k = 12; k >= 1; k--) specs.push([k * 1.5, 0, 2]);   // the farthest first in the list
  const r = room(specs, { navMesh: chf });
  const player = [100, 0, 25];
  r.part.frame(0.1, player);
  r.foes[0].entity.health = 20;
  r.part.frame(0.1, player);
  const walking = r.foes.map((f, i) => (f.ai.walkGoal ? i : -1)).filter((i) => i >= 0);
  assert.deepEqual(walking, [5, 6, 7, 8, 9, 10, 11, 12], 'the eight nearest come; the rest hear the fight\'s next noise');
});

test('the host\'s respawn sweep, its own statement run: a due foe a player watches is held through the engine, the rest come back a burst at a time', async () => {
  const { createDungeonEngine } = await import('../../../src/scenes/dungeon/dungeonEngine.js');
  // the sweep's foe loop as the host writes it, run over the engine and foes a test hands it
  const statement = rd('src/scenes/dungeonContext.js').match(/if \(_authority\) \{ let n = 0; for \(let i = 0; i < Math\.min\(_layoutFoes, foes\.length\) && n < RESPAWN_BURST; i\+\+\) \{[^\n]*?respawnFoe\(i\)\) n\+\+; \} \}/)?.[0];
  assert.ok(statement, 'the host\'s sweep reads as it did');
  const sweep = new Function('_authority', '_layoutFoes', 'foes', 'RESPAWN_BURST', 'respawnDue', 'now', 'dungeonEngine', 'respawnFoe', statement);
  const run = (part, foes, { authority = true, burst = 4, layout = foes.length } = {}) => {
    const engine = createDungeonEngine({ location: { hasDungeon: true }, blocks: [] }, [() => part]);
    const back = [];
    for (const f of foes) Object.assign(f, { dead: true, _diedAt: 1 });
    sweep(authority, layout, foes, burst, (diedAt, now) => diedAt != null && now - diedAt >= 3600, 3601, engine, (i) => (back.push(i), true));
    return back;
  };
  setPref(DIRECTOR_PREF, true);
  const w = room([[0, 0, 0], [8, 0, 0], [112, 0, 0]]);
  w.part.frame(0.1, [10, 0, 0]);
  assert.deepEqual(run(w.part, w.foes), [2], 'the two in the player\'s block are held; the one past sight comes back');
  w.part.frame(0.1, [300, 0, 0]);
  assert.deepEqual(run(w.part, w.foes), [0, 1, 2], 'no one watching: all come back');
  assert.deepEqual(run(w.part, w.foes, { burst: 2 }), [0, 1], 'a burst at a time');
  assert.deepEqual(run(w.part, w.foes, { layout: 1 }), [0], 'the layout\'s foes alone');
  assert.deepEqual(run(w.part, w.foes, { authority: false }), [], 'a joiner\'s foes are the host\'s');
  w.part.frame(0.1, [10, 0, 0]);
  setPref(DIRECTOR_PREF, false);
  assert.deepEqual(run(w.part, w.foes), [0, 1, 2], 'switched off: the respawn law alone');
  setPref(DIRECTOR_PREF, true);
});

test('the director: the Features row, forced on online, and the engine and the host wire it', () => {
  const f = FEATURES.find((x) => x.id === 'dungeon-director');
  assert.deepEqual({ ...f.control }, { store: 'prefs', key: DIRECTOR_PREF, initial: true, online: true });
  assert.match(rd('src/scenes/dungeon/dungeonParts.js'), /\bdirectorPart\b/);
  assert.match(rd('src/scenes/dungeonContext.js'), /if \(f\?\.dead && respawnDue\(f\._diedAt, now\) && !dungeonEngine\.respawnHeld\(f\) && respawnFoe\(i\)\) n\+\+;/);
  assert.match(rd('src/scenes/dungeonContext.js'), /online: onlineRoom, peers: \(\) => opts\.peers\?\.\(\) \?\? \[\],/, 'the room\'s other players, whose watch holds a respawn too');
  assert.match(rd('src/scenes/dungeonContext.js'), /layoutFoes: \(\) => _layoutFoes \}, DUNGEON_ENGINE_PARTS\);/, 'the layout\'s run, for the rounds');
});
