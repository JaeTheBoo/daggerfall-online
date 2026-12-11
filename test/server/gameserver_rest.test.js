// A rest's encounter in a dungeon the game server runs. The resting client asks the server, which judges the ask by
// the room host's own checks (src/systems/dungeon/roomEncounters.js), rolls the species on the dungeon's table, finds
// the spot round the body it believes and stands the foe among the room's, so it hunts, harms, dies and streams to
// every seat as a shared encounter.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { WebSocket } from 'ws';
import * as acorn from 'acorn';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { readGsRest, readGsHit, readGsHarm, encodeFrame, GS_LOOT_NUMBER_MAX } from '../../src/net/gsWire.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { validFoeRecord, FOE_TYPE_MAX } from '../../src/net/wire.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { encounterTable } from '../../src/characters/encounterTableDoor.js';
import { ENCOUNTER_TABLES } from '../../src/characters/encounterTables.js';
import { dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { SPAWNER_ARMS } from '../../src/systems/encounters.js';
import { PLACE_FOE_DEFAULTS } from '../../src/systems/quest/sceneMount.js';
import { placeFoeEnv } from '../../src/scenes/quest/questFoeHost.js';
import { inFireWard } from '../../src/world/dungeon/dungeonFires.js';
import * as PROBE from '../../tools/dungeonFireProbe.mjs';
import * as RE from '../../src/systems/dungeon/roomEncounters.js';
import { RESPAWN_SWEEP_S } from '../../src/systems/dungeon/dungeonRespawn.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { ASK_FEET_SLACK_M, ASKER_STANDING_MAX } from '../../game-server/src/restEncounters.js';
import { createGameServer, CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';
import { createGsFoesHost } from '../../src/scenes/gsFoesHost.js';
import { landBlow } from './landBlow.mjs';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
const ARM = SPAWNER_ARMS.dungeonRest;
const SWEEP_MS = RESPAWN_SWEEP_S * 1000;

const until = async (ok, ms = 3000) => {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((r) => setTimeout(r, 20));
  }
  return ok();
};

/** The same rolls every run. */
function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** The cemetery's foes, stood at level 5. */
async function cemeteryFoes(rolls = seeded(), log = () => {}) {
  const level = dungeonLevel(files, CEMETERY);
  const foes = new RoomFoes({ level, rolls, log });
  await foes.stand(5);
  return { level, foes };
}

/** The dungeon's own encounter table, as the online client's mods pick it. */
const tableFor = (level) => encounterTable(level.location.mapTableData.dungeonType, dungeonPlace(level.location));
/** The species the dungeon's encounter table can give. */
const tableOf = (level) => new Set(tableFor(level));

/** A resting seat whose body the server believes stands at `feet`. */
const restingSeat = (feet, n = 1) => ({ rid: `seat000${n}`, account: `acct-${n}`, level: 5, sheet: null, shadow: { anchored: true, motor: { pos: [...feet] } } });

/** The ask an honest rest sends from `feet`: a species the table gives, the rest's band, and the spot it found. */
const askAt = (feet, s = null) => ({ t: 0, lo: ARM.minDistance, hi: ARM.maxDistance, v: ARM.lineOfSightCheck, f: [...feet], y: 0, s });

/**
 * Seats resting by each layout foe in turn, a new account each, until the server's own search stands an encounter:
 * the cemetery's halls are narrow, and the rest's band finds no spot from most of them.
 */
async function restedEncounter(foes, nowMs = 1000) {
  for (const [n, lf] of foes.foes.entries()) {
    const seat = restingSeat(lf.ai.feet, n + 1);
    const ask = askAt(lf.ai.feet);
    const answer = foes.ask(seat, ask, nowMs);
    assert.equal(answer.refused, undefined, `an honest ask is taken (${answer.refused})`);
    const f = await answer.stood;
    if (f) return { seat, ask, f };
  }
  assert.fail('no spot stood an encounter by any foe of the cemetery');
}

/** A spot the asker's own placement finds round `feet` and the server holds, as the client's search finds one. */
function spotFor(foes, feet) {
  const { collider } = foes.level;
  const warded = (p) => inFireWard(foes.rest._fires(), p);
  for (let seed = 1; seed < 400; seed++) {
    const env = placeFoeEnv({ collider, playerFeet: [feet[0], feet[1] + 0.9, feet[2]], playerYawRad: 0, fovDegrees: 0, rolls: seeded(seed) });
    const s = RE.encounterSpotIn(env, ARM, warded);
    if (s && RE.askedSpotStands([s.x, s.y, s.z], ARM, feet, { collider, occupied: () => false, warded })) return [s.x, s.y, s.z];
  }
  return null;
}

/** The layout foe's feet a rest's search most often finds a spot round, and a spot an asker's placement finds there. */
function restingPlace(foes) {
  const { collider } = foes.level;
  const warded = (p) => inFireWard(foes.rest._fires(), p);
  let best = null;
  for (const lf of foes.foes) {
    const feet = [...lf.ai.feet];
    let found = 0;
    for (let seed = 1; seed <= 20; seed++) {
      const env = placeFoeEnv({ collider, playerFeet: [feet[0], feet[1] + 0.9, feet[2]], playerYawRad: 0, fovDegrees: 0, rolls: seeded(seed) });
      if (RE.encounterSpotIn(env, ARM, warded)) found++;
    }
    if (found > (best?.found ?? 0)) best = { found, feet };
  }
  const s = best && spotFor(foes, best.feet);
  if (!s) assert.fail('no layout foe stands where a rest finds a spot');
  return { feet: best.feet, s };
}

/** One of the room's encounters stood for `seat` at `nowMs`, by the server's own search. */
async function standFor(foes, seat, nowMs, ask = askAt(seat.shadow.motor.pos)) {
  const answer = foes.ask(seat, ask, nowMs);
  assert.equal(answer.refused, undefined, `the ask is taken (${answer.refused})`);
  const f = await answer.stood;
  assert.ok(f, 'the server finds a spot round the body');
  return f;
}

function pinnedRoll(t, dmg) {
  registerFormulaOverride('calculateAttackDamage', () => dmg);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
}

// First in the file: no room has stood in this process yet, so only the room's own build can have put the mods in.
test('rest: a room puts in the online mods as it is built, so the first room a thread builds reads the expansion\'s table before it stands', { skip }, () => {
  const level = dungeonLevel(files, CEMETERY);
  const foes = new RoomFoes({ level, rolls: seeded() });
  assert.ok(!foes.ready, 'not stood yet (guard)');
  const table = tableFor(level);
  assert.notDeepEqual(table, ENCOUNTER_TABLES[level.location.mapTableData.dungeonType], 'not DFU\'s own table');
  assert.ok(table.some((t) => t >= 256), `the expansion's own enemies are on it (${table})`);
});

test('rest: an ask stands one encounter by the asker, of a species the table gives, at the room\'s level, in the stream as a shared encounter', { skip }, async () => {
  const { level, foes } = await cemeteryFoes();
  const built = [];
  const build = foes._build.bind(foes);
  foes._build = (record, playerLevel) => {
    built.push([record, playerLevel]);
    return build(record, playerLevel);
  };
  const { ask, f } = await restedEncounter(foes);
  assert.equal(foes.rest.size, 1, 'one encounter stands');
  assert.equal(f.i, 1, 'numbered from 1, as a room host numbers its own');
  assert.ok(tableOf(level).has(f.t), `the server's roll, a species the table gives (${f.t})`);
  const [record, playerLevel] = built.at(-1);
  assert.deepEqual([record.mobileType, record.gender, record.spawnDistanceType, playerLevel], [f.t, 'unspecified', 0, foes.playerLevel], 'built by the roster\'s own build, at the room\'s level');
  const d = Math.hypot(f.ai.feet[0] - ask.f[0], f.ai.feet[2] - ask.f[2]);
  assert.ok(d >= ARM.minDistance - 0.5 && d <= ARM.maxDistance + 0.5, `in the rest's band of the asker (${d.toFixed(2)} m)`);
  assert.ok(Math.abs(f.ai.yaw - Math.atan2(ask.f[0] - f.ai.feet[0], ask.f[2] - f.ai.feet[2])) < 0.2, 'it faces the asker');
  const full = foes.frame(2000, true);
  assert.equal(full.xf, RE.XF_WHOLE, 'a full frame lists every encounter');
  assert.equal(full.lc, foes.foes.length, 'the layout\'s count is the layout\'s alone');
  assert.equal(full.f.length, foes.foes.length, 'and the layout\'s records do not carry it');
  assert.equal(full.x.length, 1);
  const r = full.x[0];
  assert.ok(validFoeRecord(r), 'a record the wire takes');
  assert.deepEqual([r.i, r.t, r.d, r.h, r.k], [1, f.t, 0, f.entity.health, f.entity.maxHealth]);
  assert.equal(foes.frame(2050), null, 'a delta says nothing that did not change');
  f.ai.feet[0] += 1;
  assert.deepEqual(foes.frame(2100).x.map((x) => x.i), [1], 'and carries the encounter when it moves');
});

test('rest: the server never stands the foe on the spot the asker names: it searches round the body it believes, bounded as an honest search is', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const { feet, s } = restingPlace(foes);
  const below = [s[0], s[1] - 32, s[2]];
  for (const [n, named] of [s, below, null].entries()) {
    const f = await standFor(foes, restingSeat(feet, 10 + n), 1000, askAt(feet, named));
    if (named) assert.ok(Math.hypot(f.ai.feet[0] - named[0], f.ai.feet[2] - named[2]) > 0.05, `not on the named spot (${named.map((v) => v.toFixed(2))})`);
    const d = Math.hypot(f.ai.feet[0] - feet[0], f.ai.feet[2] - feet[2]);
    assert.ok(d >= ARM.minDistance - 0.5 && d <= ARM.maxDistance + 0.5, `in the rest's band of the body (${d.toFixed(2)} m)`);
    const up = f.ai.feet[1] - feet[1];
    assert.ok(Math.abs(up) <= PLACE_FOE_DEFAULTS.maxFloorDistance + 1, `on a floor the body's own search reaches (${up.toFixed(2)} m)`);
  }
});

