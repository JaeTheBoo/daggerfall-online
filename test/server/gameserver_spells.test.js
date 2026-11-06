import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsCast, readGsHarm, spellKey, GS_BOOK_MAX, GS_CAST_N_MAX } from '../../src/net/gsWire.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { entityIsParalyzed } from '../../src/systems/effects.js';
import { setEnemySpells } from '../../src/systems/enemySpells.js';
import { EnemyCaster } from '../../src/characters/enemy/enemyCasting.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
import { setServedCasts } from '../../src/systems/servedCasts.js';
import { createGsMagicHost, bookPlace, castOneShot } from '../../src/scenes/gsMagicHost.js';
import { PLAYER_TARGET } from '../../src/characters/enemy/enemyTargets.js';
import { createGsFoesHost } from '../../src/scenes/gsFoesHost.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { CAST_BANK, CAST_FLOOR_S, ROUND_MS, bookSpell } from '../../game-server/src/spells.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { recordStats, stockSheet } from '../../game-server/src/character.js';
import { seatFrame, CLOSE_BAD_FRAME } from '../../game-server/src/seats.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { FLIGHTS_PER_OWNER_MAX, FLIGHTS_PER_ROOM_MAX } from '../../game-server/src/missiles.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const EYE = 1.7;

/** The same rolls every run. */
function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** A floor 40 m square at y 0 and a wall across x = 3. */
function walled() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const back = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: CEMETERY, buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...back] }] });
}

/** The cemetery's foes at level 5, moved into the walled room: `at` the feet of each foe used, the rest dead. The ones
 *  used are made tough, so no spell kills one between a test's casts. */
async function room(at, rolls = seeded()) {
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls });
  await foes.stand(5);
  const collider = walled();
  foes.level = { ...foes.level, collider };
  foes.foes.forEach((f, i) => {
    if (i >= at.length) return void (f.dead = true);
    f.ai.collider = collider;
    f.ai.feet[0] = at[i][0];
    f.ai.feet[1] = at[i][1];
    f.ai.feet[2] = at[i][2];
    f.trailN = 0;
    f.entity.health = f.entity.maxHealth = 500;
  });
  return { foes, used: foes.foes.slice(0, at.length), book: foes.spells.book };
}

/** A seat standing at `pos` whose record's book holds `spells`, every frame it is sent kept in `sent`. */
function caster(pos, spells, rid = 'seat0001') {
  const sheet = stockSheet();
  sheet.level = 5;
  sheet.magicka = 300;
  sheet.maxMagicka = 300;
  sheet.spells = [...spells];
  const sent = [];
  return { rid, name: rid, sheet, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [...pos] } } };
}

/** A cast frame, as readGsCast hands it on, of `spell` from the seat's eye at the middle of foe `f` (or down `dir`). */
function castOf(seat, spell, f, n = 1, dir = null) {
  const p = seat.shadow.motor.pos;
  const eye = [p[0], p[1] + EYE, p[2]];
  const d = dir ?? [f.ai.feet[0] - eye[0], f.ai.feet[1] + f.ai.height / 2 - eye[1], f.ai.feet[2] - eye[2]];
  return readGsCast({ t: 'cast', n, k: seat.sheet.spells.indexOf(spell), h: spellKey(spell), e: eye, d: unit(d) });
}

const unit = (v) => {
  const l = Math.hypot(v[0], v[1], v[2]);
  return [v[0] / l, v[1] / l, v[2] / l];
};
const fx = (type, subType, o = {}) => ({
  type, subType, durationBase: 3, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: 4, magnitudeBaseHigh: 4, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1, ...o,
});
/** A made spell that burns its target by touch for 5 rounds: 4 as it lands and 4 on each of the 4 rounds after. */
const ROT = { name: 'Rot', element: 4, rangeType: 1, custom: true, effects: [fx(1, 0, { durationBase: 5 })] };
/** A made paralysis by touch that always takes, for 5 rounds. */
const HOLD = { name: 'Hold', element: 4, rangeType: 1, custom: true, effects: [fx(0, -1, { durationBase: 5 })] };

