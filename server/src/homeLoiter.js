// @ts-check
// A loiter a page tells its home (src/systems/loiterHome.js): the hours a character waited, on its own clock. The home
// lets them pass on its held clock (net/realm/heldClock.js heldLoitered), so a raise's wait and a training session's
// count them; the night's wait is live time, which no loiter moves. A loiter takes real seconds to play, so one told
// sooner after the last than it could have run is refused, and a page cannot open a wait by words alone.
import { heldOf, newHeld, loiterFrameOk, loiterHeldOpen, heldLoitered } from '../../src/net/realm/heldClock.js';

const saidHello = (/** @type {any} */ ws) => Boolean(ws?.deserializeAttachment?.()?.hello);

/**
 * A page's loiter: `h` its whole hours. Answers `loitered` with the held waits as they stand after (`w`), or a
 * refusal: `hello`, `shape`, `held`, `busy`, or `soon` (sooner than a loiter of those hours could have run).
 * @param {any} home the Character @param {any} ws @param {any} m
 */
export function loiterTold(home, ws, m) {
  return home._serial(async () => {
    await home._ready();
    const h = home.held;
    const q = Number.isSafeInteger(m?.q) ? m.q : null;
    const no = (/** @type {string} */ why) => home._tellOne(ws, { t: 'loitered', q, ok: false, why, ...home._told(h) });
    if (!h?.owned || !saidHello(ws)) return no('hello');
    if (!loiterFrameOk(m)) return no('shape');
    if (h.lent || h.dead || h.going || typeof h.save !== 'string') return no('held');
    if (!home.gains.take()) return no('busy');
    home._heldFold(h);
    const held = heldOf(h.heldClock) ?? newHeld();
    if (!loiterHeldOpen(held, m.h)) {
      console.log(`held: ${h.id} a loiter of ${m.h} h told ${held.seconds - (held.lo ?? 0)} s after the last: not taken`);
      return no('soon');
    }
    h.heldClock = heldLoitered(held, m.h);
    await home._keep();
    home._tellOne(ws, { t: 'loitered', q, ok: true, ...home._told(h) });
  });
}
