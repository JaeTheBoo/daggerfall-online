// The skill uses the game server counts by the page's own rules (game-server/src/seatEvents.js and seatSenses.js): a
// blow from behind trains Backstabbing, a foe that does not see a seat trains Stealth once a game minute, a foe's first
// sight of a seat rolls its language once on dice the page can work out, a pupil beside a mentor trains faster below
// 100, and past 100 a use is weighed by the foe's challenge, the spam counter and the ground covered. Each count is
// pinned to the page's own rule: the same inputs give the page's tally and the server's count the same answer.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openSeatEvents, tallyUse, tallySwing, tallyMotion, tallyBackstab, seatBehind, noteChallenge, sendUses } from '../../game-server/src/seatEvents.js';
import { mentorSeats, owedLevelOf, pupilLost, KIN_ASK_MS, KIN_ASKS_A_READ, KIN_ASK_ROOM } from '../../game-server/src/seatKin.js';
import { GS_KIN_ASKS_MAX, GS_KIN_NEAR_MAX, GS_KIN_MAX_BYTES, sealGsKin } from '../../src/net/gsKinLaw.js';
import { importGsPassKey } from '../../src/net/gsPass.js';
import { raisePriceLevel } from '../../src/systems/advancement.js';
import { senseSeat, sneakSeat, realmMinute } from '../../game-server/src/seatSenses.js';
import { Room, RoomTable } from '../../game-server/src/rooms.js';
import { SeatWounds } from '../../game-server/src/seatWounds.js';
import { seatPlayer, seatFrame } from '../../game-server/src/seats.js';
import { RoomFoes, TRAIL_TICKS } from '../../game-server/src/foes.js';
import { RoomShots } from '../../game-server/src/shots.js';
import { RoomSpells } from '../../game-server/src/spells.js';
import { MovementShadow } from '../../game-server/src/shadow.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { stockSheet } from '../../game-server/src/character.js';
import { SKILLS, SKILL_COUNT, tallySkill, tallyMovementSkill, levelUpSkillSum } from '../../src/systems/skills.js';
import { backstabCounts, tongueUses, JUMP_FLOOR_S } from '../../src/systems/skillUses.js';
import { noteSkillChallenge } from '../../src/systems/skillSoftcap.js';
import { refreshPupil, refreshMentor, pupilMentorLevel, MENTOR_NEAR_METRES } from '../../src/systems/mentorMode.js';
import { calculateEnemyPacification, enemyLanguageSkill } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { EnemyAI, isBackFacing, stealthMinute, wouldBeSpawnedInClassic, STEALTH_MAX_DISTANCE, STEALTH_TALLY, STEALTH_SKIP, STEALTH_SEEN } from '../../src/characters/enemy/enemyMotor.js';
import { backstabSkillOf, tryLanguagePacification } from '../../src/scenes/hostCombat.js';
import { calmPuppet, calmLine } from '../../src/scenes/gsCalm.js';
import { readInputBatch, readGsCalm, GS_SKILL_IDS, GS_FOE_OWNER } from '../../src/net/gsWire.js';
import { sharedClassicMinutes } from '../../src/net/wire.js';
import { CLASSIC_MINUTES_PER_SECOND, tickPlayerMinutes } from '../../src/systems/worldTick.js';
import { PlayerMotor, JUMP_SPEED, GRAVITY } from '../../src/player/motor.js';

const CI = `r${'d'.repeat(20)}`;
const ROOM = 'dungeon:4242';
const ORC = 7; // an Orc's career speaks Orcish (formulas.js MONSTER_LANGUAGE)

/** A seat of a realm character on its record at `level`, its body placed at `pos`. */
function seatAt(pos = [0, 0, 0], { level = 10, sheet = stockSheet(), ci = CI, account = 'acct-ann', signedLevel = 100 } = {}) {
  const sent = [];
  const seat = { account, name: 'Ann', ci, sheet, sheetFrom: 'record', nonce: '00000000000000aa', level, signedLevel, send: (m) => sent.push(m), shadow: { anchored: true, motor: { pos: [...pos], height: 1.8, movingLessThanHalfSpeed: false }, sheathed: false } };
  openSeatEvents(seat, () => {});
  return { seat, sent };
}
const usesOf = (seat) => Object.fromEntries(seat.events.uses);
const used = (seat, skill) => seat.events.uses.get(skill) ?? 0;
/** A page player with its own count, its skills and masteries as `skills` (id -> value) say. */
function pagePlayer(skills = {}, mastered = []) {
  const p = { skillUses: new Array(SKILL_COUNT).fill(0), skills: new Array(SKILL_COUNT).fill(0), masteredSkills: [...mastered], _online: true, level: 10 };
  for (const [id, v] of Object.entries(skills)) p.skills[id] = v;
  return p;
}
/** A server seat whose sheet holds the same skills and masteries. */
function seatWith(skills = {}, mastered = [], level = 10) {
  const sheet = { skills: new Array(SKILL_COUNT).fill(0), masteredSkills: [...mastered] };
  for (const [id, v] of Object.entries(skills)) sheet.skills[id] = v;
  return seatAt([0, 0, 0], { sheet, level }).seat;
}
/** Runs `fn` with Date.now() held at `ms`: the page's tally reads the wall clock where the server passes its own. */
function at(ms, fn) {
  const real = Date.now;
  Date.now = () => ms;
  try {
    return fn();
  } finally {
    Date.now = real;
  }
}
/** A server foe facing +z at the origin. */
const foeAt = (over = {}) => ({ i: 3, t: ORC, entity: { careerIndex: ORC, level: 12 }, ai: { yaw: 0, feet: [0, 0, 0] }, ...over });

test('backstab: a blow the server took from behind trains Backstabbing once, by the page\'s facing test; in front, or on a watchful revenant, nothing', () => {
  const behind = seatAt([0, 0, -3]).seat;
  const front = seatAt([0, 0, 3]).seat;
  const f = foeAt();
  assert.equal(seatBehind(behind, f), true);
  assert.equal(seatBehind(front, f), false);
  for (const seat of [behind, front]) tallyBackstab(seat, seatBehind(seat, f), f, 0);
  assert.equal(used(behind, SKILLS.Backstabbing), 1);
  assert.equal(used(front, SKILLS.Backstabbing), 0);
  const watchful = foeAt({ entity: { revenant: { edge: { watchful: true } } } });
  tallyBackstab(behind, seatBehind(behind, watchful), watchful, 0);
  assert.equal(used(behind, SKILLS.Backstabbing), 1, 'a watchful revenant teaches nothing');
  assert.equal(seatBehind({ shadow: null }, f), false, 'no body, no back');
});

test('backstab: the server counts what the page tallies, round the foe and on a watchful revenant (one rule, skillUses.js)', () => {
  for (const watchful of [false, true]) {
    for (let deg = 0; deg < 360; deg += 15) {
      const a = (deg * Math.PI) / 180;
      const pos = [Math.sin(a) * 3, 0, Math.cos(a) * 3];
      const f = foeAt({ ai: { yaw: 0.3, feet: [0, 0, 0] }, entity: watchful ? { revenant: { edge: { watchful: true } } } : {} });
      const player = pagePlayer();
      backstabSkillOf(player, isBackFacing(f.ai.yaw, f.ai.feet, pos), f);
      const { seat } = seatAt(pos);
      tallyBackstab(seat, seatBehind(seat, f), f, 0);
      assert.equal(used(seat, SKILLS.Backstabbing), player.skillUses[SKILLS.Backstabbing], `at ${deg} degrees${watchful ? ', watchful' : ''}`);
      assert.equal(backstabCounts(isBackFacing(f.ai.yaw, f.ai.feet, pos), f), player.skillUses[SKILLS.Backstabbing] === 1);
    }
  }
});

/** A sheet at `level` whose skills owe `climbed` more points of the level sum than it started with (advancement.js). */
function owing(level, climbed = 0) {
  const career = { primarySkills: [29, 28, 30], majorSkills: [31, 32, 33], minorSkills: [34, 18, 19, 20, 21, 22] };
  const sheet = { level, _online: true, career, skills: new Array(SKILL_COUNT).fill(60), masteredSkills: [] };
  sheet.startingLevelUpSkillSum = levelUpSkillSum(sheet) - climbed;
  return sheet;
}
/**
 * The relay as a stub: one hub party `party`; a seat in it keeps the named accounts it holds, and every ask is in
 * `asked`. With `told` each home takes the pupil state the relay verified, and the answer names it.
 */
function relayOf(party, told = false) {
  const asked = [];
  const ask = async (asks) => {
    asked.push(asks);
    return new Map(
      asks.map((k) => {
        const near = party.has(k.s) ? k.near.filter(([s]) => party.has(s)) : [];
        const pu = told ? [k.pl, pupilMentorLevel(k.pl, near.map((n) => n[1])) ?? 0] : null;
        return [k.ci, { kin: new Set(near.map(([s]) => s)), pu }];
      }),
    );
  };
  return { ask, asked };
}
const settle = () => new Promise((resolve) => setImmediate(resolve));
const BEN = `r${'e'.repeat(20)}`;