test('gs wire: a cast names a place in the book, a key and a unit aim, and anything else is refused', () => {
  const c = readGsCast({ t: 'cast', n: 4, k: 2, h: 0xdeadbeef, e: [1, 2, 3], d: [0, 0, 1.6] });
  assert.equal(c, null, 'an aim far from a unit');
  const ok = readGsCast({ t: 'cast', n: 4, k: 2, h: 0xdeadbeef, e: [1, 2, 3], d: [0, 0, 1.2] });
  assert.deepEqual(ok, { n: 4, k: 2, h: 0xdeadbeef, e: [1, 2, 3], d: [0, 0, 1] }, 'the aim made a unit');
  assert.equal(readGsCast({ t: 'cast', n: 0, k: 0, h: 0, d: [1, 0, 0] }).e, null, 'no eye is the server\'s own');
  const base = { t: 'cast', n: 1, k: 0, h: 1, d: [1, 0, 0] };
  for (const bad of [{ n: -1 }, { n: GS_CAST_N_MAX + 1 }, { k: GS_BOOK_MAX }, { k: 0.5 }, { h: -1 }, { h: 2 ** 32 }, { d: [0, 0, 0] }, { d: [1, 0] }, { d: [NaN, 0, 1] }, { e: [0, 1e9, 0] }, { e: [0, 0] }]) {
    assert.equal(readGsCast({ ...base, ...bad }), null, JSON.stringify(bad));
  }
  assert.equal(readGsCast(null), null);
  const spell = { rangeType: 1, element: 3, effects: [fx(4, 0)] };
  assert.equal(spellKey(JSON.parse(JSON.stringify(spell))), spellKey(spell), 'a saved spell keeps its key');
  assert.equal(spellKey({ ...spell, name: 'Renamed', index: 9 }), spellKey(spell), 'a name or an index is not what it does');
  assert.notEqual(spellKey({ ...spell, effects: [fx(4, 0, { magnitudeBaseHigh: 5 })] }), spellKey(spell), 'a magnitude is');
  assert.equal(spellKey({ ...spell, effects: [...spell.effects, { type: -1, subType: -1 }] }), spellKey(spell), 'an empty slot is nothing');
});

test('gs wire: a harm carries a foe\'s spell by its index, or the player\'s own reflected by place and key, with its level', () => {
  const blow = { t: 'harm', i: 2, dmg: 0 };
  assert.deepEqual(readGsHarm({ ...blow, sp: 34, sl: 9 }), { i: 2, dmg: 0, far: false, mh: [], pt: null, bp: -1, sp: 34, sl: 9 });
  assert.deepEqual(readGsHarm({ ...blow, bk: 3, bh: 77, sl: 5, xs: 1, i: 1 }), { i: 1, dmg: 0, far: false, mh: [], pt: null, bp: -1, xs: true, bk: 3, bh: 77, sl: 5 });
  assert.equal(readGsHarm(blow).sp, undefined, 'a melee blow carries no spell');
  for (const bad of [{ sp: 34 }, { sp: 34, sl: 0 }, { sp: -1, sl: 2 }, { sp: 5000, sl: 2 }, { sp: 3, bk: 1, bh: 2, sl: 2 }, { bk: 1, sl: 2 }, { bk: GS_BOOK_MAX, bh: 1, sl: 2 }]) {
    assert.equal(readGsHarm({ ...blow, ...bad }), null, JSON.stringify(bad));
  }
});

test('spells: SPELLS.STD is read once a thread by the client\'s own loader, and a record\'s stock spell resolves to it', { skip }, async () => {
  const magic = await magicFiles();
  assert.equal(await magicFiles(), magic, 'one load, shared');
  const shock = magic.spellsByIndex.get(8);
  assert.equal(shock.name, 'Shock');
  assert.ok(magic.spellsByIndex.size > 88, 'with the mods\' spells merged in, as a client\'s list has them');
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  entity.spells = [shock, { ...ROT }];
  const stats = await recordStats(JSON.stringify(snapshotPlayer(entity)));
  assert.equal(stats.sheet.spells[0], shock, 'the stock spell is SPELLS.STD\'s own record');
  assert.equal(stats.sheet.spells[1].name, 'Rot', 'a made spell comes whole');
  assert.equal(bookSpell(stats.sheet.spells, 1, spellKey(ROT)), stats.sheet.spells[1]);
  assert.equal(await magicFiles({ arena2: null }), null, 'no game files, no spells');
});

test('spells: a touch cast lands the server\'s own roll through the save chain, on the foe the aim meets', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  const shock = book.get(8);
  const seat = caster([0, 0, 0], [shock]);
  const full = f.entity.health;
  foes.rolls = () => 0.99;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, shock, f), 1000), { landed: 1 });
  assert.ok(f.entity.health < full, 'the save failed and the shock landed');
  assert.equal(f.by, seat, 'and the foe turns on its caster');
  f.entity.health = full;
  foes.rolls = () => 0;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, shock, f, 2), 5000), { landed: 1 });
  assert.equal(f.entity.health, full, 'the save made: nothing lands');
  assert.match(foes.summary(seat), /^0 blows, 2 casts, 2 landed, 0 refused/);
});

