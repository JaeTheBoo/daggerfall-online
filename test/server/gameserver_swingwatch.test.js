// The game server's swing watch (game-server/src/swingWatch.js): each blow's time held against its own character's
// swing, read from the character's record with the page's own law, and logged where it came sooner. The page's side of
// every test is its own weapon swinging a held button; the last tests land blows through a real room and need the game
// files.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { heldHits, unevenFrames, wandering, weaponOf } from '../heldSwings.mjs';
import { getMeleeWeaponAnimTime, MELEE_NUM_FRAMES, SWING_FLOOR_S } from '../../src/characters/weaponStates.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { SWING_PAIR_FLOOR_S } from '../../src/net/refereeUses.js';
import { readGsHit } from '../../src/net/gsWire.js';
import { hitHand } from '../../src/net/gsHand.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { equipItem, equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { applyRarity, legendaryById } from '../../src/systems/loot/lootRarity.js';
import { LYCANTHROPE_STAT_MOD } from '../../src/systems/lycanthropy.js';
import { chooseMartialPath, MARTIAL_BY_ID, MARTIAL_NUMBERS } from '../../src/systems/martialPaths.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { liveStat } from '../../src/systems/statMods.js';
import { vampireStatAmount } from '../../src/systems/vampirism.js';
import { readGsLine } from '../../tools/lib/gsJournal.mjs';
import { stockSheet, restoredSheet } from '../../game-server/src/character.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { seatLeave } from '../../game-server/src/seats.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { wearRenown } from '../../game-server/src/seatLayer.js';
import {
  SWING_WATCH_LINE, SWING_LEAST_S, SWING_EARLY_SHARE, QUICK_TOLD_MS,
  ownSwing, leastSwingSeconds, watchSwing, noteSwingKill, swingWatchEnded,
} from '../../game-server/src/swingWatch.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const { LongBlade, ShortBlade, Axe, BluntWeapon, Archery, HandToHand } = SKILLS;
const STATS = { strength: 70, intelligence: 50, willpower: 50, agility: 60, endurance: 60, personality: 50, speed: 60, luck: 50 };
const career = buildCustomCareer({
  name: 'Fighter', hp: 12, stats: STATS,
  skills: [LongBlade, ShortBlade, Axe, BluntWeapon, Archery, HandToHand, SKILLS.Dodging, SKILLS.CriticalStrike, SKILLS.Running, SKILLS.Jumping, SKILLS.Climbing, SKILLS.Swimming],
});
const NOW = 100_000;
const FPS = 60;

const blade = (name, uid = name) => Object.assign(createWeapon(WEAPONS[name], 0, () => 0.5), { uid: uid.padEnd(16, '0').slice(0, 16) });

/** A page's own character, level 20 and online, with these weapons in its hands and this path walked. */
function character({ right = null, left = null, path = null, speed = 60, strength = 70, worn = [] } = {}) {
  const player = structuredClone(playerEntity);
  createCharacter(player, career, -1, { rolls: () => 0.5 });
  Object.assign(player, { _online: true, level: 20, activeEffects: [], health: 200, maxHealth: 200, fatigue: 0, items: [], equip: undefined });
  Object.assign(player.stats, { speed, strength });
  if (path) {
    for (const skill of MARTIAL_BY_ID[path].skills) {
      player.skills[skill] = 100;
      assert.ok(masterSkill(player, skill).ok);
    }
    assert.ok(chooseMartialPath(player, path).ok);
  }
  for (const [item, slot] of [[right, EQUIP_SLOTS.RightHand], [left, EQUIP_SLOTS.LeftHand], ...worn.map((piece) => [piece])]) {
    if (!item) continue;
    player.items.push(item);
    equipItem(player, item, slot);
  }
  computeEntityMods(player);
  return player;
}

/** A seat on the record the server reads of `player`, at its token's Renown, and the lines its room logs. */
function seated(player, { renown = 1 } = {}) {
  const sheet = restoredSheet(JSON.parse(JSON.stringify(snapshotPlayer(player))));
  wearRenown(sheet, renown);
  const lines = [];
  const room = { key: 'dungeon:1', log: (line) => lines.push(line) };
  const seat = { ci: 'r0123456789abcdef0123', name: 'Tester', renown, sheet, sheetFrom: 'record', vitals: { hp: 200, max: 200 } };
  const table = equipTableOf(sheet);
  const said = (kind) => lines.filter((line) => line.startsWith(SWING_WATCH_LINE)).map((line) => JSON.parse(line.slice(SWING_WATCH_LINE.length))).filter((line) => line.kind === kind);
  return { seat, room, said, right: table[EQUIP_SLOTS.RightHand] ?? null, left: table[EQUIP_SLOTS.LeftHand] ?? null };
}

