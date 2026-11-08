// A server foe's wind-ups. Each foe's brain thinks for the seat it hunts, so that seat's body and the way it looks are
// noted as the brain's player before the foe steps, and the brain's tells read that seat. The room keeps its own live
// wind-ups (foeBlows.js withBlowRoom). A foe's record carries its wind-up as a room host's record does, so each client
// draws it on its puppet as it draws a host's (src/ai/puppetBlows.js). The brain, the shapes and the fields are the
// client's own.
import { noteLocalPlayer, tacticsNow } from '../../src/ai/tactics.js';
import { blowWire, blowWireKey } from '../../src/ai/puppetBlows.js';

/**
 * The seat a foe hunts noted as the brain's player: where the server believes its body stands, and the way its view
 * looked at the end of its last batch. Null notes no player, so a brain stepped with no seat winds up at nobody.
 * @param {{ seat: any, feet: number[] } | null} body
 */
export function noteSeat(body) {
  if (!body) return noteLocalPlayer(null, null);
  const yaw = Number.isFinite(body.seat.shadow?.yaw) ? body.seat.shadow.yaw : 0;
  noteLocalPlayer(body.feet, [Math.sin(yaw), 0, Math.cos(yaw)]);
}

/**
 * A foe's wind-up, its stagger and its overreach on its record `r`, as a room host's record carries them: `wk` the
 * shape and its flags, `wy` its yaw, `wl` the ms to its landing, `wo` where it was wound up, `wn` its serial, `wp` a
 * leap's or a shot's point, and `ws` 1 staggered or 2 overreached. A record carries none of them while the foe does
 * none of these. Answers the share of the record's key they make, which leaves out `wl`: it runs down every frame.
 */
export function windupWire(f, r, now = tacticsNow()) {
  if (f.dead || !f.ai._tac || f.ai._tac.puppet) return '';
  const w = blowWire(f.ai, now);
  if (w.wk === undefined && w.ws === undefined) return '';
  Object.assign(r, w);
  return `,${blowWireKey(r)}`;
}
