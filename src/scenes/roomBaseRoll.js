// The base list of a room's container: one roll on dice seeded by the container's name, on the room's terms. Every
// client in the room rolls it, and so does the game server that judges the room's takes (game-server/src/loot.js),
// so each of them calls this one roll and none keeps a copy of it. A caller hands in the place and the container;
// nothing here reads the scene, the player or the clock.
import { asTheRoom, isOnlinePage } from '../systems/online/onlineLane.js';
import { groundHerb, lootGroundAt, lootGroundNow, withLootGround } from '../systems/loot/foeParts.js';
import { carryDungeonFinds } from '../systems/loot/dungeonFinds.js';
import { withRollerLevel } from '../systems/loot/lootLevelGate.js';
import { farLootAt } from '../systems/loot/farLoot.js';
import {
  baseSignature,
  ROOM_BASE_FIND,
  ROOM_BASE_LUCK,
  ROOM_BASE_MAX,
  ROOM_BASE_QUARTERS,
  roomBaseGender,
  roomRoller,
  seededRolls,
} from '../systems/roomLoot.js';
import { ENEMY_BASICS } from '../characters/enemy/enemyBasics.js';
import { grantEliteLoot, eliteLoot } from '../systems/eliteFoes.js';
import { raiseEnemyDeath } from './corpseMarker.js';
import { rollCorpseKit } from '../systems/foeLootCap.js';
import { spawnEnemyLoot, wildLootAfter } from './hostCombat.js';
import {
  stampWonWeapons,
  rollLootRarity,
  pileSource,
  dungeonRarityTier,
  dungeonFamily,
} from '../systems/loot/lootRarity.js';
import { championTraitFor } from '../systems/champions.js';
import { wildLootOpts, wildPileMore } from '../systems/wild/wildZone.js';
import { seaPileMore } from '../systems/sea/seaSpoils.js';
import {
  generateItems,
  addPileLootExtras,
  DUNGEON_LOOT_KEYS,
  RANDOM_TREASURE_MARKER_RECORD,
} from '../systems/loot/loot.js';
import { RANDOM_TREASURE_ARCHIVE } from '../systems/loot/lootDataTables.js';
import { ELITE_LOOT_DROP_MULT, ELITE_LOOT_QUALITY_MULT } from '../world/spawnedDungeons.js';
import { SUPER_LOOT_DROP_MULT, SUPER_LOOT_QUALITY_MULT, SUPER_LOOT_OPTS } from '../world/superDungeon/sdDungeon.js';
import { richerGold, richnessOf } from '../world/dungeon/dungeonRichness.js';
import { leaderGem } from '../systems/specialGems/leaderGem.js';

/**
 * Where a dungeon's containers roll: `farGrade` is 0 offline, `tablesAt` the gathering tables, `unknownGems` the game
 * server's word that elites and champions may hold an Unknown Gem. A host may wrap two rolls.
 * @typedef {{ location: any, lootKey: string, superTier: boolean, elite: boolean, richness: number, wild: boolean,
 *   ring: number, farGrade: number, deepCleared: Set<string>|null, rollPile?: (terms: any) => any[],
 *   lootOptions?: (record: any, level: number) => any,
 *   ground?: import('../systems/loot/foeParts.js').LootWhere | null, tablesAt?: (ms: number) => any, unknownGems?: boolean }} LootPlace */

/** @returns {LootPlace} */
export function lootPlace({ location, superTier = false, wild = false, ring = 0, farGrade = 0, deepCleared = null }) {
  return {
    location,
    lootKey: DUNGEON_LOOT_KEYS[location?.mapTableData?.dungeonType] ?? '-',
    superTier: !!superTier,
    elite: !!location?.elite,
    richness: richnessOf(location),
    wild: !!wild,
    ring,
    farGrade,
    deepCleared,
  };
}

/**
 * The drop, quality and gold factors a foe's record gives its loot at `level`: a Super dungeon's, an elite's, the open
 * zone's, and a far dungeon's over an elite's. A foe the game server stood on a tiered ground carries its tier's ring
 * (`tierRing`), which stands in for the place's.
 */