test('spells: a cast not in the book, too soon or past reach is refused, and a seat with no record casts nothing', { skip }, async () => {
  const { foes, used: [f, far], book } = await room([[1.5, 0, 0], [0, 0, 8]]);
  foes.rolls = () => 0.99;
  const shock = book.get(8);
  const seat = caster([0, 0, 0], [shock]);
  const c = castOf(seat, shock, f);
  assert.deepEqual(foes.spells.cast(seat, { ...c, h: (c.h ^ 1) >>> 0 }, 1000), { refused: 'not in the book' });
  assert.deepEqual(foes.spells.cast({ ...seat, sheet: null }, c, 1000), { refused: 'not in the book' }, 'no record, no book');
  assert.deepEqual(foes.spells.cast({ ...seat, sheet: stockSheet() }, c, 1000), { refused: 'not in the book' }, 'the stock sheet has none');
  seat.sheet.spells.unshift(book.get(3));
  for (let k = 0; k < CAST_BANK; k++) assert.deepEqual(foes.spells.cast(seat, c, 1000), { landed: 1 }, 'the book moved: the key finds the spell');
  assert.deepEqual(foes.spells.cast(seat, c, 1000), { refused: 'too soon' }, 'past the bank at once');
  assert.deepEqual(foes.spells.cast(seat, c, 1000 + CAST_FLOOR_S * 1000 + 1), { landed: 1 }, 'one cast floor later');
  const health = far.entity.health;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, shock, far), 9000), { refused: 'past reach' });
  assert.equal(far.entity.health, health);
  assert.match(foes.spells.summary(seat), /^4 casts, 3 landed, 3 refused/);
});

test('spells: an area around the caster meets only the foes in its sphere with a clear line', { skip }, async () => {
  const { foes, used: [near, walledOff, out], book } = await room([[0, 0, 2], [4, 0, 0.5], [-7, 0, 0]]);
  foes.rolls = () => 0.99;
  const storm = book.get(25);
  assert.equal(storm.rangeType, 3);
  const seat = caster([1.5, 0, 0], [storm]);
  const before = [near, walledOff, out].map((f) => f.entity.health);
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, storm, near), 1000), { landed: 1 });
  assert.ok(near.entity.health < before[0], 'the foe beside the caster burns');
  assert.equal(walledOff.entity.health, before[1], 'the wall stands between');
  assert.equal(out.entity.health, before[2], 'past the radius');
});

test('spells: a burn keeps hurting on the server\'s rounds as its caster\'s blow, then stops and the foe drops out', { skip }, async () => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  const seat = caster([0, 0, 0], [ROT]);
  foes.nowMs = 1000;
  const full = f.entity.health;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, ROT, f), 1000), { landed: 1 });
  assert.equal(full - f.entity.health, 4, 'it burns as it lands');
  assert.ok(foes.spells.held.has(f), 'the foe holds the burn');
  const seen = [f.entity.health];
  for (let k = 1; k <= 7; k++) {
    foes.nowMs = 1000 + k * ROUND_MS - 1;
    foes.spells.step(foes.nowMs, 0.05);
    assert.equal(f.entity.health, seen.at(-1), 'nothing between rounds');
    foes.nowMs += 1;
    foes.spells.step(foes.nowMs, 0.05);
    seen.push(f.entity.health);
  }
  const drops = seen.slice(1).map((h, k) => seen[k] - h);
  assert.deepEqual(drops, [4, 4, 4, 4, 0, 0, 0], 'it burns on each of the server\'s rounds, then stops');
  assert.equal(foes.spells.held.size, 0, 'a foe that holds nothing runs no rounds');
  assert.equal(f.by, seat, 'its caster\'s blows');
});

test('spells: a room whose foes hold no effect pays nothing for them', { skip }, async () => {
  const { foes } = await room([[1.5, 0, 0]]);
  assert.equal(foes.spells.held.size, 0);
  const N = 1e6;
  const t0 = performance.now();
  for (let i = 0; i < N; i++) foes.spells.step(i * 50, 0.05);
  const ns = ((performance.now() - t0) / N) * 1e6;
  console.log(`spells.step with no effect held: ${ns.toFixed(1)} ns a tick`);
  assert.ok(ns < 1000, `${ns} ns a tick`);
});