test('rest: the table is the one every online client rolls, Daggerfall Enemy Expansion\'s, so its species are asked for and stood', { skip }, async () => {
  const { level, foes } = await cemeteryFoes();
  const dungeonType = level.location.mapTableData.dungeonType;
  const table = tableFor(level);
  assert.notDeepEqual(table, ENCOUNTER_TABLES[dungeonType], 'not DFU\'s own table');
  const theirs = table.filter((t) => t >= 256);
  assert.ok(theirs.length > 0, `the expansion's own enemies are on it (${table})`);
  const rolled = new Set(Array.from({ length: 400 }, () => foes.rest._species({ level: 20 })));
  assert.ok([...rolled].every((t) => table.includes(t)), `the server rolls the client's table (${[...rolled]})`);
  assert.ok(theirs.some((t) => rolled.has(t)), 'the expansion\'s own among its rolls');
  const { feet } = restingPlace(foes);
  const f = await standFor(foes, restingSeat(feet), 1000, { ...askAt(feet), t: theirs[0] });
  assert.ok(table.includes(f.t), `an ask naming one is taken, and the server's roll stands (${f.t})`);
  assert.equal(foes.ask(restingSeat(feet, 2), { ...askAt(feet), t: 4000 }, 1000).refused, 'a species the table cannot give', 'one no table has is refused');
});

