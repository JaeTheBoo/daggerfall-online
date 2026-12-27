// @ts-check
// A served foe's blow at a seat rolls past the seat's Dodging on the server (combat/dodgeRoll.js), and the `harm` frame
// carries the word it earned, `dw`, for the struck page to say (game-server/src/seatRolls.js rollAtSeatHeard,
// dodgingWords; net/gsWire.js readGsHarm).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { dodgingWords, rollAtSeatHeard } from '../../game-server/src/seatRolls.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { GS_HARM_DODGING, readGsHarm } from '../../src/net/gsWire.js';
import { SKILLS } from '../../src/systems/skills.js';

const ORC = 7;
/** A chance-to-hit modifier far past the clamp: every blow is at the cap, 97 to hit. */
const AT_THE_CAP = 1000;
/** A roll in the dodge band at the cap for 100 Dodging: past 72.75, under 97. */
const DODGED_ROLL = 0.8;
/** The game's own die, held at 0: a monster's every attack passes the Reflexes gate and rolls. */
const passesReflexes = () => 0;

const stats = () => ({ strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 });
/** A level-30 seat whose sheet has 100 Dodging, skills at 40 and no armour. */
const seatWithDodging = () => ({
  level: 30,
  renown: null,
  sheet: {
    isPlayer: true,
    level: 30,
    raceId: 1,
    stats: stats(),
    skills: Object.fromEntries(Array.from({ length: 35 }, (_, index) => [index, 40])),
    skillOverrides: { [SKILLS.Dodging]: 100 },
    career: { weaponArmorShieldsBitfield: 0, abilityFlagsAndSpellPointsBitfield: 0 },
    health: 500,
    maxHealth: 500,
    items: [],
    armorValues: new Array(7).fill(100),
    reflexes: 2,
    biographyAvoidHitMod: 0,
  },
});
const orc = () => makeEnemyEntity(ORC, ENEMY_BASICS[ORC], { ...stats(), attackModifierFlags: 0 }, 12, () => 0.5);

test('served foe: the blow\'s resolution at the seat is heard with its roll, and a dodge is the frame\'s word', () => {
  const foe = orc();
  const seat = seatWithDodging();
  const blowAt = (/** @type {any} */ target) => () =>
    calculateAttackDamage(foe, target, { toHitMod: AT_THE_CAP, rolls: () => DODGED_ROLL, dfRand: passesReflexes, say: () => {} });
  const { dmg, resolution } = rollAtSeatHeard(foe, seat, blowAt(seat.sheet));
  assert.equal(dmg, 0);
  assert.equal(resolution?.dodged, true, 'the seat\'s Dodging turned it aside');
  assert.deepEqual(dodgingWords(resolution, dmg), { dw: GS_HARM_DODGING.dodge });
  assert.equal(readGsHarm({ t: 'harm', i: 0, dmg, ...dodgingWords(resolution, dmg) })?.dodging, 'dodge', 'the page reads the word back');

  const elsewhere = rollAtSeatHeard(foe, seat, blowAt(seatWithDodging().sheet));
  assert.equal(elsewhere.resolution, null, 'a blow at another sheet is not this seat\'s');
});

test('served foe: a graze that hurt is the frame\'s word; any other blow carries none', () => {
  assert.deepEqual(dodgingWords({ grazed: true }, 3), { dw: GS_HARM_DODGING.graze });
  assert.deepEqual(dodgingWords({ grazed: true }, 0), {}, 'a graze that did no harm');
  assert.deepEqual(dodgingWords({ dodged: true }, 4), {}, 'a monster\'s other attack landed');
  assert.deepEqual(dodgingWords({ hit: true }, 4), {});
  assert.deepEqual(dodgingWords(null, 0), {}, 'a roll the formula said nothing of');
});