export function eliteLootOptions(/** @type {any} */ record, /** @type {LootPlace} */ place, /** @type {number} */ level) {
  if (record?.superTier) return SUPER_LOOT_OPTS;
  const base = record?.elite ? { lootDropMult: ELITE_LOOT_DROP_MULT, lootQualityMult: ELITE_LOOT_QUALITY_MULT } : {};
  if (record?.tierRing > 0) return wildLootOpts(base, record.tierRing);
  if (place.wild) return wildLootOpts(base, place.ring);
  const far = farLootAt(place.farGrade, level);
  if (far === 1) return base;
  return { lootDropMult: (base.lootDropMult ?? 1) * far, lootQualityMult: (base.lootQualityMult ?? 1) * far, goldMult: far };
}

/**
 * One treasure pile's roll at the dungeon's tier. Every term is the caller's: a player's own offline, the room's
 * for a room's base.
 * @param {LootPlace} place
 * @param {{ rolls: () => number, level: number, gender: string, luck: number, quarters?: number, find?: number, roller?: any }} terms
 * `roller` is who the pile's listeners roll for, a room's base its room's roller: none, the player's own. Online a
 * pile's plants are its room's ground's herbs, none outside a room, and its dungeon's finds follow (dungeonFinds.js).
 */
export function rollPileLoot(place, { rolls, level, gender, luck, quarters = undefined, find = undefined, roller = undefined }) {
  const type = place.location.mapTableData.dungeonType;
  const plantDraw = isOnlinePage() ? () => groundHerb(lootGroundNow(), rolls) : null;
  const scale = place.superTier
    ? { itemChanceScale: SUPER_LOOT_DROP_MULT }
    : place.elite
      ? { itemChanceScale: ELITE_LOOT_DROP_MULT }
      : {};
  const far = farLootAt(place.farGrade, level);
  const itemChanceScale = (scale.itemChanceScale ?? 1) * place.richness * far;
  const items = richerGold(generateItems(place.lootKey, { level, gender }, rolls, { itemChanceScale, plantDraw }), place.richness * far);
  addPileLootExtras(items, place.lootKey, rolls, { locationIndex: type, luck, level, where: 'dungeon', quarters, roller });
  const quality = (place.superTier ? SUPER_LOOT_QUALITY_MULT : place.elite ? ELITE_LOOT_QUALITY_MULT : 1) * far;
  const source = { ...pileSource(dungeonRarityTier(type)), qualityMult: quality, family: dungeonFamily(type) };
  rollLootRarity(items, source, { luck, rolls, find, level });
  stampWonWeapons(items, 1, { rolls });
  if (isOnlinePage()) carryDungeonFinds(items, type, lootGroundNow()?.region ?? null, rolls);
  return items;
}

/**
 * The layout's treasure piles in the order every client builds them: each marker that is a random pile or a fixed
 * one, where it stands in the dungeon, and the key a passing company stops at (a random pile's alone).
 * @param {any[]} blocks the placed blocks, each with its layout and origin
 */
export function lootPileMarkers(blocks) {
  const out = [];
  for (const [index, block] of blocks.entries()) {
    for (const marker of block.layout.markers) {
      const isRandom = !marker.archive && marker.record === RANDOM_TREASURE_MARKER_RECORD;
      const isFixed = marker.archive === RANDOM_TREASURE_ARCHIVE;
      if (!isRandom && !isFixed) continue;
      const pos = [marker.x + block.originX, marker.y, marker.z + block.originZ];
      out.push({ marker, pos, isFixed, stopKey: isRandom ? `${index}:${marker.position}` : null });
    }
  }
  return out;
}

/** A pile's base: its roll on the room's terms, the open zone's share on the same dice, then the deep's. */
function pileBase(place, pile, terms, rolls, gender) {
  const pileTerms = { rolls, level: terms.lv, gender, luck: ROOM_BASE_LUCK, quarters: ROOM_BASE_QUARTERS, find: ROOM_BASE_FIND, roller: roomRoller(terms.lv, gender) };
  const roll = () => (place.rollPile ? place.rollPile(pileTerms) : rollPileLoot(place, pileTerms));
  const items = roll();
  if (place.wild) wildPileMore(items, roll, place.ring, rolls);
  seaPileMore(items, place.location, rolls);
  if (pile.stopKey && place.deepCleared?.has(pile.stopKey)) items.length = 0;
  return items;
}

/**
 * A body's base: the foe's whole loot chain and its death's, run over the fallen foe's own entity and handed back
 * without touching what it wore or fought with. A class foe stands at the room's level, and its champion mark is
 * judged at that level, so a copy built at another player's level rolls the same. `rejects` receives the pieces
 * the plain keep let go, which the player's bonus reads.
 */