test('rest: the species is the server\'s roll on the dungeon\'s table at the asker\'s level, never the asker\'s word', { skip }, async () => {
  const { level, foes } = await cemeteryFoes();
  const table = tableFor(level);
  const rows = (lo, hi) => new Set(table.slice(lo, hi + 1));
  const low = [];
  const high = [];
  for (let k = 0; k < 200; k++) {
    low.push(foes.rest._species({ level: 1 }));
    high.push(foes.rest._species({ level: 20 }));
  }
  assert.ok(low.every((t) => rows(0, 5).has(t)), `a first-level rest wakes the table's first rows (${[...new Set(low)]})`);
  assert.ok(high.filter((t) => rows(14, 19).has(t)).length >= 180, 'a twentieth-level rest its last, but for the one roll in twenty that takes the whole table');
  assert.ok(high.some((t) => !rows(0, 5).has(t)), 'and the two differ');
  const { feet } = restingPlace(foes);
  const f = await standFor(foes, { ...restingSeat(feet), level: 20 }, 1000, { ...askAt(feet), t: 3 });
  assert.ok(f.t !== 3 && rows(14, 19).has(f.t), `the asker said a 3; the server rolled a ${f.t}`);
});

test('rest: the server wards a spot by the fires the client stands, and stands no encounter in a fire\'s ward', { skip }, async () => {
  const { level, foes } = await cemeteryFoes();
  const { blocks } = level.dungeon;
  const col = PROBE.hostFireCollider(blocks, PROBE.hostModelReader(files.arch));
  const seed = level.location.dungeon.recordElement.header.locationId;
  const host = PROBE.probeFires(col, blocks, { seed, elite: !!level.location.elite, sizeOf: PROBE.hostFlatSize(ARENA2) });
  assert.deepEqual(foes.rest._fires(), host.doorFire ? [host.doorFire, ...host.fires] : host.fires, 'the fires the host\'s own collider stands');
  const { feet, s } = restingPlace(foes);
  foes.rest.fires = [[s[0], s[1], s[2]]];
  const f = await foes.ask(restingSeat(feet), askAt(feet, s), 1000).stood;
  assert.ok(!f || !inFireWard(foes.rest.fires, { x: f.ai.feet[0], y: f.ai.feet[1], z: f.ai.feet[2] }), 'a fire by the asked spot: the foe stands outside its ward, or not at all');
});

