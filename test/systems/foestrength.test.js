// A foe's strength (src/systems/foeStrength.js): how many times its kind its marks stand it, the square root of its
// health's multiplier times its blows'. A foe teaches the uses past 100 at its challenge level times its strength
// (skillSoftcap.js challengeTier), so a tiered ground's foe, an elite or a boss teaches a high skill as its marks make
// it fight. The layer that answers the player is left out, and a puppet reads the same strength as its owner's foe.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { foeMarkStrength, noteOwnerMark, notePlayerScale } from '../../src/systems/foeStrength.js';
import { challengeTier, challengeQuality, progressionScaling } from '../../src/systems/skillSoftcap.js';
import { applyProgressionScaling } from '../../src/characters/enemy/enemyEntity.js';
import {
  applyWildFoe,
  wildRingLoot,
  tierFoeDamageMult,
  TIER_GROUND,
  WILD_FOE_HEALTH_MULT,
  WILD_RINGS,
} from '../../src/systems/wild/wildZone.js';
import {
  applyGreaterGiant,
  standPuppetGiant,
  WILD_GIANT_HEALTH_MULT,
  WILD_GIANT_DAMAGE_MULT,
} from '../../src/systems/wild/wildGiants.js';
import {
  promoteEliteFoe,
  promoteColossus,
  promoteStaffBoss,
  promoteInvasionBoss,
  ELITE_FOE_HEALTH_MULT,
  ELITE_FOE_DAMAGE_MULT,
} from '../../src/systems/eliteFoes.js';
import { applyChampion, CHAMPION_HEALTH, CHAMPION_DAMAGE } from '../../src/systems/champions.js';
import { wearStreetMarks } from '../../src/systems/dungeon/foeMarks.js';
import { heroThreat } from '../../src/systems/heroThreat.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';

const FOE_LEVEL = 10;
const MASTERED_DODGING = 145;
const HEART = WILD_RINGS;
const CLOSE = 1e-9;

/** A freshly built foe of `level`, with no mark on it. */
const plainFoe = (level = FOE_LEVEL) => ({ level, isClass: false, mobileType: 14, maxHealth: 100, health: 100 });

/** Asserts `actual` and `expected` agree to within float rounding. */
function assertClose(actual, expected, message) {
  assert.ok(Math.abs(actual - expected) < CLOSE, `${message}: ${actual} against ${expected}`);
}

/** The strength a ring of a ground stands a foe at, read off the zone's own numbers. */
const zoneStrength = (ring, ground) =>
  Math.sqrt(WILD_FOE_HEALTH_MULT * wildRingLoot(ring) * tierFoeDamageMult(ground) * wildRingLoot(ring));

test('a plain foe is its kind: strength 1, and it teaches at its own level', () => {
  const foe = plainFoe();
  assert.equal(foeMarkStrength(foe), 1);
  assert.equal(challengeTier(foe), FOE_LEVEL * 5 + 30);
  assert.equal(foeMarkStrength(null), 1);
});

test("a tiered ground's foe is its ring's and its ground's times its kind, and teaches at that many times its level", () => {
  for (const ground of [TIER_GROUND.cyrodiil, TIER_GROUND.sea])
    for (let ring = 1; ring <= WILD_RINGS; ring++) {
      const foe = plainFoe();
      applyWildFoe(foe, { ring, ground });
      assertClose(foeMarkStrength(foe), zoneStrength(ring, ground), `${ground} ring ${ring}`);
      assertClose(challengeTier(foe), FOE_LEVEL * zoneStrength(ring, ground) * 5 + 30, `${ground} ring ${ring}'s tier`);
    }
  assert.ok(zoneStrength(1, TIER_GROUND.cyrodiil) > 3.5, "Cyrodiil's outer tier stands a foe over three times its kind");
});

test("an elite, a champion and a Greater Giant each multiply the strength by their own health and blows", () => {
  const elite = plainFoe();
  promoteEliteFoe(elite, { checkLevel: false });
  assertClose(foeMarkStrength(elite), Math.sqrt(ELITE_FOE_HEALTH_MULT * ELITE_FOE_DAMAGE_MULT), 'an elite');
  _resetForTests();
  setPref('lootRarity', true);
  try {
    const champion = plainFoe();
    assert.ok(applyChampion(champion, 0));
    assert.ok(foeMarkStrength(champion) >= Math.sqrt(CHAMPION_HEALTH * CHAMPION_DAMAGE) - CLOSE, 'a champion, its trait over it');
  } finally {
    _resetForTests();
  }
  const giant = plainFoe();
  applyWildFoe(giant, { ring: HEART, ground: TIER_GROUND.cyrodiil });
  applyGreaterGiant(giant, 0);
  assertClose(foeMarkStrength(giant), zoneStrength(HEART, TIER_GROUND.cyrodiil) * Math.sqrt(WILD_GIANT_HEALTH_MULT * WILD_GIANT_DAMAGE_MULT), 'a Greater Giant over its tier');
});