/** The seconds a swing takes on the page of `player`, by its own weapon's read of the law. */
const pageSeconds = (player) => MELEE_NUM_FRAMES.StrikeDown * getMeleeWeaponAnimTime(liveStat(player, 'speed'), weaponOf(player).animCtx());

/** Two numbers of seconds the same but for a float's rounding. */
const sameSeconds = (one, other, why) => assert.ok(Math.abs(one - other) < 1e-9, `${why}: ${one} against ${other}`);

/** Blows at one foe, `apartMs` between two, from `from`. */
function blows(room, seat, weapon, { count, apartMs, from = NOW, foe = {} }) {
  for (let k = 0; k < count; k++) watchSwing(room, seat, foe, { weapon }, from + k * apartMs);
}

test('swing watch: the server times a swing from the record as the page times it, whatever the weapon and the Speed', () => {
  for (const name of ['Dagger', 'Longsword', 'Claymore', 'Warhammer', 'Staff', 'War_Axe']) {
    for (const speed of [40, 100, 260]) {
      const player = character({ right: blade(name), speed });
      const { seat, right } = seated(player);
      const own = ownSwing(seat, right, NOW);
      sameSeconds(own.seconds, pageSeconds(player), `${name} at Speed ${speed}`);
      assert.deepEqual([own.pair, own.speed, own.strength, own.windows], [false, liveStat(player, 'speed'), 70, {}]);
    }
  }
  const bare = character();
  sameSeconds(ownSwing(seated(bare).seat, null, NOW).seconds, pageSeconds(bare), 'a bare hand');
});

test('swing watch: a held button is never too quick, one weapon or a pair, its blows bunched and stretched on their way', () => {
  const hands = [
    { right: blade('Dagger') }, { right: blade('Claymore') }, { right: blade('Dagger', 'one'), left: blade('Dagger', 'two') },
    { right: blade('Longsword'), left: blade('Dagger') }, { right: blade('Dagger'), left: blade('Battle_Axe') },
  ];
  for (const held of hands) {
    for (const speed of [60, 300]) {
      const player = character({ ...held, speed });
      const { seat, room, said, right, left } = seated(player);
      const weapon = weaponOf(player);
      const late = wandering();
      const foe = {};
      let heard = 0;
      let struck = 0;
      heldHits(weapon, unevenFrames(FPS), 120, (time) => {
        heard = Math.max(heard, NOW + time * 1000 + 120 * late());
        watchSwing(room, seat, foe, { weapon: weapon.activeHand === 'R' ? right : left }, heard);
        struck++;
      });
      swingWatchEnded(room, seat);
      const names = [held.right, held.left].filter(Boolean).map((item) => item.name).join(' and ');
      assert.ok(struck > 90, `${names} at Speed ${speed}: ${struck} hits`);
      assert.deepEqual(said('quick'), [], `${names} at Speed ${speed}`);
      const [visit] = said('visit');
      assert.deepEqual([visit.judged, visit.quick, visit.untimed], [struck, 0, 0], `${names} at Speed ${speed}`);
    }
  }
});

