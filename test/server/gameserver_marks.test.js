// The game server's foes wear the marks the room picked, by the client's own rule (systems/dungeon/foeMarks.js). Each
// mark kind stands on the server's entity as on an online client's copy, an elite takes its whole health to die, an
// elite's boss trait answers the blows the server lands, a room built again from its keep stands the same marks, and
// a foe's scale on its blow at a seat is applied once, by the struck client.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ENEMY_BASICS, isClassEnemyId } from '../../src/characters/enemy/enemyBasics.js';
import { turnTowards } from '../../src/characters/enemy/enemyMotor.js';
import { makeEnemyEntity, loadEnemyCareer } from '../../src/characters/enemy/enemyEntity.js';
import { CHAMPION_TRAITS } from '../../src/systems/champions.js';
import { ELITE_FOE_HEALTH_MULT, eliteRng } from '../../src/systems/eliteFoes.js';
import { rollBossTraits, tickBossClock, bossClockS, WARD_SHARE, CURB_SHARE, RESIST_SHARE, WEAPON_RESIST_SHARE, WRATH_AFTER_S, WRATH_X } from '../../src/systems/bossTraits.js';
import { wearDungeonMarks } from '../../src/systems/dungeon/foeMarks.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { foeStatsRefusal } from '../../src/net/foeBounds.js';
import { readGsHarm } from '../../src/net/gsWire.js';
import { adoptGsMarks } from '../../src/scenes/gsFoeMarks.js';
import { servedRoll } from '../../src/scenes/gsFoesHost.js';
import { keepRoom } from '../../game-server/src/roomKeep.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { stockSheet } from '../../game-server/src/character.js';
import { buildScaling, roomChallenge } from '../../game-server/src/seatChallenge.js';
import { skip, PARITY, seeded, seatAt, roomFoes, kill, take, claimOf, until } from './gsLootSeats.mjs';

/** A dungeon whose level-1 roster stands an elite (18) and champions its kinds refuse; at level 20 the pick differs. */
const MARKS_ROOM = 'dungeon:m114723151';
/** The elite there: a monster whose level takes every mark. */
const ELITE_AT = 18;
const LONG_BOW = 130;

/** What a foe wears of its marks. */
const worn = (e) => ({
  maxHealth: e.maxHealth,
  health: e.health,
  healthMult: e.healthMult ?? 1,
  damageScale: e.damageScale ?? 1,
  speed: e.stats?.speed,
  eliteFoe: !!e.eliteFoe,
  elite: !!e.elite,
  champion: e.champion ?? null,
  traits: e.bossTraits ?? [],
});

/** The client's copy of a layout foe as its dungeon build stands one: the entity at its player's level, then its marks. */
async function copyOf(foes, src, playerLevel, rolls) {
  const career = await loadEnemyCareer(src.mobileType, foes.level.bytes);
  const entity = makeEnemyEntity(src.mobileType, ENEMY_BASICS[src.mobileType], career, playerLevel, rolls);
  wearDungeonMarks(entity, src);
  return entity;
}

/** A seed whose elite draws boss trait `id`. */
function seedFor(id) {
  for (let s = 1; s < 10_000; s++) if (rollBossTraits(1, eliteRng(s))[0] === id) return s;
  throw new Error(`no seed draws ${id}`);
}

const KINDS = [
  ['an elite', { eliteFoe: true, eliteSeed: 77 }],
  ...CHAMPION_TRAITS.map((t, i) => [`a ${t.id} champion`, { champion: i }]),
  ["an Elite dungeon's foe", { elite: true }],
  ["an Elite dungeon's elite", { elite: true, eliteFoe: true, eliteSeed: 77 }],
  ["an Elite dungeon's champion", { elite: true, champion: 1 }],
  ["a Super dungeon's foe", { elite: true, superTier: true }],
  ["a Super dungeon's elite", { elite: true, superTier: true, eliteFoe: true, eliteSeed: 77 }],
];

