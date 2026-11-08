// A server foe's wind-ups. Each foe's brain thinks for the seat it hunts, so that seat's body and the way it looks are
// noted as the brain's player before the foe steps, and the brain's tells read that seat. The room keeps its own live
// wind-ups (foeBlows.js withBlowRoom). A foe's record carries its wind-up as a room host's record does, so each client
// draws it on its puppet as it draws a host's (src/ai/puppetBlows.js). The brain, the shapes and the fields are the
// client's own. A wind-up at a seat with a measured lag is held for it, so its landing is judged where the seat stood
// when its own screen showed it.
import { noteLocalPlayer, tacticsNow } from '../../src/ai/tactics.js';
import { blowWire, blowWireKey, WIRE_LANDED, WIRE_LAND_MS } from '../../src/ai/puppetBlows.js';

/**
 * How far behind the tick a held seat is read: one of the client's batches (SEND_MS) and a little more, so the batch
 * that holds that moment has arrived when the brain reads it.
 */
export const HOLD_MARGIN_MS = 75;
/** The longest hold. It covers a round trip up to 175 ms, and it is all a forged lag can buy. */
export const HOLD_MAX_MS = 250;

/**
 * How long a blow at `seat` is held past the landing its record tells, in seconds: the seat's round trip and
 * HOLD_MARGIN_MS, at most HOLD_MAX_MS. So the brain judges the landing where the seat stood when its own screen showed
 * it. A seat with no measured lag is held for none.
 */
export function holdOf(seat) {
  const lag = seat?.lagMs;
  if (typeof lag !== 'number' || !Number.isFinite(lag) || lag < 0) return 0;
  return Math.min(lag + HOLD_MARGIN_MS, HOLD_MAX_MS) / 1000;
}

/**
 * The seat a foe hunts noted as the brain's player: where the server believes its body stands, and the way its view
 * looked at the end of its last batch. While foe `f`'s wind-up is held, the seat is read HOLD_MARGIN_MS behind the tick
 * `nowMs`, from its trail (seatLag.js). Null notes no player, so a brain stepped with no seat winds up at nobody.
 * @param {{ seat: any, feet: number[] } | null} body
 */
export function noteSeat(body, nowMs = 0, f = null) {
  if (!body) return noteLocalPlayer(null, null);
  const s = f?.ai._tac;
  const seen = s?.state === 'windup' && s.blow?.hold > 0 ? body.seat.trail?.seen(nowMs - HOLD_MARGIN_MS) : null;
  const looked = body.seat.shadow?.yaw;
  const yaw = seen ? seen.yaw : Number.isFinite(looked) ? looked : 0;
  noteLocalPlayer(seen ? seen.feet : body.feet, [Math.sin(yaw), 0, Math.cos(yaw)]);
}

/**
 * A wind-up the brain began at `seat` this step, held for the seat's lag (holdOf): its whole course runs that much
 * later on the server, so its tracking, its late sample and its landing read the trail where the seat's own screen
 * was. Its record still tells the landing unheld (windupWire). An aimed shot is judged by its arrow and a charge by
 * its run, so neither is held, and nor is a pyre, whose blast no server foe casts.
 */
export function holdWindup(f, seat) {
  const s = f.ai._tac;
  const b = s?.state === 'windup' ? s.blow : null;
  if (!b || b.hold !== undefined) return;
  b.hold = b.kind === 'aimed' || b.kind === 'charge' || b.kind === 'pyre' ? 0 : holdOf(seat);
  if (!(b.hold > 0)) return;
  seat?.feel?.held(b.hold * 1000);
  b.start += b.hold;
  b.land += b.hold;
  if (Number.isFinite(b.jumpAt)) b.jumpAt += b.hold;
}

/**
 * A foe's wind-up, its stagger and its overreach on its record `r`, as a room host's record carries them: `wk` the
 * shape and its flags, `wy` its yaw, `wl` the ms to its landing, `wo` where it was wound up, `wn` its serial, `wp` a
 * leap's or a shot's point, and `ws` 1 staggered or 2 overreached. A held wind-up's `wl` is to its unheld landing, and
 * through its hold it is told as landed. A record carries none of them while the foe does none of these. Answers the
 * share of the record's key they make, which leaves out `wl`: it runs down every frame.
 */
export function windupWire(f, r, now = tacticsNow()) {
  if (f.dead || !f.ai._tac || f.ai._tac.puppet) return '';
  const w = blowWire(f.ai, now);
  if (w.wk === undefined && w.ws === undefined) return '';
  const s = f.ai._tac;
  const b = s.state === 'windup' ? s.blow : null;
  if (b?.hold > 0 && w.wk !== undefined && (w.wk & WIRE_LANDED) === 0) {
    const left = b.land - b.hold - now;
    if (left > 0) w.wl = Math.min(WIRE_LAND_MS, Math.round(left * 1000));
    else {
      w.wk |= WIRE_LANDED;
      w.wl = 0;
    }
  }
  Object.assign(r, w);
  return `,${blowWireKey(r)}`;
}