test('spells: paralysis holds a foe still on the server: it neither moves nor swings until it ends', { skip }, async () => {
  const { foes, used: [f] } = await room([[1.2, 0, 0]]);
  foes.rolls = () => 0.99;
  const seat = caster([0, 0, 0], [HOLD]);
  const players = new Map([['acct', seat]]);
  foes.nowMs = 1000;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, HOLD, f), 1000), { landed: 1 });
  assert.ok(entityIsParalyzed(f.entity));
  const at = [...f.ai.feet];
  for (let t = 1; t <= 100; t++) foes.step(1000 + t * 50, players);
  assert.ok(Math.hypot(f.ai.feet[0] - at[0], f.ai.feet[1] - at[1], f.ai.feet[2] - at[2]) < 1e-9, 'it stands where it stood');
  assert.equal(f.a, 0, 'and swings at no one');
  assert.equal(seat.sent.length, 0, 'no blow at the seat');
  f.entity.activeEffects = [];
  for (let t = 101; t <= 400 && f.a === 0; t++) foes.step(1000 + t * 50, players);
  assert.ok(f.a > 0, 'freed, it swings');
});

test('spells: a server caster\'s touch lands one harm naming its spell at the seat, and its self spell lands on itself', { skip }, async () => {
  const { foes, used: [f, g], book } = await room([[1.2, 0, 0], [-1.2, 0, 0]]);
  setEnemySpells(f.entity, [8], book);
  f.caster = new EnemyCaster(f.entity, foes.rolls);
  const seat = caster([0, 0, 0], []);
  const players = new Map([['acct', seat]]);
  for (let t = 1; t <= 400 && f.castN === 0; t++) foes.step(t * 50, players);
  assert.equal(f.castN, 1, 'it cast');
  const spelled = seat.sent.filter((h) => h.sp != null);
  assert.deepEqual(spelled, [{ t: 'harm', i: f.i, dmg: 0, sp: 8, sl: f.entity.level }], 'one harm, the spell named');
  assert.equal(readGsHarm(spelled[0]).sp, 8, 'a harm the client reads');
  assert.ok(f.entity.magicka < f.entity.maxMagicka, 'its magicka spent');
  const r = foes.frame(foes.nowMs, true).f.find((x) => x.i === f.i);
  assert.equal(r.c, 1);
  assert.equal(r.s, 8, 'the cast streamed for every client\'s one-shot');
  assert.equal(foes.frame(foes.nowMs, true).f.find((x) => x.i === g.i).c, undefined, 'a foe that casts nothing streams no cast');
  // A self spell: Shield on the caster itself, and nothing at the seat.
  const shield = book.get(17);
  g.entity.spells = [];
  setEnemySpells(g.entity, [17], book);
  g.caster = new EnemyCaster(g.entity, foes.rolls);
  f.dead = true;
  const sent = seat.sent.length;
  for (let t = 401; t <= 1200 && g.castN === 0; t++) foes.step(t * 50, players);
  assert.equal(g.castN, 1, 'it cast');
  assert.equal(g.castIdx, shield.index);
  assert.ok(g.entity.activeEffects.some((a) => !a.ended), 'the shield is on the caster');
  assert.equal(seat.sent.slice(sent).filter((h) => h.sp != null).length, 0, 'nothing at the seat');
});

test('spells: a hit frame\'s spell is refused - a spell lands from its cast alone - and a cast frame comes in through the seat', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  const shock = book.get(8);
  const seat = caster([0, 0, 0], [shock]);
  const health = f.entity.health;
  assert.equal(foes.hit(seat, { i: f.i, kind: 'spell', dmg: 500 }, 1000), null);
  assert.equal(f.entity.health, health, 'the client\'s number lands nothing');
  const closed = [];
  Object.assign(seat, { roomKey: CEMETERY, left: false, close: (code, why) => closed.push([code, why]) });
  const rooms = new Map([[CEMETERY, { foes, players: new Map() }]]);
  const c = castOf(seat, shock, f);
  foes.nowMs = 2000;
  assert.deepEqual(seatFrame(rooms, seat, JSON.stringify({ t: 'cast', ...c })), { landed: 1 });
  assert.ok(f.entity.health < health, 'the cast frame landed the spell');
  seatFrame(rooms, seat, JSON.stringify({ t: 'cast', n: 1, k: 0, h: 1, d: [0, 0, 0] }));
  assert.deepEqual(closed, [[CLOSE_BAD_FRAME, 'bad cast']], 'a malformed cast closes the socket');
});

