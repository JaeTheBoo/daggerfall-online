// @ts-check
// Unquiet foes and champions: a name drawn from the kind and the place (systems/foeLoreNames.js,
// scenes/specialFoeLook.js) and the title every surface calls one by (systems/foeTitle.js); a yellow glow on an Unquiet
// foe alone, while a plain elite keeps "Elite" and its blue and a champion glows blue; and no hard foe (an elite, a
// champion, a foe with a boss's traits, a Greater Giant) takes an instant death at any damage door, while an ordinary
// foe still does.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  loreFoeName,
  loreGivenName,
  regionPlaceName,
  seededMonsterName,
  EXPANSION_KINDS,
  LORE_TITLE_MOST,
} from '../../src/systems/foeLoreNames.js';
import { nameLoreFoe, drawSpecialFoe } from '../../src/scenes/specialFoeLook.js';
import {
  refusesInstantDeath,
  glowsYellow,
  glowsAfterDeath,
  specialFoeGlow,
  markEliteCorpseBatch,
  eliteCorpseSize,
  STAFF_BOSS_GLOW,
} from '../../src/systems/eliteFoes.js';
import { foeTitle } from '../../src/systems/foeTitle.js';
import { revenantGivenName } from '../../src/systems/revenant/revenant.js';
import { hashStr } from '../../src/systems/revenant/revenantFeud.js';
import { setFolkPlace } from '../../src/characters/provinceFolk.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { GENDERS } from '../../src/characters/nameHelper.js';
import { REGION_NAMES, isProvinceRegion } from '../../src/formats/mapsTables.js';
import { getSeed, setSeed } from '../../src/formats/dfRandom.js';
import { DEX_ENEMY_IDS } from '../../src/systems/enemyExpansion/dexIds.js';
import { DEX_TABLE_TEXT } from '../../src/systems/enemyExpansion/dexTableText.js';
import { readCsvTable } from '../../src/systems/enemyExpansion/dexCsv.js';
import { tamrielBiomeAt } from '../../src/world/tamriel/tamrielBiomes.js';
import { setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { RoomFoes } from '../../game-server/src/foes.js';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const SEEDS = Array.from({ length: 40 }, (_, i) => 0x9e3779b9 * (i + 1));
const WAYREST = REGION_NAMES.indexOf('Wayrest');
const SKYRIM = REGION_NAMES.indexOf('Skyrim');
/** The lowest pulse a glow answers, and the highest: an elite's blue lies between them, a yellow one's past STAFF_BOSS_GLOW. */
const PULSE_LOW = 0.55;
const PULSE_HIGH = 1;
/** Every title one kind draws over SEEDS at one place. @param {number} mobileType @param {object} where */
const titlesOf = (mobileType, where) =>
  SEEDS.map((seed) => loreFoeName({ mobileType, female: false, seed, ...where })?.title ?? null);
/** A street foe as a pool holds one, its entity's marks `entity`. @param {number} mobileType @param {object} entity
 *  @param {object} [extra] */
const poolFoe = (mobileType, entity, extra = {}) => ({
  entity: { ...entity },
  mobileType,
  gender: 'male',
  seq: 7,
  ai: { feet: [1, 0, 2] },
  batch: {},
  ...extra,
});
const UNQUIET_ELITE = { eliteFoe: true, unquiet: true };
const CHAMPION = { champion: 'swift' };
const UNQUIET_CHAMPION = { champion: 'swift', unquiet: true };

test('one seed, kind and place draw one name, and the dice stand where they were', () => {
  const where = { region: WAYREST, place: regionPlaceName(WAYREST), home: null, race: 'Breton', bloodline: null };
  const before = getSeed();
  const first = loreFoeName({ mobileType: MOBILE_TYPES.Knight, female: false, seed: 1234, ...where });
  assert.equal(getSeed(), before, 'naming moves nobody\'s dice');
  assert.deepEqual(loreFoeName({ mobileType: MOBILE_TYPES.Knight, female: false, seed: 1234, ...where }), first);
  assert.ok(new Set(titlesOf(MOBILE_TYPES.Knight, where)).size >= 30, 'forty knights are not a handful of names');
  setSeed(before);
});

test('every kind of the game and of the Enemy Expansion is named, in a title the HUD holds', () => {
  const where = { region: WAYREST, place: regionPlaceName(WAYREST), home: null, race: 'Breton', bloodline: 'Lyrezi' };
  const kinds = [...Object.values(MOBILE_TYPES), ...DEX_ENEMY_IDS];
  for (const mobileType of kinds) {
    if (mobileType === MOBILE_TYPES.Horse_Invalid || mobileType === EXPANSION_KINDS.VengefulKingLysandus) {
      assert.equal(loreFoeName({ mobileType, female: false, seed: 5, ...where }), null, `${mobileType} keeps its own`);
      continue;
    }
    for (const seed of SEEDS.slice(0, 8)) {
      const name = loreFoeName({ mobileType, female: seed % 2 === 0, seed, ...where });
      assert.ok(name && name.given.trim() && name.title.includes(name.given), `${mobileType} named (${name?.title})`);
      assert.ok(name.title.length <= LORE_TITLE_MOST, `${name.title} fits`);
      assert.doesNotMatch(name.title, /\{|\}|\bundefined\b|\bnull\b/, `${name.title} has no hole`);
    }
  }
});

test('the Enemy Expansion\'s kinds are its own tables\' ids and names', () => {
  const tableName = new Map();
  for (const file of ['MonsterBase.mdb.csv', 'ClassBase.mdb.csv']) {
    for (const row of readCsvTable(DEX_TABLE_TEXT[file]).rows) tableName.set(Number(row.tokens[0]), row.tokens[1]);
  }
  const plain = (name) => String(name).replace(/[^A-Za-z]/g, '').toLowerCase();
  assert.deepEqual(Object.values(EXPANSION_KINDS).sort((a, b) => a - b), [...DEX_ENEMY_IDS]);
  for (const [kind, id] of Object.entries(EXPANSION_KINDS)) assert.equal(plain(kind), plain(tableName.get(id)), `${id}`);
});

test('a vampire is named by its region\'s bloodline, and a place or bloodline unknown is never said', () => {
  const where = { region: WAYREST, place: 'Wayrest', home: null, race: 'Breton' };
  const bloodied = titlesOf(MOBILE_TYPES.Vampire, { ...where, bloodline: 'Haarvenu' });
  assert.ok(bloodied.some((title) => title?.includes('Haarvenu')), 'the Haarvenu named');
  assert.ok(bloodied.every((title) => !/Lyrezi|Montalion/.test(title ?? '')), 'no other bloodline');
  const nowhere = titlesOf(MOBILE_TYPES.Vampire, { region: -1, place: '', home: null, race: null, bloodline: null });
  assert.ok(nowhere.every((title) => title && !/ of $| of the $|\{/.test(title)), 'no empty "of"');
});

test('a region reads as a title says it: "the" before a land, a coast by its province, a province as itself', () => {
  assert.equal(regionPlaceName(REGION_NAMES.indexOf("Alik'r Desert")), "the Alik'r Desert");
  assert.equal(regionPlaceName(REGION_NAMES.indexOf('Orsinium Area')), 'Orsinium');
  assert.equal(regionPlaceName(REGION_NAMES.indexOf('High Rock sea coast')), 'High Rock');
  assert.equal(regionPlaceName(WAYREST), 'Wayrest');
  assert.equal(regionPlaceName(SKYRIM), 'Skyrim');
  assert.ok(isProvinceRegion(SKYRIM));
  assert.equal(regionPlaceName(-1), '');
});

test('past the Bay an Unquiet foe is named by the land it stands in, through the pool\'s door', (context) => {
  setTamrielTrace(null);
  setTamrielFit(null);
  let reach = null;
  for (let y = -900; y < 1400 && !reach; y += 9) {
    for (let x = -1800; x < 3600 && !reach; x += 9) if (tamrielBiomeAt(x, y)?.key === 'skyrimReach') reach = { x, y };
  }
  assert.ok(reach, 'a pixel of the Reach');
  setFolkPlace(() => reach, () => SKYRIM);
  context.after(() => setFolkPlace(null, null));
  const titles = SEEDS.slice(0, 24).map((seed) => {
    const foe = poolFoe(MOBILE_TYPES.Knight, UNQUIET_ELITE, { seq: seed });
    nameLoreFoe(foe, null);
    return foe.entity.loreName;
  });
  assert.ok(titles.some((title) => title.includes('the Reach')), 'the Reach named');
  assert.ok(titles.every((title) => !title.includes('Skyrim')), 'the land, never the province, where a land stands');
});

test('the pool\'s door names an Unquiet foe and a champion once: only the Unquiet one yellow, the rest blue', () => {
  const marked = poolFoe(MOBILE_TYPES.Orc, UNQUIET_ELITE);
  drawSpecialFoe(marked, 10, 0.5, null);
  assert.ok(marked.batch.eliteGlow >= STAFF_BOSS_GLOW + PULSE_LOW, 'an Unquiet foe glows yellow');
  const named = marked.entity.loreName;
  assert.ok(typeof named === 'string' && named.includes(marked.entity.loreGiven));
  marked.seq = 99;
  nameLoreFoe(marked, null);
  assert.equal(marked.entity.loreName, named, 'named once');

  const champion = poolFoe(MOBILE_TYPES.Orc, CHAMPION);
  drawSpecialFoe(champion, 10, 0.5, null);
  assert.ok(
    champion.batch.eliteGlow >= PULSE_LOW && champion.batch.eliteGlow <= PULSE_HIGH,
    'a champion glows blue, never yellow',
  );
  assert.ok(typeof champion.entity.loreName === 'string' && champion.entity.loreName, 'a champion named');
  const unquietChampion = poolFoe(MOBILE_TYPES.Orc, UNQUIET_CHAMPION);
  drawSpecialFoe(unquietChampion, 10, 0.5, null);
  assert.ok(unquietChampion.batch.eliteGlow >= STAFF_BOSS_GLOW + PULSE_LOW, 'an Unquiet champion glows yellow');

  const elite = poolFoe(MOBILE_TYPES.Orc, { eliteFoe: true });
  drawSpecialFoe(elite, 10, 0.5, null);
  assert.ok(elite.batch.eliteGlow >= PULSE_LOW && elite.batch.eliteGlow <= PULSE_HIGH, 'a plain elite glows blue');
  assert.equal(elite.entity.loreName, undefined, 'a plain elite keeps "Elite"');
  const plain = poolFoe(MOBILE_TYPES.Orc, {});
  drawSpecialFoe(plain, 10, 0.5, null);
  assert.equal(plain.batch.eliteGlow || 0, 0, 'a plain foe does not glow');
  assert.equal(plain.entity.loreName, undefined, 'nor is it named');
});

test('a copy waits for its owner\'s seed, and a foe named by something else keeps that name', () => {
  const copy = poolFoe(MOBILE_TYPES.Orc, CHAMPION, { _mwWire: 'kit' });
  nameLoreFoe(copy, null);
  assert.equal(copy.entity.loreName, undefined, 'a copy waits for its owner\'s seed');
  copy._mwSeedWire = 4242;
  const owner = poolFoe(MOBILE_TYPES.Orc, CHAMPION, { _mwSeedWire: 4242, seq: 1 });
  nameLoreFoe(copy, null);
  nameLoreFoe(owner, null);
  assert.equal(copy.entity.loreName, owner.entity.loreName, 'the copy named as its owner');

  const keepers = [
    { revenant: { name: 'Grushnak the Kinslayer' } },
    { raidLeader: { name: 'Knight-Captain' } },
    { properName: 'the Summoner' },
    { staffBoss: { size: 2 } },
  ];
  for (const own of keepers) {
    const keeper = poolFoe(MOBILE_TYPES.Orc, { ...UNQUIET_ELITE, ...own });
    nameLoreFoe(keeper, null);
    assert.equal(keeper.entity.loreName, null, `${Object.keys(own).at(-1)} keeps its own`);
  }
});

test('the yellow glow is a mini boss\'s and an Unquiet foe\'s alone, alive and fallen; a champion\'s is blue', () => {
  assert.equal(glowsYellow({ eliteFoe: true }), false, 'a plain elite: blue');
  assert.equal(glowsYellow(UNQUIET_ELITE), true);
  assert.equal(glowsYellow(CHAMPION), false, 'a champion: blue');
  assert.equal(glowsYellow(UNQUIET_CHAMPION), true, 'an Unquiet champion does');
  assert.equal(glowsYellow({ eliteFoe: true, staffBoss: { size: 2 } }), true);
  assert.equal(glowsYellow({ ...UNQUIET_ELITE, wildFoe: true }), false, 'the zone\'s mark is never worn');
  assert.equal(glowsYellow({ ...UNQUIET_ELITE, wildGiant: true }), false, 'a Greater Giant\'s is never said');
  assert.equal(glowsYellow({ champion: '' }), false);
  assert.equal(glowsYellow(null), false);
  assert.equal(specialFoeGlow({}, 1), 0, 'a plain foe: no glow');
  const championPulse = specialFoeGlow(CHAMPION, 1);
  assert.ok(championPulse >= PULSE_LOW && championPulse <= PULSE_HIGH, 'a champion glows blue');
  assert.ok(specialFoeGlow({ eliteFoe: true }, 1) <= PULSE_HIGH);

  assert.equal(glowsAfterDeath(CHAMPION), true, 'a champion\'s body keeps its outline');
  assert.equal(glowsAfterDeath(UNQUIET_CHAMPION), true, 'an Unquiet champion\'s body keeps its outline');
  assert.equal(glowsAfterDeath({}), false);
  const size = { w: 1, h: 2 };
  assert.deepEqual(eliteCorpseSize(size, CHAMPION), size, 'only an elite\'s body lies larger');
  assert.deepEqual(eliteCorpseSize(size, UNQUIET_CHAMPION), size);
  const batch = {};
  markEliteCorpseBatch(batch, 0.5, glowsYellow(UNQUIET_CHAMPION));
  assert.ok(batch.eliteGlow <= -(STAFF_BOSS_GLOW + 0.05), 'its outline stays yellow');
  markEliteCorpseBatch(batch, 0.5, glowsYellow({ eliteFoe: true }));
  assert.ok(batch.eliteGlow < 0 && batch.eliteGlow >= -PULSE_HIGH, 'an elite\'s stays blue');
  markEliteCorpseBatch(batch, 0.5, glowsYellow(CHAMPION));
  assert.ok(batch.eliteGlow < 0 && batch.eliteGlow >= -PULSE_HIGH, 'a champion\'s stays blue');
});

test('the title is the lore name, after the mark and a champion\'s word, and "Elite" before a plain elite', () => {
  assert.equal(foeTitle({ eliteFoe: true }, 'Orc'), 'Elite Orc');
  assert.equal(foeTitle({ ...UNQUIET_ELITE, loreName: 'Burak gro-Lurbash' }, 'Orc'), 'Unquiet Burak gro-Lurbash');
  assert.equal(foeTitle({ ...CHAMPION, loreName: 'Burak gro-Lurbash' }, 'Orc'), 'Swift Burak gro-Lurbash');
  assert.equal(foeTitle({ ...CHAMPION, loreName: null }, 'Orc'), 'Swift Orc', 'a champion that keeps its kind\'s');
  assert.equal(foeTitle({ ...UNQUIET_ELITE, loreName: 'Burak', bossTitle: 'Warded' }, 'Orc'), 'Unquiet Warded Burak');
  assert.equal(foeTitle({ ...UNQUIET_ELITE, loreName: 'Burak', raidLeader: { name: 'Knight-Captain' } }, 'Orc'), 'Unquiet Knight-Captain');
  assert.equal(foeTitle({ eliteFoe: true, loreName: null, staffBoss: { size: 2 } }, 'Orc'), 'Mighty Orc');
});

test('a revenant born of a named Unquiet foe keeps its name; any other draws DFU\'s as before', () => {
  assert.equal(loreGivenName({ loreGiven: 'Burak gro-Lurbash' }), 'Burak gro-Lurbash');
  assert.equal(loreGivenName({ loreGiven: null }), null);
  assert.equal(loreGivenName(null), null);
  assert.equal(revenantGivenName('rvn-0', MOBILE_TYPES.Imp, 'male'), 'Deminx', 'a monster\'s, as it always was');
  assert.equal(revenantGivenName('rvn-1', MOBILE_TYPES.Imp, 'male'), 'Jubinx');
  assert.equal(revenantGivenName('rvn-0', MOBILE_TYPES.Knight, 'male'), 'Dunyval', 'a person\'s, as it always was');
  assert.equal(seededMonsterName(hashStr('rvn-0'), GENDERS.Male), 'Deminx', 'one draw, the lore name\'s and the revenant\'s');
  assert.match(read('src/systems/revenant/revenant.js'), /const given = loreGivenName\(entity\) \?\? revenantGivenName\(/);
});

test('an instant death does nothing to a hard foe: a spell\'s, never a weapon\'s, and never to an ordinary foe', () => {
  const instantDeath = { kind: 'spell', whole: true };
  const hardFoes = {
    'an elite': { eliteFoe: true },
    'a staff event\'s mini boss': { eliteFoe: true, staffBoss: { size: 2 } },
    'a champion': CHAMPION,
    'a foe with a boss\'s traits': { bossTraits: ['warded'] },
    'a Greater Giant': { wildGiant: true },
  };
  for (const [name, foe] of Object.entries(hardFoes)) {
    assert.equal(refusesInstantDeath(foe, instantDeath), true, name);
    assert.equal(refusesInstantDeath(foe, { kind: 'melee', whole: true }), false, `${name}: the Razor still lands`);
    assert.equal(refusesInstantDeath(foe, { kind: 'spell', whole: false }), false, `${name}: a fireball lands`);
    assert.equal(refusesInstantDeath(foe, null), false, name);
  }
  const ordinaryFoes = {
    'a plain foe': {},
    'a common creature of Cyrodiil\'s tiers': { mobileType: MOBILE_TYPES.Rat, wildFoe: true, wildRing: 4, wildGround: 'cyrodiil' },
    'a foe whose trait list is empty': { bossTraits: [] },
    'a foe with no champion trait': { champion: '' },
  };
  for (const [name, foe] of Object.entries(ordinaryFoes)) assert.equal(refusesInstantDeath(foe, instantDeath), false, `${name} still dies`);
});

test('the game server lands no instant death on a hard foe, and still lands a weapon\'s and an ordinary foe\'s', () => {
  const room = {
    _landBlow: () => {
      throw new Error('reached the blow');
    },
  };
  const elite = { entity: { eliteFoe: true, health: 500, maxHealth: 500 }, dead: false };
  assert.equal(RoomFoes.prototype._land.call(room, elite, null, 500, 0, { kind: 'spell', whole: true }), 0);
  assert.equal(elite.entity.health, 500, 'refused before the blow');
  for (const marks of [{ champion: 'mighty' }, { wildGiant: true }, { bossTraits: ['curbing'] }]) {
    const hardFoe = { entity: { ...marks, health: 500, maxHealth: 500 }, dead: false };
    assert.equal(RoomFoes.prototype._land.call(room, hardFoe, null, 500, 0, { kind: 'spell', whole: true }), 0, JSON.stringify(marks));
  }
  assert.throws(
    () => RoomFoes.prototype._land.call(room, { entity: { health: 500, maxHealth: 500 }, dead: false }, null, 500, 0, { kind: 'spell', whole: true }),
    /reached the blow/,
    'an ordinary foe\'s instant death reaches the blow',
  );
  assert.throws(
    () => RoomFoes.prototype._land.call(room, elite, null, 500, 0, { kind: 'melee', whole: true }),
    /reached the blow/,
    'a weapon\'s whole strike reaches the blow',
  );
});

test('every page\'s damage door refuses it, the player hears why once, and the elite\'s rim stays blue', () => {
  for (const host of ['src/scenes/exteriorFoes.js', 'src/scenes/dungeonContext.js']) {
    const source = read(host);
    assert.match(source, /\.roaring \|\| refusesInstantDeath\((?:f|foe)\.entity, \{ kind, whole \}\)\) return;/, host);
    assert.match(source, /drawSpecialFoe\(f, performance\.now\(\) \/ 1000, /, `${host} names its foes and glows them`);
    assert.match(source, /if \(glowsAfterDeath\(f\.entity\)\) [^\n]*glowsYellow\(f\.entity\)/, `${host}'s bodies`);
  }
  const magic = read('src/scenes/hostMagic.js');
  assert.match(magic, /if \(refusesInstantDeath\(foe\.entity, \{ kind: 'spell', whole: o\?\.whole \}\)\) \{ shruggedOff \+= n; return; \}/);
  assert.match(magic, /say\(t\('eliteFoes\.deathWard', 'Elites, champions, bosses and Greater Giants are immune to instant death\. So are strong enemies in Cyrodiil and in dungeons with skulls\.'\)\)/);
  const rim = read('src/systems/hitFlash.js').match(/const vec3 ELITE_RIM = vec3\(([\d.]+), ([\d.]+), ([\d.]+)\)/);
  assert.ok(rim, 'the elite rim');
  const [red, , blue] = rim.slice(1).map(Number);
  assert.ok(blue > red, `blue (${rim.slice(1).join(', ')})`);
});