test("marks: each mark kind stands on the server's foe as on the client's copy on the same draw - its health, speed, blows' scale and traits - and more than the plain foe", { skip, timeout: 120_000 }, async () => {
  const { foes } = await roomFoes(MARKS_ROOM, { level: 1 });
  const src = foes.foes[ELITE_AT].src;
  foes.rolls = seeded(3);
  const plain = worn((await foes._build(src, 1, null)).entity);
  for (const [name, marks] of KINDS) {
    const rec = { ...src, ...marks };
    foes.rolls = seeded(3);
    const server = worn((await foes._build(src, 1, rec)).entity);
    assert.deepEqual(server, worn(await copyOf(foes, rec, 1, seeded(3))), name);
    assert.ok(server.maxHealth > plain.maxHealth && server.health === server.maxHealth, `${name}: its whole health, past the plain foe's`);
    if (marks.champion === CHAMPION_TRAITS.findIndex((t) => t.id === 'swift')) assert.ok(server.speed > plain.speed, `${name}: quicker`);
  }
});

for (const [serverLevel, clientLevel] of [
  [1, 20],
  [20, 1],
]) {
  test(`marks: a client at level ${clientLevel} takes the marks of a room stood at level ${serverLevel} off the stream, and each copy wears what the server's foe wears`, { skip, timeout: 120_000 }, async () => {
    const { foes } = await roomFoes(MARKS_ROOM, { level: serverLevel });
    const { foes: own } = await roomFoes(MARKS_ROOM, { level: clientLevel });
    // The client's own records, with its own picks at its level, and its copies of them.
    const ctx = { foes: [], rebuildFoe: null };
    for (const f of own.foes) {
      const src = { ...f.src, ...own.loot.marks.get(f.src) };
      ctx.foes.push({ src, mobileType: f.t, dead: false, entity: await copyOf(own, src, clientLevel, seeded(f.i)) });
    }
    const pending = [];
    ctx.rebuildFoe = (i) => {
      const p = copyOf(own, ctx.foes[i].src, clientLevel, seeded(i)).then((entity) => ((ctx.foes[i].entity = entity), true));
      pending.push(p);
      return p;
    };
    const changed = adoptGsMarks(ctx, foes.frame(1000, true), () => {});
    await Promise.all(pending);
    assert.ok(changed.length > 0, "the client's own picks differ from the room's (guard)");
    // What a foe wears of its marks alone. The server's build also scales it for its room's place and player
    // (seatChallenge.js buildScaling), which is no mark and no copy's: that is taken out of the server's foe (`t`).
    const terms = roomChallenge(foes.level.location);
    const less = (v, by) => Math.round((v / by) * 1e9) / 1e9;
    const marked = (e, t = null) => {
      const s = t == null ? null : buildScaling(e, ENEMY_BASICS[t], terms, foes.scaleFor);
      return { eliteFoe: !!e.eliteFoe, champion: e.champion ?? null, traits: e.bossTraits ?? [], healthMult: less(e.healthMult ?? 1, s?.heroHealth ?? 1), damageScale: less(e.damageScale ?? 1, s?.damageMult ?? 1) };
    };
    let compared = 0;
    let elites = 0;
    for (const f of foes.foes) {
      const c = ctx.foes[f.i];
      // A class foe stands at its builder's level, so a champion the room's level takes may be one a lower copy refuses.
      if (!c || c.mobileType !== f.t || (isClassEnemyId(f.t) && serverLevel > clientLevel)) continue;
      assert.deepEqual(marked(c.entity), marked(f.entity, f.t), `foe ${f.i}`);
      compared++;
      if (f.entity.eliteFoe) elites++;
    }
    assert.ok(compared > 20 && elites > 0, `${compared} copies compared, ${elites} an elite (guard)`);
  });
}