/** The client's cast engine, as the dungeon hands it a foe the game server streams. */
function clientRig({ live }) {
  const player = {
    isPlayer: true, level: 5, health: 50, maxHealth: 50, magicka: 200, maxMagicka: 200, skills: new Array(40).fill(50), skillUses: new Array(40).fill(0),
    stats: { intelligence: 50, willpower: 50, endurance: 50, strength: 50, agility: 50, speed: 50, personality: 50, luck: 50 }, career: {}, activeEffects: [], items: [],
  };
  const touch = { name: 'Touch', index: 8, element: 4, rangeType: 1, effects: [fx(4, 0, { durationBase: 0 })] };
  player.spells = [touch];
  const puppet = { dead: false, ai: { feet: [0, 0, 1.5], height: 1.8 }, entity: { level: 1, health: 40, maxHealth: 40, magicka: 0, maxMagicka: 0, skills: new Array(40).fill(30), stats: { willpower: 30 }, career: {}, activeEffects: [] } };
  const hurt = [];
  const sent = [];
  const modes = { mode: 'dungeon' };
  const host = createGsMagicHost(modes, { live, send: (f) => sent.push(f) > 0, entity: player });
  const magic = createPlayerMagic({
    renderer: { createBillboardBatch: () => ({ origin: null }), destroyBillboardBatch: () => {} },
    audio: { playOneShot() {}, play3d() {}, playOneShotId() {}, play3dId() {} },
    getTexture: async () => ({ getSize: () => [16, 16], getScale: () => [0, 0] }),
    uploadRecord() {}, uploadRecordFrame() {},
    collider: { raycast: () => Infinity },
    playerEntity: player,
    playerSinks: { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {}, say: () => {} },
    say: () => {}, surfacePlayer() {},
    foes: () => [puppet],
    isPuppet: (f) => f === puppet,
    foeSinks: () => ({ hurt: (n) => hurt.push(n), heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} }),
    absorbCtx: () => ({ inside: true, day: false }),
    rolls: () => 0.99,
  });
  return { player, touch, puppet, hurt, sent, host, magic, modes };
}

test('client: with the game server live a release sends its cast and still spends, no puppet takes the spell and no spell blow goes up', () => {
  const rig = clientRig({ live: () => true });
  try {
    rig.magic.readySpell(rig.touch);
    assert.equal(rig.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5])), true, 'the spell is released');
    assert.equal(rig.sent.length, 1);
    const [frame] = rig.sent;
    assert.equal(frame.t, 'cast');
    assert.deepEqual(readGsCast(frame) && { k: frame.k, h: frame.h }, { k: 0, h: spellKey(rig.touch) }, 'its place in the book and its key');
    assert.deepEqual(rig.hurt, [], 'nothing lands on the puppet here');
    assert.ok(rig.player.magicka < 200, 'the cast still spends here');
    assert.equal(bookPlace(rig.player.spells, { ...rig.touch }), 0, 'a copy of a book spell is found by its key');
    // The blow door: a spell's blow on a layout foe goes nowhere; a swing still goes up.
    const up = [];
    const foesHost = createGsFoesHost(() => null, rig.modes, { send: (f) => up.push(f) > 0, log: () => {} });
    foesHost.welcome(true);
    const relay = { sendHit: () => 'relay' };
    foesHost.route(relay);
    assert.equal(relay.sendHit({ i: 0, kind: 'spell', dmg: 9 }), true, 'taken and dropped');
    assert.equal(relay.sendHit({ i: 1, kind: 'melee' }), true);
    assert.deepEqual(up, [{ t: 'hit', i: 1, kind: 'melee' }], 'only the swing went up');
    assert.equal(relay.sendHit({ i: 0, kind: 'spell', own: 1, dmg: 9 }), 'relay', 'a spell on a foe a party mate owns goes as before');
  } finally {
    rig.host.stop();
  }
});

test('client: with the game server off the cast lands on the foe here as it always has, and nothing goes up', () => {
  const rig = clientRig({ live: () => false });
  try {
    rig.magic.readySpell(rig.touch);
    assert.equal(rig.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5])), true);
    assert.equal(rig.sent.length, 0);
    assert.ok(rig.hurt.length > 0 && rig.hurt[0] > 0, 'the touch landed here');
  } finally {
    rig.host.stop();
  }
  setServedCasts(null);
});

