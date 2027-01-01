// What a dungeon room keeps past its drop. A room the server drops EMPTY_KEEP_MS after its last seat left would
// otherwise forget its dead and its loot, and its next build would stand every foe and mint every pile again. So the
// drop keeps the level, the day and the pack level its roster stood at, each dead layout foe with its death on the wall
// clock and where it lies, and the loot's containers (loot.js keep). The next build of the room stands as it stood and
// takes them back. The keep lasts the dungeon's respawn time past the drop, since by then every foe and pile has come
// back on its own.
// A room worker hands each keep to the main thread (pool.js), which hands it to the worker that next builds the room.

/** The most dungeons kept at once; the least recently used goes first. */
export const KEPT_ROOMS_MAX = 128;

/** Dropped rooms' keeps by room key, bounded and each past its time let go. `clock` is the wall clock in ms. */
export class KeptRooms {
  constructor({ max = KEPT_ROOMS_MAX, clock = () => Date.now() } = {}) {
    this.max = max;
    this.clock = clock;
    /** @type {Map<string, any>} */
    this.rooms = new Map();
  }

  get size() {
    return this.rooms.size;
  }

  /** Keeps a room's keep, or lets the room's go for none. */
  put(key, kept) {
    this.rooms.delete(key);
    if (!kept) return;
    this.rooms.set(key, kept);
    while (this.rooms.size > this.max) this.rooms.delete(this.rooms.keys().next().value);
  }

  /** A room's keep while it lasts, or null. */
  get(key) {
    const kept = this.rooms.get(key);
    if (!kept) return null;
    this.rooms.delete(key);
    if (!(kept.until > this.clock())) return null;
    this.rooms.set(key, kept);
    return kept;
  }
}

/**
 * A room's foes and loot as its drop keeps them, or null for a room whose layout never stood. `foes` is the room's
 * RoomFoes; a death on its tick clock is put on the loot's wall clock, which outlives the thread.
 */
export function keepRoom(foes) {
  if (!foes?.laidOut) return null;
  const wall = Math.trunc(foes.loot.clock());
  // a foe an abyss destroyed is its build's own, dead again on every build, and has no hour to keep
  const dead = foes.foes
    .filter((f) => f.dead && !f.src?.abyssGone)
    .map((f) => [f.i, f.t, Number.isFinite(f.killedWall) ? f.killedWall : wall - Math.max(0, foes.nowMs - f.killedMs), [...f.ai.feet]]);
  // `w`: when it was kept, so a keep older than one the room's memory read is not taken over it (rooms.js offer)
  return { level: foes.playerLevel, day: foes.rosterDay, pack: foes.packLevel, until: wall + foes.respawnMs, w: wall, dead, boxes: foes.loot.keep() };
}

/**
 * A new build takes a keep's dead back: each dead foe of its species falls again where it lay, before the room streams
 * it. A death's tick stamp waits for the room's next tick (settleKeptDead), which knows the thread's clock.
 */
export function restoreDead(built, kept) {
  for (const [i, t, at, feet] of kept.dead) {
    const f = built[i];
    if (!f || f.t !== t || f.dead) continue;
    f.dead = true;
    f.entity.health = 0;
    f.ai.moving = false;
    f.ai.feet[0] = feet[0];
    f.ai.feet[1] = feet[1];
    f.ai.feet[2] = feet[2];
    f.killedWall = at;
  }
}

/** Each restored death on the room's tick clock, at its first tick. */
export function settleKeptDead(foes, nowMs) {
  const wall = foes.loot.clock();
  for (const f of foes.foes) {
    if (!Number.isFinite(f.killedWall)) continue;
    f.killedMs = nowMs - Math.max(0, wall - f.killedWall);
    delete f.killedWall;
  }
}
