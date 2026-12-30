// @ts-check
// What special gems hold on an enemy of a game server's room, by the enemy's record: slowed, rooted, ice, stone or fooled
// (`gh`), where the copy stands that fools it (`gl`), and its last shove (`gp`). The page that leads the enemy has its
// brain obey them, and every page has them to draw.
import { setServedHolds, shoveFoe } from '../systems/specialGems/foeHolds.js';

/** @typedef {{ i?: number, gh?: number, gl?: number[], gp?: [number, number, number] }} HoldsRecord */

const isPlace = (/** @type {unknown} */ place) =>
  Array.isArray(place) && place.length === 3 && place.every((value) => Number.isFinite(value));

/**
 * One enemy's holds, as its record says them. `onPage` turns a place of the room into the page's, and is null for an
 * enemy whose brain another machine runs.
 * @param {any} foe @param {HoldsRecord} record @param {((place: number[]) => number[] | null) | null} onPage
 */
export function gemHolds(foe, record, onPage) {
  if (!foe?.entity || foe.dead) return;
  setServedHolds(
    foe.entity,
    record.gh,
    onPage && isPlace(record.gl) ? onPage(/** @type {number[]} */ (record.gl)) : null,
  );
  if (!onPage || !isPlace(record.gp)) return;
  const [count, east, north] = /** @type {[number, number, number]} */ (record.gp);
  const seen = foe.gemShoveSeen?.of === record.i ? foe.gemShoveSeen.count : 0;
  if (count <= seen) return;
  foe.gemShoveSeen = { of: record.i, count };
  shoveFoe(foe.entity, east, north);
}

/** The records of a frame's list that name an enemy. @param {unknown} list @returns {HoldsRecord[]} */
const recordsOf = (list) => (Array.isArray(list) ? list.filter((record) => Number.isInteger(record?.i)) : []);

/** The holds of a dungeon's enemies in one `foes` frame, on the page's copies of them. @param {any} scene the dungeon
 *  @param {{ f?: HoldsRecord[], x?: HoldsRecord[] }} data */
export function showGemHolds(scene, { f, x }) {
  const foes = scene?.foes ?? [];
  for (const record of recordsOf(f))
    gemHolds(foes.find((/** @type {any} */ foe) => foe?._surI === record.i) ?? foes[record.i ?? -1], record, null);
  for (const record of recordsOf(x))
    gemHolds(
      foes.find((/** @type {any} */ foe) => foe?._encId === record.i),
      record,
      null,
    );
}
