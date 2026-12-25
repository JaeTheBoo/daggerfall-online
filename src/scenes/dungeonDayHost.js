// @ts-check
// The day's dungeon rolls wired to the world (net/dungeonDayBook.js keeps them). The lairs and spawned dungeons around
// the player are asked for ahead, and every lair the player has found, for the map to name. At a door the page waits a
// moment for the dungeon's roll, then holds it while the player is inside. A quest's site, the remains of the family's
// fallen, a loaded save and a Recall's anchor hold the roll their dungeon was laid from. A roll that arrives or moves
// stands its dungeon again.
import { discoveryGeneration, foundMadePlaces } from '../systems/discovery.js';
import { isShelved } from '../systems/quest/quest.js';
import { isRerollingId, isSpawnWorldId, lairCellOfId } from '../net/madeDungeonIds.js';
import { LAIR_CELL, lairSite } from '../world/tamrielDungeons.js';
import { worldLanePixel } from '../world/worldWide/worldLanes.js';
import { dungeonIdOfKey } from '../systems/save/save.js';

/** @typedef {ReturnType<typeof import('../net/dungeonDayBook.js').createDungeonDayBook>} DayBook */

/** @typedef {{ line: string, id: string, place: any }} RemainsRow one of the family's fallen, and where they lie */

/**
 * A roll kept for a dungeon that rerolls: who keeps it, the dungeon's map id, and the roll with its day. A null `dayRoll`
 * is what a record made on the map id's own layout keeps, one from before the rolls among them.
 * @typedef {{ holder: string, mapId: number, dayRoll: ?{ day: number, roll: any } }} KeptRoll
 */

/** The lairs asked for ahead: those within two cells of the player, so a lair is rolled before it comes into view. */
export const DAY_ROLLS_REACH = 2 * LAIR_CELL;
/** The spawned dungeons asked for ahead: those in the player's cell and the cells beside it, counted from the cell's
 *  middle, so each pixel the land view builds stands its spawn on its roll wherever the player goes in the cell. */
export const SPAWN_ROLLS_REACH = LAIR_CELL + LAIR_CELL / 2;
/** How long a dungeon's door waits for its roll. Past it, a lair is laid on its map id's own layout and a spawned dungeon
 *  on its own roll (world/dungeon/spawnOfDay.js ownSpawnEntryOf). */
export const DAY_ROLL_ENTRY_WAIT_MS = 4000;
/** How often the player's cell, the dungeon entered and the quests' sites are read. */
export const DAY_ROLLS_TICK_MS = 2000;
/** How long a save's or an anchor's roll is held for the load or the Recall to re-enter its dungeon, and an entered
 *  dungeon's for the player to stand in it. */
export const SAVED_ROLL_HOLD_MS = 60_000;

/**
 * What the world hands the host. `locationAt` is what it stands on a pixel now, `insideKey` the dungeon entered
 * (`dungeon:<id>`) or null, and `remains` where the family's fallen lie.
 * @typedef {{ book: DayBook, lairIdsNear: (px: number, py: number, reach: number) => number[],
 *   spawnIdsNear: (px: number, py: number, reach: number) => number[], locationAt: (px: number, py: number) => any,
 *   playerPixel: () => { x: number, y: number }, insideKey: () => (string | null), questMachine: () => any }} WorldReads
 */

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
 * The rolls the quests running now keep: each dungeon site past the Bay with the roll its markers were chosen on, one for
 * each quest and place. A quest names its dungeon to the player before it puts anything there, and some never do, so
 * every site is kept from the quest's start and not from its site link's. A quest set aside keeps none.
 * @param {any} machine the quest machine (systems/quest/machine.js)
 * @returns {KeptRoll[]}
 */
export function questDayRolls(machine) {
  const holds = [];
  for (const quest of machine?.quests?.values() ?? []) {
    if (quest.questTombstoned || isShelved(quest)) continue;
    for (const resource of quest.resources.values()) {
      const site = resource.isPlace ? resource.siteDetails : null;
      if (!site || !isRerollingId(site.mapId)) continue;
      holds.push({
        holder: `quest:${quest.uid}:${resource.symbol.name}`,
        mapId: site.mapId,
        dayRoll: site.dayRoll ?? null,
      });
    }
  }
  return holds;
}

/**
 * The rolls the remains of the family's fallen keep: each who lies in a dungeon past the Bay, with the roll it was laid
 * from when they fell. Their things lie at a spot of that layout, so an heir finds them there on a later day.
 * @param {RemainsRow[]} rows the line's lying remains (scenes/legacyHost.js remainsWhere)
 * @returns {KeptRoll[]}
 */
export function remainsDayRolls(rows) {
  const holds = [];
  for (const { line, id, place } of rows) {
    if (!place?.dungeon) continue;
    const mapId = dungeonIdOfKey(place.dungeon.key) ?? place.mapId;
    if (isRerollingId(mapId))
      holds.push({ holder: `remains:${line}:${id}`, mapId, dayRoll: place.dungeon.dayRoll ?? null });
  }
  return holds;
}

/** `foundPlaces` lists the places past the Bay the player has found, and `foundGeneration` moves when that list does.
 * @typedef {{ remains?: () => RemainsRow[], foundPlaces?: () => Array<{ mapId: number }>, foundGeneration?: () => number,
 *   nowMs?: () => number, every?: (run: () => void, ms: number) => any, stopEvery?: (handle: any) => void }} HostOptions */

