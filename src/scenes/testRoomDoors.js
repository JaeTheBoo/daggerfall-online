// @ts-check
// THE TEST ROOM'S DOORS ONCE THE PLAYER STANDS (systems/testRoom.js). The music door's songs are learnt here, not at
// the boot, because the boot's end lays the songbook fresh. Its tavern is walked into through the town's own door
// once the city around the start has built. The forge hall stands in front of the player as soon as they stand. The
// world host calls testRoomFrame once a frame from its spawn gate; with no door asked it does nothing.
import { learnTestSongs, TEST_MUSIC, TEST_MUSIC_TEXT } from '../systems/testRoom.js';
import { createForgeHall } from './forgeHall.js';

/** @type {{ songs: boolean, tavern: 'waiting' | 'entering' | null, hall: boolean } | null} what the door still asks */
let wanted = null;
/** @type {ReturnType<typeof createForgeHall> | null} */
let hall = null;

/** The boot's Test Room entry (testRoom.js testEntryById): which of the doors' steps wait for the first stand. */
export function wantTestRoomDoors(/** @type {any} */ entry) {
  wanted = entry?.music || entry?.hall ? { songs: !!entry.music, tavern: entry.music ? 'waiting' : null, hall: !!entry.hall } : null;
}

/**
 * One frame. `busy` is the ring still building round the player (truthy until the town's doors stand); `say` the
 * HUD's speaker (townTalk). The modes' `restoreInterior` walks the tavern's door as a load does.
 * @param {boolean} spawned @param {any} modes @param {any} foes the street's pool (exteriorFoes.js)
 * @param {any} player @param {any} cam @param {unknown} busy @param {{ say: (line: string) => void }} talk
 */
export function testRoomFrame(spawned, modes, foes, player, cam, busy, talk) {
  hall?.frame();
  if (!wanted || !spawned) return;
  const asked = wanted;
  if (asked.songs) {
    learnTestSongs();
    asked.songs = false;
  }
  if (asked.tavern === 'waiting' && !busy && (modes?.mode ?? 'exterior') === 'exterior') {
    asked.tavern = 'entering';
    Promise.resolve(modes?.restoreInterior?.({ door: TEST_MUSIC.door }, null, { strictDoor: true }))
      .then((inside) => {
        console.log(`[testroom] the tavern: ${inside ? 'inside' : 'not reached'}`);
        talk.say(inside ? TEST_MUSIC_TEXT.inside : TEST_MUSIC_TEXT.outside);
      })
      .catch((e) => {
        console.warn('[testroom] the tavern was not reached', e);
        talk.say(TEST_MUSIC_TEXT.outside);
      })
      .finally(() => { asked.tavern = null; });
  }
  if (asked.hall) {   // the ground under the player is enough: the pool lands each foe as its sprite comes
    asked.hall = false;
    hall?.dispose();
    hall = createForgeHall({ foes, player, cam, say: (line) => talk.say(line) });
    hall.stand();
  }
  if (!asked.songs && !asked.tavern && !asked.hall && wanted === asked) wanted = null;
}

/** Forget the doors (tests). */
export function _resetTestRoomDoors() {
  hall?.dispose();
  hall = null;
  wanted = null;
}