test("pupil: below 100 a seat trains at the page's pupil factor beside a mentor the relay says shares its party, by both sides' owed levels", async () => {
  const pupil = seatAt([0, 0, 0], { sheet: owing(3) }).seat;
  const mentor = seatAt([20, 0, 0], { sheet: owing(5, 300), account: 'acct-ben', ci: BEN }).seat;
  const owes = raisePriceLevel(mentor.sheet);
  assert.ok(owes > mentor.sheet.level + 10, 'its skills owe far more than its sheet says');
  const players = new Map([
    [pupil.account, pupil],
    [mentor.account, mentor],
  ]);
  const relay = relayOf(new Set(['acct-ann', 'acct-ben']));
  mentorSeats(players, relay.ask, 0);
  assert.equal(pupil.events.tally._pupil, null, 'nothing before the relay says');
  await settle();
  assert.deepEqual(
    relay.asked[0].map((k) => [k.s, k.ci, k.pl, k.near]),
    [
      ['acct-ann', CI, raisePriceLevel(pupil.sheet), [['acct-ben', owes]]],
      ['acct-ben', BEN, owes, [['acct-ann', raisePriceLevel(pupil.sheet)]]],
    ],
    'each seat asks with the levels the records owe',
  );
  mentorSeats(players, relay.ask, 1000);
  assert.equal(relay.asked.length, 1, 'nothing changed, so nothing is asked again');
  assert.deepEqual(pupil.events.tally._pupil, { mentor: owes });
  assert.equal(pupil.events.tally._pupil.mentor, pupilMentorLevel(raisePriceLevel(pupil.sheet), [owes]), "the page's rule on owed levels");
  assert.equal(mentor.events.tally._pupil, null);
  assert.equal(mentor.events.tally._mentor?.realLevel, owes, 'the mentor fights down from the level it owes');
  assert.equal(pupil.sheet._pupil, undefined, 'the sheet the blows roll on is untouched');
  const page = pagePlayer();
  page.level = raisePriceLevel(pupil.sheet);
  refreshPupil(page, [owes]);
  for (let i = 0; i < 10; i++) {
    tallyUse(pupil, SKILLS.Stealth, 1, false, 0);
    tallySkill(page, SKILLS.Stealth, 1);
  }
  assert.equal(used(pupil, SKILLS.Stealth), 12, 'ten uses at 1.2');
  assert.equal(used(pupil, SKILLS.Stealth), page.skillUses[SKILLS.Stealth], 'as the page counts them');
  players.delete(mentor.account);
  mentorSeats(players, relay.ask, 2000);
  assert.equal(pupil.events.tally._pupil, null, 'alone again, no factor');
  await settle();
  assert.deepEqual(relay.asked[1].map((k) => [k.s, k.near]), [['acct-ann', []]], 'and the relay hears so, for the home');
});

test('pupil: no factor from a mentor outside the party, with only a claimed level, or with no relay to ask; past 150 m in the same room it counts', async () => {
  const pupil = seatAt([0, 0, 0], { sheet: owing(3) }).seat;
  const mentor = seatAt([20, 0, 0], { sheet: owing(5, 300), account: 'acct-ben', ci: BEN }).seat;
  const room = new Map([
    [pupil.account, pupil],
    [mentor.account, mentor],
  ]);
  const players = () => room;
  mentorSeats(players(), null, 0);
  assert.equal(pupil.events.tally._pupil, null, 'no relay to ask');
  const stranger = relayOf(new Set(['acct-ann']));
  mentorSeats(players(), stranger.ask, 1000);
  await settle();
  mentorSeats(players(), stranger.ask, 2000);
  assert.equal(pupil.events.tally._pupil, null, "not in the pupil's party");
  const party = relayOf(new Set(['acct-ann', 'acct-ben']));
  mentor.shadow.motor.pos = [MENTOR_NEAR_METRES + 1, 0, 0];
  mentorSeats(players(), party.ask, 3000);
  assert.equal(party.asked.length, 0, 'the same seats, so no ask before KIN_ASK_MS, near or far');
  mentorSeats(players(), party.ask, 1000 + KIN_ASK_MS);
  await settle();
  mentorSeats(players(), party.ask, 2000 + KIN_ASK_MS);
  assert.deepEqual(pupil.events.tally._pupil, { mentor: raisePriceLevel(mentor.sheet) }, "past 150 m: a dungeon is the page's bound, as the room is here");
  mentor.sheet = owing(5);
  mentor.level = 40;
  mentorSeats(players(), party.ask, 5000);
  await settle();
  mentorSeats(players(), party.ask, 6000);
  assert.equal(pupil.events.tally._pupil, null, 'a level the seat claims, past what its record owes, mentors nobody');
  mentor.sheet = owing(5, 300);
  mentor.sheetFrom = 'claim';
  mentorSeats(players(), party.ask, 7000);
  await settle();
  mentorSeats(players(), party.ask, 8000);
  assert.equal(pupil.events.tally._pupil, null, 'nor a seat with no record');
});

test("pupil: a record's skills owe no more than the level its token signs, and a seat with none signed owes level 1", async () => {
  const pupil = seatAt([0, 0, 0], { sheet: owing(3) }).seat;
  const mentor = seatAt([20, 0, 0], { sheet: owing(5, 300), account: 'acct-ben', ci: BEN, signedLevel: 6 }).seat;
  assert.ok(raisePriceLevel(mentor.sheet) > 6);
  assert.equal(owedLevelOf(mentor), 6, 'the signed level');
  assert.equal(owedLevelOf(pupil), raisePriceLevel(pupil.sheet), 'under it, what the skills owe');
  const players = new Map([
    [pupil.account, pupil],
    [mentor.account, mentor],
  ]);
  const relay = relayOf(new Set(['acct-ann', 'acct-ben']));
  mentorSeats(players, relay.ask, 0);
  await settle();
  assert.deepEqual(relay.asked[0][0].near, [['acct-ben', 6]], 'the relay hears the signed level');
  delete mentor.signedLevel;
  assert.equal(owedLevelOf(mentor), 1, 'none signed');
  const rooms = new RoomTable({ placeOf: () => null });
  const conn = { send() {}, close() {}, open: () => false };
  const sit = (who) => seatPlayer({ rooms, conn, roomKey: ROOM, who: { s: 'acct-cat', n: 'Cat', rc: 1, ci: CI, ...who }, hello: { tok: 't' }, log: () => {}, clock: () => 0 }).signedLevel;
  assert.equal(sit({ cl: 12, wa: [1, 0] }), 12, "a seat takes its token's signed level");
  assert.equal(sit({ cl: 12 }), 1, 'and none the judge did not sign beside its arms');
});

test('pupil: a seat asks the relay again when its partners change and each KIN_ASK_MS while any stand near, one ask at a time', async () => {
  const pupil = seatAt([0, 0, 0], { sheet: owing(3) }).seat;
  const mentor = seatAt([20, 0, 0], { sheet: owing(5, 300), account: 'acct-ben', ci: BEN }).seat;
  pupil.shadow.step = mentor.shadow.step = () => {};
  const room = new Room('dungeon:m1');
  const relay = relayOf(new Set(['acct-ann', 'acct-ben']));
  room.kin = relay.ask;
  room.players.set(pupil.account, pupil);
  room.step(0);
  assert.equal(relay.asked.length, 0, 'alone, nothing to ask');
  room.players.set(mentor.account, mentor);
  room.step(500);
  assert.equal(relay.asked.length, 0, 'not before the second is out');
  room.step(1000);
  assert.equal(relay.asked.length, 1);
  room.step(2000);
  await settle();
  room.step(3000);
  assert.deepEqual(pupil.events.tally._pupil, { mentor: raisePriceLevel(mentor.sheet) });
  room.step(1000 + KIN_ASK_MS - 1);
  assert.equal(relay.asked.length, 1, 'the same partners, within KIN_ASK_MS');
  room.step(2000 + KIN_ASK_MS);
  assert.equal(relay.asked.length, 2, 'asked again for a party left meanwhile');
  const table = new RoomTable({ kin: relay.ask });
  assert.equal(table.join('dungeon:m2', pupil).kin, relay.ask, "each room the table stands asks its relay");
});

test("pupil: in a room of 40 seats a party at its two ends finds itself, a seat naming at most GS_KIN_NEAR_MAX and asking at most GS_KIN_ASKS_MAX a step; a step with nothing changed lays nothing again", async () => {
  const room = new Map();
  for (let n = 0; n < 40; n++) {
    const sheet = n === 39 ? owing(5, 300) : owing(3);
    const seat = seatAt([n, 0, 0], { sheet, account: `acct-${n}`, ci: `r${String(n).padStart(20, '0')}` }).seat;
    room.set(seat.account, seat);
  }
  const relay = relayOf(new Set(['acct-0', 'acct-39']));
  mentorSeats(room, relay.ask, 0);
  mentorSeats(room, relay.ask, 1000);
  assert.deepEqual(relay.asked.map((a) => a.length), [GS_KIN_ASKS_MAX, 40 - GS_KIN_ASKS_MAX], 'each seat once, a capped batch a step');
  assert.ok(relay.asked.flat().every((k) => k.near.length <= GS_KIN_NEAR_MAX));
  await settle();
  mentorSeats(room, relay.ask, 2000);
  const pupil = room.get('acct-0').events;
  assert.deepEqual(pupil.tally._pupil, { mentor: raisePriceLevel(room.get('acct-39').sheet) }, 'its mentor named it, so it shares the mentor\'s party');
  assert.equal(room.get('acct-1').events.tally._pupil, null, 'a stranger beside it does not');
  const laidOn = pupil.partners;
  mentorSeats(room, relay.ask, 3000);
  assert.equal(pupil.partners, laidOn, 'nothing changed: nothing laid again');
  assert.equal(relay.asked.length, 2, 'and nothing asked');
  room.delete('acct-39');
  mentorSeats(room, relay.ask, 4000);
  assert.equal(pupil.tally._pupil, null, 'the mentor left the room');
});