function bodyBase(place, foe, terms, rolls, gender, rejects) {
  const entity = foe.entity;
  const src = foe.src;
  const fields = ['items', 'weapon', 'armorValues', 'equip', 'level', 'champion', 'lootCap'];
  // A copy built before the stream named its marks may not wear them yet, so its holder says the mark the room picked.
  if (foe.eliteFoe !== undefined) fields.push('eliteFoe');
  const saved = Object.fromEntries(fields.map((name) => [name, entity[name]]));
  const roller = roomRoller(terms.lv, gender);
  const dice = { rolls, quarters: ROOM_BASE_QUARTERS, luck: ROOM_BASE_LUCK, find: ROOM_BASE_FIND };
  try {
    if (foe.eliteFoe !== undefined) entity.eliteFoe = foe.eliteFoe;
    if (entity.isClass) entity.level = terms.lv;
    entity.champion = entity.eliteFoe ? undefined : championTraitFor(entity, src?.champion)?.id;
    entity.lootCap = undefined;
    entity.items = [];
    entity.equip = undefined;
    const basics = ENEMY_BASICS[foe.mobileType];
    const factors = place.lootOptions ? place.lootOptions(src, terms.lv) : eliteLootOptions(src, place, terms.lv);
    const options = { ...factors, where: 'dungeon', ...dice, rejects, onRoll: null };
    spawnEnemyLoot(entity, foe.mobileType, basics, roller, options);
    if (place.wild || src?.tierRing > 0) wildLootAfter(entity);
    if (src?.eliteFoe) grantEliteLoot(entity, terms.lv, rolls);
    // a Greater Giant is no elite, and carries an elite's drop twice, as its page's build gives it
    if (src?.greaterGiant) entity.items.push(...eliteLoot(terms.lv, rolls), ...eliteLoot(terms.lv, rolls));
    rollCorpseKit(entity, { ...dice, room: true });
    stampWonWeapons(entity.items, terms.n ?? 1, { rolls });
    raiseEnemyDeath(entity, { ...dice, level: terms.lv, room: true });
    const gem = place.unknownGems && (entity.eliteFoe || entity.champion) ? leaderGem(rolls) : null;
    if (gem) entity.items.push(gem);
    const lootCap = Number.isInteger(entity.lootCap) ? entity.lootCap : null;
    return { items: entity.items, lootCap, champion: entity.champion ?? null };
  } finally {
    Object.assign(entity, saved);
  }
}

/**
 * The base of one container: `holder` is `{ pile }` or `{ foe: { entity, mobileType, src, eliteFoe? } }`, `name` the
 * container's name (roomLoot.js roomContainerName), `terms` the room's. Rolled as the room, with every mod at its
 * shipped default, and at the room's level for the level gate, so no reader's own switches or level colour it.
 * Answers `{ name, terms, items, full, rejects, lootCap, champion, h }`: `full` each piece's count as rolled, `h`
 * the list's signature. Its herbs are its ground's by the tables in force when its terms were minted (`tm`).
 * @param {LootPlace} place @param {any} holder @param {string} name @param {any} terms
 */
export function rollContainerBase(place, holder, name, terms) {
  const rolls = seededRolls(name);
  const gender = roomBaseGender(name);
  /** @type {any[]} */
  const rejects = [];
  /** @type {{ items: any[], lootCap: number|null, champion: string|null }} */
  let rolled = { items: [], lootCap: null, champion: null };
  const ground = lootGroundAt(place.ground ?? null, place.tablesAt?.(terms.tm ?? 0));
  withLootGround(ground, () => {
    asTheRoom(() =>
      withRollerLevel(terms.lv, () => {
        if (!holder.pile) rolled = bodyBase(place, holder.foe, terms, rolls, gender, rejects);
        else rolled = { items: pileBase(place, holder.pile, terms, rolls, gender), lootCap: null, champion: null };
      }),
    );
  });
  const items = rolled.items;
  if (items.length > ROOM_BASE_MAX) items.length = ROOM_BASE_MAX;
  const full = items.map((piece) => (Number.isInteger(piece?.stackCount) ? piece.stackCount : null));
  const { lootCap, champion } = rolled;
  return { name, terms: { ...terms }, items, full, rejects, lootCap, champion, h: baseSignature(items) };
}