/**
 * The day's rolls wired to the world: asked for around the player, waited for at a dungeon's door, and held.
 * @param {WorldReads & HostOptions} deps
 */
export function createDungeonDayHost({
  book,
  lairIdsNear,
  spawnIdsNear,
  locationAt,
  playerPixel,
  insideKey,
  questMachine,
  remains = () => [],
  foundPlaces = foundMadePlaces,
  foundGeneration = discoveryGeneration,
  nowMs = Date.now,
  every = setInterval,
  stopEvery = clearInterval,
}) {
  let askedCell = '';
  /** @type {?number} the found places' generation the found lairs were last asked for at */
  let askedFound = null;
  /** @type {?{ id: number, at: number, wasIn: boolean }} the dungeon entered, and whether the player has stood in it */
  let entered = null;
  /** @type {?{ id: number, at: number }} */
  let saved = null;
  /** @type {Map<string, number>} each quest and each of the fallen that holds a roll, with the dungeon it holds */
  const keepers = new Map();

  /** The roll a record keeps: its own, or the map id's own layout for one that kept none. @param {any} dayRoll */
  const rollKept = (dayRoll) => dayRoll ?? { day: book.day(), roll: null };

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

  /** Asks for the lairs the player has found, wherever they stand, each time the found places move: the map and its find
   *  box name a lair by the roll in force, and one far away would go by a name it no longer has. The book asks again for
   *  every roll it keeps when the day turns. */
  function askFound() {
    const generation = foundGeneration();
    if (generation === askedFound) return;
    askedFound = generation;
    book.want(
      foundPlaces()
        .map((place) => place.mapId)
        .filter((id) => lairCellOfId(id) !== null),
    );
  }

  /** Lets go of the dungeon entered. */
  function letGoOfEntered() {
    if (entered) book.release(entered.id, INSIDE);
    entered = null;
  }

  /** Lets go of the entered dungeon once the player is out of it, never while it still builds, and of a save's roll no
   *  load re-entered. */
  function letGoBehind() {
    const here = dungeonIdOfKey(insideKey());
    if (entered && here === entered.id) entered.wasIn = true;
    else if (entered && (entered.wasIn || nowMs() - entered.at > SAVED_ROLL_HOLD_MS)) letGoOfEntered();
    if (saved && saved.id !== here && nowMs() - saved.at > SAVED_ROLL_HOLD_MS) {
      book.release(saved.id, SAVED);
      saved = null;
    }
  }

  /** Holds the roll of each running quest and of each of the fallen, and lets go once the quest's place or the remains
   *  are gone. */
  function holdKept() {
    const kept = [...questDayRolls(questMachine()), ...remainsDayRolls(remains())];
    const wanted = new Map(kept.map((hold) => [hold.holder, hold]));
    for (const [holder, id] of keepers)
      if (!wanted.has(holder)) {
        book.release(id, holder);
        keepers.delete(holder);
      }
    for (const [holder, hold] of wanted)
      if (!keepers.has(holder) && book.hold(hold.mapId, rollKept(hold.dayRoll), holder)) keepers.set(holder, hold.mapId);
  }

  function tick() {
    askAround();
    askFound();
    letGoBehind();
    holdKept();
  }

  /** Holds `dayRoll` for dungeon `id` until the player is inside it, or the wait is past. A dungeon the player has just
   *  come out of, however soon, is let go of first, so the roll it was entered on gives way.
   *  @param {number} id @param {any} dayRoll */
  function holdForReturn(id, dayRoll) {
    if (!isRerollingId(id)) return;
    if (dungeonIdOfKey(insideKey()) !== entered?.id) letGoOfEntered();
    if (saved && saved.id !== id) book.release(saved.id, SAVED);
    saved = null;
    if (book.hold(id, rollKept(dayRoll), SAVED)) saved = { id, at: nowMs() };
  }

  const ticker = every(tick, DAY_ROLLS_TICK_MS);

  return {
    tick,
    /**
     * At a rerolling dungeon's door: waits a moment for its roll, holds the roll in force while the player is inside,
     * and hands the door the dungeon as that roll lays it. Always answers true: a roll that does not come leaves the
     * dungeon as it stands with none.
     * @param {any} hit the door's hit, its `dfLocation` the dungeon as the exterior stood it
     */
    async enter(hit) {
      const id = hit?.dfLocation?.mapTableData?.mapId;
      const pixel = isRerollingId(id) ? rerollingPixelOf(id) : null;
      if (!pixel) return true;
      await book.ready(id, DAY_ROLL_ENTRY_WAIT_MS);
      if (entered?.id !== id) letGoOfEntered();
      book.hold(id, book.inForce(id), INSIDE);
      entered = { id, at: nowMs(), wasIn: false };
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
      holdForReturn(dungeonRecord?.mapId, dungeonRecord?.dayRoll);
    },
    /**
     * A Recall back into the dungeon its anchor was set in: holds the roll the dungeon was laid from then, so the anchor's
     * spot is a spot of the layout the player lands in.
     * @param {any} anchor the Recall's anchor (systems/teleportAnchor.js makeAnchor), set inside a dungeon
     */
    holdAnchor(anchor) {
      const laid = locationAt(anchor.pixel.x, anchor.pixel.y);
      holdForReturn(laid?.mapTableData?.mapId, anchor.dungeon?.dayRoll);
    },
    /** Stops the reads: the page is leaving the world. */
    stop() {
      stopEvery(ticker);
      book.stop();
    },
  };
}
