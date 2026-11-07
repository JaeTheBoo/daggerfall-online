// @ts-check
// The NPCs who play: Daggerfall's own musicians, the flats a building's block stands
// in its rooms (TEXTURE.182's lutist, flutist, flute player and drummer), and the living world's minstrel while it
// plays a tavern or the market. Each plays its instrument's part of the room's set (systems/instruments/liveMusic.js
// npcSongAt): every NPC in one room plays the same song at the same bar, so a tavern's musicians are a band, and every
// player in the room hears the same song at the same moment. A player may join a part they leave free. The minstrel's
// instrument is its own, seeded by its name, and while it plays it stands as Daggerfall's musician of that instrument.
import { setMusicSource, clearMusicSources } from './liveMusic.js';
import { musicianKindOf } from './musicianIds.js';
export { MUSICIAN_FLATS, musicianKindOf, isMusicianFlat, minstrelKindOf, minstrelFlatOf } from './musicianIds.js';

/** An NPC's instrument sounds this far over its feet, m. */
export const NPC_MUSIC_HEIGHT_M = 1.0;

/** The building the player is in, as every player names it: its block and record (interiorContext.js sets it). */
let _room = /** @type {string | null} */ (null);
export const setInteriorMusicRoom = (/** @type {string | null} */ key) => {
  _room = typeof key === 'string' && key ? key : null;
};
export const interiorMusicRoom = () => _room;

/**
 * A room's placed musicians, published this frame (the interior's flat tick): each standing musician its part at its
 * feet. `people` the interior's (interiorContext.js), each `{ textureArchive, textureRecord, drawArchive?, drawRecord?,
 * x, y, z, standBatch }`. Answers how many play.
 */
export function publishPlacedMusicians(/** @type {any[]} */ people, /** @type {string | null} */ room) {
  let n = 0;
  people.forEach((person, i) => {
    const kind = room && person?.standBatch ? musicianKindOf(person.drawArchive ?? person.textureArchive, person.drawRecord ?? person.textureRecord) : null;
    setMusicSource(`npc:room:${i}`, kind ? { who: 'npc', part: kind, pos: [person.x, person.y + NPC_MUSIC_HEIGHT_M, person.z], room } : null);
    if (kind) n++;
  });
  return n;
}
/** The room left: its musicians fall silent. */
export const clearPlacedMusicians = () => clearMusicSources('npc:room:');
