// @ts-check
// The doors a foe pool tells a death through (src/scenes/foeKill.js), for a rig that runs the pool's own code out of
// its file: the real ones, and a pool where no body gets up again.
import { foeFelled, foeSlainByMe } from '../src/scenes/foeKill.js';

export const KILL_DOORS = Object.freeze({ foeFelled, foeSlainByMe, corpsePrefabs: Object.freeze({ rises: () => false, told() {}, mint: () => null, forget() {} }) });
