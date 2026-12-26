// @ts-check
// A fallen Troll's body: what the mod's corpse prefab says of it, and what a spell's missile does to it. The body lies
// a while and a new Troll rises from it, unless a spell burns it to ash first. The page that draws the body and the
// game server that rolls a spell on it read this one copy.
import { DEX_TABLE_TEXT } from './dexTableText.js';
import { applySpell } from '../effects.js';
import { runMagicRoundsFor } from '../worldTick.js';

const COMPONENTS = JSON.parse(DEX_TABLE_TEXT['Prefabs/1618_20.imported.json']).Components;
const BILLBOARD = COMPONENTS.find((/** @type {any} */ component) => component.$type === 'DaggerfallBestiaryProject.BestiaryTrollCorpseBillboard');

/** The prefab's billboard, as the bundle serializes it: the body's picture, the ash's, the seconds before it rises. The
 *  ash stands by its centre, `centre` over the body's foot (BestiaryTrollCorpseEntity.SetHealth). */
export const TROLL_CORPSE = Object.freeze({
  archive: BILLBOARD.Archive,
  record: BILLBOARD.Record,
  respawnTime: BILLBOARD.RespawnTime,
  ash: Object.freeze({ archive: BILLBOARD.AshArchive, record: BILLBOARD.AshRecord, centre: 0.1 }),
});
/** The prefab's SphereCollider: a trigger of radius 1 about the body's centre (Prefabs/1618_20.components.json). */
export const TROLL_TRIGGER_RADIUS = 1;
/** How high the body's centre stands over the ground it lies on: half its picture, 39 rows of 2.5 cm. */
export const TROLL_BODY_MIDDLE_M = 0.49;
/** What a DaggerfallEntity's stats start at (DaggerfallStats.SetDefaults), and the body's stay at. */
const DEFAULT_STAT = 50;

/** Whether a corpse's picture is the body a Troll rises from. @param {{ archive?: number, record?: number } | null | undefined} picture */
export const isTrollBody = (picture) => picture?.archive === TROLL_CORPSE.archive && picture?.record === TROLL_CORPSE.record;

/**
 * The body's entity (BestiaryTrollCorpseEntity.SetEntityDefaults over a bare DaggerfallEntity): health 1 of 1, level 0,
 * and the dead Troll's career, which its saving throws read.
 * @param {any} career
 */
export function trollCorpseEntity(career) {
  const stat = DEFAULT_STAT;
  return {
    isPlayer: false,
    isClass: false,
    level: 0,
    maxHealth: 1,
    health: 1,
    career: career ?? null,
    activeEffects: [],
    items: [],
    stats: { strength: stat, intelligence: stat, willpower: stat, agility: stat, endurance: stat, personality: stat, speed: stat, luck: stat },
  };
}

/** The one thing a spell does to a body: its damage comes off the body's health. @param {any} entity */
const bodySinks = (entity) => ({
  hurt: (/** @type {number} */ amount) => {
    if (amount > 0) entity.health = Math.max(0, entity.health - amount);
  },
});

/**
 * A missile's spell lands on the body's entity: its saves against the Troll's career, and its first round now. Answers
 * the landing; the body is burnt where the entity has no health left.
 * @param {any} entity trollCorpseEntity's @param {any} spell @param {number} casterLevel @param {any} caster @param {() => number} [rolls]
 */
export const spellOnBody = (entity, spell, casterLevel, caster, rolls = Math.random) => applySpell(spell, casterLevel, entity, bodySinks(entity), rolls, caster);

/**
 * The magic rounds a lasting spell runs on the body, from round `from` to round `to`.
 * @param {any} entity @param {number} from @param {number} to @param {(() => number) | undefined} [rolls]
 */
export function roundsOnBody(entity, from, to, rolls) {
  if (!entity?.activeEffects.length) return;
  runMagicRoundsFor(entity, from, to, /** @type {any} */ ({ sinks: bodySinks(entity), ...(rolls ? { rolls } : {}) }));
}