test('pupil: in a room of more than GS_KIN_NEAR_MAX others a seat names them in turns, so a party no first ask names finds itself at a later one', async () => {
  const room = new Map();
  for (let n = 0; n < 40; n++) {
    const sheet = n === 39 ? owing(5, 300) : owing(3);
    const seat = seatAt([n, 0, 0], { sheet, account: `acct-${n}`, ci: `r${String(n).padStart(20, '0')}` }).seat;
    room.set(seat.account, seat);
  }
  const relay = relayOf(new Set(['acct-20', 'acct-39']));
  mentorSeats(room, relay.ask, 0);
  mentorSeats(room, relay.ask, 1000);
  await settle();
  mentorSeats(room, relay.ask, 2000);
  const pupil = room.get('acct-20').events;
  assert.equal(pupil.tally._pupil, null, 'neither first ask names the other');
  mentorSeats(room, relay.ask, KIN_ASK_MS);
  await settle();
  mentorSeats(room, relay.ask, KIN_ASK_MS + 1000);
  assert.deepEqual(pupil.tally._pupil, { mentor: raisePriceLevel(room.get('acct-39').sheet) }, "the next ask names the room's next others");
});

test("pupil: a crowded room's asks each fit the relay's door: thirty-two seats of sixteen long accounts go as two, a read sends no more than its most, and a seat left over is asked at the next as it stood", async () => {
  const key = await importGsPassKey('ab'.repeat(32));
  // an account as the token names one: thirty-six characters
  const acct = (n) => `0f8fad5b-d9cb-469f-a165-${String(n).padStart(12, '0')}`;
  const room = new Map();
  for (let n = 0; n < 200; n++) {
    const seat = seatAt([n, 0, 0], { sheet: owing(3), account: acct(n), ci: `r${String(n).padStart(20, '0')}` }).seat;
    room.set(seat.account, seat);
  }
  const relay = relayOf(new Set());
  mentorSeats(room, relay.ask, 0);
  assert.equal(relay.asked.length, KIN_ASKS_A_READ, 'a read sends its most asks and no more');
  const sizes = [];
  for (const asks of relay.asked) sizes.push((await sealGsKin(key, asks, 1_800_000_000_000)).body.byteLength);
  assert.ok(sizes.every((b) => b <= GS_KIN_MAX_BYTES), `each ask as it is sealed fits the door: ${sizes.join(', ')}`);
  assert.ok(sizes.every((b) => b > KIN_ASK_ROOM - 1200), `and each is filled: ${sizes.join(', ')}`);
  assert.ok(relay.asked.every((asks) => asks.length < GS_KIN_ASKS_MAX), 'cut by its bytes before its count');
  // thirty-two such seats in one ask are past the door, which is what a read sent before
  const whole = relay.asked.flat().slice(0, GS_KIN_ASKS_MAX);
  assert.ok((await sealGsKin(key, whole, 1_800_000_000_000)).body.byteLength > GS_KIN_MAX_BYTES);
  // every seat is asked once, in order, and the ones this read had no room for wait as they stood
  const first = relay.asked.flat().map((k) => k.s);
  assert.deepEqual(first, [...room.keys()].slice(0, first.length));
  const waiting = room.get(acct(first.length)).events;
  assert.deepEqual([waiting.asking ?? false, waiting.stale, waiting.said ?? null, waiting.askedMs ?? null], [false, true, null, null]);
  await settle();
  for (let read = 1; read < 10 && relay.asked.flat().length < 200; read++) mentorSeats(room, relay.ask, read * 1000);
  const all = relay.asked.flat().map((k) => k.s);
  assert.deepEqual([all.length, new Set(all).size], [200, 200], 'each seat asked once over the next reads');
});

test('past 100: a mastered combat skill trains only against a challenging foe, damped by the spam counter, as the page weighs it', () => {
  const skills = { [SKILLS.LongBlade]: 120 };
  const mastered = [SKILLS.LongBlade];
  const seat = seatWith(skills, mastered);
  const page = pagePlayer(skills, mastered);
  const T = 1_000_000;
  for (let i = 0; i < 4; i++) {
    tallyUse(seat, SKILLS.LongBlade, 1, false, T);
    at(T, () => tallySkill(page, SKILLS.LongBlade, 1));
  }
  assert.equal(used(seat, SKILLS.LongBlade), 0, 'no foe, no use past 100');
  const foe = { level: 40 };
  noteChallenge(seat, { t: ORC, entity: foe }, T);
  noteSkillChallenge(page, foe, T);
  for (let i = 0; i < 200; i++) {
    tallyUse(seat, SKILLS.LongBlade, 1, false, T + i * 10);
    at(T + i * 10, () => tallySkill(page, SKILLS.LongBlade, 1));
  }
  const n = used(seat, SKILLS.LongBlade);
  assert.ok(n > 0 && n < 200, `a challenge teaches, the spam counter damps it (${n} of 200)`);
  assert.equal(n, page.skillUses[SKILLS.LongBlade], 'the page\'s count');
  const stale = used(seat, SKILLS.LongBlade);
  tallyUse(seat, SKILLS.LongBlade, 1, false, T + 60_000);
  assert.equal(used(seat, SKILLS.LongBlade), stale, 'a challenge long past teaches nothing');
  const unmastered = seatWith({ [SKILLS.ShortBlade]: 100 });
  tallyUse(unmastered, SKILLS.ShortBlade, 5, false, T);
  assert.equal(used(unmastered, SKILLS.ShortBlade), 5, 'a skill not mastered counts as Daggerfall counts it');
  const capped = seatWith({ [SKILLS.Axe]: 200 }, [SKILLS.Axe]);
  noteChallenge(capped, { t: ORC, entity: foe }, T);
  tallyUse(capped, SKILLS.Axe, 5, false, T);
  assert.equal(used(capped, SKILLS.Axe), 0, 'nothing at 200');
});

test('past 100: the server weighs a blow and a foe\'s blow on the server\'s clock - a swing it took counts by the challenge noted', () => {
  const seat = seatWith({ [SKILLS.HandToHand]: 110, [SKILLS.CriticalStrike]: 110 }, [SKILLS.HandToHand, SKILLS.CriticalStrike]);
  tallySwing(seat, null, 5000);
  assert.deepEqual(usesOf(seat), {}, 'no challenge yet');
  noteChallenge(seat, { t: ORC, entity: { level: 60 } }, 5000);
  for (let i = 0; i < 4; i++) tallySwing(seat, null, 5000 + i);
  assert.ok(used(seat, SKILLS.HandToHand) >= 1 && used(seat, SKILLS.CriticalStrike) >= 1);
});

test('past 100: a movement skill counts the ground the replayed body covered, as the page counts its motor\'s', () => {
  const skills = { [SKILLS.Running]: 130, [SKILLS.Jumping]: 130, [SKILLS.Swimming]: 130 };
  const mastered = [SKILLS.Running, SKILLS.Jumping, SKILLS.Swimming];
  const seat = seatWith(skills, mastered);
  const page = pagePlayer(skills, mastered);
  const odometer = { h: 0, v: 0 };
  page._odometer = odometer;
  const step = (m) => {
    tallyMotion(seat, { ...m, odometer }, 0.25);
    if (m.isRunning) tallyMovementSkill(page, SKILLS.Running);
    if (m.jumped) tallyMovementSkill(page, SKILLS.Jumping);
  };
  for (let i = 0; i < 8; i++) step({ isRunning: true });
  assert.equal(used(seat, SKILLS.Running), 0, 'running on the spot teaches a master nothing');
  for (let i = 0; i < 8; i++) {
    odometer.h += 1.5;
    step({ isRunning: true, jumped: i % 4 === 0 });
  }
  assert.ok(used(seat, SKILLS.Running) > 0 && used(seat, SKILLS.Jumping) > 0);
  assert.equal(used(seat, SKILLS.Running), page.skillUses[SKILLS.Running]);
  assert.equal(used(seat, SKILLS.Jumping), page.skillUses[SKILLS.Jumping]);
  assert.equal(seat.events.tally._odometer, odometer, 'the replay\'s odometer');
  for (let i = 0; i < 4; i++) {
    odometer.h += 6;
    tallyMotion(seat, { swimming: true, odometer }, 1 / CLASSIC_MINUTES_PER_SECOND);
    tallyMovementSkill(page, SKILLS.Swimming);
  }
  assert.ok(used(seat, SKILLS.Swimming) > 0, 'a swim\'s game minutes, by the water covered');
  assert.equal(used(seat, SKILLS.Swimming), page.skillUses[SKILLS.Swimming]);
});

test("jump: a jump the replay sees counts one Jumping at the page's jump pace - 5 told in 5 steps count the bank of two - and one each JUMP_FLOOR_S after, as the page's own tick counts", () => {
  const seat = seatWith();
  const page = pagePlayer();
  const tick = (dt) => tickPlayerMinutes({ entity: page, classicMinutes: 0, dt, sinks: { drainFatigue() {}, restoreFatigue() {} }, activity: { jumped: true }, rolls: () => 0.5 });
  for (let i = 0; i < 5; i++) {
    tallyMotion(seat, { jumped: true, odometer: { h: 0, v: 0 } }, 1 / 60);
    tick(1 / 60);
  }
  assert.equal(used(seat, SKILLS.Jumping), 2, 'what the bucket allows');
  assert.equal(used(seat, SKILLS.Jumping), page.skillUses[SKILLS.Jumping], 'and the page counts its own the same');
  for (let i = 0; i < 9; i++) {
    tallyMotion(seat, { jumped: true, odometer: { h: 0, v: 0 } }, JUMP_FLOOR_S);
    tick(JUMP_FLOOR_S);
  }
  assert.equal(used(seat, SKILLS.Jumping), 11, 'a jump each flat air time counts each');
  assert.equal(used(seat, SKILLS.Jumping), page.skillUses[SKILLS.Jumping]);
  assert.equal(JUMP_FLOOR_S, Math.round(((2 * JUMP_SPEED) / GRAVITY) * 100) / 100, "a flat jump's air time");
});