test("marks: an elite takes its whole health to die - the plain foe's health no longer kills it - and the health its record says is what it has", { skip, timeout: 60_000 }, async () => {
  const { foes } = await roomFoes(MARKS_ROOM, { level: 1 });
  const f = foes.foes[ELITE_AT];
  assert.equal(f.entity.eliteFoe, true, "the room's elite (guard)");
  const plain = Math.round(f.entity.maxHealth / ELITE_FOE_HEALTH_MULT);
  const seat = seatAt([...f.ai.feet], { level: 1 });
  const first = foes._record(f, 1000, true);
  assert.deepEqual([first.z, first.k, first.h], [1, f.entity.maxHealth, f.entity.maxHealth], 'its record: an elite, its whole health');
  foes._land(f, seat, plain, 1000);
  assert.equal(f.dead, false, "the plain foe's health is a blow it stands");
  assert.equal(foes._record(f, 1001, false).h, f.entity.maxHealth - plain);
  let blows = 1;
  while (!f.dead && blows < 100) foes._land(f, seat, plain, 1000 + blows++);
  assert.ok(f.dead && blows >= ELITE_FOE_HEALTH_MULT, `dead after ${blows} such blows`);
  assert.equal(foes._record(f, 2000, false).h, 0);
});

test("marks: an elite's boss trait answers the blows the server lands - a resistance, a curb, a ward - and a wrath turns on the traits' clock and rides the record", { skip, timeout: 60_000 }, async () => {
  const { foes } = await roomFoes(MARKS_ROOM, { level: 1 });
  const src = foes.foes[ELITE_AT].src;
  const seat = seatAt([...foes.foes[ELITE_AT].ai.feet], { level: 1 });
  const elite = async (trait) => {
    const f = await foes._build(src, 1, { ...src, eliteFoe: true, eliteSeed: seedFor(trait) });
    assert.deepEqual(f.entity.bossTraits, [trait], `a ${trait} elite (guard)`);
    return Object.assign(f, { i: ELITE_AT, src });
  };
  /** A door's blow on a traited foe, and the same blow on the same draw with its traits taken off: what each took. */
  const against = (f, land) => {
    const traits = f.entity.bossTraits;
    const fresh = (seed) => {
      f.entity.health = f.entity.maxHealth;
      f.banks = new WeakMap();
      foes.seats = new WeakMap();
      foes.rolls = seeded(seed);
    };
    for (let seed = 1; seed < 200; seed++) {
      fresh(seed);
      const resisted = land(f);
      f.entity.bossTraits = [];
      fresh(seed);
      const bare = land(f);
      f.entity.bossTraits = traits;
      if (bare > 0) return [resisted, bare];
    }
    throw new Error('no blow landed');
  };
  const took = (f, act) => {
    const before = f.entity.health;
    act();
    return before - f.entity.health;
  };
  const halved = (n, share) => Math.max(1, Math.round(n * share));
  seat.sheet = stockSheet();
  // A resistance, at each door a seat's blow lands by: its swing, its shaft, its spell.
  const stone = await elite('stoneskin');
  foes.foes[ELITE_AT] = stone;
  const [fist, bareFist] = against(stone, () => foes.hit(seat, { i: ELITE_AT, kind: 'melee', dmg: 0 }, 1000));
  assert.equal(fist, halved(bareFist, WEAPON_RESIST_SHARE), 'a fist on a stoneskin one: a blunt blow');
  const blade = await elite('bladeturning');
  const shot = { data: { seat, weapon: createWeapon(LONG_BOW, 0, () => 0.5), fast: 0, pull: 1, off: false, summoned: false, drawMs: 1000, technique: null } };
  const [arrow, bareArrow] = against(blade, (f) => took(f, () => foes.shots._shotHit(shot, 'foe', f)));
  assert.equal(arrow, halved(bareArrow, WEAPON_RESIST_SHARE), 'an arrow on a bladeturning one');
  const fire = await elite('flameproof');
  const [spell, bareSpell] = against(fire, (f) => took(f, () => foes.spells._sinks(f, seat, seat.sheet, 0).hurt(100)));
  assert.equal(spell, halved(bareSpell, RESIST_SHARE), 'a fire spell on a flameproof one');
  // A foe's spell on a foe is no striker's.
  assert.equal(foes._land(fire, null, 100, 1000, { kind: 'spell', element: 0 }), 100, "another foe's spell");
  // A curb: no blow past its share of the foe's health; a kill is no blow.
  const curb = await elite('curbing');
  assert.equal(foes._land(curb, seat, 1e6, 1000), Math.max(1, Math.round(curb.entity.maxHealth * CURB_SHARE)));
  foes._land(curb, seat, 1e6, 1000, { whole: true });
  assert.equal(curb.dead, true);
  // A ward: it takes its share of a blow first, and its record says what it holds.
  const ward = await elite('warded');
  const share = Math.max(1, Math.round(ward.entity.maxHealth * WARD_SHARE));
  assert.equal(foes._record(ward, 1000, true).bv, 100, 'a whole ward rides the record');
  assert.equal(foes._land(ward, seat, share, 1000), 0, 'the ward takes the blow whole');
  assert.equal(ward.entity.health, ward.entity.maxHealth);
  assert.equal(foes._record(ward, 1001, false)?.bv, 0, 'its broken ward rides the next record, its health unchanged');
  assert.equal(foes._land(ward, seat, 10, 1001), 10, 'then the blows reach its health');
  // A wrath: a seat's blows start its clock, and the room's step turns it once that has run, struck or not.
  const wrath = await elite('wrathful');
  foes.foes[ELITE_AT] = wrath;
  const scale = wrath.entity.damageScale;
  let now = 10_000;
  tickBossClock(now);
  for (let s = 0; s <= WRATH_AFTER_S + 1; s++) {
    if (s % 25 === 0 && s <= 50) foes._land(wrath, seat, 1, now);
    assert.equal(!!wrath.entity.bossWrath, s >= WRATH_AFTER_S, `${s} s on`);
    now += 1000;
    tickBossClock(now);
    foes.step(now, new Map());
  }
  assert.equal(wrath.entity.damageScale, scale * WRATH_X, 'its blows the harder');
  assert.equal(foes._record(wrath, now, true).bw, 1, 'its wrath rides the record');
});