test('client: a foe\'s spell in a harm lands on this player through its own effects, and an unknown one is dropped', async () => {
  const rig = clientRig({ live: () => true });
  try {
    const landed = [];
    const magic = { applySpellToPlayer: (...a) => landed.push(a) };
    const foe = { entity: { level: 3 } };
    assert.equal(rig.host.landing(readGsHarm({ t: 'harm', i: 0, dmg: 0 })), undefined, 'a blow is no spell');
    assert.equal(rig.host.landing(readGsHarm({ t: 'harm', i: 0, dmg: 0, sp: 4000, sl: 3 })), null, 'a spell this client does not know');
    rig.host.landing(readGsHarm({ t: 'harm', i: 0, dmg: 0, bk: 0, bh: spellKey(rig.touch), sl: 5 }))(foe, magic);
    assert.equal(landed[0][0], rig.touch, 'my own spell, reflected');
    assert.deepEqual(landed[0][3], { reflectedCount: 1 });
    assert.equal(rig.host.landing(readGsHarm({ t: 'harm', i: 0, dmg: 0, bk: 0, bh: 1, sl: 5 })), null, 'a book that changed');
    const foesHost = createGsFoesHost(() => null, { mode: 'dungeon', dungeonCtx: { servedFoeBlow: (h, land) => (land ? (land(foe, magic), true) : 'melee') } }, { send: () => true, log: () => {} });
    foesHost.welcome(true);
    assert.equal(foesHost.harm({ t: 'harm', i: 0, dmg: 0, sp: 4000, sl: 3 }, rig.host.landing), false, 'dropped, not landed as a swing');
    assert.equal(foesHost.harm({ t: 'harm', i: 0, dmg: 0, bk: 0, bh: spellKey(rig.touch), sl: 5 }, rig.host.landing), true);
    assert.equal(landed.length, 2);
    if (!skip) {
      await magicFiles();
      rig.host.landing(readGsHarm({ t: 'harm', i: 0, dmg: 0, sp: 8, sl: 3 }))(foe, magic);
      const [spell, level, caster] = landed[2];
      assert.equal(spell.name, 'Shock', 'the foe\'s spell by its SPELLS.STD index');
      assert.equal(level, 3, 'at the level the server cast it');
      assert.equal(caster.foe, foe, 'cast by the foe the frame names');
    }
  } finally {
    rig.host.stop();
  }
});

/** The room's flights stepped at its own tick until none is in the air, against the seats' `bodies`. Answers the ticks. */
function fly(foes, bodies = [], most = 200) {
  let n = 0;
  while (foes.shots.flights.size && n++ < most) foes.shots.step(0.05, bodies);
  return n;
}

test('spells: a missile flies to the foe in line and lands there, and a wall stops one short of the foe behind it', { skip }, async () => {
  const { foes, used: [f, behind], book } = await room([[0, 0, 8], [7, 0, 0]]);
  foes.rolls = () => 0.99;
  const bolt = book.get(7);
  assert.equal(bolt.rangeType, 2);
  const seat = caster([0, 0, 0], [bolt]);
  const before = [f.entity.health, behind.entity.health];
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, bolt, f), 1000), { flew: true });
  assert.equal(foes.shots.flights.size, 1, 'it is in the air');
  assert.equal(f.entity.health, before[0], 'nothing lands before it arrives');
  assert.ok(fly(foes) > 3, 'it takes its flight to arrive');
  assert.ok(f.entity.health < before[0], 'it landed on the foe in line');
  assert.equal(f.by, seat, 'as the seat\'s blow');
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, bolt, behind, 2), 5000), { flew: true });
  fly(foes);
  assert.equal(behind.entity.health, before[1], 'the wall took it');
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, bolt, null, 3, [0, 0, -1]), 9000), { flew: true }, 'at nothing');
  assert.ok(fly(foes) >= 8 / 0.05, 'it flies its whole life and lands nothing');
  assert.match(foes.spells.summary(seat), /^3 casts, 1 landed, 0 refused/);
});

test('spells: an area at range bursts on its first contact, a foe or a wall, and lands on the foes in its sphere with a clear line', { skip }, async () => {
  const { foes, used: [hit, beside, far, walledOff, byWall], book } = await room([[0, 0, 8], [1.5, 0, 9], [0, 0, 15], [4, 0, 8], [2, 0, -1.5]]);
  foes.rolls = () => 0.99;
  const fireball = book.get(14);
  assert.equal(fireball.rangeType, 4);
  const seat = caster([0, 0, 0], [fireball]);
  const all = [hit, beside, far, walledOff, byWall];
  const before = all.map((f) => f.entity.health);
  const struck = () => all.map((f, i) => f.entity.health < before[i]);
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, fireball, hit), 1000), { flew: true });
  fly(foes);
  assert.deepEqual(struck(), [true, true, false, false, false], 'the foe it met and the one beside it; not past the radius, nor past the wall');
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, fireball, null, 2, [1, 0, 0]), 5000), { flew: true }, 'at the wall');
  fly(foes);
  assert.deepEqual(struck(), [true, true, false, false, true], 'it burst on the wall, by the foe that stands there');
  assert.match(foes.spells.summary(seat), /^2 casts, 3 landed, 0 refused/);
});

