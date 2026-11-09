// When the page asks the relay to seal its game server pass again (src/net/gsPass.js), for gsShadowHost.js. The game
// server opens a pass only at a hello or an `id` frame, and a seat it names nobody runs no kill of this player's as
// its own. So the page asks when the server says the seat is unnamed, and before the pass it holds runs out, and the
// shadow host sends the new pass up in an `id` frame. An ask waits the relay's GS_PASS_ASK_MS and PASS_ASK_SLACK_MS
// after the last, as the relay strikes one inside its wait, doubling to PASS_ASK_MAX_MS while the seat stays unnamed,
// so a relay or a server that will not name it is seldom asked.
import { GS_PASS_ASK_MS, GS_PASS_RENEW_S, gsPassExpiry } from '../net/gsPass.js';

/** The longest wait between two asks while the seat stays unnamed. */
export const PASS_ASK_MAX_MS = 10 * 60_000;
/** More than the relay's wait, so an ask that crosses the wire faster than the last is never inside it. */
export const PASS_ASK_SLACK_MS = 2000;

/**
 * The asks for one shadow host. `ask()` sends one and says whether it went; `now()` is the host's clock in ms, and
 * `nowS()` the wall clock in seconds that a pass's expiry is read against.
 * @param {{ ask: () => boolean, now: () => number, nowS?: () => number }} o
 */
export function createGsPassAsk({ ask, now, nowS = () => Math.floor(Date.now() / 1000) }) {
  /** Whether the server last said the seat is unnamed, when the last ask went, and the wait after it. */
  let unnamed = false;
  let at = -Infinity;
  let wait = GS_PASS_ASK_MS + PASS_ASK_SLACK_MS;
  /** The pass last read, and when it runs out: read once a pass, as the host asks every frame. */
  let seen = null;
  let ends = null;
  return {
    /** The server's welcome or `id` answer: whether its seat answers to this page's id. @param {boolean} named */
    heard(named) {
      unnamed = !named;
      if (named) wait = GS_PASS_ASK_MS + PASS_ASK_SLACK_MS;
    },
    /**
     * Each frame, with the pass held for this room: asks when the seat is unnamed, or the pass runs out within
     * GS_PASS_RENEW_S, once the wait since the last ask is over.
     * @param {string | null} pass
     */
    pump(pass) {
      if (pass !== seen) {
        seen = pass;
        ends = gsPassExpiry(pass);
      }
      if (!unnamed && (ends == null || ends - nowS() > GS_PASS_RENEW_S)) return;
      const time = now();
      if (time - at < wait || !ask()) return;
      if (at > -Infinity) wait = Math.min(wait * 2, PASS_ASK_MAX_MS);
      at = time;
    },
  };
}
