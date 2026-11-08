// @ts-check
// THE TEST ROOM'S DOORS ONCE THE PLAYER STANDS (systems/testRoom.js). The music door's songs are learnt here, not at
// the boot, because the boot's end lays the songbook fresh. Its tavern is walked into through the town's own door as
// soon as the tavern's block stands: tried each TAVERN_RETRY_MS while the ring still builds, given up only once it has
// built. The forge hall stands in front of the player as soon as they stand. The world host calls testRoomFrame once a
// frame from its spawn gate; with no door asked it does nothing.
import { learnTestSongs, TEST_MUSIC, TEST_MUSIC_TEXT } from '../systems/testRoom.js';
import { createForgeHall } from './forgeHall.js';
import { hostPaused } from '../ui/input.js';

/** How often the tavern's door is tried while the ring round the player still builds, ms. */
export const TAVERN_RETRY_MS = 1000;
const nowMs = () => globalThis.performance?.now?.() ?? Date.now();

/** @type {{ songs: boolean, tavern: 'waiting' | 'entering' | null, tryAt: number, hall: boolean } | null} what the door still asks */
let wanted = null;
/** @type {ReturnType<typeof createForgeHall> | null} */
let hall = null;

/** The boot's Test Room entry (testRoom.js testEntryById): which of the doors' steps wait for the first stand. */
export function wantTestRoomDoors(/** @type {any} */ entry) {
  wanted = entry?.music || entry?.hall ? { songs: !!entry.music, tavern: entry.music ? 'waiting' : null, tryAt: 0, hall: !!entry.hall } : null;
}

/**
 * One frame. `busy` is the ring still building round the player (truthy until the town's doors stand); `say` the
 * HUD's speaker (townTalk). The modes' `restoreInterior` walks the tavern's door as a load does; it finds no door
 * while the tavern's block is still to build, and the door is tried again.
 * @param {boolean} spawned @param {any} modes @param {any} foes the street's pool (exteriorFoes.js)
 * @param {any} player @param {any} cam @param {unknown} busy @param {{ say: (line: string) => void }} talk
 */
export function testRoomFrame(spawned, modes, foes, player, cam, busy, talk, now = nowMs()) {
  hall?.frame();
  if (!wanted || !spawned) return;
  const asked = wanted;
  if (asked.songs) {
    learnTestSongs();
    asked.songs = false;
  }
  if (asked.tavern === 'waiting' && now >= asked.tryAt && (modes?.mode ?? 'exterior') === 'exterior') {
    asked.tavern = 'entering';
    const built = !busy;
    Promise.resolve(modes?.restoreInterior?.({ door: TEST_MUSIC.door }, null, { strictDoor: true }))
      .then((inside) => {
        if (!inside && !built) {
          asked.tavern = 'waiting';
          asked.tryAt = nowMs() + TAVERN_RETRY_MS;
          return;
        }
        asked.tavern = null;
        console.log(`[testroom] the tavern: ${inside ? 'inside' : 'not reached'}`);
        talk.say(inside ? TEST_MUSIC_TEXT.inside : TEST_MUSIC_TEXT.outside);
      })
      .catch((e) => {
        asked.tavern = null;
        console.warn('[testroom] the tavern was not reached', e);
        talk.say(TEST_MUSIC_TEXT.outside);
      });
  }
  if (asked.hall) {   // the ground under the player is enough: the pool lands each foe as its sprite comes
    asked.hall = false;
    hall?.dispose();
    // its keys are play's: never under a window, nor anywhere but the street it stands in
    hall = createForgeHall({ foes, player, cam, say: (line) => talk.say(line), free: () => hostPaused() !== true && (modes?.mode ?? 'exterior') === 'exterior' });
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
