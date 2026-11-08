// The client's half of the server's count of this player's health (game-server/src/seatVitals.js). While a game server
// runs a dungeon's foes and its welcome says it counts this player's health, this client reports its health, magicka
// and fatigue when they move, with the last word of the count it applied and the potions it drank. A `harm` frame's
// word is applied as it lands. The server's `vit` frame cuts this player's health by what it could not account for, or
// calls this player dead: the death runs through the player's own death, as any other does.
import { readGsVitDown, GS_VIT_REPORT_MS } from '../net/gsWire.js';
import { DECLARE, DECLARES_PER_REPORT } from '../net/wild/pvpVitals.js';
import { forcePlayerDeath, surfacePlayer } from '../characters/playerEntity.js';
import { maxFatigue } from '../systems/statMods.js';
import { setPotionListener } from '../combat/pvpPotions.js';

/** A potion's kind as a report declares it. */
const DECLARED = Object.freeze({ health: DECLARE.hpPotion, magicka: DECLARE.mpPotion, other: DECLARE.otherPotion });

/**
 * `modes` is the world's mode machine. `live` answers whether the server runs this dungeon's foes, `send` puts a frame
 * on its socket, and `entity` is the player.
 * @param {any} modes @param {{ live: () => boolean, send: (frame: object) => boolean, entity: any }} io
 */
export function createGsVitalsHost(modes, { live, send, entity }) {
  let on = false;
  let n = 0;
  let w = 0;
  let sentAt = -Infinity;
  let last = '';
  /** @type {number[]} */
  const drunk = [];
  const served = () => on && live() && modes?.mode === 'dungeon';
  setPotionListener((kinds) => {
    if (!served()) return;
    for (const kind of kinds) if (DECLARED[kind] && drunk.length < DECLARES_PER_REPORT) drunk.push(DECLARED[kind]);
  });

  /** What the player's vitals are now, as a report says them: whole numbers, never more than the player holds. */
  const vitals = () => {
    const e = entity;
    const whole = (/** @type {unknown} */ value) => (Number.isFinite(value) ? Math.max(0, Math.floor(/** @type {number} */ (value))) : 0);
    return { h: whole(e.health), hm: whole(e.maxHealth), m: whole(e.magicka), mm: whole(e.maxMagicka), f: whole(e.fatigue), fm: whole(maxFatigue(e)) };
  };

  return {
    /** What the hello says: this client reports its health. */
    hello: () => ({ vt: 1 }),
    /** The welcome's word: the server counts this player's health, or it does not. Each welcome starts the reports afresh. */
    welcome(counted) {
      on = counted === true;
      n = 0;
      w = 0;
      last = '';
      sentAt = -Infinity;
      drunk.length = 0;
    },
    /** A `harm` frame went through the dungeon: its word is applied, whether the blow landed or was dropped. */
    saw(harm) {
      if (on && Number.isSafeInteger(harm?.w) && harm.w > w) w = harm.w;
    },
    /** A `vit` frame: a cut off this player's health, never to below 1, or a death the server called. */
    apply(frame) {
      const down = on ? readGsVitDown(frame) : null;
      if (!down) return false;
      w = Math.max(w, down.w);
      if (down.d) return forcePlayerDeath(entity);
      if (!(entity.health > 0)) return false;
      entity.health = Math.max(1, entity.health - down.c);
      surfacePlayer();
      return true;
    },
    /** Once a motor update: a report when the vitals moved, a word came or a potion was drunk, at most every GS_VIT_REPORT_MS. */
    pump(nowMs) {
      if (!served() || nowMs - sentAt < GS_VIT_REPORT_MS) return false;
      const now = vitals();
      const key = `${w},${now.h},${now.hm},${now.m},${now.mm},${now.f},${now.fm}`;
      if (key === last && !drunk.length) return false;
      n++;
      const told = drunk.splice(0, drunk.length);
      if (!send({ t: 'vit', n, w, ...now, ...(told.length ? { u: told } : {}) })) {
        drunk.unshift(...told);
        return false;
      }
      last = key;
      sentAt = nowMs;
      return true;
    },
    /** The socket closed or left the room: nothing is reported. */
    stop() {
      on = false;
    },
    get on() {
      return on;
    },
  };
}
