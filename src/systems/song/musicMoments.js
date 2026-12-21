// @ts-check
// The game's moments that play scores of their own, and each one's songs: the title screen, the intro and the made
// scores. A song the player tags with a moment's special tag plays in place of the moment's own.

import { GATE_SONGS, gateScoreSongs } from '../gate/gateScore.js';
import { HOUR_SONGS, sdScoreSongs } from '../superDungeon/sdScore.js';
import { ARENA_SONGS, arenaScoreSongs } from '../arena/arenaScore.js';
import { SEA_SONGS, seaScoreSongs } from '../soundscape/seaScore.js';
import { SPIRE_BAND_SONGS, SPIRE_SONGS, spireScoreSongs } from '../eliteGates/egScore.js';
import { INTRO_SONG } from '../introScore.js';

/** The title screen's songs, the first the archive holds playing: DFU's start scene song, then a stand-in. */
export const TITLE_SONGS = Object.freeze(['5STRONG.HMI', '03.HMI']);

/** Each moment's songs, by its special tag. The court's are DFU's playlist, and play through the tags. */
export const MOMENT_SONGS = Object.freeze({
  title: TITLE_SONGS,
  intro: Object.freeze([INTRO_SONG]),
  oblivionGate: Object.freeze(Object.values(GATE_SONGS)),
  hour: Object.freeze(Object.values(HOUR_SONGS)),
  arena: Object.freeze(Object.values(ARENA_SONGS)),
  sea: Object.freeze(Object.values(SEA_SONGS)),
  spire: Object.freeze(Object.values(SPIRE_SONGS)),
});

/**
 * The made scores' songs as their makers give them with no moment under way (a spire's halls by each band), for a
 * preview that plays one before its moment has made it. The intro's theme is a recording, not one of these.
 * @returns {{ name: string }[]}
 */
export function madeMomentSongs() {
  const spireBands = SPIRE_BAND_SONGS.map((_, band) => spireScoreSongs({ band }));
  const makers = [gateScoreSongs(), sdScoreSongs(), arenaScoreSongs(), seaScoreSongs(), ...spireBands];
  const byName = new Map(makers.flatMap((songs) => Object.values(songs)).map((song) => [song.name, song]));
  return [...byName.values()];
}
