// @ts-check
// The NPCs who play: Daggerfall's own musicians, the flats a building's block stands
// in its rooms (TEXTURE.182's lutist, flutist, flute player and drummer), and the living world's minstrel while it
// plays a tavern or the market. Each plays its instrument's part of the room's set (systems/instruments/liveMusic.js
// npcSongAt): every NPC in one room plays the same song at the same bar, so a tavern's musicians are a band, and every
// player in the room hears the same song at the same moment. A player may join a part they leave free. The minstrel's
// instrument is its own, seeded by its name, and while it plays it stands as Daggerfall's musician of that instrument.
import { setMusicSource, clearMusicSources } from './liveMusic.js';
import { musicianKindOf } from './musicianIds.js';
import { playerDoor } from '../playerDoor.js';
import { worldPixelKey } from '../../world/worldWide/worldGrid.js';
import { worldPixelOk } from '../../net/wire.js';
export { MUSICIAN_FLATS, musicianKindOf, isMusicianFlat, minstrelKindOf, minstrelFlatOf } from './musicianIds.js';

/** An NPC's instrument sounds this far over its feet, m. */
export const NPC_MUSIC_HEIGHT_M = 1.0;

/** The building the player is in, as every player names it: the place's map pixel, then its block and record
 *  (interiorContext.js sets those). The pixel is read off the scene's door once it answers; until then the block and
 *  record alone. Two of one block in one town share a set. */
let _room = /** @type {string | null} */ (null);
let _here = /** @type {number | null} */ (null);
export const setInteriorMusicRoom = (/** @type {string | null} */ key) => {
  _room = typeof key === 'string' && key ? key : null;
  _here = null;
};
export function interiorMusicRoom(door = playerDoor()) {
  if (!_room) return null;
  if (_here == null) {
    try {
      const at = door?.lairHere?.();
      if (worldPixelOk(at?.px) && worldPixelOk(at?.py)) _here = worldPixelKey(at.px, at.py);
    } catch {
      /* asked again next frame */
    }
  }
  return _here == null ? _room : `${_here}:${_room}`;
}
/** The room left: its name let go, unless a newer room has taken it. */
export const leaveInteriorMusicRoom = (/** @type {string} */ key) => {
  if (_room === key) setInteriorMusicRoom(null);
};

/**
 * A room's placed musicians, published this frame (the interior's flat tick): each standing musician its part at its
 * feet. `people` the interior's (interiorContext.js), each `{ textureArchive, textureRecord, drawArchive?, drawRecord?,
 * x, y, z, standBatch }`. Answers how many play.
 */
export function publishPlacedMusicians(/** @type {any[]} */ people, /** @type {string | null} */ room) {
  let n = 0;
  for (const [i, kind] of bandOf(people)) {
    const person = people[i];
    const plays = !!room && !!person?.standBatch;
    setMusicSource(`npc:room:${i}`, plays ? { who: 'npc', part: kind, pos: [person.x, person.y + NPC_MUSIC_HEIGHT_M, person.z], room } : null);
    if (plays) n++;
  }
  return n;
}
/** Which of a room's people are musicians, each with its kind: worked out once a room (its people's pictures are
 *  theirs for as long as they stand), again only if the room's list changes length. */
const _bands = new WeakMap();
function bandOf(/** @type {any[]} */ people) {
  let band = _bands.get(people);
  if (!band || band.size !== people.length) {
    const found = /** @type {[number, string][]} */ ([]);
    people.forEach((person, i) => {
      const kind = musicianKindOf(person?.drawArchive ?? person?.textureArchive, person?.drawRecord ?? person?.textureRecord);
      if (kind) found.push([i, kind]);
    });
    _bands.set(people, (band = { size: people.length, found }));
  }
  return band.found;
}
/** The room left: its musicians fall silent. */
export const clearPlacedMusicians = () => clearMusicSources('npc:room:');
