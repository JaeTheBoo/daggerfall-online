// A companion's blow in a dungeon the game server runs. The companion stands on its player's client, so its client
// sends each swing that reaches a server foe as an `ally` frame, and the server rolls the blow from the companion's
// species at the seat's level. It lands as the seat's own blow, and the stream tells every seat of it. A blow past
// the record's companions, its reach, its leash, its swing or the seat's slots is refused, counted and logged.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsAlly } from '../../src/net/gsWire.js';
import { validFoeRecord } from '../../src/net/wire.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { MELEE_DISTANCE } from '../../src/characters/enemy/enemyMotor.js';
import { CATCH_UP_M } from '../../src/scenes/crewAshore.js';
import { COMPANION_SLOTS } from '../../src/systems/companionSlots.js';
import { foeFighters } from '../../src/systems/party/partyScale.js';
import { NAVAL_VENDOR, REVENANT_VENDOR } from '../../src/net/realm/realmGoldLaw.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes, KILLED_BY_MS } from '../../game-server/src/foes.js';
import { recordCompanions, allySwingS, ALLY_SWING_BANK, ALLY_IDLE_MS, ALLY_LEASH_SLACK_M, ALLY_REACH_SLACK_M } from '../../game-server/src/allyBlows.js';
import { seatFrame } from '../../game-server/src/seats.js';
import { recordStats } from '../../game-server/src/character.js';
import { standSheet } from '../../game-server/src/sheet.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';
import { VIT_ACK_MS } from '../../game-server/src/seatVitals.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
/** A Warrior, a crew hand's kind, and a Spider, a monster a sworn revenant can be. */
const WARRIOR = 144;
const SPIDER = 6;
/** An Orc Shaman, a kind that casts an area about itself. */
const SHAMAN = 21;

/** The same rolls every run. */
function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** The cemetery's foes, stood at level 5, with the log's lines kept. */
async function cemetery() {
  const lines = [];
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls: seeded(), log: (line) => lines.push(line) });
  await foes.stand(5);
  return { foes, lines };
}

/** A seat on a record with these companions, its body believed at `feet`. */
const seatAt = (feet, companions = [WARRIOR, SPIDER], n = 1) => ({ rid: `seat000${n}`, account: `acct-${n}`, name: `Seat ${n}`, level: 5, sheet: null, companions, shadow: { anchored: true, motor: { pos: [...feet] } } });

/** A spot `metres` from the foe with no wall between their chests: a step off, where a companion stands to strike it. */
function besideFoe(foes, f, metres = 1.2) {
  const at = f.ai.feet;
  for (let k = 0; k < 8; k++) {
    const yaw = (k * Math.PI) / 4;
    const feet = [at[0] + metres * Math.sin(yaw), at[1], at[2] + metres * Math.cos(yaw)];
    if (foes.sees([feet[0], feet[1] + 1, feet[2]], [at[0], at[1] + 1, at[2]])) return feet;
  }
  return null;
}

/** The first layout foe a companion can stand beside, and that spot. */
function struckFoe(foes) {
  for (const f of foes.foes) {
    const feet = !f.dead && besideFoe(foes, f);
    if (feet) return { f, feet };
  }
  return assert.fail('no foe of the cemetery has an open step beside it');
}

const ally = (f, feet, over = {}) => ({ i: f.i, n: 1, m: WARRIOR, f: [...feet], ...over });

