// The player's music as the tests keep it: a song file as a picker hands one over, and a store of their own in memory.
import { memoryKeyedStore } from '../src/systems/keyedBrowserStore.js';
import { usePlayerMusicStore, registerPlayerMusic } from '../src/systems/song/playerMusicStore.js';

/** A song file as a picker hands it: a Blob with a name. */
export const songFile = (name, bytes = [1, 2, 3]) => Object.assign(new Blob([new Uint8Array(bytes)]), { name });

/** A fresh store in memory, the music put in play from it. */
export async function freshPlayerMusic() {
  usePlayerMusicStore(memoryKeyedStore());
  await registerPlayerMusic();
}
