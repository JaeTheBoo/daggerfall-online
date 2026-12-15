// @ts-check
// The day's dungeon rolls wired to the world (net/dungeonDayBook.js keeps them). The lairs and spawned dungeons around
// the player are asked for ahead. At a door the page waits a moment for the dungeon's roll, then holds it while the
// player is inside. A quest's site and a loaded save hold the roll their dungeon was laid from. A roll that arrives or
// moves stands its dungeon again.
import { isRerollingId, isSpawnWorldId, lairCellOfId } from '../net/madeDungeonIds.js';
import { LAIR_CELL, lairSite } from '../world/tamrielDungeons.js';
import { worldLanePixel } from '../world/worldWide/worldLanes.js';
import { dungeonIdOfKey } from '../systems/save/save.js';

/** @typedef {ReturnType<typeof import('../net/dungeonDayBook.js').createDungeonDayBook>} DayBook */

/** The lairs asked for ahead: those within two cells of the player, so a lair is rolled before it comes into view. */
export const DAY_ROLLS_REACH = 2 * LAIR_CELL;
/** The spawned dungeons asked for ahead: those in the player's cell and the cells beside it, counted from the cell's
 *  middle, so each pixel the land view builds stands its spawn on its roll wherever the player goes in the cell. */
export const SPAWN_ROLLS_REACH = LAIR_CELL + LAIR_CELL / 2;
/** How long a dungeon's door waits for its roll. Past it, the dungeon is laid on its map id's own layout. */
export const DAY_ROLL_ENTRY_WAIT_MS = 4000;
/** How often the player's cell, the dungeon entered and the quests' sites are read. */
export const DAY_ROLLS_TICK_MS = 2000;
/** How long a save's roll is held for the load to re-enter its dungeon. */
export const SAVED_ROLL_HOLD_MS = 60_000;

const INSIDE = 'inside';
const SAVED = 'save';

/**
 * The pixel a dungeon that rerolls stands on, `[px, py]`, by its map id: a lair's cell's site or a spawn's world pixel.
 * Null for any other id.
 * @param {number} id
 * @returns {?number[]}
 */
export function rerollingPixelOf(id) {
  const cell = lairCellOfId(id);
  if (cell !== null) {
    const site = lairSite(cell);
    return [site.px, site.py];
  }
  return isSpawnWorldId(id) ? worldLanePixel(id) : null;
}

/**
 * The pixel keys ("px,py") of the dungeons that reroll among `ids`, for the host to build again when their roll moves.
 * @param {Iterable<number>} ids
 * @returns {string[]}
 */
export function dayPixelKeysOf(ids) {
  const keys = [];
  for (const id of ids) {
    const pixel = rerollingPixelOf(id);
    if (pixel) keys.push(`${pixel[0]},${pixel[1]}`);
  }
  return keys;
}

/**
 * The rolls the quests running now keep: each dungeon site past the Bay whose place recorded the roll its markers were
 * chosen on, `{ holder, mapId, dayRoll }`, one for each quest and place.
 * @param {any} machine the quest machine (systems/quest/machine.js)
 */
export function questDayRolls(machine) {
  const holds = [];
  for (const link of machine?.siteLinks ?? []) {
    if (!isRerollingId(link.mapId)) continue;
    const place = machine.getQuest?.(link.questUID)?.getPlace?.(link.placeSymbol);
    const dayRoll = place?.siteDetails?.dayRoll;
    const symbol = String(link.placeSymbol?.name ?? link.placeSymbol);
    if (dayRoll) holds.push({ holder: `quest:${link.questUID}:${symbol}`, mapId: link.mapId, dayRoll });
  }
  return holds;
}

/**
 * The day's rolls wired to the world: asked for around the player, waited for at a dungeon's door, and held.
 * @param {{ book: DayBook, lairIdsNear: (px: number, py: number, reach: number) => number[],
 *   spawnIdsNear: (px: number, py: number, reach: number) => number[], locationAt: (px: number, py: number) => any,
 *   playerPixel: () => { x: number, y: number }, insideKey: () => (string | null), questMachine: () => any,
 *   nowMs?: () => number, every?: (run: () => void, ms: number) => any, stopEvery?: (handle: any) => void }} deps
 *   `locationAt` what the world stands on a pixel now; `insideKey` the dungeon entered (`dungeon:<id>`), or null
 */
