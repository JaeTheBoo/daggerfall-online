// The metal a foe's blow needs to hurt a seat (game-server/src/character.js curseMetal): the record's curse alone sets
// it, a werewolf's or a vampire's, and the floor the page saved is not read, so a told floor of 99 makes no foe's
// blow and no arrow harmless. The stock core refuses a blade under the floor; the combat overhaul's softer rule
// (pcaao.js softMaterialRequirements) cuts its blow by how far under it falls.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { restoredSheet, curseMetal } from '../../game-server/src/character.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { calculateAttackDamage, dropWeaponIfTargetImmune } from '../../src/combat/formulas.js';
import { WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { ownerOf } from '../../src/net/realm/saveOwners.js';

/** A save of a fresh character with `fields` over it, as the page writes one. */
function saveOf(/** @type {Record<string, any>} */ fields = {}) {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  Object.assign(e, fields);
  return JSON.parse(JSON.stringify(snapshotPlayer(e)));
}
/** A foe that swings an iron blade, every roll a hit. */
const foe = () => ({ isPlayer: false, level: 5, careerIndex: 0, skills: 60, stats: { strength: 80, agility: 50, luck: 50 }, armorValues: [0, 0, 0, 0, 0, 0, 0], items: [] });
const IRON = { templateIndex: 120, material: WEAPON_MATERIALS.Iron };
const blow = (/** @type {any} */ sheet) => calculateAttackDamage(foe(), sheet, { weapon: IRON, rolls: () => 0.01, say: () => {} });

test('metal: a save that told a floor of 99 with no curse is hurt by an iron blade on the server, as by any blow', () => {
  const forged = restoredSheet(saveOf({ minMetalToHit: 99 }));
  assert.ok(forged, 'the save restores');
  assert.equal(forged.minMetalToHit, undefined, 'no floor the page told');
  assert.equal(dropWeaponIfTargetImmune(IRON, forged), IRON, 'a foe keeps its blade on it');
  assert.ok(blow(forged) > 0, 'and the blade hurts');
  assert.equal(blow(forged), blow(restoredSheet(saveOf())), 'as it hurts a character that told none');
  assert.equal(ownerOf('minMetalToHit'), 'client', 'the home takes the page\'s field freely, as no roll reads it');
});

test('metal: a werewolf needs iron in its own shape and silver as the beast, a vampire silver, whatever the save told', () => {
  const curse = (/** @type {any} */ entry) => restoredSheet(saveOf({ minMetalToHit: -1, activeEffects: [{ kind: 'racialOverride', roundsRemaining: 999, ...entry }] }));
  assert.equal(curse({ racial: 'lycanthropy', isTransformed: false }).minMetalToHit, WEAPON_MATERIALS.Iron);
  const beast = curse({ racial: 'lycanthropy', isTransformed: true });
  assert.equal(beast.minMetalToHit, WEAPON_MATERIALS.Silver);
  assert.ok(blow(beast) < blow(restoredSheet(saveOf())), 'an iron blade hurts the beast less, as its curse holds');
  assert.equal(curse({ racial: 'vampirism', clan: 0 }).minMetalToHit, WEAPON_MATERIALS.Silver);
  assert.equal(curse({ racial: 'vampirism', clan: 0, ended: true }).minMetalToHit, undefined, 'a cured curse sets none');
  assert.equal(curse({ racial: 'ghost' }).minMetalToHit, undefined, 'nor a curse of no table');
  assert.equal(curseMetal({}), undefined);
});