test('spells: a server caster\'s missile flies at the seat it hunts and lands one harm there, and misses a seat that stepped aside', { skip }, async () => {
  const { foes, used: [f, g], book } = await room([[0, 0, 8], [1, 0, 0.5]]);
  setEnemySpells(f.entity, [7], book);
  f.caster = new EnemyCaster(f.entity, foes.rolls);
  f.entity.magicka = f.entity.maxMagicka = 1e6;
  g.dead = true;
  const seat = caster([0, 0, 0], []);
  const players = new Map([['acct', seat]]);
  const spelled = () => seat.sent.filter((h) => h.sp != null);
  let t = 1;
  for (; t <= 600 && f.castN === 0; t++) foes.step(t * 50, players);
  assert.equal(f.castN, 1, 'it cast at range');
  assert.equal(f.castIdx, 7);
  assert.deepEqual(spelled(), [], 'nothing lands as it leaves');
  assert.equal(foes.shots.flights.size, 1, 'its missile is in the air');
  for (const end = t + 40; t < end && !spelled().length; t++) foes.step(t * 50, players);
  assert.deepEqual(spelled(), [{ t: 'harm', i: f.i, dmg: 0, sp: 7, sl: f.entity.level }], 'one harm, when it arrived');
  // Cast again, and the seat steps aside as it flies: the aim was taken as it left.
  const bodies = [{ seat, feet: seat.shadow.motor.pos }];
  foes.spells._foeCast(f, book.get(7), seat);
  seat.shadow.motor.pos.splice(0, 3, -2.5, 0, 0);
  fly(foes, bodies);
  assert.equal(spelled().length, 1, 'it missed');
  // An area at range: it bursts on the seat, and lands on a foe beside it too.
  g.dead = false;
  g.ai.feet.splice(0, 3, -1.5, 0, 0.5);
  const health = g.entity.health;
  foes.rolls = () => 0.99;
  foes.spells._foeCast(f, book.get(14), seat);
  fly(foes, bodies);
  assert.deepEqual(spelled().slice(1), [{ t: 'harm', i: f.i, dmg: 0, sp: 14, sl: f.entity.level }], 'the seat it burst on');
  assert.ok(g.entity.health < health, 'and the foe beside it');
});

test('client: a ranged cast of a foe the game server runs is drawn from its middle at the body it hunts; any other is the one-shot alone', () => {
  const drawn = [];
  const magic = { spellVisual: (o) => drawn.push(o) };
  const f = { ai: { feet: [0, 0, 4], height: 2 } };
  const bolt = { element: 0, rangeType: 2 };
  assert.equal(castOneShot(f, bolt, magic, PLAYER_TARGET, [0, 0, 0], 1.8), true, 'the one-shot plays');
  assert.equal(drawn.length, 1);
  assert.deepEqual(drawn[0].from, [0, 1, 4], 'from its middle');
  assert.deepEqual(drawn[0].dir.map((v) => Math.round(v * 1e4) / 1e4), unit([0, -0.1, -4]).map((v) => Math.round(v * 1e4) / 1e4), 'at the middle of this player');
  assert.deepEqual([drawn[0].element, drawn[0].rangeType, drawn[0].casterFoe], [0, 2, f]);
  castOneShot(f, { element: 1, rangeType: 4 }, magic, { isPeer: true, id: 'peer0001', feet: [3, 0, 4], height: 1.8 }, [0, 0, 0], 1.8);
  assert.deepEqual(drawn[1].dir.map((v) => Math.round(v * 1e4) / 1e4), unit([3, -0.1, 0]).map((v) => Math.round(v * 1e4) / 1e4), 'or at a peer\'s');
  assert.equal(castOneShot(f, null, magic, PLAYER_TARGET, [0, 0, 0], 1.8), true, 'a foe no game server runs');
  assert.equal(castOneShot(f, { element: 0, rangeType: 1 }, magic, PLAYER_TARGET, [0, 0, 0], 1.8), true, 'a touch');
  assert.equal(castOneShot(f, bolt, magic, null, [0, 0, 0], 1.8), true, 'a body not in this dungeon');
  assert.equal(drawn.length, 2, 'none of those drawn');
});