test('ally wire: readGsAlly takes the foe, the companion\'s number, its species and its feet, and nothing else; a malformed frame is null', () => {
  const frame = { t: 'ally', i: 4, n: 7, m: WARRIOR, f: [1.5, -2, 3.25], dmg: 9999 };
  assert.deepEqual(readGsAlly(frame), { i: 4, n: 7, m: WARRIOR, f: [1.5, -2, 3.25] }, 'no number of the client\'s is read');
  assert.deepEqual(readGsAlly({ ...frame, xs: 1, i: 2 }), { i: 2, n: 7, m: WARRIOR, f: [1.5, -2, 3.25], xs: true }, 'a rest encounter by its number');
  for (const bad of [
    { ...frame, n: 0 },
    { ...frame, n: 1.5 },
    { ...frame, n: undefined },
    { ...frame, m: -1 },
    { ...frame, m: 0x10000 },
    { ...frame, f: [1, 2] },
    { ...frame, f: [1, 2, Infinity] },
    { ...frame, f: [1, 2, 1e8] },
    { ...frame, f: 'here' },
    { ...frame, i: -1 },
    { ...frame, xs: 1, i: 0 },
    { ...frame, xs: 2 },
    null,
  ])
    assert.equal(readGsAlly(bad), null, JSON.stringify(bad));
});

test('ally record: the companions a record holds are the crew ashore in the sea\'s record, each boat\'s roster, and the sworn revenants in the feud\'s, never one defeated, gone or unsworn', () => {
  const snap = {
    modData: {
      [NAVAL_VENDOR]: { party: { party: [{ boat: 1, name: 'Ann', mobile: WARRIOR }, { boat: 1, name: 'Bo', mobile: 'x' }], resting: [{ boat: 1, name: 'Cy', until: 9 }] } },
      [REVENANT_VENDOR]: { list: [{ id: 'a', sworn: true, mobileType: SPIDER }, { id: 'b', sworn: true, defeated: true, mobileType: 9 }, { id: 'c', sworn: true, gone: true, mobileType: 10 }, { id: 'd', mobileType: 11 }] },
    },
  };
  assert.deepEqual(recordCompanions(snap), [WARRIOR, SPIDER]);
  // a hand on a boat's roster may come ashore after the record was read: its kind is one of the record's, once
  snap.modData[NAVAL_VENDOR].boats = { 7: { mates: { hands: [{ name: 'Di', mobile: 130 }, { name: 'Ann', mobile: WARRIOR }, { name: 'Ed', mobile: 'x' }] } }, 8: { mates: null } };
  assert.deepEqual(recordCompanions(snap), [WARRIOR, 130, SPIDER]);
  assert.deepEqual(recordCompanions({}), [], 'a record with none');
  assert.deepEqual(recordCompanions(null), []);
});

test('ally record: a restored record names its companions, and the seat stands on them, a late record\'s too', async () => {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  const modData = { [NAVAL_VENDOR]: { party: { party: [{ boat: 1, name: 'Ann', mobile: WARRIOR }], resting: [] } }, [REVENANT_VENDOR]: { list: [{ id: 'a', sworn: true, mobileType: SPIDER }] } };
  const record = await recordStats(JSON.stringify(snapshotPlayer(entity, { modData })));
  assert.deepEqual(record.companions, [WARRIOR, SPIDER]);
  const seat = { name: 'Ann' };
  standSheet(seat, { who: {}, hello: {}, read: { record }, log: () => {} });
  assert.deepEqual(seat.companions, [WARRIOR, SPIDER], 'the record\'s');
  const waiting = { name: 'Bo' };
  let answer = null;
  standSheet(waiting, { who: {}, hello: {}, read: { record: null, late: new Promise((resolve) => (answer = resolve)) }, log: () => {} });
  assert.equal(waiting.companions, null, 'none before its record comes');
  answer({ record });
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(waiting.companions, [WARRIOR, SPIDER], 'the late record\'s');
});

test('ally swing: a companion swings no quicker than its shortest attack row plays', () => {
  assert.equal(allySwingS({}), 0.5, 'the five frames a row with none named plays');
  assert.equal(allySwingS({ primaryAttackAnimFrames: [0, 1, 2, -1, 3, 4, 5], primaryAttackAnimFrames2: [0, 1, 2] }), 0.3);
  for (const id of [WARRIOR, SPIDER]) assert.ok(allySwingS(ENEMY_BASICS[id]) >= 0.2, `${id}`);
});