test("marks: a marked foe's blow at a seat, a swing or a shaft, is rolled with its scale held out, and the struck client applies its copy's scale once", { skip, timeout: 60_000 }, async () => {
  const { foes } = await roomFoes(MARKS_ROOM, { level: 1 });
  const f = foes.foes[ELITE_AT];
  const scale = f.entity.damageScale;
  assert.ok(scale > 1, 'an elite: its blows scaled (guard)');
  // The seat half a metre before it, the foe facing it and in its reach.
  const seat = seatAt([f.ai.feet[0] + 0.5, f.ai.feet[1], f.ai.feet[2]], { level: 1 });
  Object.assign(f.ai, { yaw: turnTowards(f.ai.yaw, 0.5, 0, 360), _dist: 0.5, inSight: true, _blowVerdict: null, _blowMult: undefined });
  const shaft = () => {
    foes.shots._shaftHit({ data: { foe: f, seat, weapon: f.entity.weapon, aimed: false } }, 'seat', seat);
    return seat.sent.at(-1);
  };
  for (const [name, blow] of [
    ['a swing', () => foes.blow(f, seat, 1000)],
    ['a shaft', shaft],
  ]) {
    let held = null;
    let bare = null;
    let after = null;
    for (let seed = 1; seed < 300 && !(held?.dmg > 0); seed++) {
      foes.rolls = seeded(seed);
      held = blow();
      after = f.entity.damageScale;
      f.entity.damageScale = 1;
      foes.rolls = seeded(seed);
      bare = blow();
      f.entity.damageScale = scale;
    }
    assert.ok(held.dmg > 0, `${name} that landed (guard)`);
    assert.equal(held.dmg, bare.dmg, `${name}: the server's roll holds the scale out`);
    assert.equal(after, scale, `${name}: and puts it back`);
    const copy = { isPlayer: false, damageScale: scale };
    const landed = servedRoll(readGsHarm(held)).calculateAttackDamage(copy, { isPlayer: true, peer: true });
    assert.equal(landed, Math.max(1, Math.round(held.dmg * scale)), `${name}: the client scales it once`);
  }
});