test('swing watch: a stream past the slack is found, told once in ten seconds with what the time was read from, and counted at the leave', () => {
  const { seat, room, said, right } = seated(character({ right: blade('Longsword') }));
  const { seconds } = ownSwing(seat, right, NOW);
  const apartMs = seconds * 1000 * 0.75;
  const count = Math.ceil((4 * QUICK_TOLD_MS) / apartMs);
  const foe = {};
  const toldAt = [];
  for (let at = NOW; at < NOW + count * apartMs - 1; at += apartMs) {
    watchSwing(room, seat, foe, { weapon: right }, at);
    if (said('quick').length > toldAt.length) toldAt.push(at);
  }
  assert.ok(toldAt.length >= 3, `${toldAt.length} lines in forty seconds`);
  for (let k = 1; k < toldAt.length; k++) assert.ok(toldAt[k] - toldAt[k - 1] >= QUICK_TOLD_MS, `line ${k}`);
  const [first, second] = said('quick');
  assert.ok(second.count > first.count + 1, 'a line carries the count so far');
  assert.deepEqual(
    { ...first, count: 0, blows: 0, apartSeconds: 0 },
    {
      kind: 'quick', room: 'dungeon:1', id: seat.ci, name: 'Tester', count: 0, weapon: 'Longsword', technique: null, pair: false,
      ownSeconds: Math.round(seconds * 1000) / 1000, leastSeconds: Math.round(leastSwingSeconds(seconds) * 1000) / 1000,
      apartSeconds: 0, blows: 0, speed: 60, strength: 70, quickerPct: 0, windows: {}, path: null,
    },
  );
  assert.equal(first.count, 1);
  assert.ok(Math.abs(first.apartSeconds - apartMs / 1000) < 0.002, `the blows' own time apart: ${first.apartSeconds}`);
  assert.ok(first.blows >= 2, 'over more than one gap');
  swingWatchEnded(room, seat);
  const [visit] = said('visit');
  assert.equal(visit.judged, count);
  assert.ok(visit.quick > 5 && visit.quick < count, `${visit.quick} of ${count}`);
  assert.equal(visit.shortestOwnSeconds, first.ownSeconds);
  swingWatchEnded(room, seat);
  assert.equal(said('visit').length, 1, 'a leave told twice writes one line');
  assert.equal(readGsLine(SWING_WATCH_LINE + JSON.stringify(visit)).what, 'swingWatch', 'the journal digest knows the line');
});

test('swing watch: a tenth sooner than its own swing is let by, a blow at two foes is two banks, and no rule goes under 0.18 s', () => {
  const { seat, room, said, right } = seated(character({ right: blade('Longsword') }));
  const { seconds } = ownSwing(seat, right, NOW);
  blows(room, seat, right, { count: 200, apartMs: seconds * 1000 * (1 - SWING_EARLY_SHARE + 0.005) });
  for (let k = 0; k < 40; k++) for (const foe of [seat, room]) watchSwing(room, seat, foe, { weapon: right }, NOW * 10 + k * seconds * 1000);
  assert.deepEqual(said('quick'), []);
  assert.equal(SWING_LEAST_S, 0.18);
  assert.ok(Math.abs(leastSwingSeconds(1) - 0.9) < 1e-9);
  assert.equal(leastSwingSeconds(0.19), 0.18);
});

test('swing watch: a pair\'s flurry has the pair\'s time', () => {
  const player = character({ right: blade('Dagger', 'one'), left: blade('Dagger', 'two') });
  const { seat, right, left } = seated(player);
  for (const weapon of [right, left]) {
    const own = ownSwing(seat, weapon, NOW);
    assert.equal(own.pair, true);
    sameSeconds(own.seconds, (pageSeconds(player) * SWING_PAIR_FLOOR_S) / SWING_FLOOR_S, 'the flurry');
  }
  const mixed = seated(character({ right: blade('Longsword'), left: blade('Dagger', 'one') }));
  sameSeconds(ownSwing(mixed.seat, mixed.left, NOW).seconds, ownSwing(seat, right, NOW).seconds, 'the off hand\'s dagger beside a longsword');
  assert.ok(ownSwing(mixed.seat, mixed.right, NOW).seconds > ownSwing(mixed.seat, mixed.left, NOW).seconds, 'and the longsword its own');
});

test('swing watch: a Warblade\'s kill quickens its swings for War Rhythm\'s time, and no other path\'s does', () => {
  const { pct, seconds } = MARTIAL_NUMBERS.warRhythm;
  const { seat, room, right } = seated(character({ right: blade('Longsword'), path: 'warblade' }));
  const before = ownSwing(seat, right, NOW).seconds;
  noteSwingKill(room, seat, NOW);
  const during = ownSwing(seat, right, NOW + seconds * 1000 - 1);
  assert.deepEqual(during.windows, { warRhythm: pct });
  sameSeconds(during.seconds, before / (1 + pct / 100), 'in the window');
  sameSeconds(ownSwing(seat, right, NOW + seconds * 1000).seconds, before, 'past it');
  const other = seated(character({ right: blade('Longsword'), path: 'bladedancer' }));
  noteSwingKill(other.room, other.seat, NOW);
  assert.deepEqual(ownSwing(other.seat, other.right, NOW + 1).windows, {});
});