test('rest: the encounter hunts the seat and its blows are rolled here and told to that seat as the encounter\'s', { skip }, async (t) => {
  pinnedRoll(t, 6);
  const { foes } = await cemeteryFoes();
  const { seat, f } = await restedEncounter(foes);
  for (const lf of foes.foes) lf.dead = true;
  seat.shadow.motor.pos = [f.ai.feet[0] + 1.2, f.ai.feet[1], f.ai.feet[2]];
  const sent = [];
  seat.send = (frame) => sent.push(frame);
  const players = new Map([[seat.account, seat]]);
  for (let tick = 1; tick <= 600 && !sent.some((m) => m.dmg >= 1); tick++) foes.step(1000 + tick * 50, players);
  assert.equal(f.target, seat, 'it hunts the seat');
  const landed = sent.find((m) => m.dmg >= 1);
  assert.ok(landed, 'a blow landed');
  assert.deepEqual([landed.t, landed.i, landed.xs, landed.dmg], ['harm', f.i, 1, 6], 'the server\'s roll, by the room\'s number for the encounter');
  assert.deepEqual(readGsHarm(landed), { i: f.i, dmg: 6, far: false, mh: [], pt: null, bp: landed.bp ?? -1, xs: true, w: 1, ev: landed.ev }, 'a frame the client reads, with the word of the seat\'s count it took and its seed');
  assert.equal(foes.frame(60_000, true).x[0].g, seat.rid, 'the stream names whose blow it is');
});

test('rest: a second ask inside the gap, a band that is not a rest\'s, a species the table cannot give, feet off the body and no body are refused', { skip }, async () => {
  const { level, foes } = await cemeteryFoes();
  const { seat, ask } = await restedEncounter(foes);
  const at = 1000;
  assert.equal(foes.ask(seat, ask, at + RE.REST_ASK_GAP_MS - 1).refused, 'inside the gap');
  const rejoined = { ...seat, shadow: { anchored: true, motor: { pos: [...ask.f] } } };
  assert.equal(foes.ask(rejoined, ask, at + 1).refused, 'inside the gap', 'the gap is the account\'s, past a rejoin');
  const never = Object.keys(ENEMY_BASICS).map(Number).find((t) => !tableOf(level).has(t));
  const fresh = restingSeat(ask.f, 90);
  for (const [why, bad, refused] of [
    ['a nearer band', { ...ask, lo: 4 }, "not a rest's band"],
    ['a wider band', { ...ask, hi: 40 }, "not a rest's band"],
    ['the sight test set', { ...ask, v: true }, "not a rest's band"],
    ['a species the table cannot give', { ...ask, t: never }, 'a species the table cannot give'],
    ['a species no table has', { ...ask, t: 4000 }, 'a species the table cannot give'],
    ['feet away from the body', { ...ask, f: [ask.f[0] + ASK_FEET_SLACK_M + 0.5, ask.f[1], ask.f[2]] }, 'feet away from the body'],
  ]) assert.equal(foes.ask(fresh, bad, at).refused, refused, why);
  assert.equal(foes.ask({ ...fresh, shadow: null }, ask, at).refused, 'no body');
  assert.equal(foes.ask({ ...fresh, shadow: { anchored: false, motor: { pos: [...ask.f] } } }, ask, at).refused, 'no body', 'nor one not yet anchored');
  foes.rest.building.set('others', RE.SHARED_FOES_MAX - foes.rest.held());
  assert.equal(foes.ask(fresh, ask, at).refused, 'the room is full');
  foes.rest.building.delete('others');
  const taken = foes.ask(fresh, ask, at);
  assert.equal(taken.refused, undefined, 'a refused ask spends no gap');
  await taken.stood;
  const again = foes.ask(seat, ask, at + RE.REST_ASK_GAP_MS);
  assert.equal(again.refused, undefined, 'past the gap the asker asks again');
  await again.stood;
});

test('rest: no ask is taken before the layout\'s foes stand, so a full frame never counts a layout of none', { skip }, async () => {
  const level = dungeonLevel(files, CEMETERY);
  const foes = new RoomFoes({ level, rolls: seeded() });
  const laying = foes.stand(5);
  assert.ok(foes.ready, 'the layout is being stood');
  const early = foes.ask(restingSeat([0, 0, 0]), askAt([0, 0, 0]), 1000);
  assert.equal(early.refused, 'the room has no foes yet');
  assert.equal(foes.rest.size, 0);
  await laying;
  const { feet } = restingPlace(foes);
  const f = await standFor(foes, restingSeat(feet), 1000);
  const full = foes.frame(1100, true);
  assert.deepEqual([full.lc, full.x.map((r) => r.i)], [foes.foes.length, [f.i]], 'the layout\'s count, and the encounter beside it');
});

