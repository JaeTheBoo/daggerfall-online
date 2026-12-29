// A dungeon layout's groups mixed over their kin (characters/foeGroups.js), and both builds that stand them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { mixFoeGroups, foeGroupsOf, GROUP_REACH_M, GROUP_RISE_M } from '../../src/characters/foeGroups.js';
import { foeKin } from '../../src/characters/foeKin.js';
import { standLayoutFoes } from '../../src/characters/farFoes.js';
import { DUNGEON_TYPES } from '../../src/formats/mapsFile.js';
import { expandEliteEnemies } from '../../src/characters/dungeonEnemies.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { EnemyAI } from '../../src/characters/enemy/enemyMotor.js';
import { Collider } from '../../src/player/collider.js';
import { getTargets } from '../../src/characters/enemy/enemyTargets.js';
import { wildHallAllows, WILD_HALL_FOES } from '../../src/systems/wild/wildDungeons.js';

const { DaedraLord, Imp, Rat, Harpy } = MOBILE_TYPES;
const OPTIONS = { seed: 4242, level: 20 };
/** A rolled foe of kind `mobileType` at `x` on the floor. */
const foeAt = (mobileType, x, more = {}) => ({
  x,
  y: 0,
  z: 0,
  mobileType,
  fixed: false,
  reaction: 'hostile',
  gender: 'unspecified',
  ...more,
});
const kindsOf = (records) => records.map((record) => record.mobileType);

test('five Daedra Lords in a room become five kinds of the Daedra, the first still a Lord', () => {
  const room = [0, 2, 4, 6, 8].map((x) => foeAt(DaedraLord, x));
  const mixed = mixFoeGroups(room, OPTIONS);
  assert.equal(mixed[0].mobileType, DaedraLord);
  assert.equal(new Set(kindsOf(mixed)).size, 5);
  for (const kind of kindsOf(mixed)) assert.ok(foeKin(DaedraLord, 20).includes(kind), `${kind}`);
});

test('an Elite dungeon\'s three at a marker are three kinds, at the places the copies were given', () => {
  const stood = expandEliteEnemies([foeAt(Harpy, 0), foeAt(Rat, 100)], { copies: 3 });
  const mixed = mixFoeGroups(stood, OPTIONS);
  assert.equal(new Set(kindsOf(mixed.slice(0, 3))).size, 3);
  assert.equal(new Set(kindsOf(mixed.slice(3))).size, 3);
  assert.deepEqual(
    mixed.map(({ x, y, z, elite, eliteCopy }) => ({ x, y, z, elite, eliteCopy })),
    stood.map(({ x, y, z, elite, eliteCopy }) => ({ x, y, z, elite, eliteCopy })),
  );
});

test('every machine mixes one dungeon alike, and another dungeon its own way', () => {
  const room = [0, 2, 4, 6].map((x) => foeAt(DaedraLord, x));
  assert.deepEqual(mixFoeGroups(room, OPTIONS), mixFoeGroups(structuredClone(room), OPTIONS));
  const drawn = new Set(Array.from({ length: 20 }, (_, seed) => String(kindsOf(mixFoeGroups(room, { seed, level: 20 })))));
  assert.ok(drawn.size > 5, `${drawn.size} draws of 20`);
});

test('the records handed in stay as they were', () => {
  const room = [0, 2, 4].map((x) => foeAt(DaedraLord, x));
  const before = structuredClone(room);
  mixFoeGroups(room, OPTIONS);
  assert.deepEqual(room, before);
});

test('a foe alone, a room away or a storey up is no group and keeps its kind', () => {
  const apart = [
    foeAt(DaedraLord, 0),
    foeAt(DaedraLord, GROUP_REACH_M + 0.1),
    foeAt(DaedraLord, 0, { y: GROUP_RISE_M + 0.1 }),
    foeAt(Rat, 1),
  ];
  assert.deepEqual(foeGroupsOf(apart).length, 4);
  assert.deepEqual(mixFoeGroups(apart, OPTIONS), apart);
  assert.equal(foeGroupsOf([foeAt(Rat, 0), foeAt(Rat, GROUP_REACH_M, { y: GROUP_RISE_M })]).length, 1, 'at the reach is by it');
});

test('a foe the block\'s maker placed keeps its kind; its Elite copies and the rolled foes by it are mixed', () => {
  const placed = foeAt(DaedraLord, 0, { fixed: true });
  const both = [placed, foeAt(DaedraLord, 2, { fixed: true })];
  assert.deepEqual(mixFoeGroups(both, OPTIONS), both);
  const mixed = mixFoeGroups([placed, foeAt(DaedraLord, 2)], OPTIONS);
  assert.equal(mixed[0].mobileType, DaedraLord);
  assert.notEqual(mixed[1].mobileType, DaedraLord);
  assert.equal(new Set(kindsOf(mixFoeGroups(expandEliteEnemies([placed], { copies: 3 }), OPTIONS))).size, 3);
});