test('swing watch: a Bladedancer\'s Cyclone quickens the blow that lands it and those after it, for its time', () => {
  const { pace, seconds } = MARTIAL_NUMBERS.cyclone;
  const { seat, room, right } = seated(character({ right: blade('Longsword'), path: 'bladedancer' }));
  const before = ownSwing(seat, right, NOW).seconds;
  watchSwing(room, seat, {}, { weapon: right, technique: 'whirlwind' }, NOW);
  assert.deepEqual(ownSwing(seat, right, NOW).windows, {}, 'another technique opens no window');
  watchSwing(room, seat, {}, { weapon: right, technique: 'cyclone' }, NOW);
  const during = ownSwing(seat, right, NOW);
  assert.deepEqual(during.windows, { cyclone: pace });
  sameSeconds(during.seconds, before / (1 + pace / 100), 'in the window');
  assert.deepEqual(ownSwing(seat, right, NOW + seconds * 1000).windows, {});
});

test('swing watch: Frenzy is read off the health the server counts, not the record\'s', () => {
  const { below, pace } = MARTIAL_NUMBERS.frenzy;
  const { seat, right } = seated(character({ right: blade('Battle_Axe'), path: 'berserker' }));
  assert.ok(seat.sheet.health >= seat.sheet.maxHealth, 'the record was read at full health');
  const whole = ownSwing(seat, right, NOW);
  seat.vitals.hp = seat.vitals.max * below - 1;
  const hurt = ownSwing(seat, right, NOW);
  assert.equal(hurt.quickerPct - whole.quickerPct, pace);
  assert.ok(hurt.seconds < whole.seconds);
  assert.ok(seat.sheet.health >= seat.sheet.maxHealth, 'and the sheet is left as it was');
});

test('swing watch: a kill in the Courier\'s Treads gives their Speed, a round longer than they say', () => {
  const treads = applyRarity(mintCondition(setItemFields({ group: 'Armor', templateIndex: 108, material: ARMOR_MATERIAL.Ebony })), 'legendary', () => 0, [legendaryById('wayrest-treads')]);
  const { seat, room, right } = seated(character({ right: blade('Longsword'), worn: [treads] }));
  const before = ownSwing(seat, right, NOW);
  noteSwingKill(room, seat, NOW);
  assert.equal(ownSwing(seat, right, NOW + 3 * ROUND_MS - 1).speed, before.speed + 20);
  assert.equal(ownSwing(seat, right, NOW + 3 * ROUND_MS).speed, before.speed);
  const plain = seated(character({ right: blade('Longsword') }));
  noteSwingKill(plain.room, plain.seat, NOW);
  assert.equal(ownSwing(plain.seat, plain.right, NOW + 1).speed, 60, 'a kill in plain boots gives none');
});

test('swing watch: a curse is taken at its best where its page changes before the record does', () => {
  const player = character({ right: blade('Longsword') });
  const cursed = (racial, statMods) => {
    const { seat, right } = seated(player);
    seat.sheet.activeEffects = [{ kind: 'racialOverride', racial, clan: 0, isTransformed: false, statMods, skillMods: {} }];
    computeEntityMods(seat.sheet);
    return { armed: ownSwing(seat, right, NOW), bare: ownSwing(seat, null, NOW) };
  };
  const wolf = cursed('lycanthropy', {});
  const beast = cursed('lycanthropy', { speed: LYCANTHROPE_STAT_MOD, strength: LYCANTHROPE_STAT_MOD });
  assert.deepEqual([wolf.armed.speed, wolf.armed.strength], [60, 70], 'the beast strikes with nothing but a bare hand');
  assert.equal(beast.bare.speed, 60 + LYCANTHROPE_STAT_MOD, 'what the sheet already holds is not added twice');
  assert.deepEqual([wolf.bare.speed, wolf.bare.strength], [beast.bare.speed, beast.bare.strength], 'a record read in the other form gives the same');
  const given = vampireStatAmount(player, 'speed');
  assert.ok(given > 0);
  const sunlit = cursed('vampirism', {});
  const night = cursed('vampirism', { speed: given, strength: given });
  assert.equal(sunlit.armed.speed, night.armed.speed, 'a vampire read in the sun, its page past dusk');
  assert.ok(sunlit.armed.speed > 60);
});

