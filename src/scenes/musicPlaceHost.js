// @ts-check
// The facts the music tags read in the streaming world, gathered each frame from what the world host knows: the region
// and climate of the player's pixel, the dungeon's foes, the fight, and the names of the place and the building.

import { foeAlerted } from '../systems/encounters.js';
import { climateTagOf, createFightHold, dungeonFoeFamily, regionTagsOf } from '../systems/song/musicPlace.js';

/** The tag facts of one frame, as the music director reads them.
 *  @typedef {{ region: TagFact, climate: TagFact, enemies: TagFact, mode: TagFact, location: TagFact }} PlaceFacts */
/**
 * The world host's music place.
 * @param {MusicPlaceReads} reads  the host's answers, each read at the frame
 * @returns {{ facts: () => PlaceFacts }}
 */
export function createMusicPlaceHost(reads) {
  const now = reads.now ?? (() => performance.now());
  const fightHold = createFightHold();
  let familyDungeon = null;
  let family = null;
  /** The dungeon's foe family, read once a visit: the table does not change while the player is in it. */
  const familyOf = (dungeon) => {
    if (dungeon !== familyDungeon) family = dungeon ? dungeonFoeFamily(dungeon) : null;
    familyDungeon = dungeon;
    return family;
  };
  return {
    facts() {
      const mode = reads.mode();
      const { x, y } = reads.pixel();
      const dungeon = mode === 'dungeon' ? reads.dungeonLocation() : null;
      const place = dungeon ?? (mode !== 'exterior' || reads.inLocationRect() ? reads.location() : null);
      const names = [place?.name, mode === 'interior' ? reads.building()?.name : null].filter(Boolean);
      const fighting = reads.otherFight() || reads.foes().some(foeAlerted);
      return {
        region: regionTagsOf(reads.regionAt(x, y)),
        climate: climateTagOf(reads.climateAt(x, y)),
        enemies: familyOf(dungeon),
        mode: fightHold.update(fighting, now()),
        location: names.length ? names : null,
      };
    },
  };
}

/** @typedef {import('../systems/song/taggedSongManager.js').TagFact} TagFact */
/** The world host's answers: its mode ('exterior', 'interior' or 'dungeon'), the player's map pixel, the region and
 *  climate at a pixel, the pixel's location and whether the player is in its bounds, the dungeon and building the
 *  player is in, the foes about them, a fight no foe pool holds (a duel, a bout, a ship) and a clock in milliseconds.
 *  @typedef {{ mode: () => string, pixel: () => { x: number, y: number }, regionAt: (x: number, y: number) => number,
 *    climateAt: (x: number, y: number) => number, location: () => any, inLocationRect: () => boolean,
 *    dungeonLocation: () => any, building: () => any, foes: () => readonly any[], otherFight: () => boolean,
 *    now?: () => number }} MusicPlaceReads */
