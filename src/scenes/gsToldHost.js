// What the page does with damage it resolved on a foe the game server holds (gsLedHost.js told). The page's copy of
// a held foe takes none of it: its health and its death are the server's records. Where the server rolls the blow
// itself, the page sends nothing, or sends what the server rolls it from, and never a number: the player's own
// shaft or spell (`shot` and `cast` with `on`), a party mate's blow (the mate's own seat sends it), a later round of
// any effect (the server runs the rounds of every effect it landed), a companion's swing or shaft (`ally`,
// game-server/src/allyBlows.js) and a rider's charge (`charge`). Any other number goes up as told, with why (`wy`)
// and the proof the server checks it by: a fall (`fl`) or a quest's kill of its own foe (`qk`). A power's own blow
// (a follow-up, an arc, thorns) is the player's, though no swing, shaft or cast the server rolls: it is told as such.
import { gsToldWhyPart, GS_TOLD_WHY } from '../net/gsWire.js';
import { ownCompanion } from './gsFoeCasts.js';

/** The cause a pool's door names for its next landing on a foe, where the door's own words cannot say it. @type {WeakMap<object, 'fall'|'quest'|'charge'|'power'>} */
const causes = new WeakMap();

/** Names `cause` for the pool's next landing on `f`, and answers `f`. */
function named(/** @type {any} */ f, /** @type {'fall'|'quest'|'charge'|'power'} */ cause) {
  if (f) causes.set(f, cause);
  return f;
}
/** The pool's next landing on `f` is its fall (a pool's ApplyFallDamage): the server checks it by the drop it saw. Answers `f`. */
export const toldFall = (/** @type {any} */ f) => named(f, 'fall');
/** The pool's next landing on `f` is a quest's setting its own foe's health to nothing (questFoeHost.js). Answers `f`. */
export const toldQuestKill = (/** @type {any} */ f) => named(f, 'quest');
/** The pool's next landing on `f` is a rider's charge into it (rrRidingHost.js chargeFoe): the server rolls it. Answers `f`. */
export const toldCharge = (/** @type {any} */ f) => named(f, 'charge');
/** The pool's next landing on `f` is a power's own blow of the player's (systems/playerDoor.js hurtFoe). Answers `f`. */
export const toldPower = (/** @type {any} */ f) => named(f, 'power');

/** The cause named for `f`'s landing now, taken once whether or not the server holds the foe. */
export function toldCause(/** @type {any} */ f) {
  const cause = f ? (causes.get(f) ?? null) : null;
  if (cause) causes.delete(f);
  return cause;
}

/** A companion's number on this page's lane, as the server keeps its stand-in by it: from one up. */
const companionNumber = (/** @type {any} */ c) => [c.seq, c._ownSeq].find((n) => Number.isInteger(n) && n >= 1) ?? null;

const centimetres = (/** @type {number} */ v) => Math.round(v * 100) / 100;

/**
 * `send` puts a frame on the game server's socket; `inRoom(p)` answers a point of the page in the room's frame, or null;
 * `asked(c, f)` says whether companion `c`'s blow on `f` was asked of the server as it came due (gsFoeCasts.js).
 * @param {{ send: (frame: object) => boolean, inRoom: (p: number[]) => number[]|null, asked?: (c: any, f: any) => boolean }} io
 */
export function createGsTold({ send, inRoom, asked = () => false }) {
  return {
    /**
     * Damage `dmg` this page resolved on held foe `f`, the server's number `f._gs`, with its door's `kind`, its
     * striker, its word of the blow (`how`: `fromPlayer`, `peer`, `round`) and the cause its pool named
     * (toldCause). Answers what went up: `ally`, `charge`, `hit`, or null for nothing.
     * @param {any} f @param {string} kind @param {number} dmg @param {any} [striker] @param {any} [how] @param {'fall'|'quest'|'charge'|'power'|null} [cause]
     */
    tell(f, kind, dmg, striker = null, how = null, cause = null) {
      // a mate's blow is sent by the mate's own seat; this one only came here through the relay. A round is of a
      // lasting effect on this page's copy: the server runs the rounds of each it landed, and holds none of the rest
      if (how?.peer || how?.round) return null;
      if (cause === 'charge') return send({ t: 'charge', i: f._gs }) ? 'charge' : null;
      const why = cause === 'power' ? { wy: GS_TOLD_WHY.indexOf('other') } : gsToldWhyPart(kind, how, striker);
      // the player's own shaft and spell are the server's to roll from its `shot` and its `cast`
      if (why.wy == null) return null;
      if (ownCompanion(striker) && (kind === 'melee' || kind === 'arrow')) {
        // a blow asked of the server as it came due has gone up already: this is only the page's own roll of it
        if (asked(striker, f)) return null;
        const n = companionNumber(striker);
        const at = striker.ai?.feet ? inRoom(striker.ai.feet) : null;
        if (n == null || !Number.isInteger(striker.mobileType) || !at) return null;
        return send({ t: 'ally', i: f._gs, xs: 1, n, m: striker.mobileType, f: at.map(centimetres), ...(kind === 'arrow' ? { sh: 1 } : {}) }) ? 'ally' : null;
      }
      // a fall is judged by the drop the server saw, so where the foe came down goes up before it
      const down = cause === 'fall' && f.ai?.feet ? inRoom(f.ai.feet) : null;
      if (down) send({ t: 'led', f: [[f._gs, ...down, f.ai.yaw ?? 0]] });
      const proof = cause === 'fall' ? { fl: 1 } : cause === 'quest' ? { qk: 1 } : {};
      return send({ t: 'hit', i: f._gs, xs: 1, kind: kind === 'arrow' ? 'arrow' : 'spell', dmg, ...why, ...proof }) ? 'hit' : null;
    },
  };
}