test('client: the engine flies a served foe\'s drawn missile past its caster to this player, an area one stops on a foe, and neither lands', () => {
  const rig = clientRig({ live: () => true });
  try {
    const me = [0, 0, -6];
    const flies = (o) => {
      rig.magic.spellVisual({ element: 0, ...o });
      let frames = 0;
      while (rig.magic.missileCount() && frames++ < 40) rig.magic.update(0.05, me);
      return frames;
    };
    const healths = () => [rig.player.health, rig.puppet.entity.health];
    const before = healths();
    // The rig's puppet casts from its middle; then a caster behind it casts, with the puppet between it and me.
    assert.ok(flies({ from: [0, 0.9, 1.5], dir: [0, 0, -1], rangeType: 4, casterFoe: rig.puppet }) > 4, 'it passes its caster by, to me');
    const from = [0, 0.9, 4];
    const casterFoe = { dead: false, ai: { feet: [0, 0, 4], height: 1.8 } };
    assert.ok(flies({ from, dir: [0, 0, -1], rangeType: 2, casterFoe }) > 6, 'a single target passes every other foe, to me');
    assert.ok(flies({ from, dir: [0, 0, -1], rangeType: 4, casterFoe }) <= 3, 'an area at range stops on the foe in its way');
    assert.ok(flies({ from, dir: [0, 0, -1], rangeType: 2 }) <= 3, 'a peer\'s stops on any foe, as it did');
    assert.deepEqual(healths(), before, 'nothing landed');
    assert.deepEqual(rig.hurt, []);
  } finally {
    rig.host.stop();
  }
});

test('client: a missile this player releases sends its cast, and lands on the puppet only with the game server off', () => {
  const bolt = { name: 'Bolt', index: 7, element: 0, rangeType: 2, effects: [fx(4, 0, { durationBase: 0 })] };
  const release = (live) => {
    const rig = clientRig({ live: () => live });
    try {
      rig.player.spells.push(bolt);
      rig.magic.readySpell(bolt);
      assert.equal(rig.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5])), true, 'the spell is released');
      assert.equal(rig.magic.missileCount(), 1, 'its missile flies here either way');
      for (let k = 0; k < 20 && rig.magic.missileCount(); k++) rig.magic.update(0.05, [0, 0, 0]);
      assert.equal(rig.magic.missileCount(), 0, 'and met the puppet');
      return { sent: rig.sent, hurt: rig.hurt };
    } finally {
      rig.host.stop();
      setServedCasts(null);
    }
  };
  const on = release(true);
  assert.deepEqual(on.sent.map((f) => [f.t, f.k, f.h]), [['cast', 1, spellKey(bolt)]], 'live: its cast went up');
  assert.deepEqual(on.hurt, [], 'and nothing landed on the puppet');
  const off = release(false);
  assert.deepEqual(off.sent, [], 'off: nothing went up');
  assert.ok(off.hurt.length > 0 && off.hurt[0] > 0, 'and the missile landed here');
});

test('spells: a room with its cap of spell missiles in the air, each landing through the room, steps cheaply', { skip }, async (t) => {
  const at = [];
  for (let k = 0; k < 12; k++) at.push([-15 + (k % 4) * 5, 0, -12 + Math.floor(k / 4) * 10]);
  const { foes, book } = await room(at);
  foes.rolls = seeded(5);
  const spells = [book.get(7), book.get(16), book.get(14)];
  const seats = [];
  for (let k = 0; k < 8; k++) seats.push(caster([-16 + k * 2, 0, 0], spells, `seat000${k}`));
  const bodies = seats.map((seat) => ({ seat, feet: seat.shadow.motor.pos }));
  const rolls = seeded(9);
  let n = 0;
  let landed = 0;
  const keepUp = () => {
    for (const seat of seats) {
      while ((foes.shots.flights.owned.get(seat) ?? 0) < FLIGHTS_PER_OWNER_MAX) {
        const a = rolls() * Math.PI * 2;
        const p = seat.shadow.motor.pos;
        const shot = { n: ++n, spell: spells[n % 3], level: 5, from: [p[0], EYE, p[2]], dir: [Math.cos(a), 0, Math.sin(a)] };
        foes.spells.flight.spell({ seat, shot, land: (hit) => (landed += foes.spells.landAt(seat, shot, hit)) });
      }
    }
  };
  const times = [];
  for (let tick = 0; tick < 400; tick++) {
    keepUp();
    const t0 = performance.now();
    foes.shots.step(0.05, bodies);
    times.push(performance.now() - t0);
  }
  times.sort((x, y) => x - y);
  const p50 = times[times.length >> 1];
  const p99 = times[Math.floor(times.length * 0.99)];
  t.diagnostic(`64 spell missiles, 12 foes, 8 seats: p50 ${p50.toFixed(3)} ms, p99 ${p99.toFixed(3)} ms a tick; ${n} flown, ${landed} landings`);
  assert.equal(foes.shots.flights.size, FLIGHTS_PER_ROOM_MAX, 'the room\'s cap in the air');
  assert.ok(p50 < 2, `a tick of a full room takes ${p50.toFixed(3)} ms`);
  assert.ok(landed > 0, 'missiles landed on foes');
});