test(`rest: one account holds at most ${ASKER_STANDING_MAX} encounters standing in a room, so one player cannot fill it`, { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const { feet } = restingPlace(foes);
  const gap = RE.REST_ASK_GAP_MS;
  const mine = [];
  for (let k = 0; k < ASKER_STANDING_MAX; k++) mine.push(await standFor(foes, restingSeat(feet), 1000 + k * gap));
  const late = 1000 + ASKER_STANDING_MAX * gap;
  assert.equal(foes.ask(restingSeat(feet), askAt(feet), late).refused, 'the asker has its most standing');
  assert.equal(foes.ask({ ...restingSeat(feet), rid: 'seat0009' }, askAt(feet), late).refused, 'the asker has its most standing', 'the limit is the account\'s, on any seat');
  await standFor(foes, restingSeat(feet, 2), late);
  const building = [foes.ask(restingSeat(feet, 3), askAt(feet), late), foes.ask(restingSeat(feet, 3), askAt(feet), late + gap)];
  assert.equal(foes.ask(restingSeat(feet, 3), askAt(feet), late + 2 * gap).refused, 'the asker has its most standing', 'the ones still being built are held too');
  await Promise.all(building.map((a) => a.stood));
  mine[0].dead = true;
  mine[0].killedMs = late;
  assert.equal(foes.ask(restingSeat(feet), askAt(feet), late + 50).refused, 'the asker has its most standing', 'a death no frame has told is held');
  foes.frame(late + 50, true);
  await standFor(foes, restingSeat(feet), late + 100);
  assert.equal(foes.rest.held('acct-1'), ASKER_STANDING_MAX, 'one of its own killed, it asks again');
});

test('rest: past the cap a frame sheds the body that died first, once a frame has told its death, and its full frames then list the standing alone', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const { feet } = restingPlace(foes);
  const spot = { x: foes.foes[0].ai.feet[0], y: foes.foes[0].ai.feet[1] + 1.25, z: foes.foes[0].ai.feet[2] };
  foes.rest._spot = () => ({ ...spot });
  const stood = [];
  for (let n = 1; n <= RE.SHARED_FOES_MAX; n++) stood.push(await standFor(foes, restingSeat(feet, n), 1000));
  assert.equal(foes.ask(restingSeat(feet, 99), askAt(feet), 1000).refused, 'the room is full');
  // They die in neither the order they stood nor its reverse, so the frame and the shed go by each death's time.
  stood.forEach((f, k) => Object.assign(f, { dead: true, killedMs: 2000 + ((k * 7 + 3) % RE.SHARED_FOES_MAX) }));
  const byDeath = [...stood].sort((a, b) => a.killedMs - b.killedMs);
  assert.equal(foes.ask(restingSeat(feet, 99), askAt(feet), 1000).refused, 'the room is full', 'deaths no frame has told are held');
  let full = foes.frame(3000, true);
  assert.deepEqual([full.xf, full.x.length, full.x.every((r) => r.d === 1)], [RE.XF_WHOLE, RE.SHARED_FOES_MAX, true], 'every death told, the list whole');
  const next = await standFor(foes, restingSeat(feet, 99), 3000);
  full = foes.frame(4000, true);
  assert.deepEqual(full.x.map((r) => r.i).slice(0, 3), [next.i, byDeath.at(-1).i, byDeath.at(-2).i], 'the standing first, then the newest bodies');
  assert.equal(full.x.length, RE.SHARED_FOES_MAX);
  assert.equal(foes.rest.get(byDeath[0].i), null, 'the body that died first is shed');
  assert.ok(foes.rest.get(stood[0].i), 'not the first to stand');
  assert.equal(foes.rest.size, RE.SHARED_FOES_MAX);
  assert.equal(full.xf, RE.XF_STANDING, 'and the full frame lists the standing alone, so a client keeps the body');
  assert.equal(foes.frame(5000, true).xf, RE.XF_STANDING, 'from then on');
  Object.assign(next, { dead: true, killedMs: 1, told: false });
  await standFor(foes, restingSeat(feet, 100), 5000);
  foes.frame(6000, true);
  assert.ok(foes.rest.get(next.i), 'a body whose death no frame has told stays, though it died first');
  assert.equal(foes.rest.get(byDeath[1].i), null, 'and the first of the told goes');
});

test('rest: refused asks are counted for the seat\'s leave line and told once a gap, so a flood of them floods no log', { skip }, async () => {
  const lines = [];
  const { foes } = await cemeteryFoes(seeded(), (line) => lines.push(line));
  const bodiless = { ...restingSeat([0, 0, 0]), name: 'Flood', shadow: null };
  for (let k = 0; k < 2000; k++) assert.ok(foes.ask(bodiless, askAt([0, 0, 0]), 1000 + k).refused);
  assert.equal(lines.filter((l) => l.startsWith('rest:')).length, 1, 'one line for two thousand');
  foes.ask(bodiless, askAt([0, 0, 0]), 1000 + RE.REST_ASK_GAP_MS);
  assert.equal(lines.filter((l) => l.startsWith('rest:')).length, 2, 'and one more a gap later');
  assert.equal(foes.summary(bodiless), '0 blows landed, 0 refused, 2001 rest asks refused');
});

