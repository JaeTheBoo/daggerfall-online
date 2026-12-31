// @ts-check
// What the affixes that add damage add to a kit's might (src/net/kitAffixes.js, over src/net/kitMight.js): the account
// service's judge reads it off a save, and an Elite Breach takes that much more from the character's blows.
import test from 'node:test';
import assert from 'node:assert/strict';
import { kitMightOf, kitMightParts } from '../../src/net/kitMight.js';
import { SKILLS } from '../../src/systems/skills.js';
import { BLOW_TOPS } from '../../src/systems/powerCeiling.js';
import { SPELL_POWER_MOST } from '../../src/systems/powerBlows.js';
import { DAMAGE_MOST } from '../../src/systems/loot/damageAffixes.js';
import { OUTNUMBERED_FOES } from '../../src/systems/loot/damageRules.js';
import { supportPiece, affix } from '../supportPieces.mjs';

const all = () => true;
const SWORD = 120,
  DAGGER = 113,
  LONG_BOW = 130,
  BUCKLER = 109;
const [AMULET, BRACELET, RING] = [133, 134, 135];
const weapon = (/** @type {number} */ templateIndex, /** @type {any[]} */ ...affixes) => ({
  group: 'Weapons',
  templateIndex,
  material: 0,
  flags: 0,
  rarity: 'rare',
  isIdentified: true,
  affixes,
});
const shield = (/** @type {any[]} */ ...affixes) => ({
  group: 'Armor',
  templateIndex: BUCKLER,
  material: 0,
  flags: 0,
  rarity: 'rare',
  isIdentified: true,
  affixes,
});
const parts = (/** @type {any[]} */ items, save = {}) => kitMightParts({ items, ...save }, all);
const near = (/** @type {number} */ got, /** @type {number} */ want, /** @type {string} */ why) =>
  assert.ok(Math.abs(got - want) < 1e-9, `${why}: ${got}, not ${want}`);

test('Brawn counts the held weapon’s own points against the wearer’s Strength, with the gear’s points and shares on it', () => {
  const save = { stats: { strength: 100 } };
  near(parts([weapon(SWORD, affix('brawn', 2))], save).loot, 100 / 12, 'a per cent for each 12 Strength');
  near(
    parts([weapon(SWORD, affix('brawn', 3)), supportPiece([affix('stat', 10, 'strength')], AMULET)], save).loot,
    110 / 8,
    'with ten points of gear',
  );
  near(
    parts(
      [
        weapon(SWORD, affix('brawn', 3)),
        supportPiece([affix('stat', 10, 'strength'), affix('statPct', 7, 'strength')], AMULET),
      ],
      save,
    ).loot,
    (110 * 1.07) / 8,
    'and a share of them all',
  );
  near(
    parts([weapon(SWORD), supportPiece([affix('stat', 10, 'strength')], AMULET)], save).loot,
    0,
    'no Brawn: Strength adds nothing here',
  );
  assert.equal(parts([weapon(SWORD, affix('brawn', 3))]).loot, 0, 'a save that names no Strength');
});

test('Outnumbered counts every enemy it can, Shield Counter only beside a shield, and each keeps to its top and the loot’s', () => {
  const outnumbered = [AMULET, BRACELET, RING].map((slot) => supportPiece([affix('outnumbered', 2)], slot));
  near(parts([outnumbered[0]]).loot, 2 * OUTNUMBERED_FOES, 'one piece');
  near(parts(outnumbered).loot, DAMAGE_MOST.outnumbered * OUTNUMBERED_FOES, 'three pieces, at the top');
  near(parts([shield(affix('shieldCounter', 25))]).loot, 25, 'a shield');
  near(parts([weapon(SWORD, affix('shieldCounter', 25))]).loot, 0, 'a counter with no shield to block with');
  near(
    parts([shield(affix('shieldCounter', 25)), weapon(SWORD, affix('shieldCounter', 25))]).loot,
    DAMAGE_MOST.shieldCounter,
    'both, at the top',
  );
  const slayers = Array.from({ length: 5 }, () => affix('slayer', 60, 'undead'));
  assert.ok(
    parts([weapon(SWORD, ...slayers), ...outnumbered, shield(affix('shieldCounter', 25))]).loot <= BLOW_TOPS.loot,
  );
});

test('Ruthless counts for what it makes a critical strike of the save’s skill do over one without it', () => {
  const ring = supportPiece([affix('ruthless', 30)], RING);
  const skills = Array.from({ length: 35 }, () => 0);
  near(parts([ring], { skills }).whole, 30, 'no skill: a plain blow and the thirty');
  skills[SKILLS.CriticalStrike] = 100;
  near(parts([ring], { skills }).whole, 15, 'a critical strike that already does twice as much');
  const many = [AMULET, AMULET, BRACELET, BRACELET, RING, RING].map((slot) =>
    supportPiece([affix('ruthless', 30)], slot),
  );
  near(parts(many, { skills }).whole, DAMAGE_MOST.ruthless / 2, 'at its top');
});

test('a blow counts the wounds it leaves: poison and bleed, an arrow’s poison at its odds and a bow’s alone, and Virulence on what is poison', () => {
  near(parts([supportPiece([affix('venomStrike', 10), affix('openWound', 20)], RING)]).whole, 30, 'the two of them');
  near(parts([weapon(LONG_BOW, affix('poisonArrows', 25))]).whole, 15, 'one arrow in four, sixty per cent of its hit');
  near(parts([weapon(SWORD, affix('poisonArrows', 25))]).whole, 0, 'a sword looses no arrow');
  near(
    parts([supportPiece([affix('venomStrike', 10), affix('elementPower', 10, 'poison')], RING)]).whole,
    11,
    'a tenth more of the poison',
  );
  near(
    parts([supportPiece([affix('openWound', 20), affix('elementPower', 10, 'poison')], RING)]).whole,
    20,
    'and none of the bleed',
  );
});

test('a spell counts its best element and Outnumbered, under the top of all spell damage from gear', () => {
  const base = parts([]).spell;
  const spellOf = (/** @type {any[]} */ ...pieces) => Math.round((parts(pieces).spell / base - 1) * 1000) / 10;
  assert.equal(
    spellOf(supportPiece([affix('elementPower', 12, 'fire'), affix('elementPower', 8, 'frost')], RING)),
    12,
    'one element a spell',
  );
  assert.equal(
    spellOf(supportPiece([affix('elementPower', 12, 'magic')], RING)),
    10,
    'Attunement pays five sixths of its points',
  );
  assert.equal(spellOf(supportPiece([affix('elementPower', 12, 'fire'), affix('outnumbered', 2)], RING)), 22);
  const all4 = [AMULET, AMULET, BRACELET, BRACELET, RING, RING].map((slot) =>
    supportPiece([affix('elementPower', 12, 'fire'), affix('potency', 10), affix('outnumbered', 2)], slot),
  );
  assert.equal(spellOf(...all4), SPELL_POWER_MOST);
});

test('a kit’s might reads one held weapon and the best of what its other hand may hold, and a kit with none of the affixes reads as it did', () => {
  const daggers = [10, 5, 8].map((value) => weapon(DAGGER, affix('venomStrike', value)));
  near(parts(daggers).whole, 18, 'the best two of three');
  near(parts([weapon(LONG_BOW, affix('venomStrike', 5)), ...daggers]).whole, 18, 'a bow is held alone');
  assert.equal(kitMightOf({ items: [weapon(SWORD)] }, all), 100);
  assert.equal(
    kitMightOf({ items: [weapon(SWORD), supportPiece([affix('ruthless', 30), affix('venomStrike', 10)], RING)] }, all),
    143,
  );
});