test('marks: a room built again from its keep stands each foe with the marks, health and records it stood with', { skip, timeout: 120_000 }, async () => {
  const { foes } = await roomFoes(MARKS_ROOM, { level: 1 });
  kill(foes, ELITE_AT + 1, seatAt([0, 0, 0], { level: 1 }));
  const kept = keepRoom(foes);
  const { foes: again } = await roomFoes(MARKS_ROOM, { level: 20, kept });
  assert.equal(again.playerLevel, 1, 'at the level it was kept at (guard)');
  const marks = (room) => room.foes.map((f) => [f.dead, worn(f.entity).maxHealth, worn(f.entity).damageScale, !!f.entity.eliteFoe, f.entity.champion ?? null, f.entity.bossTraits ?? []]);
  assert.deepEqual(marks(again), marks(foes));
  const said = (room) => room.foes.map((f) => [room._record(f, 1000, true).z, room._record(f, 1000, true).cp]);
  assert.deepEqual(said(again), said(foes), 'and streams them alike');
});

test('marks: a foe that stands again past its respawn time wears its marks again, at its whole health', { skip, timeout: 60_000 }, async () => {
  const { foes } = await roomFoes(MARKS_ROOM, { level: 1 });
  const before = worn(foes.foes[ELITE_AT].entity);
  kill(foes, ELITE_AT, seatAt([0, 0, 0], { level: 1 }));
  assert.equal(foes._rise(ELITE_AT), true);
  assert.ok(await until(() => foes.foes[ELITE_AT].dead === false), 'it stands again');
  const risen = worn(foes.foes[ELITE_AT].entity);
  assert.deepEqual([risen.eliteFoe, risen.traits, risen.healthMult, risen.damageScale], [true, before.traits, before.healthMult, before.damageScale]);
  assert.equal(risen.health, risen.maxHealth);
});

test("marks: the room table ticks the boss traits' clock with its own tick", () => {
  const table = new RoomTable({ log: () => {} });
  table.step(500_000);
  const at = bossClockS();
  table.step(500_500);
  assert.ok(Math.abs(bossClockS() - at - 0.5) < 1e-9, 'half a second on');
});

test('marks: a champion its kind refuses (a class foe or a monster under its level) is not streamed, so no client refuses the record', { skip, timeout: 60_000 }, async () => {
  const { foes } = await roomFoes(PARITY, { level: 1 });
  const refused = foes.foes.filter((f) => Number.isInteger(foes.loot.marks.get(f.src)?.champion) && f.entity.champion == null);
  assert.ok(refused.some((f) => isClassEnemyId(f.t)) && refused.some((f) => !isClassEnemyId(f.t)), 'a class foe and a monster the room picked a champion for (guard)');
  for (const f of refused) {
    const r = foes._record(f, 1000, true);
    assert.equal(r.cp, undefined, `foe ${f.i}: no champion said`);
    assert.equal(foeStatsRefusal(r, { lane: 'dungeon' }), null, `foe ${f.i}: its record stands`);
    assert.notEqual(foeStatsRefusal({ ...r, cp: foes.loot.marks.get(f.src).champion }, { lane: 'dungeon' }), null, `foe ${f.i}: as the pick's would not (guard)`);
  }
  // An elite the room picked whose kind refused the promotion stands, and is said, as a plain foe.
  const plain = foes.foes.find((f) => !f.entity.eliteFoe);
  foes.loot.marks.set(plain.src, { ...foes.loot.marks.get(plain.src), eliteFoe: true });
  assert.equal(foes._record(plain, 1000, true).z, 0, 'no elite said of a foe that is none');
});

test("marks: a seat's leave line names its loot claims refused, by reason, and another seat's names none", { skip, timeout: 60_000 }, async () => {
  const { foes } = await roomFoes(MARKS_ROOM, { level: 1 });
  const seat = seatAt([0, 0, 0], { level: 1 });
  const other = seatAt([0, 0, 0], { level: 1, account: 'acct0002', rid: 'seat0002' });
  foes.loot.claim(seat, { k: 'corpse:999', q: [], a: [], bq: [] });
  foes.loot.claim(seat, { k: 'corpse:998', q: [], a: [], bq: [] });
  const f = kill(foes, 0, other);
  seat.shadow.motor.pos = [f.ai.feet[0] + 50, f.ai.feet[1], f.ai.feet[2]];
  foes.loot.claim(seat, claimOf(foes, 'corpse:0', { q: [take(seat, 0)] }));
  assert.equal(foes.summary(seat), '0 blows, loot claims refused: 2 unborn, 1 far');
  assert.equal(foes.summary(other), '0 blows');
});