test('ally: a companion\'s blow lands on a server foe as the seat\'s own - rolled from its species at the seat\'s level, its kill the seat\'s, and the stream tells every seat', { skip, timeout: 60_000 }, async () => {
  const { foes } = await cemetery();
  const { f, feet } = struckFoe(foes);
  const seat = seatAt(feet);
  const landed = [];
  const land = foes._land.bind(foes);
  foes._land = (...args) => {
    landed.push(args);
    return land(...args);
  };
  const first = foes.allies.blow(seat, ally(f, feet), 1000);
  assert.ok(first instanceof Promise, 'the first blow waits on the companion\'s stand-in');
  await first;
  const companion = foes.allies.seats.get(seat).companions.get(1);
  assert.deepEqual([companion.species, companion.level, companion.entity.mobileType, companion.entity.level], [WARRIOR, 5, WARRIOR, 5], 'a Warrior at the seat\'s level');
  assert.equal(landed.length, 1, 'landed through the room\'s own landing');
  const [onFoe, bySeat, , , how] = landed[0];
  assert.deepEqual([onFoe, bySeat, how.kind], [f, seat, 'melee'], 'as the seat\'s melee blow: its fighters, its wrath clock, its kill');
  assert.equal(f.by, seat, 'the foe turns on the seat');
  // A blow each swing until one lands: the server's roll, never the client's number.
  const health = f.entity.health;
  let now = 1000;
  for (let n = 0; n < 40 && f.entity.health === health; n++) {
    now += 1000;
    const dmg = foes.allies.blow(seat, ally(f, feet), now);
    assert.ok(typeof dmg === 'number' && dmg >= 0 && dmg < 100, `a roll of its own (${dmg})`);
  }
  assert.ok(f.entity.health < health, 'it hurt the foe');
  assert.ok(foeFighters(f, now) >= 1, 'the seat is counted among its fighters');
  const hurt = foes.frame(now, true).f.find((r) => r.i === f.i);
  assert.equal(hurt.h, f.entity.health, 'the stream says its health');
  // The kill.
  f.entity.health = 1;
  for (let n = 0; n < 40 && !f.dead; n++) foes.allies.blow(seat, ally(f, feet), (now += 1000));
  assert.ok(f.dead, 'it dies');
  assert.equal(f.killedBy, seat, 'the kill is the seat\'s');
  const dead = foes.frame(now, true).f.find((r) => r.i === f.i);
  assert.deepEqual([dead.d, dead.v], [1, seat.rid], 'the stream names the seat its killer');
  assert.ok(validFoeRecord(dead), 'a record the relay takes');
  assert.equal(foes.frame(now + KILLED_BY_MS + 1, true).f.find((r) => r.i === f.i).v, undefined, 'for the killed-by window alone');
  assert.equal(foes.allies.blow(seat, ally(f, feet), now + 600), null, 'a dead foe takes no blow');
  assert.match(foes.summary(seat), /companion blows landed, 0 refused/);
});