test('the layer that answers the player - the place, the climb and the hero’s threat - raises no strength', () => {
  const hero = heroThreat(40, 60);
  assert.ok(hero.health > 1 && hero.damage > 1, 'this hero pays a threat on both numbers');
  const scaling = progressionScaling({ edge: 0.5, veteran: 0.5 }, 1, 1, 0.5, hero);
  assert.ok(scaling.damageMult > 1 && scaling.heroHealth > 1, 'and the scaling raises both');
  const scaled = applyProgressionScaling(plainFoe(), scaling);
  assertClose(foeMarkStrength(scaled), 1, 'a plain foe the player scaled');
  const zoned = plainFoe();
  applyWildFoe(zoned, { ring: HEART, ground: TIER_GROUND.cyrodiil });
  applyProgressionScaling(zoned, scaling);
  assertClose(foeMarkStrength(zoned), zoneStrength(HEART, TIER_GROUND.cyrodiil), "a zone's foe the player scaled after its marks");
});

test("a puppet reads its owner's strength, though its maximum and its owner's own blows are its owner's word", () => {
  const pairs = [
    [(foe) => applyWildFoe(foe, { ring: 2, ground: TIER_GROUND.cyrodiil }), (foe) => applyWildFoe(foe, { own: false, ring: 2, ground: TIER_GROUND.cyrodiil })],
    [(foe) => promoteEliteFoe(foe, { checkLevel: false }), (foe) => promoteEliteFoe(foe, { own: false })],
    [(foe) => promoteColossus(foe, { loot: false }), (foe) => promoteColossus(foe, { own: false, loot: false })],
    [(foe) => promoteStaffBoss(foe, { healthX: 20, loot: false }), (foe) => promoteStaffBoss(foe, { own: false, healthX: 20, loot: false })],
    [(foe) => promoteStaffBoss(foe, { hp: 5000, loot: false }), (foe) => promoteStaffBoss(foe, { own: false, hp: 5000, loot: false })],
    [(foe) => promoteInvasionBoss(foe, { loot: false }), (foe) => promoteInvasionBoss(foe, { own: false, loot: false })],
    [
      (foe) => (applyWildFoe(foe, { ring: HEART, ground: TIER_GROUND.cyrodiil }), applyGreaterGiant(foe, 1)),
      (foe) => (applyWildFoe(foe, { own: false, ring: HEART, ground: TIER_GROUND.cyrodiil }), standPuppetGiant(foe, 1), standPuppetGiant(foe, 1)),
    ],
  ];
  for (const [ownerBuild, puppetBuild] of pairs) {
    const owner = plainFoe();
    const puppet = plainFoe();
    ownerBuild(owner);
    puppetBuild(puppet);
    assert.ok(foeMarkStrength(owner) > 1, `${ownerBuild} raises the strength`);
    assertClose(foeMarkStrength(puppet), foeMarkStrength(owner), `the puppet of ${puppetBuild}`);
    assert.equal(puppet.maxHealth, 100, "the puppet's maximum is left to its owner's word");
  }
});

test('a Greater Giant puppet takes its owner’s blows once, however many records name it', () => {
  const puppet = plainFoe();
  standPuppetGiant(puppet, 3);
  standPuppetGiant(puppet, 3);
  assert.equal(puppet.damageScale, WILD_GIANT_DAMAGE_MULT);
  assert.deepEqual(puppet.ownerMarks, { health: WILD_GIANT_HEALTH_MULT, blows: 1 });
  assert.equal(puppet.zoneGiant, 3);
});

test("the game server's street marks stand the strength its page's own builders stand", () => {
  const tier = { ring: HEART, ground: TIER_GROUND.cyrodiil };
  const server = plainFoe();
  wearStreetMarks(server, { eliteFoe: true, tier, scaling: progressionScaling({ edge: 0.5, veteran: 0.5 }, 1, 1, 0.5, null) });
  const page = plainFoe();
  promoteEliteFoe(page, { checkLevel: false });
  applyWildFoe(page, tier);
  assertClose(foeMarkStrength(server), foeMarkStrength(page), 'an elite of the heart, built by the server and by its page');
});

test('a mark never lowers what a foe teaches, and a bad number stands as no mark', () => {
  assert.equal(foeMarkStrength({ healthMult: 0.5, damageScale: 0.5 }), 1);
  assert.equal(foeMarkStrength({ healthMult: Number.NaN, damageScale: -2 }), 1);
  const foe = plainFoe();
  noteOwnerMark(foe, { health: Number.POSITIVE_INFINITY });
  notePlayerScale(foe, { blows: 0 });
  assert.equal(foeMarkStrength(foe), 1);
});

test("Dodging mastered at 145: a plain level 10 foe teaches nothing, the same foe on Cyrodiil's tiers teaches it again", () => {
  const plain = plainFoe();
  assert.equal(challengeQuality(challengeTier(plain), MASTERED_DODGING), 0);
  const outer = plainFoe();
  applyWildFoe(outer, { ring: 1, ground: TIER_GROUND.cyrodiil });
  assert.ok(challengeQuality(challengeTier(outer), MASTERED_DODGING) >= 1, 'the outer tier teaches a whole use or more');
  const heart = plainFoe();
  applyWildFoe(heart, { ring: HEART, ground: TIER_GROUND.cyrodiil });
  assert.equal(challengeQuality(challengeTier(heart), MASTERED_DODGING), 1.5, "the heart teaches the law's most");
});