test("jump: the page's vault and leap take the jump's bank - 5 told in 5 frames count two Jumping - and a mantle's Climbing counts each", () => {
  const page = pagePlayer();
  const tick = (/** @type {string} */ parkoured) => tickPlayerMinutes({ entity: page, classicMinutes: 0, dt: 1 / 60, sinks: { drainFatigue() {}, restoreFatigue() {} }, activity: { parkoured }, rolls: () => 0.5 });
  for (let i = 0; i < 5; i++) tick(i % 2 ? 'leap' : 'vault');
  assert.equal(page.skillUses[SKILLS.Jumping], 2, 'what the bucket allows');
  for (let i = 0; i < 5; i++) tick('mantle');
  assert.equal(page.skillUses[SKILLS.Climbing], 5, 'a climb is not a jump');
  assert.equal(page.skillUses[SKILLS.Jumping], 2);
});

/** A hostile foe at the origin that does not see a seat `dist` away, its ear walled off unless `hears`. */
function unseenFoe({ dist = 10, met = false, hears = false } = {}) {
  const ai = { isHostile: true, inSight: false, feet: [0, 0, 0], centreOffset: 0.9, height: 1.8, spawnDistanceType: 0, playerInside: true, _dist: dist, collider: { raycast: () => (hears ? Infinity : 0.1) } };
  return { i: 2, t: ORC, entity: { careerIndex: 99 }, ai, ...(met ? { met: new Set([CI]) } : {}) };
}
const bodyOf = (seat, dist = 10) => ({ seat, feet: [0, 0, dist], height: 1.8 });
const evenMinute = 1_000_000;

test('stealth: once a game minute a seat, a slow mover on even minutes only, a fast mover only before the foe has met it', () => {
  const room = { key: ROOM, rolls: () => 0 };
  const { seat } = seatAt([0, 0, 10]);
  seat.shadow.motor.movingLessThanHalfSpeed = true;
  const f = unseenFoe();
  senseSeat(room, f, bodyOf(seat), evenMinute, 0);
  senseSeat(room, f, bodyOf(seat), evenMinute, 1);
  senseSeat(room, unseenFoe(), bodyOf(seat), evenMinute, 1);
  assert.equal(used(seat, SKILLS.Stealth), 1, 'once in the minute, across its foes');
  senseSeat(room, f, bodyOf(seat), evenMinute + 1, 2);
  assert.equal(used(seat, SKILLS.Stealth), 1, 'a slow mover\'s odd minute');
  senseSeat(room, f, bodyOf(seat), evenMinute + 2, 3);
  assert.equal(used(seat, SKILLS.Stealth), 2);
  seat.shadow.motor.movingLessThanHalfSpeed = false;
  senseSeat(room, f, bodyOf(seat), evenMinute + 3, 4);
  assert.equal(used(seat, SKILLS.Stealth), 3, 'a fast mover the foe has not met, odd minute or not');
  const met = unseenFoe({ met: true });
  senseSeat(room, met, bodyOf(seat), evenMinute + 4, 5);
  assert.equal(used(seat, SKILLS.Stealth), 3, 'a fast mover a foe has met is seen outright');
});

test('stealth: none out of stealth reach or out of the spawn band, none while seen, none from a calm foe, none while a foe that detects the seat hears it', () => {
  const room = { key: ROOM, rolls: () => 0.99 };
  const { seat } = seatAt([0, 0, 10]);
  seat.shadow.motor.movingLessThanHalfSpeed = true;
  const beyond = unseenFoe({ dist: STEALTH_MAX_DISTANCE + 0.1 });
  senseSeat(room, beyond, bodyOf(seat, 20), evenMinute, 0);
  assert.equal(beyond.sense.get(CI).band, true, 'in the spawn band, but past stealth reach');
  const far = unseenFoe({ dist: 10 });
  senseSeat(room, far, { seat, feet: [0, 0, 400], height: 1.8 }, evenMinute, 0);
  assert.equal(far.sense.get(CI).band, false, 'out of the spawn band');
  const seen = unseenFoe();
  seen.ai.inSight = true;
  senseSeat(room, seen, bodyOf(seat), evenMinute, 0);
  const calm = unseenFoe();
  calm.ai.isHostile = false;
  senseSeat(room, calm, bodyOf(seat), evenMinute, 0);
  const heard = unseenFoe({ hears: true });
  heard.ai.inSight = true;
  senseSeat(room, heard, bodyOf(seat), evenMinute, 0);
  heard.ai.inSight = false;
  senseSeat(room, heard, bodyOf(seat), evenMinute, 1);
  assert.equal(used(seat, SKILLS.Stealth), 0, 'out of sight, but in the ear of a foe that detects the seat');
  const plain = { ci: null, events: null, shadow: seat.shadow };
  senseSeat({ key: ROOM }, unseenFoe(), bodyOf(plain), evenMinute, 0);
});

test("stealth: a foe asks its ear only while it detects the seat, as the page's does - a foe that met the seat and lost it checks again, and its Stealth roll on the room's dice decides whether it detects it", () => {
  const { seat } = seatAt([0, 0, 10]);
  seat.shadow.motor.movingLessThanHalfSpeed = true;
  const lost = unseenFoe({ met: true, hears: true });
  senseSeat({ key: ROOM, rolls: () => 0.99 }, lost, bodyOf(seat), evenMinute, 0);
  assert.equal(used(seat, SKILLS.Stealth), 1, 'a met foe that lost the sneaker: its ear is not asked, the minute counts');
  assert.equal(lost.sense.get(CI).det, true, 'and a failed roll finds it');
  senseSeat({ key: ROOM, rolls: () => 0.99 }, lost, bodyOf(seat), evenMinute + 2, 1);
  assert.equal(used(seat, SKILLS.Stealth), 1, 'found, it is heard: no check the next even minute');
  const page = Object.create(EnemyAI.prototype);
  Object.assign(page, { isHostile: true, wouldBeSpawned: true, _dist: 10, _lastStealthMinute: null, _armedTargeting: false, hasEncounteredPlayer: true, detected: false });
  const senses = { gameMinutes: evenMinute, movingLessThanHalfSpeed: true, sharedStealth: { minute: null }, tallyStealth() {}, playerStealth: 0, rolls: () => 0.99 };
  assert.equal(page._stealthCheck(senses), lost.sense.get(CI).det, "the page's foe finds it on the same roll");
  const hid = unseenFoe({ hears: true });
  const skilled = seatAt([0, 0, 10], { sheet: Object.assign(stockSheet(), { skills: new Array(SKILL_COUNT).fill(100) }), ci: `r${'b'.repeat(20)}` }).seat;
  skilled.shadow.motor.movingLessThanHalfSpeed = true;
  senseSeat({ key: ROOM, rolls: () => 0 }, hid, bodyOf(skilled), evenMinute, 0);
  assert.equal(hid.sense.get(skilled.ci).det, false, 'a roll its Stealth wins keeps it hidden');
  senseSeat({ key: ROOM, rolls: () => 0 }, hid, bodyOf(skilled), evenMinute + 2, 1);
  assert.equal(used(skilled, SKILLS.Stealth), 2, 'and hidden, it checks each even minute, its ear unasked');
});

test("stealth: a foe's ear is asked once a minute for each seat it detects - another seat in the same minute is heard on its own", () => {
  const f = unseenFoe({ dist: 5 });
  f.ai.collider = { raycast: (_o, d) => (d[2] > 0 ? Infinity : 0.1) };
  const heard = seatAt([0, 0, 5]).seat;
  const walled = seatAt([0, 0, -5], { ci: `r${'b'.repeat(20)}`, account: 'acct-ben' }).seat;
  for (const seat of [heard, walled]) {
    seat.shadow.motor.movingLessThanHalfSpeed = true;
    f.ai.inSight = true;
    senseSeat({ key: ROOM }, f, { seat, feet: seat.shadow.motor.pos, height: 1.8 }, evenMinute, 0);
    f.ai.inSight = false;
    senseSeat({ key: ROOM, rolls: () => 0 }, f, { seat, feet: seat.shadow.motor.pos, height: 1.8 }, evenMinute, 1);
  }
  assert.equal(used(heard, SKILLS.Stealth), 0, 'in its ear');
  assert.equal(used(walled, SKILLS.Stealth), 1, 'walled off from it, the same minute');
});

test("stealth: the spawn band is kept each step, seen or not, per foe and seat - a seat that came near in sight and stepped back into the gap is still in the band, as on the page", () => {
  const { seat } = seatAt([0, 0, 15]);
  seat.shadow.motor.movingLessThanHalfSpeed = true;
  const f = unseenFoe({ dist: 15, hears: false });
  f.ai.spawnDistanceType = 1;
  const at = (z) => ({ seat, feet: [0, 0, z], height: 1.8 });
  assert.equal(wouldBeSpawnedInClassic(15, 0, false, 1, true), false, 'the gap: past the spawn reach...');
  assert.equal(wouldBeSpawnedInClassic(15, 0, true, 1, true), true, '...within the despawn reach');
  f.ai.inSight = true;
  senseSeat({ key: ROOM }, f, at(5), evenMinute, 0);
  f.ai.inSight = false;
  senseSeat({ key: ROOM, rolls: () => 0 }, f, at(15), evenMinute, 1);
  assert.equal(used(seat, SKILLS.Stealth), 1, 'in the band it entered while seen');
  const cold = unseenFoe({ dist: 15 });
  cold.ai.spawnDistanceType = 1;
  const other = seatAt([0, 0, 15], { ci: `r${'b'.repeat(20)}` }).seat;
  other.shadow.motor.movingLessThanHalfSpeed = true;
  senseSeat({ key: ROOM }, cold, { seat: other, feet: [0, 0, 15], height: 1.8 }, evenMinute, 0);
  assert.equal(used(other, SKILLS.Stealth), 0, 'a foe that never had it in the band: the gap is out');
});