test('rest: the wire takes a rest frame only as an honest rest sends it', () => {
  const rs = { t: 0, lo: ARM.minDistance, hi: ARM.maxDistance, v: 0, f: [1, 2, 3], y: 0.5, s: [9, 2, 3] };
  assert.deepEqual(readGsRest({ t: 'rest', rs }), { t: 0, lo: ARM.minDistance, hi: ARM.maxDistance, v: false, f: [1, 2, 3], y: 0.5, s: [9, 2, 3] });
  assert.equal(readGsRest({ t: 'rest', rs: { ...rs, s: undefined } }).s, null, 'a client that names no spot');
  assert.equal(readGsRest({ t: 'rest', rs: { ...rs, t: 4000 } }).t, 4000, 'a species no table here has is the server\'s to refuse, not the wire\'s');
  for (const [why, bad] of [
    ['a band past any rest', { ...rs, hi: RE.REST_ASK_BAND_MAX + 1 }],
    ['a band upside down', { ...rs, lo: 21 }],
    ['a band below the feet', { ...rs, lo: -1 }],
    ['a species past any kind', { ...rs, t: FOE_TYPE_MAX + 1 }],
    ['a species below any', { ...rs, t: -1 }],
    ['a species not whole', { ...rs, t: 2.5 }],
    ['feet out of the world', { ...rs, f: [RE.REST_ASK_POS_MAX * 2, 0, 0] }],
    ['no feet', { ...rs, f: [1, 2] }],
  ]) assert.equal(readGsRest({ t: 'rest', rs: bad }), null, why);
  assert.equal(readGsRest({ t: 'rest' }), null);
  assert.equal(readGsRest(null), null);
  assert.deepEqual(readGsHit({ t: 'hit', i: 1, xs: 1, kind: 'arrow', dmg: 4 }), { i: 1, kind: 'arrow', dmg: 4, xs: true }, 'a blow on an encounter, by its number');
  for (const bad of [{ i: 0, xs: 1 }, { i: 1, xs: 2 }]) assert.equal(readGsHit({ t: 'hit', ...bad }), null, JSON.stringify(bad));
});

test('rest: a melee blow by an encounter\'s number lands on the encounter, never on the layout foe at that index', { skip }, async (t) => {
  pinnedRoll(t, 4);
  const { foes } = await cemeteryFoes();
  const { seat, f } = await restedEncounter(foes);
  assert.ok(foes.foes[f.i], 'a layout foe holds the same index (guard)');
  seat.shadow.motor.pos = [...f.ai.feet];
  const layout = foes.foes.map((lf) => lf.entity.health);
  const was = f.entity.health;
  const landed = foes.hit(seat, readGsHit({ t: 'hit', i: f.i, xs: 1, kind: 'melee' }), 1000);
  assert.ok(landed > 0, `the blow landed (${landed})`);
  assert.equal(was - f.entity.health, landed, 'on the encounter');
  assert.deepEqual(foes.foes.map((lf) => lf.entity.health), layout, 'and on no layout foe');
});

test('rest: a kill on the encounter is judged here, names its killer, and the encounter stays dead while the layout\'s foes rise again', { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const { seat, f } = await restedEncounter(foes);
  const NOBODY = new Map();
  foes.step(1000, NOBODY);
  f.entity.health = 3;
  assert.equal(foes.hit(seat, readGsHit({ t: 'hit', i: f.i, xs: 1, kind: 'spell', dmg: 10 }), 1000), null, 'a spell\'s number lands on no encounter');
  assert.equal(landBlow(foes, seat, f.i, 10, 1000, true), 10, 'the blow landed on the encounter');
  assert.equal(f.dead, true);
  assert.equal(foes.foes.every((lf) => !lf.dead), true, 'no layout foe took it');
  const rec = foes.frame(1000, true).x.find((r) => r.i === f.i);
  assert.deepEqual([rec.d, rec.h, rec.v, rec.g], [1, 0, seat.rid, '']);
  assert.equal(foes.hit(seat, { i: f.i, xs: true, kind: 'melee' }, 1100), null, 'a corpse takes no blow');
  const lf = foes.foes[0];
  assert.equal(landBlow(foes, seat, 0, 9999, 1200), 9999);
  assert.equal(lf.dead, true);
  const due = 1200 + foes.respawnMs;
  foes.step(due, NOBODY);
  foes.step(due + SWEEP_MS, NOBODY);
  assert.ok(await until(() => foes.foes[0] !== lf), 'the layout foe stands again');
  assert.equal(foes.rest.get(f.i), f, 'the encounter is the same body');
  assert.equal(f.dead, true, 'and stays dead');
  assert.equal(foes.frame(due + SWEEP_MS, true).x.find((r) => r.i === f.i).d, 1, 'the stream says so');
});

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