test('swing watch: a set\'s awake Speed counts at the seat\'s Renown', () => {
  const pieces = [107, 106].map((templateIndex) => Object.assign(mintCondition({ group: 'Armor', templateIndex, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { sigil: { set: 'eltheric', party: 1, xp: 0 }, isIdentified: true }));
  const wearer = character({ right: blade('Longsword'), worn: pieces });
  const { seat, right } = seated(wearer);
  const awake = ownSwing(seat, right, NOW).speed;
  assert.ok(awake > 60, `two pieces of the Tidemail: Speed ${awake}`);
  const asleep = seated(wearer, { renown: null });
  assert.equal(ownSwing(asleep.seat, asleep.right, NOW).speed, 60, 'a seat with no Renown wears no awake set');
});

test('swing watch: a seat on no record is not watched, and a weapon in neither hand is counted apart', () => {
  const stock = seated(character({ right: blade('Longsword') }));
  Object.assign(stock.seat, { sheet: stockSheet(), sheetFrom: 'stock' });
  noteSwingKill(stock.room, stock.seat, NOW);
  blows(stock.room, stock.seat, null, { count: 50, apartMs: 1 });
  swingWatchEnded(stock.room, stock.seat);
  assert.deepEqual([stock.said('quick'), stock.said('visit'), stock.said('fault')], [[], [], []]);

  const { seat, room, said } = seated(character({ right: blade('Longsword') }));
  assert.equal(ownSwing(seat, blade('Dagger', 'packed'), NOW), null);
  blows(room, seat, blade('Dagger', 'packed'), { count: 5, apartMs: 1 });
  swingWatchEnded(room, seat);
  assert.deepEqual(said('visit'), [{ kind: 'visit', room: 'dungeon:1', id: seat.ci, name: 'Tester', judged: 5, quick: 0, untimed: 5, shortestOwnSeconds: null }]);
});

test('swing watch: a fault is logged once and never reaches the blow', () => {
  const { seat, room, said, right } = seated(character({ right: blade('Longsword') }));
  Object.defineProperty(seat, 'vitals', { get: () => { throw new Error('no vitals'); } });
  blows(room, seat, right, { count: 5, apartMs: 1 });
  assert.deepEqual(said('fault').map((line) => line.why), ['no vitals']);
});

/** A floor 40 m square at y 0, with a room's foes stood on it and the first foe 1.5 m from the seat. */
async function fightingRoom(seat) {
  const collider = colliderOfPlace({ v: 1, room: 'dungeon:m131233', buckets: [{ key: 'floor', tris: [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20] }] });
  const lines = [];
  const foes = new RoomFoes({ level: { ...dungeonLevel(loadGameFiles(ARENA2), 'dungeon:m131233'), collider }, rolls: () => 0.5 });
  await foes.stand(5);
  foes.log = (line) => lines.push(line);
  const [foe] = foes.foes;
  foe.ai.feet.splice(0, 3, 1.5, 0, 0);
  Object.assign(foe, { trailN: 0 });
  Object.assign(foe.entity, { health: 1e6, maxHealth: 1e6 });
  Object.assign(seat, { rid: 'seat0001', account: 'seat0001', send: () => 1, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } });
  return { foes, foe, watched: (kind) => lines.filter((line) => line.startsWith(`${SWING_WATCH_LINE}{"kind":"${kind}"`)).map((line) => JSON.parse(line.slice(SWING_WATCH_LINE.length))) };
}

test('swing watch: a room still lands every blow its own floor allows, and logs the ones its character could not swing', { skip }, async () => {
  const { seat, right } = seated(character({ right: blade('Longsword') }));
  const { foes, watched } = await fightingRoom(seat);
  const hit = readGsHit({ t: 'hit', i: 0, kind: 'melee', ...hitHand(right) });
  for (let k = 0; k < 40; k++) assert.notEqual(foes.hit(seat, hit, NOW + k * (SWING_FLOOR_S * 1000 + 1)), null, `blow ${k}`);
  const quick = watched('quick');
  assert.ok(quick.length >= 1, 'a longsword that swings as quick as a dagger');
  assert.deepEqual([quick[0].weapon, quick[0].room], ['Longsword', foes.key]);
  seatLeave({ get: () => ({ foes, players: new Map() }), leave() {} }, seat, NOW, () => {});
  const [visit] = watched('visit');
  assert.equal(visit.judged, 40, 'the seat\'s leave writes its visit');
  assert.ok(visit.quick > quick.length);
});

test('swing watch: a kill the room lands opens the window of the seat that landed it', { skip }, async () => {
  const { seat, right } = seated(character({ right: blade('Longsword'), path: 'warblade' }));
  const { foes, foe } = await fightingRoom(seat);
  foe.entity.health = 1;
  const hit = readGsHit({ t: 'hit', i: 0, kind: 'melee', ...hitHand(right) });
  let at = NOW;
  while (foe.entity.health > 0 && at < NOW + 60_000) foes.hit(seat, hit, (at += 1000));
  assert.equal(foe.entity.health, 0);
  assert.deepEqual(ownSwing(seat, right, at + 1).windows, { warRhythm: MARTIAL_NUMBERS.warRhythm.pct });
});