test("eye: a server foe's brain aims at the hunted seat's own capsule - a crouched seat behind a low wall is not seen, a standing one is - as the page's foe aims at its crouched player", () => {
  const wall = colliderOfPlace({
    v: 1,
    room: ROOM,
    buckets: [
      { key: 'floor', tris: [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20] },
      { key: 'wall', tris: [-5, 0, 2, 5, 0, 2, 5, 1.2, 2, -5, 0, 2, 5, 1.2, 2, -5, 1.2, 2] },
    ],
  });
  const sees = (height, senses = null) => {
    const ai = new EnemyAI(wall, [0, 0, 0], 0, { liveSpeed: 50, rolls: () => 0.5 });
    ai.seatHeight = height;
    ai.update(1 / 20, [0, 0, 4], senses);
    return ai.inSight;
  };
  assert.equal(sees(1.8), true, 'standing: over the wall');
  assert.equal(sees(0.9), false, 'crouched: behind it');
  const page = new EnemyAI(wall, [0, 0, 0], 0, { liveSpeed: 50, rolls: () => 0.5 });
  page.update(1 / 20, [0, 0, 4], { playerHeight: 0.9, gameMinutes: 0, sharedStealth: { minute: null }, playerStealth: 0, rolls: () => 0.5 });
  assert.equal(page.inSight, false, "the page's foe, its player crouched");
});

test("stealth: a quest foe's check the page sends (`sneak`) counts in the minute the server's foes count: once across them all, not on a slow mover's odd minute, not on the stock sheet", () => {
  const room = { key: ROOM, rolls: () => 0 };
  const { seat } = seatAt([0, 0, 10]);
  seat.shadow.motor.movingLessThanHalfSpeed = true;
  assert.equal(sneakSeat(seat, evenMinute, 0), true, "a quest foe's check counts");
  assert.equal(sneakSeat(seat, evenMinute, 1), false, 'once in its minute');
  senseSeat(room, unseenFoe(), bodyOf(seat), evenMinute, 1);
  assert.equal(used(seat, SKILLS.Stealth), 1, "a server foe's check in the same minute adds none");
  assert.equal(sneakSeat(seat, evenMinute + 1, 2), false, "a slow mover's odd minute");
  senseSeat(room, unseenFoe(), bodyOf(seat), evenMinute + 2, 3);
  assert.equal(sneakSeat(seat, evenMinute + 2, 3), false, 'a server foe counted the minute first');
  assert.equal(used(seat, SKILLS.Stealth), 2);
  seat.shadow.motor.movingLessThanHalfSpeed = false;
  assert.equal(sneakSeat(seat, evenMinute + 3, 4), true, 'a fast mover, odd minute or not');
  assert.equal(used(seat, SKILLS.Stealth), 3);
  const stock = seatAt([0, 0, 10]).seat;
  stock.stock = true;
  assert.equal(sneakSeat(stock, evenMinute, 0), false, 'a seat on the stock sheet takes no part');
  assert.equal(sneakSeat({ ...stock, stock: false, sheet: null }, evenMinute, 0), false, 'nor one with no sheet');
});

test("stealth: a `sneak` frame reaches the room's foes, counted on the realm's minute; a seat with no body, or out of the fight, counts none", () => {
  const t0 = 1_800_000_000_000;
  const { seat } = seatAt([0, 0, 10]);
  Object.assign(seat, { roomKey: ROOM, close: () => assert.fail('a sneak closes nothing') });
  const refused = [];
  let out = false;
  const foes = { wallMs: () => t0, nowMs: 7, sneak: RoomFoes.prototype.sneak, vitals: { refuses: (s, kind) => out && refused.push(kind) > 0 } };
  const rooms = new Map([[ROOM, { foes, players: new Map([[seat.account, seat]]) }]]);
  assert.equal(seatFrame(rooms, seat, JSON.stringify({ t: 'sneak' })), true);
  assert.deepEqual([used(seat, SKILLS.Stealth), seat.events.carry.stealthMin], [1, realmMinute(t0)], "on the realm's minute");
  foes.wallMs = () => t0 + 5000;
  out = true;
  assert.equal(seatFrame(rooms, seat, JSON.stringify({ t: 'sneak' })), undefined);
  assert.deepEqual([used(seat, SKILLS.Stealth), refused], [1, ['sneak']], 'out of the fight');
  out = false;
  const shadow = seat.shadow;
  seat.shadow = null;
  assert.equal(seatFrame(rooms, seat, JSON.stringify({ t: 'sneak' })), undefined, 'no body yet');
  seat.shadow = shadow;
  assert.equal(seatFrame(rooms, seat, JSON.stringify({ t: 'sneak' })), true);
  assert.equal(used(seat, SKILLS.Stealth), 2, 'the next minute');
});

test('stealth: the server\'s minute rule is the page\'s (enemyMotor.js stealthMinute) - its foe\'s _stealthCheck tallies where the server counts', () => {
  const page = (slow, met, minute) => {
    const ai = Object.create(EnemyAI.prototype);
    Object.assign(ai, { isHostile: true, wouldBeSpawned: true, _dist: 10, _lastStealthMinute: null, _armedTargeting: false, hasEncounteredPlayer: met, detected: false });
    let n = 0;
    ai._stealthCheck({ gameMinutes: minute, movingLessThanHalfSpeed: slow, sharedStealth: { minute: null }, tallyStealth: () => n++, playerStealth: 0, rolls: () => 0.5 });
    return n;
  };
  assert.equal(wouldBeSpawnedInClassic(10, 0, false, 0, true), true, 'the geometry stands in the band');
  for (const slow of [false, true]) {
    for (const met of [false, true]) {
      for (const minute of [evenMinute, evenMinute + 1]) {
        const { seat } = seatAt([0, 0, 10]);
        seat.shadow.motor.movingLessThanHalfSpeed = slow;
        senseSeat({ key: ROOM }, unseenFoe({ met }), bodyOf(seat), minute, 0);
        assert.equal(used(seat, SKILLS.Stealth), page(slow, met, minute), `slow ${slow}, met ${met}, minute ${minute}`);
      }
    }
  }
  assert.equal(stealthMinute(true, false, 3), STEALTH_SKIP);
  assert.equal(stealthMinute(false, true, 2), STEALTH_SEEN);
  assert.equal(stealthMinute(true, true, 2), STEALTH_TALLY);
});

test('stealth: the server reads the realm\'s game minute, a minute every five real seconds as the page\'s clock', () => {
  const t0 = 1_800_000_000_000;
  assert.equal(realmMinute(t0), Math.floor(sharedClassicMinutes(t0)));
  assert.equal(realmMinute(t0 + 5000) - realmMinute(t0), 1);
});

/** Rolls in [0, 1) on which `sheet`'s language check wins (`want` true) or loses, sheathed, with `bonus` Comprehend Languages. */
function rollsFor(sheet, want, n = 2, bonus = 0) {
  const out = [];
  for (let k = 0; k < 400 && out.length < n; k++) {
    const r = (k + 0.5) / 400;
    if (calculateEnemyPacification(sheet, SKILLS.Orcish, true, r, bonus) === want) out.push(r);
  }
  return out;
}
function orcishSheet() {
  const sheet = stockSheet();
  sheet.skills = new Array(SKILL_COUNT).fill(0);
  sheet.skills[SKILLS.Orcish] = 30;
  return sheet;
}
/** A room whose dice give `rolls` in turn, and counts what it gave. */
function dice(rolls, tongueChance = () => 0) {
  const room = { key: ROOM, spells: { tongueChance }, given: 0, rolls: () => (room.given++, rolls.shift() ?? 0.5) };
  return room;
}