export function createDungeonDayHost({
  book,
  lairIdsNear,
  spawnIdsNear,
  locationAt,
  playerPixel,
  insideKey,
  questMachine,
  nowMs = Date.now,
  every = setInterval,
  stopEvery = clearInterval,
}) {
  let askedCell = '';
  /** @type {?number} */
  let insideId = null;
  /** @type {?{ id: number, at: number }} */
  let saved = null;
  /** @type {Map<string, number>} each quest holder and the dungeon it holds */
  const questHeld = new Map();

  /** Asks for the lairs and spawned dungeons around the player once each time it comes into another cell. */
  function askAround() {
    const pixel = playerPixel();
    const cellX = Math.floor(pixel.x / LAIR_CELL);
    const cellY = Math.floor(pixel.y / LAIR_CELL);
    const cell = `${cellX},${cellY}`;
    if (cell === askedCell) return;
    askedCell = cell;
    const middle = LAIR_CELL / 2;
    const spawns = spawnIdsNear(cellX * LAIR_CELL + middle, cellY * LAIR_CELL + middle, SPAWN_ROLLS_REACH);
    book.want([...lairIdsNear(pixel.x, pixel.y, DAY_ROLLS_REACH), ...spawns]);
  }

  /** Lets go of the entered dungeon once the player is out of it, and of a save's roll no load re-entered. */
  function letGoBehind() {
    const here = dungeonIdOfKey(insideKey());
    if (insideId !== null && here !== insideId) {
      book.release(insideId, INSIDE);
      insideId = null;
    }
    if (saved && saved.id !== here && nowMs() - saved.at > SAVED_ROLL_HOLD_MS) {
      book.release(saved.id, SAVED);
      saved = null;
    }
  }

  /** Holds each running quest's roll, and lets go of those whose quest or place is gone. */
  function holdQuests() {
    const wanted = new Map(questDayRolls(questMachine()).map((hold) => [hold.holder, hold]));
    for (const [holder, id] of questHeld)
      if (!wanted.has(holder)) {
        book.release(id, holder);
        questHeld.delete(holder);
      }
    for (const [holder, hold] of wanted)
      if (!questHeld.has(holder) && book.hold(hold.mapId, hold.dayRoll, holder)) questHeld.set(holder, hold.mapId);
  }

  function tick() {
    askAround();
    letGoBehind();
    holdQuests();
  }

  const ticker = every(tick, DAY_ROLLS_TICK_MS);

  return {
    tick,
    /**
     * At a rerolling dungeon's door: waits a moment for its roll, holds the roll in force while the player is inside,
     * and hands the door the dungeon as that roll lays it. Always answers true: a roll that does not come leaves the
     * map id's layout.
     * @param {any} hit the door's hit, its `dfLocation` the dungeon as the exterior stood it
     */
    async enter(hit) {
      const id = hit?.dfLocation?.mapTableData?.mapId;
      const pixel = isRerollingId(id) ? rerollingPixelOf(id) : null;
      if (!pixel) return true;
      await book.ready(id, DAY_ROLL_ENTRY_WAIT_MS);
      if (insideId !== null && insideId !== id) book.release(insideId, INSIDE);
      book.hold(id, book.inForce(id), INSIDE);
      insideId = id;
      if (saved?.id === id) {
        book.release(id, SAVED);
        saved = null;
      }
      const laid = locationAt(pixel[0], pixel[1]);
      if (laid && laid !== hit.dfLocation && laid.mapTableData?.mapId === id) hit.dfLocation = laid;
      return true;
    },
    /**
     * A load that re-enters the dungeon a save was taken in: holds the roll the save kept, or the map id's own layout for
     * a save made before rolls, so the saved place and foes land on the layout they were saved on.
     * @param {any} dungeonRecord the save's `dungeon` record (`{ pixel, mapId, dayRoll? }`)
     */
    holdSaved(dungeonRecord) {
      const id = dungeonRecord?.mapId;
      if (!isRerollingId(id)) return;
      if (saved && saved.id !== id) book.release(saved.id, SAVED);
      saved = null;
      const kept = dungeonRecord.dayRoll ?? { day: book.day(), roll: null };
      if (book.hold(id, kept, SAVED)) saved = { id, at: nowMs() };
    },
    /** Stops the reads: the page is leaving the world. */
    stop() {
      stopEvery(ticker);
      book.stop();
    },
  };
}