/** A seat on a server run with or without foes, in the cemetery: its socket, the frames it got and its close. */
async function joined(foes, t) {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), log: () => {}, foes });
  t.after(() => gs.close());
  // A level the judge signed (`cl` beside `wa`); a Renown (`lv`) alone would stand level 1.
  const signed = { rc: 1, ci: 'r0123456789abcdef0123', cl: 5, wa: [0, 0], lv: 30 };
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', ...signed }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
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

test('game server: a rest frame stands the encounter, the foes stream carries it, an unknown species is refused, and a malformed frame closes the socket', { skip }, async (t) => {
  const { gs, ws, frames, closed } = await joined(true, t);
  const room = gs.rooms.get(CEMETERY);
  const seat = room.players.get('acct-one');
  await room.foes.ready;
  const { feet } = restingPlace(room.foes);
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: feet, w: null, anchor: true, free: true, a: 0 }));
  assert.ok(await until(() => seat.shadow?.anchored), 'the body stands');
  const body = [...seat.shadow.motor.pos];
  const s = spotFor(room.foes, body);
  assert.ok(s, 'the asker\'s placement finds a spot');
  ws.send(JSON.stringify({ t: 'rest', rs: { t: 4000, lo: ARM.minDistance, hi: ARM.maxDistance, v: 0, f: body, y: 0, s } }));
  assert.ok(await until(() => /1 rest asks refused$/.test(room.foes.summary(seat))), 'a species no table has is refused');
  assert.equal(ws.readyState, ws.OPEN, 'and the socket stays open');
  ws.send(JSON.stringify({ t: 'rest', rs: { t: 0, lo: ARM.minDistance, hi: ARM.maxDistance, v: 0, f: body, y: 0, s } }));
  assert.ok(await until(() => frames.some((m) => m.t === 'foes' && m.data.x?.length === 1)), 'the stream carries the encounter');
  const r = frames.find((m) => m.t === 'foes' && m.data.x?.length === 1).data.x[0];
  assert.ok(validFoeRecord(r));
  assert.equal(r.i, 1);
  assert.equal(room.foes.rest.get(1).t, r.t);
  assert.equal(seat.level, 5, 'the level the token signs, not its Renown, rolled it');
  ws.send(JSON.stringify({ t: 'rest', rs: { t: 0, lo: ARM.minDistance, hi: 999, v: 0, f: body, y: 0 } }));
  const open = new Promise((resolve) => setTimeout(() => resolve('still open'), 3000));
  assert.equal(await Promise.race([closed, open]), CLOSE_BAD_FRAME);
});

test('game server: without foes on, a rest frame stands nothing', { skip }, async (t) => {
  const { gs, ws, frames } = await joined(false, t);
  ws.send(JSON.stringify({ t: 'rest', rs: { t: 0, lo: ARM.minDistance, hi: ARM.maxDistance, v: 0, f: [0, 0, 0], y: 0 } }));
  await new Promise((r) => setTimeout(r, 200));
  assert.equal(gs.rooms.get(CEMETERY).foes, null);
  assert.equal(ws.readyState, ws.OPEN);
  assert.ok(!frames.some((m) => m.t === 'foes'));
});

// ---- the client: the dungeon's own rest doors, sliced out of its source and mounted over a stub scope ----
const D = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
const AST = acorn.parse(D, { ecmaVersion: 'latest', sourceType: 'module' });
function find(pred) {
  let hit = null;
  (function walk(n) {
    if (!n || typeof n.type !== 'string' || hit) return;
    if (pred(n)) {
      hit = n;
      return;
    }
    for (const k of Object.keys(n)) {
      const v = n[k];
      if (Array.isArray(v)) v.forEach(walk);
      else if (v && typeof v.type === 'string') walk(v);
    }
  })(AST);
  return hit;
}
const srcOf = (node, what) => {
  assert.ok(node, `dungeonContext.js has ${what}`);
  return D.slice(node.start, node.end);
};
const fnSrc = (name) => srcOf(find((x) => x.type === 'FunctionDeclaration' && x.id?.name === name), `function ${name}`);
const declSrc = (name) => srcOf(find((x) => x.type === 'VariableDeclaration' && x.declarations.some((d) => d.id?.name === name)), name);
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

const HIT = { mobileType: 0, ...ARM };

/** A joiner's rest doors - the ask and its latch - whose act frames go to `session.sendAct`, as world.js sends them. */
function restDoors(session) {
  const state = {
    opts: { selfId: () => 'me', onActions: (d) => session.sendAct(d) },
    _authority: false, lastPlayerFeet: [1.234, 2, 3.456], _motorYaw: 0.5, _locationKey: 'dungeon:7',
    REST_ASK_WAIT_MS: RE.REST_ASK_WAIT_MS, REST_ASK_GAP_MS: RE.REST_ASK_GAP_MS,
    encounterSpot: () => ({ x: 9, y: 2, z: 3.5 }), ambushNight: () => false, restReturn: () => false,
    _spawnEncounter: () => assert.fail('a joiner stands no foe of its own'),
  };
  return mount(`
    ${['onlineRoom', 'q2', 'q3', '_restAskAt', '_restAskSentAt'].map(declSrc).join('\n')}
    ${fnSrc('restEncounter')}
    ${fnSrc('roomEncounterComing')}
    return { restEncounter, roomEncounterComing };
  `, state);
}