test('tongue: a foe\'s first sight of a seat rolls its language once a body and character, on the room\'s dice; a win calms it and trains 3, a loss trains 1', () => {
  const sheet = orcishSheet();
  const [win] = rollsFor(sheet, true, 1);
  const [lose] = rollsFor(sheet, false, 1);
  assert.ok(win != null && lose != null);
  const room = dice([win, lose]);
  const { seat, sent } = seatAt([0, 0, 3], { sheet });
  seat.shadow.sheathed = true;
  const calmed = foeAt({ i: 4, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(room, calmed, bodyOf(seat, 3), evenMinute, 0);
  assert.equal(calmed.ai.isHostile, false, 'calmed for the room');
  assert.equal(used(seat, SKILLS.Orcish), 3);
  assert.deepEqual(sent, [{ t: 'calm', i: 4, m: ORC, s: SKILLS.Orcish }]);
  assert.deepEqual(readGsCalm(sent[0]), { i: 4, m: ORC, s: SKILLS.Orcish });
  const angry = foeAt({ i: 5, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(room, angry, bodyOf(seat, 3), evenMinute, 0);
  senseSeat(room, angry, bodyOf(seat, 3), evenMinute, 1);
  assert.equal(angry.ai.isHostile, true);
  assert.equal(used(seat, SKILLS.Orcish), 4, 'one roll a body and character: a loss trains 1, once');
  assert.deepEqual([...angry.met], [CI]);
  assert.equal(sent.length, 1, 'a loss says nothing');
  assert.equal(room.given, 2);
});

test("tongue: a foe that finds the seat on a failed Stealth roll meets it then, unseen, as the page's foe meets its player on any detection", () => {
  const sheet = orcishSheet();
  const [win] = rollsFor(sheet, true, 1);
  const room = dice([0.99, win]);
  const { seat } = seatAt([0, 0, 10], { sheet });
  seat.shadow.sheathed = true;
  seat.shadow.motor.movingLessThanHalfSpeed = true;
  const ai = { isHostile: true, inSight: false, feet: [0, 0, 0], centreOffset: 0.9, height: 1.8, spawnDistanceType: 0, playerInside: true, _dist: 10, collider: { raycast: () => 0.1 } };
  const f = foeAt({ i: 6, ai });
  senseSeat(room, f, bodyOf(seat), evenMinute, 0);
  assert.equal(f.sense.get(CI).det, true, 'the roll failed: found');
  assert.deepEqual([...f.met], [CI], 'met, unseen');
  assert.equal(ai.isHostile, false, 'and its language rolled then');
  assert.deepEqual([used(seat, SKILLS.Stealth), used(seat, SKILLS.Orcish)], [1, 3]);
  assert.equal(room.given, 2, 'one roll for Stealth, one for the tongue');
  const hidden = foeAt({ i: 7, ai: { ...ai, isHostile: true } });
  senseSeat(dice([0]), hidden, bodyOf(seatAt([0, 0, 10], { sheet: Object.assign(orcishSheet(), { skills: new Array(SKILL_COUNT).fill(100) }), ci: `r${'b'.repeat(20)}` }).seat), evenMinute, 0);
  assert.equal(hidden.met, undefined, 'a roll the Stealth wins meets nothing');
});

test('tongue: the dice are fresh for each body - a seat that joins again rolls no second time, a risen foe and a rest encounter roll anew - and Comprehend Languages and the hand are read as the page reads them', () => {
  const sheet = orcishSheet();
  const room = dice([]);
  const { seat } = seatAt([0, 0, 3], { sheet });
  const f = foeAt({ i: 17, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(room, f, bodyOf(seat, 3), evenMinute, 0);
  const { seat: again } = seatAt([0, 0, 3], { sheet });
  senseSeat(room, f, bodyOf(again, 3), evenMinute, 1);
  assert.equal(room.given, 1, 'the same character on a new seat: no second roll');
  const risen = foeAt({ i: 17, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(room, risen, bodyOf(seat, 3), evenMinute, 2);
  senseSeat(room, foeAt({ i: 17, enc: true, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } }), bodyOf(seat, 3), evenMinute, 3);
  assert.equal(room.given, 3, 'a risen body at the slot and a rest encounter each roll their own');
  const [turned] = rollsFor(sheet, true, 400, 100).filter((r) => !calculateEnemyPacification(sheet, SKILLS.Orcish, true, r, 0));
  assert.ok(turned != null, 'a roll Comprehend Languages turns');
  const { seat: reader } = seatAt([0, 0, 3], { sheet, ci: `r${'c'.repeat(20)}` });
  reader.shadow.sheathed = true;
  const g = foeAt({ i: 2, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(dice([turned], (s) => (s === reader ? 100 : 0)), g, bodyOf(reader, 3), evenMinute, 0);
  assert.equal(g.ai.isHostile, false, 'its bonus is read');
  const drawn = rollsFor(sheet, true, 400).find((r) => !calculateEnemyPacification(sheet, SKILLS.Orcish, false, r, 0));
  assert.ok(drawn != null);
  const { seat: armed } = seatAt([0, 0, 3], { sheet, ci: `r${'b'.repeat(20)}` });
  const h = foeAt({ i: 3, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(dice([drawn]), h, bodyOf(armed, 3), evenMinute, 0);
  assert.equal(h.ai.isHostile, true, 'a drawn weapon costs the roll it would have won sheathed');
});

test('tongue: the server\'s check is the page\'s (hostCombat.js tryLanguagePacification) on the same roll - the same foe calmed, the same uses', () => {
  for (const want of [true, false]) {
    for (const roll of rollsFor(orcishSheet(), want, 3)) {
      const sheet = orcishSheet();
      const ai = { justEncountered: true, isHostile: true };
      const said = [];
      const got = tryLanguagePacification(ai, { careerIndex: ORC }, ORC, sheet, {
        sheathed: true,
        enemyLanguageSkill,
        calculateEnemyPacification: (p, l, sh, _r, c) => calculateEnemyPacification(p, l, sh, roll, c),
        say: (l) => said.push(l),
      });
      const { seat } = seatAt([0, 0, 3], { sheet: orcishSheet() });
      seat.shadow.sheathed = true;
      const f = foeAt({ ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
      senseSeat(dice([roll]), f, bodyOf(seat, 3), evenMinute, 0);
      assert.equal(got.pacified, want);
      assert.equal(f.ai.isHostile, ai.isHostile, `roll ${roll}`);
      assert.equal(used(seat, SKILLS.Orcish), sheet.skillUses[SKILLS.Orcish], `roll ${roll}: the uses`);
      assert.equal(used(seat, SKILLS.Orcish), tongueUses(want, SKILLS.Orcish));
      if (want) assert.equal(calmLine(ORC, SKILLS.Orcish), said[0], 'the HUD says what the page says');
    }
  }
  assert.equal(tongueUses(false, SKILLS.Etiquette), 0);
  assert.equal(tongueUses(false, SKILLS.Streetwise), 0);
  assert.equal(tongueUses(true, SKILLS.Etiquette), 3);
});

test('tongue: a foe with no language, or immune, rolls nothing; every seat with a sheet takes part, but not one on the stock sheet', () => {
  const room = dice([]);
  const { seat, sent } = seatAt([0, 0, 3], { sheet: orcishSheet() });
  const mute = foeAt({ entity: { careerIndex: 99 }, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  assert.equal(enemyLanguageSkill(mute.entity), -1);
  senseSeat(room, mute, bodyOf(seat, 3), evenMinute, 0);
  const immune = foeAt({ entity: { careerIndex: ORC, pacifyImmune: true }, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(room, immune, bodyOf(seat, 3), evenMinute, 0);
  assert.deepEqual(usesOf(seat), {});
  assert.deepEqual(sent, []);
  assert.deepEqual([...mute.met], [CI], 'met all the same');
  const sheet = orcishSheet();
  const [win] = rollsFor(sheet, true, 1);
  const wild = dice([win]);
  const plain = { account: 'acct-cat', name: 'Cat', ci: null, events: null, sheet, sheetFrom: 'claim', send: (m) => sent.push(m), shadow: { motor: { pos: [0, 0, 3] }, sheathed: true } };
  const f = foeAt({ i: 6, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(wild, f, { seat: plain, feet: [0, 0, 3], height: 1.8 }, evenMinute, 0);
  assert.equal(f.ai.isHostile, false, 'a seat with no realm character talks a foe down too');
  assert.deepEqual([...f.met], ['acct-cat'], 'met by its account');
  const stock = { ...plain, account: 'acct-dan', stock: true };
  const g = foeAt({ i: 7, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(dice([win]), g, { seat: stock, feet: [0, 0, 3], height: 1.8 }, evenMinute, 0);
  assert.equal(g.ai.isHostile, true, 'the stock sheet holds no language');
  assert.equal(g.met, undefined);
});

test("tongue: a mentor's roll reads its skill and Personality through the mentor overlay its tally holds, as the page's mentored character reads them", () => {
  const sheet = orcishSheet();
  sheet.skills[SKILLS.Orcish] = 80;
  sheet.level = 40;
  sheet.stats = { ...sheet.stats, personality: 90 };
  const { seat } = seatAt([0, 0, 3], { sheet });
  seat.shadow.sheathed = true;
  const page = Object.assign(stockSheet(), { skills: [...sheet.skills], level: 40, stats: { ...sheet.stats } });
  refreshMentor(page, [5, 5]);
  assert.ok(page._mentor, 'the page mentors');
  seat.events.tally._mentor = page._mentor;
  const roll = rollsFor(sheet, true, 400).find((r) => !calculateEnemyPacification(page, SKILLS.Orcish, true, r, 0));
  assert.ok(roll != null, 'a roll the full skill wins and the mentored one loses');
  const f = foeAt({ i: 8, ai: { isHostile: true, inSight: true, feet: [0, 0, 0] } });
  senseSeat(dice([roll]), f, bodyOf(seat, 3), evenMinute, 0);
  assert.equal(f.ai.isHostile, true, 'the mentored roll');
  assert.equal(sheet._mentor, undefined, 'the sheet the blows roll on is untouched');
});

test('tongue: the record says a calmed foe is calm, so every page\'s puppet stands down; a woken one fights again', () => {
  const f = { i: 1, t: ORC, dead: false, a: 0, target: null, marksSent: true, sent: null, maxSent: true, entity: { health: 10, maxHealth: 10 }, ai: { feet: [0, 0, 0], yaw: 0, moving: false, isHostile: false } };
  const fake = { loot: null };
  const calm = RoomFoes.prototype._record.call(fake, f, 0, false);
  assert.equal(calm.pc, 1);
  assert.equal(calm.g, '');
  f.ai.isHostile = true;
  const woken = RoomFoes.prototype._record.call(fake, f, 0, false);
  assert.ok(woken, 'a change of calm is sent');
  assert.equal(woken.pc, undefined);
  const puppet = { ai: { isHostile: true } };
  calmPuppet(puppet, calm, GS_FOE_OWNER);
  assert.equal(puppet.ai.isHostile, false);
  calmPuppet(puppet, { i: 1 }, GS_FOE_OWNER);
  assert.equal(puppet.ai.isHostile, true);
  const passive = { ai: { isHostile: false } };
  calmPuppet(passive, { i: 0 }, GS_FOE_OWNER);
  assert.equal(passive.ai.isHostile, false, 'a puppet the stream never calmed keeps its own word');
});

test('tongue: the page\'s calm frame and its hand on the wire are read strictly', () => {
  assert.equal(readGsCalm({ i: 2, m: ORC, s: GS_SKILL_IDS }), null);
  assert.equal(readGsCalm({ i: 2, m: -1, s: SKILLS.Orcish }), null);
  assert.equal(readGsCalm({ i: 2, m: ORC }), null);
  assert.deepEqual(readGsCalm({ i: 2, m: ORC, s: SKILLS.Orcish, xs: 1 }), { i: 2, m: ORC, s: SKILLS.Orcish, xs: true });
  assert.equal(GS_SKILL_IDS, SKILL_COUNT);
  const base = { f: [], p: [0, 0, 0] };
  assert.equal(readInputBatch(base).sheathed, false);
  assert.equal(readInputBatch({ ...base, h: 1 }).sheathed, true);
  assert.equal(readInputBatch({ ...base, h: 0 }).sheathed, false);
  assert.equal(readInputBatch({ ...base, h: 2 }), null);
  assert.equal(readInputBatch({ ...base, h: true }), null);
});

test('tongue: the shadow keeps the hand its last batch said, and the server tracks a self cast of Comprehend Languages', () => {
  const quad = (x0, z0, x1, z1, y) => [x0, y, z0, x1, y, z0, x1, y, z1, x0, y, z0, x1, y, z1, x0, y, z1];
  const collider = colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'floor', tris: quad(-60, -60, 60, 60, 0) }] });
  const shadow = new MovementShadow({ level: { collider }, stats: { speed: 50, running: 30, swimming: 30 }, report: () => {} });
  const client = new PlayerMotor(collider, { speed: 50, running: 30, swimming: 30 });
  client.spawn(0, 0, 0);
  shadow.push(readInputBatch({ f: [], p: [...client.pos], anchor: true, h: 1 }));
  shadow.step(50);
  assert.equal(shadow.sheathed, true);
  shadow.push(readInputBatch({ f: [], p: [...client.pos] }));
  shadow.step(100);
  assert.equal(shadow.sheathed, false);
  const spells = new RoomSpells({ key: ROOM, nowMs: 0, log: () => {} });
  const { seat } = seatAt();
  const comprehend = { type: 44, subType: 255, durationBase: 5, durationMod: 0, durationPerLevel: 1, chanceBase: 40, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 0, magnitudeBaseHigh: 0, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 };
  const s = spells._seat(seat, 0);
  spells._self(seat, s, { effects: [comprehend] }, 1, 0);
  assert.equal(spells.tongueChance(seat, 1000), 40);
  assert.equal(spells.tongueChance(seat, 1e9), 0, 'its rounds run out');
  seat.sheet.activeEffects = [{ kind: 'comprehendLanguages', chance: 55, roundsRemaining: 3 }];
  seat.sheet.spells = [{ effects: [{ ...comprehend, chanceBase: 55 }] }];
  assert.equal(spells.tongueChance(seat, 1e9), 55, 'one the record saved, for the rounds it had left');
  assert.equal(spells.tongueChance(seat, 1e9 + 1e6), 0);
});

test('seat events: the new counts go home in the use event like the rest', () => {
  const got = [];
  const seat = { account: 'acct-cy', ci: CI, sheet: stockSheet(), sheetFrom: 'record', nonce: '00000000000000cc', shadow: { motor: { pos: [0, 0, -3] } } };
  openSeatEvents(seat, (ev) => got.push(ev));
  tallyBackstab(seat, seatBehind(seat, foeAt()), foeAt(), 0);
  sendUses(seat, 0, true);
  assert.deepEqual(got.map(({ m: _m, ...ev }) => ev), [{ ci: CI, k: 'use', u: { [SKILLS.Backstabbing]: 1 }, w: { [SKILLS.Backstabbing]: [0, 0] }, n: '00000000000000cc' }]);
});

const LONG_BOW = 130; // the Long Bow's weapon template
/** A real Orc at the origin facing +z, at `level`: a challenge to a skill past 100 from level 16 up. */
function orcAt(level = 40) {
  const entity = makeEnemyEntity(ORC, ENEMY_BASICS[ORC], null, 10, () => 0.5);
  entity.level = level;
  const ai = { yaw: 0, feet: [0, 0, 0], isHostile: true, inSight: false, _dist: 1, centreOffset: 0.9, height: 1.8, spawnDistanceType: 0, playerInside: true, collider: { raycast: () => 0.1 }, update() {} };
  return { i: 0, t: ORC, entity, ai, attack: { update() {}, swingSeq: 0, firedRanged: false }, swings: 0, trail: new Float64Array(TRAIL_TICKS * 3), trailN: 0, scope: null, target: null, by: null, byMs: -Infinity, banks: new WeakMap(), dead: false };
}
/** The server's own room code on foe `f`, with what a level's files would build stood in by hand. */
function roomOf(f, over = {}) {
  return Object.assign(
    Object.create(RoomFoes.prototype),
    {
      key: ROOM,
      foes: [f],
      rest: new Map(),
      seats: new WeakMap(),
      rolls: () => 0.5,
      nowMs: 1000,
      lastMs: null,
      keptDead: false,
      reaches: () => true,
      vitals: { pending: new Map(), out: () => false, spent() {}, harm() {} },
      spells: { book: null, strikeSpell() {}, step() {}, decide() {}, tongueChance: () => 0 },
      shots: { step() {} },
      wounds: new SeatWounds(),
      level: { collider: { raycast: () => Infinity } },
      log() {},
      _land: (_f, _s, dmg) => dmg,
      _respawn() {},
      _unscope() {},
      _animate() {},
      wallMs: () => 1_800_000_000_000,
    },
    over,
  );
}
/** An anchored seat at `pos`, every skill 30 but those `skills` names, mastered as `mastered` says. */
function bodySeat(pos, skills = {}, mastered = [], account = 'acct-ann') {
  const sheet = stockSheet();
  sheet.skills = new Array(SKILL_COUNT).fill(30);
  for (const [id, v] of Object.entries(skills)) sheet.skills[id] = v;
  sheet.masteredSkills = [...mastered];
  const { seat } = seatAt(pos, { sheet, account });
  seat.shadow.anchored = true;
  return seat;
}

test('backstab through the room\'s own paths: a melee blow it took and an arrow it landed from behind count Backstabbing, from the front nothing', () => {
  const f = orcAt();
  const room = roomOf(f);
  const behind = bodySeat([0, 0, -1.5]);
  const front = bodySeat([0, 0, 1.5], {}, [], 'acct-ben');
  assert.ok(Number.isFinite(room.hit(behind, { i: 0, kind: 'melee', dmg: 0 }, 1000)));
  assert.ok(Number.isFinite(room.hit(front, { i: 0, kind: 'melee', dmg: 0 }, 1000)));
  assert.equal(used(behind, SKILLS.Backstabbing), 1);
  assert.equal(used(front, SKILLS.Backstabbing), 0);
  assert.equal(used(behind, SKILLS.HandToHand), 1, 'and the blow itself');
  const shots = new RoomShots(room);
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  for (const seat of [behind, front]) shots._shotHit({ data: { seat, weapon: bow, fast: false, pull: 1, off: false, summoned: false, drawMs: 500, technique: null, strikes: false } }, 'foe', f);
  assert.equal(used(behind, SKILLS.Backstabbing), 2, 'an arrow in the back');
  assert.equal(used(front, SKILLS.Backstabbing), 0);
});

test('past 100 through the room\'s own paths: the foe is noted before a blow is counted and after a dodge is, as the page\'s roll notes it, and a spell either way notes it', () => {
  const T = 1000;
  const f = orcAt(40);
  const room = roomOf(f);
  const master = bodySeat([0, 0, 1.5], { [SKILLS.HandToHand]: 110 }, [SKILLS.HandToHand]);
  const page = pagePlayer({ [SKILLS.HandToHand]: 110 }, [SKILLS.HandToHand]);
  room.hit(master, { i: 0, kind: 'melee', dmg: 0 }, T);
  noteSkillChallenge(page, f.entity, T);
  at(T, () => tallySkill(page, SKILLS.HandToHand, 1));
  assert.ok(used(master, SKILLS.HandToHand) >= 1, 'the first blow at a challenging foe teaches');
  assert.equal(used(master, SKILLS.HandToHand), page.skillUses[SKILLS.HandToHand], 'as the page counts it');
  const dodger = bodySeat([0, 0, 1], { [SKILLS.Dodging]: 110 }, [SKILLS.Dodging], 'acct-cy');
  const pd = pagePlayer({ [SKILLS.Dodging]: 110 }, [SKILLS.Dodging]);
  f.ai.inSight = true;
  for (const t of [T, T + 500]) {
    assert.equal(room.blow(f, dodger, t).far, undefined, 'a blow in reach');
    at(t, () => tallySkill(pd, SKILLS.Dodging, 1));
    noteSkillChallenge(pd, f.entity, t);
    if (t === T) assert.equal(used(dodger, SKILLS.Dodging), 0, 'the page counts a dodge before its roll notes the foe');
  }
  assert.ok(used(dodger, SKILLS.Dodging) >= 1, 'the foe noted, the next blow teaches');
  assert.equal(used(dodger, SKILLS.Dodging), pd.skillUses[SKILLS.Dodging], 'as the page counts it');
  const spells = new RoomSpells({ key: ROOM, nowMs: T, log: () => {}, rolls: () => 0.5, vitals: { out: () => true } });
  const caster = bodySeat([0, 0, 5], {}, [], 'acct-dee');
  spells._strike(f, caster, { effects: [], index: 1 }, 1);
  assert.equal(caster.events.tally._skillChallenge?.at, T, 'a spell the seat landed on a foe');
  const struck = bodySeat([0, 0, 5], {}, [], 'acct-eve');
  spells._harm(struck, f, { effects: [], index: 1 });
  assert.equal(struck.events.tally._skillChallenge?.at, T, 'a foe\'s spell on the seat');
  const shots = new RoomShots(room);
  const archer = bodySeat([0, 0, 5], {}, [], 'acct-fay');
  shots._shotHit({ data: { seat: archer, weapon: createWeapon(LONG_BOW, 0, () => 0.5), fast: false, pull: 1, off: false, summoned: false, drawMs: 500, technique: null, strikes: false } }, 'foe', f);
  assert.equal(archer.events.tally._skillChallenge?.at, room.nowMs, 'an arrow the seat landed on a foe');
  const shot = bodySeat([0, 0, 5], {}, [], 'acct-gus');
  shots._shaftHit({ data: { foe: f, seat: shot, weapon: null, aimed: false } }, 'seat', shot);
  assert.equal(shot.events.tally._skillChallenge?.at, room.nowMs, "a foe's arrow on the seat");
});

test('senses through the room\'s own step: the seat a foe hunts trains Stealth once a game minute of the realm\'s clock, and its first sight rolls the language once', () => {
  const f = orcAt(12);
  f.ai.update = function (_dt, feet, senses) {
    this.aimed = this.seatHeight;
    this._dist = Math.hypot(feet[0] - this.feet[0], feet[1] - this.feet[1], feet[2] - this.feet[2]);
    // the brain's own Stealth check, with the senses the room hands it for the seat
    this.wouldBeSpawned = true;
    this.detected = this.inSight === true || EnemyAI.prototype._stealthCheck.call(this, senses);
  };
  let wall = 1_800_000_000_000;
  const room = roomOf(f, { wallMs: () => wall });
  const seat = bodySeat([0, 0, 10], { [SKILLS.Orcish]: 30, [SKILLS.Stealth]: 100 });
  seat.shadow.motor.height = 0.9;
  const players = new Map([[seat.account, seat]]);
  room.step(1000, players);
  assert.equal(f.ai.aimed, 0.9, "the brain aims at the crouched seat's capsule");
  room.step(1050, players);
  assert.equal(used(seat, SKILLS.Stealth), 1, 'once in the minute');
  wall += 5000;
  room.step(1100, players);
  assert.equal(used(seat, SKILLS.Stealth), 2, 'once in the next');
  f.ai.inSight = true;
  room.step(1150, players);
  room.step(1200, players);
  assert.deepEqual([...f.met], [seat.ci], 'its first sight of the seat');
  assert.equal(used(seat, SKILLS.Orcish), tongueUses(f.ai.isHostile === false, SKILLS.Orcish), 'its language rolled once');
});

test("pupil: an answer that moves no party lays nothing again, and each ask says the pupil state its seat's home took last", async () => {
  const pupil = seatAt([0, 0, 0], { sheet: owing(3) }).seat;
  const mentor = seatAt([20, 0, 0], { sheet: owing(5, 300), account: 'acct-ben', ci: BEN }).seat;
  const players = new Map([
    [pupil.account, pupil],
    [mentor.account, mentor],
  ]);
  const party = new Set(['acct-ann', 'acct-ben']);
  const relay = relayOf(party, true);
  const [pl, owes] = [raisePriceLevel(pupil.sheet), raisePriceLevel(mentor.sheet)];
  mentorSeats(players, relay.ask, 0);
  await settle();
  mentorSeats(players, relay.ask, 1000);
  assert.deepEqual(pupil.events.tally._pupil, { mentor: owes });
  assert.deepEqual(relay.asked[0].map((k) => k.pu), [undefined, undefined], 'no home has taken one yet');
  const laidOn = pupil.events.partners;
  mentorSeats(players, relay.ask, KIN_ASK_MS);
  assert.deepEqual(relay.asked[1].map((k) => k.pu), [[pl, pupilMentorLevel(pl, [owes])], [owes, 0]], 'the state each home took');
  await settle();
  mentorSeats(players, relay.ask, KIN_ASK_MS + 1000);
  assert.equal(pupil.events.partners, laidOn, 'the same party: nothing laid again');
  party.delete('acct-ben');
  mentorSeats(players, relay.ask, 2 * KIN_ASK_MS);
  await settle();
  mentorSeats(players, relay.ask, 2 * KIN_ASK_MS + 1000);
  assert.equal(pupil.events.tally._pupil, null, 'a party left on the hub: laid again');
  assert.equal(mentor.events.kin.has(pupil.account), false, 'on both sides');
});

test('pupil: a home that holds no pupil state has its seat ask at the next step saying none, so the relay tells it again; an answer still out keeps it forgotten', async () => {
  const pupil = seatAt([0, 0, 0], { sheet: owing(3) }).seat;
  const mentor = seatAt([20, 0, 0], { sheet: owing(5, 300), account: 'acct-ben', ci: BEN }).seat;
  const players = new Map([
    [pupil.account, pupil],
    [mentor.account, mentor],
  ]);
  const relay = relayOf(new Set(['acct-ann', 'acct-ben']), true);
  const [pl, owes] = [raisePriceLevel(pupil.sheet), raisePriceLevel(mentor.sheet)];
  const state = [pl, pupilMentorLevel(pl, [owes])];
  const last = () => relay.asked.at(-1).map((k) => [k.s, k.pu]);
  mentorSeats(players, relay.ask, 0);
  await settle();
  assert.deepEqual(pupil.events.pu, state);
  pupilLost(pupil);
  mentorSeats(players, relay.ask, 1000);
  assert.deepEqual(last(), [['acct-ann', undefined]], 'asked at the next step, alone of the room, saying none');
  await settle();
  assert.deepEqual(pupil.events.pu, state, 'the relay told the home again');
  mentorSeats(players, relay.ask, 2000);
  assert.equal(relay.asked.length, 2, 'told: nothing more asked');
  mentorSeats(players, relay.ask, KIN_ASK_MS);
  assert.deepEqual(last(), [['acct-ben', [owes, 0]]]);
  pupilLost(mentor);
  await settle();
  assert.equal(mentor.events.pu, undefined, 'lost while its ask was out: the answer, on the word the ask said, keeps it forgotten');
  mentorSeats(players, relay.ask, KIN_ASK_MS + 500);
  assert.deepEqual(last(), [['acct-ben', undefined]]);
  await settle();
  assert.deepEqual(mentor.events.pu, [owes, 0]);
  players.delete(mentor.account);
  mentorSeats(players, relay.ask, KIN_ASK_MS + 1000);
  await settle();
  assert.deepEqual(pupil.events.pu, [pl, 0], 'its partner gone, the state the home took');
  pupilLost(pupil);
  mentorSeats(players, relay.ask, KIN_ASK_MS + 2000);
  assert.deepEqual(last(), [['acct-ann', undefined]], 'a seat alone asks too');
  await settle();
  const asks = relay.asked.length;
  pupil.events.pu = null;
  pupilLost(pupil);
  mentorSeats(players, relay.ask, KIN_ASK_MS + 3000);
  assert.equal(relay.asked.length, asks, 'a seat whose home took none asks nothing more');
});

test("pupil: a seat back in the room as a new seat is laid again when only its partner's answer names it", async () => {
  const pupil = seatAt([0, 0, 0], { sheet: owing(3) }).seat;
  const mentor = seatAt([20, 0, 0], { sheet: owing(5, 300), account: 'acct-ben', ci: BEN }).seat;
  const players = new Map([
    [pupil.account, pupil],
    [mentor.account, mentor],
  ]);
  const relay = relayOf(new Set(['acct-ann', 'acct-ben']), true);
  mentorSeats(players, relay.ask, 0);
  await settle();
  mentorSeats(players, relay.ask, 1000);
  const back = seatAt([0, 0, 0], { sheet: owing(3) }).seat;
  players.delete(pupil.account);
  players.set(back.account, back);
  mentorSeats(players, relay.ask, KIN_ASK_MS);
  assert.deepEqual(relay.asked.at(-1).map((k) => k.s), ['acct-ben', 'acct-ann'], "the mentor's ask is due as the pupil comes back");
  await settle();
  mentorSeats(players, relay.ask, KIN_ASK_MS + 1000);
  assert.deepEqual(back.events.tally._pupil, { mentor: raisePriceLevel(mentor.sheet) }, "laid on its partner's word");
  const again = seatAt([0, 0, 0], { sheet: owing(3) }).seat;
  players.delete(back.account);
  players.set(again.account, again);
  mentorSeats(players, relay.ask, KIN_ASK_MS + 2000);
  assert.deepEqual(relay.asked.at(-1).map((k) => k.s), ['acct-ann'], 'back again at a step its partner does not ask');
  await settle();
  mentorSeats(players, relay.ask, KIN_ASK_MS + 3000);
  assert.deepEqual(again.events.tally._pupil, { mentor: raisePriceLevel(mentor.sheet) }, 'laid on its own answer');
});