test('ally: a forged blow is refused, counted and logged - a species none of the record\'s, a number another species holds, too far, out of reach, too quick, past the slots, no body, no record', { skip, timeout: 60_000 }, async () => {
  const { foes, lines } = await cemetery();
  const { f, feet } = struckFoe(foes);
  const seat = seatAt(feet);
  // A foe the honest blows between cannot kill, so each refusal is the bound's and not a body's.
  f.entity.health = f.entity.maxHealth = 5000;
  const refused = () => foes.allies.seats.get(seat)?.refused ?? 0;
  let now = 1000;
  const refuse = (over, what, at = (now += 600)) => {
    const before = refused();
    assert.equal(foes.allies.blow(seat, ally(f, feet, over), at), null, what);
    assert.equal(refused(), before + 1, `${what}: counted`);
  };
  refuse({ m: 30 }, 'an Ancient Vampire the record holds no companion of');
  await foes.allies.blow(seat, ally(f, feet), (now += 1000));
  refuse({ m: SPIDER }, 'its number, now a Spider');
  const far = [seat.shadow.motor.pos[0] + CATCH_UP_M + ALLY_LEASH_SLACK_M + 1, feet[1], feet[2]];
  refuse({ f: far }, 'past the companion\'s leash of its player');
  const off = [f.ai.feet[0] + MELEE_DISTANCE + ALLY_REACH_SLACK_M + 1, f.ai.feet[1], f.ai.feet[2]];
  refuse({ f: off }, 'out of reach of the foe');
  const above = [feet[0], feet[1] + 10, feet[2]];
  refuse({ f: above }, 'a floor above the foe');
  now += 2000;
  for (let n = 0; n < ALLY_SWING_BANK; n++) assert.notEqual(foes.allies.blow(seat, ally(f, feet), now), null, 'a bunched swing');
  refuse({}, 'a swing quicker than its attack plays', now);
  assert.ok(COMPANION_SLOTS >= seat.companions.length, 'the record\'s two are under the slots');
  await foes.allies.blow(seat, ally(f, feet, { n: 2, m: SPIDER }), (now += 600));
  refuse({ n: 3, m: SPIDER }, 'a third companion where the record holds two');
  const later = now + ALLY_IDLE_MS + 1;
  assert.notEqual(await foes.allies.blow(seat, ally(f, feet, { n: 3, m: SPIDER }), later), null, 'one idle that long gives its slot up');
  now = later;
  const away = { ...seat, name: 'Away', shadow: { anchored: false, motor: null } };
  assert.equal(foes.allies.blow(away, ally(f, feet), (now += 600)), null, 'no body, no blow');
  const stranger = seatAt(feet, null, 2);
  assert.equal(foes.allies.blow(stranger, ally(f, feet), (now += 600)), null, 'a seat with no record has no companions');
  assert.match(foes.summary(seat), /, 5 companion blows landed, 7 refused \(1 for a species none of its record's companions is, 1 for a number another species holds, 1 for too far from its player, 2 for out of reach, 1 for quicker than its swing, 1 for past its companion slots\)/);
  assert.ok(lines.some((line) => /^ally: Seat 1 in dungeon:\d+: 1 companion blows refused, the last for a species none of its record's companions is$/.test(line)), 'the first refusal is logged');
  assert.equal(lines.filter((line) => line.startsWith('ally: Seat 1')).length, 1, 'and the rest wait for the log\'s gap');
});

test('ally: a companion\'s shaft is rolled on its stand-in\'s bow, from a kind with one; its spell is one its kind casts, on a foe its sphere meets', { skip, timeout: 60_000 }, async () => {
  const { foes } = await cemetery();
  const { f, feet } = struckFoe(foes);
  f.entity.health = f.entity.maxHealth = 5000;
  const seat = seatAt(feet, [WARRIOR, SPIDER, SHAMAN]);
  const kinds = [];
  const land = foes._land.bind(foes);
  foes._land = (...args) => {
    kinds.push(args[4]?.kind);
    return land(...args);
  };
  const why = () => [...(foes.allies.seats.get(seat)?.why.keys() ?? [])];
  let now = 1000;
  // a Warrior's shaft from a few steps off, on its stand-in's bow
  const off = besideFoe(foes, f, 6) ?? feet;
  const first = foes.allies.blow(seat, ally(f, off, { sh: true }), now);
  assert.notEqual(await first, null, 'a shaft lands');
  assert.equal(kinds.at(-1), 'arrow', 'as the seat\'s shaft');
  // a Spider has no bow
  assert.equal(await foes.allies.blow(seat, ally(f, feet, { n: 2, m: SPIDER, sh: true }), (now += 2000)), null, 'a shaft from a kind with no bow');
  // a Shaman's area about it, as its stand-in casts it
  const cast = await foes.allies.blow(seat, ally(f, feet, { n: 3, m: SHAMAN, sp: 0 }), (now += 2000));
  const shaman = foes.allies.seats.get(seat).companions.get(3).entity;
  const area = shaman.spells?.find((sp) => sp.rangeType === 3) ?? null;
  assert.ok(area, `the stand-in casts an area about itself (${(shaman.spells ?? []).map((sp) => sp.index)})`);
  if (area.index !== 0) assert.equal(cast, null, 'a spell its kind does not cast');
  const lacks = [0, 1, 2, 3, 14, 20, 29].find((sp) => !shaman.spells.some((own) => own.index === sp));
  assert.equal(foes.allies.blow(seat, ally(f, feet, { n: 3, m: SHAMAN, sp: lacks }), (now += 4000)), null, 'a spell its kind does not cast');
  const health = f.entity.health;
  for (let k = 0; k < 12 && f.entity.health === health; k++) assert.notEqual(foes.allies.blow(seat, ally(f, feet, { n: 3, m: SHAMAN, sp: area.index }), (now += 4000)), null, 'its own area lands');
  assert.ok(f.entity.health < health, 'the area hurt the foe');
  const far = [9, 8, 7, 6, 5.6].map((metres) => besideFoe(foes, f, metres)).find(Boolean) ?? null;
  assert.ok(far, 'a spot past the sphere in sight of the foe');
  assert.equal(foes.allies.blow(seat, ally(f, far, { n: 3, m: SHAMAN, sp: area.index }), (now += 4000)), null, 'a foe outside its sphere');
  for (const reason of ['a shaft from a kind with no bow', 'a spell its kind does not cast', 'out of its spell’s reach']) assert.ok(why().includes(reason), `${reason}: in ${why()}`);
});

test('ally: a revenant knelt to the seat since its record was read fights beside it by its species (ledRevenant.js noteOath)', { skip, timeout: 60_000 }, async () => {
  const { foes } = await cemetery();
  const { f, feet } = struckFoe(foes);
  f.entity.health = f.entity.maxHealth = 5000;
  const seat = seatAt(feet, []);
  assert.equal(foes.allies.blow(seat, ally(f, feet, { m: SPIDER }), 1000), null, 'a species its record does not hold');
  seat.oaths = new Set([SPIDER]);
  assert.notEqual(await foes.allies.blow(seat, ally(f, feet, { m: SPIDER }), 3000), null, 'the sworn one fights');
});

test('ally: a companion\'s blow on a rest\'s encounter lands on it by the room\'s number', { skip, timeout: 60_000 }, async () => {
  const { foes } = await cemetery();
  // An encounter stood by the room's own build, beside a layout foe a companion can reach.
  const { f: beside } = struckFoe(foes);
  const built = await foes._build({ mobileType: beside.t, gender: 'male', x: beside.ai.feet[0], y: beside.ai.feet[1], z: beside.ai.feet[2], spawnDistanceType: 0 }, 5);
  built.i = 1;
  built.enc = true;
  foes.rest.get = (id) => (id === 1 ? built : null);
  const feet = besideFoe(foes, built);
  const seat = seatAt(feet);
  await foes.allies.blow(seat, { i: 1, n: 1, m: WARRIOR, f: feet, xs: true }, 1000);
  assert.equal(built.by, seat, 'the encounter turns on the seat');
  assert.equal(beside.by, null, 'the layout foe at its feet is not the one struck');
  assert.equal(foes.allies.blow(seat, { i: 2, n: 1, m: WARRIOR, f: feet, xs: true }, 1600), null, 'no such encounter');
});

test('ally and the count: the foe a companion struck turns on its seat over a nearer one, and its blows come off that seat\'s count; a seat dead on the count is refused its companion\'s blow', { skip, timeout: 60_000 }, async (t) => {
  // Every blow hits, so the first swing that reaches is on the count.
  registerFormulaOverride('calculateAttackDamage', () => 3);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const { foes } = await cemetery();
  foes.vitals.enforce = true;
  const { f, feet } = struckFoe(foes);
  // A foe the companion's blows cannot kill before it strikes back.
  f.entity.health = f.entity.maxHealth = 5000;
  const at = f.ai.feet;
  const sent = [];
  const seat = { ...seatAt(feet), roomKey: CEMETERY, send: (frame) => sent.push(frame), close() {} };
  const nearer = { ...seatAt([at[0] + 0.3, at[1], at[2]], null, 2), send() {} };
  for (const s of [seat, nearer]) {
    s.shadow.motor.height = 1.8;
    foes.vitals.join(s, { vt: true, signed: 5 }, 0);
  }
  const players = new Map([[seat.rid, seat], [nearer.rid, nearer]]);
  let now = 1000;
  await foes.allies.blow(seat, ally(f, feet), now);
  foes.step(now, players);
  assert.equal(f.target, seat, 'it hunts the seat whose companion struck it, not the one at its feet');
  const L = seat.vitals;
  let harm = null;
  for (let n = 0; n < 600 && !harm; n++) {
    now += 50;
    if (n % 80 === 0) foes.allies.blow(seat, ally(f, feet), now);
    foes.step(now, players);
    harm = sent.find((frame) => frame.t === 'harm' && frame.i === f.i && frame.dmg > 0) ?? null;
  }
  assert.ok(harm, 'it struck the seat');
  const blow = L.blows.find((b) => b.w === harm.w);
  assert.ok(blow && blow.foe === `f${f.i}` && blow.ev === harm.ev, 'its blow is on the seat\'s count, under the frame\'s word and seed');
  assert.ok(L.hp < L.max, `the count took it (${L.hp} of ${L.max})`);
  foes.vitals.harm(seat, f, 1e6, now);
  foes.vitals.harm(seat, f, 1e6, now);
  foes.step((now += VIT_ACK_MS), players);
  assert.equal(L.dead, true, 'dead on the count');
  const landed = foes.allies.seats.get(seat).landed;
  const rooms = new Map([[CEMETERY, { foes, players }]]);
  assert.equal(seatFrame(rooms, seat, JSON.stringify({ t: 'ally', ...ally(f, feet) })), undefined);
  assert.equal(foes.allies.seats.get(seat).landed, landed, 'its companion lands nothing');
  assert.deepEqual(L.refused, { ally: 1 }, 'refused and counted');
  assert.notEqual(f.target, seat, 'and the foe it struck hunts it no more');
});

test('ally socket: an `ally` frame reaches the room\'s companion door; a malformed one closes the socket, and a seat with no body yet is passed over', () => {
  const calls = [];
  const rooms = new Map([['dungeon:m1', { foes: { allies: { blow: (seat, blow) => calls.push(blow) } } }]]);
  const seat = (shadow) => {
    const closed = [];
    return { closed, name: 'Ann', roomKey: 'dungeon:m1', left: false, shadow, close: (code, why) => closed.push([code, why]) };
  };
  const live = seat({ anchored: true });
  seatFrame(rooms, live, JSON.stringify({ t: 'ally', i: 0, n: 1, m: WARRIOR, f: [0, 0, 0] }));
  assert.deepEqual(calls, [{ i: 0, n: 1, m: WARRIOR, f: [0, 0, 0] }]);
  seatFrame(rooms, live, JSON.stringify({ t: 'ally', i: 0, n: 0, m: WARRIOR, f: [0, 0, 0] }));
  assert.deepEqual(live.closed, [[CLOSE_BAD_FRAME, 'bad ally']]);
  const early = seat(null);
  seatFrame(rooms, early, JSON.stringify({ t: 'ally', i: 0, n: 1, m: WARRIOR, f: [0, 0, 0] }));
  assert.deepEqual([calls.length, early.closed], [1, []]);
});