/** A session whose act frames go to the relay, and the game server's foes host over it. */
function client({ mode = 'dungeon' } = {}) {
  const relay = [];
  const session = { sendHit: () => true, sendAct: (d) => relay.push(d) > 0 };
  const modes = { mode, setDungeonAuthority: () => {}, applyDungeonFoes: () => true };
  const sent = [];
  const host = createGsFoesHost(() => session, modes, { send: (f) => sent.push(f) > 0, log: () => {} });
  return { session, modes, relay, sent, host };
}

const RS = { t: 0, lo: ARM.minDistance, hi: ARM.maxDistance, v: 0, f: [1.23, 2, 3.46], y: 0.5, s: [9, 2, 3.5] };

test('client: while the game server runs the dungeon\'s foes, a rest\'s ask goes up its socket, not to the relay, and the rest breaks once', () => {
  const c = client();
  c.host.route(c.session);
  c.host.welcome(true);
  const doors = restDoors(c.session);
  doors.restEncounter(HIT);
  assert.deepEqual(c.sent, [{ t: 'rest', rs: RS }], 'the ask, whole, as a rest frame');
  assert.deepEqual(c.relay, [], 'the relay hears nothing of it');
  assert.ok(readGsRest(c.sent[0]), 'a frame the server reads');
  assert.equal(doors.roomEncounterComing(), true, 'the rest breaks at the hour');
  assert.equal(doors.roomEncounterComing(), false, 'once');
  doors.restEncounter(HIT);
  assert.equal(c.sent.length, 1, 'inside the server\'s gap, no second ask');
});

test('client: with no game server, or one that does not run the foes, or out of a dungeon, the ask goes to the relay as before', () => {
  const plain = client();
  const off = client();
  off.host.route(off.session);
  off.host.welcome(false);
  const stopped = client();
  stopped.host.route(stopped.session);
  stopped.host.welcome(true);
  stopped.host.stop();
  const outdoors = client({ mode: 'exterior' });
  outdoors.host.route(outdoors.session);
  outdoors.host.welcome(true);
  for (const [why, c] of [['no game server', plain], ['foes off', off], ['stopped', stopped], ['out of a dungeon', outdoors]]) {
    const doors = restDoors(c.session);
    doors.restEncounter(HIT);
    assert.deepEqual(c.relay, [{ k: 'dungeon:7', rs: RS }], `${why}: the relay's host is asked`);
    assert.deepEqual(c.sent, [], `${why}: the game server is not`);
    assert.equal(doors.roomEncounterComing(), true, `${why}: the rest breaks`);
    assert.equal(doors.roomEncounterComing(), false, `${why}: once`);
  }
});

test(`rest: a room numbers its encounters round again past ${GS_LOOT_NUMBER_MAX}, the most a loot key holds - the next takes the first number free, and a container left under that number goes`, { skip }, async () => {
  const { foes } = await cemeteryFoes();
  const { feet, s } = restingPlace(foes);
  foes.rest._spot = () => ({ x: s[0], y: s[1], z: s[2] });
  const first = await foes.ask(restingSeat(feet, 1), askAt(feet), 1000).stood;
  assert.equal(first.i, 1);
  foes.rest.seq = GS_LOOT_NUMBER_MAX - 1;
  // a body the room let go long before left its container under the number the room comes round to
  foes.loot.boxes.set('enc:2', { canon: 'enc:2', holder: {} });
  foes.loot.pending.add('enc:2');
  const both = [foes.ask(restingSeat(feet, 2), askAt(feet), 1000), foes.ask(restingSeat(feet, 3), askAt(feet), 1000)];
  assert.deepEqual(both.map((a) => a.refused), [undefined, undefined], 'neither is refused for the room’s numbers');
  const stood = await Promise.all(both.map((a) => a.stood));
  assert.deepEqual(stood.map((f) => f.i).sort((a, b) => a - b), [2, GS_LOOT_NUMBER_MAX], 'the last number, then round again past 1, which still stands');
  assert.equal(foes.rest.get(1), first, 'the encounter that held 1 holds it still');
  assert.equal(foes.loot.boxes.has('enc:2'), false, 'the old container under the number is gone');
  assert.equal(foes.loot.pending.has('enc:2'), false);
  assert.equal(foes.ask(restingSeat(feet, 4), askAt(feet), 1000).refused, undefined, 'and the room numbers on');
});