test('swimmers in one pool are mixed with swimmers alone', () => {
  const pool = [0, 1, 2].map((x) => foeAt(MOBILE_TYPES.Dreugh, x));
  const { Dreugh, Slaughterfish, Lamia } = MOBILE_TYPES;
  assert.deepEqual(new Set(kindsOf(mixFoeGroups(pool, OPTIONS))), new Set([Dreugh, Slaughterfish, Lamia]));
});

test('passive foes are left as they were placed', () => {
  const quiet = [0, 1, 2].map((x) => foeAt(DaedraLord, x, { reaction: 'passive' }));
  assert.deepEqual(mixFoeGroups(quiet, OPTIONS), quiet);
});

test('a new kind drops the marker\'s gender', () => {
  const knights = [0, 1, 2].map((x) => foeAt(145, x, { gender: 'female' }));
  const mixed = mixFoeGroups(knights, OPTIONS);
  assert.deepEqual(
    mixed.map((record) => record.gender),
    ['female', 'unspecified', 'unspecified'],
  );
});

test('a Cyrodiil hall mixes its tier\'s own foes alone', () => {
  assert.equal(wildHallAllows(0), null);
  assert.equal(wildHallAllows(undefined), null);
  const heart = wildHallAllows(4);
  assert.ok(!heart(Imp), 'no low tier');
  assert.ok(heart(145), 'a human class');
  const room = [0, 1, 2, 3, 4, 5, 6].map((x) => foeAt(DaedraLord, x));
  for (const kind of kindsOf(mixFoeGroups(room, { ...OPTIONS, level: 50, allows: heart }))) assert.ok(WILD_HALL_FOES[4].includes(kind), `${kind}`);
});

test('a group whose family spans teams keeps its truce, by the name its records carry', () => {
  const [lord, imp] = mixFoeGroups([foeAt(DaedraLord, 0), foeAt(DaedraLord, 2)], { ...OPTIONS, allows: (id) => id === Imp });
  assert.equal(imp.mobileType, Imp);
  assert.equal(lord.kinGroup, imp.kinGroup);
  const body = (team, campId, x) => ({
    entity: { team, mobileTeam: team, campId },
    ai: Object.assign(new EnemyAI(new Collider(), [x, 0, 0], 0, { liveSpeed: 50, height: 1.8, centreOffset: 0.9 }), { wouldBeSpawned: true }),
  });
  const hunts = (campId) => {
    const self = body('Daedra', lord.kinGroup, 0),
      other = body('Magic', campId, 2);
    return getTargets(self, [self, other], [500, 0, 0], { infighting: true }).target === other;
  };
  assert.equal(hunts('kin:another'), true, 'an Imp of another group is its foe');
  assert.equal(hunts(imp.kinGroup), false, 'one of its own is not');
});

test('both builds mix after an Elite\'s copies stand, before the far foes stand, before the marks are picked and before the packs grow', () => {
  const page = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  const steps = ['expandEliteEnemies(_layoutEnemies', 'standLayoutFoes(_stoodEnemies', 'markDungeonChampions(enemies', 'pickDungeonElites(enemies', 'standDungeonPacks(enemies'];
  const [copies, stand, marks, elites, packs] = steps.map((text) => page.indexOf(text));
  assert.ok(copies > 0 && copies < stand && stand < marks && marks < elites && elites < packs);
  assert.match(page, /if \(e\?\.kinGroup && entity\) entity\.campId = e\.kinGroup;/);
  const server = readFileSync(new URL('../../game-server/src/foes.js', import.meta.url), 'utf8');
  const serverSteps = ['standElite(stood', 'standLayoutFoes(stood', 'this.loot.mark(own, far)', 'standRoomPacks(own'];
  const [serverCopies, serverStand, serverMarks, serverPacks] = serverSteps.map((text) => server.indexOf(text));
  assert.ok(serverCopies > 0 && serverCopies < serverStand && serverStand < serverMarks && serverMarks < serverPacks);
  // the one step both take: the mix first, so a far foe never leads a group of its own kind
  const room = [foeAt(DaedraLord, 0), foeAt(DaedraLord, 2), foeAt(DaedraLord, 4)];
  const terms = { strong: 0, high: 0, championPerMille: 70, elites: 0 };
  assert.deepEqual(standLayoutFoes(room, { ...OPTIONS, terms, dungeonType: DUNGEON_TYPES.Coven }), mixFoeGroups(room, OPTIONS));
});
