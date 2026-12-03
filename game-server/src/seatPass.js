// The game server's half of the relay's pass (src/net/gsPass.js). With GS_PASS_KEY set, a seat answers to a relay id
// only on the relay's pass for it, and a token opens one seat, as a token opens one hello in a relay room. Without the
// key, a seat takes the id its client names and a token opens any number of seats.
import { importGsPassKey, openGsPass } from '../../src/net/gsPass.js';

/** The most spent tokens kept. Past it the oldest goes, so a flood cannot push out a token about to be shown again. */
export const SPENT_MAX = 65_536;

/**
 * The reader of the relay's passes under `secret`, or null when no secret is set. A secret that is not 32 bytes as
 * hex stops the start: a server that took every relay id on the client's word would be the hole the key closes.
 * @param {unknown} secret
 */
export async function seatPassOf(secret, subtle = globalThis.crypto.subtle) {
  if (secret == null || secret === '') return null;
  const key = await importGsPassKey(secret, subtle);
  if (!key) throw new Error('GS_PASS_KEY must be 32 bytes as 64 hex digits');
  /** A spent token's signature, to when the token dies. Tokens come in about the order they die. */
  const spent = new Map();
  return {
    /** Whether token `tok`, good until `e`, opens a seat: only the first time it is shown. */
    spend(tok, e, nowS) {
      // Kept by the signature's bytes, not its text: the text's last character holds bits a reader drops, so one
      // signature has many spellings, and each would open a seat.
      const sig = Buffer.from(tok.slice(tok.lastIndexOf('.') + 1), 'base64url').toString('base64url');
      for (const [k, until] of spent) {
        if (until > nowS) break;
        spent.delete(k);
      }
      if (spent.has(sig)) return false;
      if (spent.size >= SPENT_MAX) spent.delete(spent.keys().next().value);
      spent.set(sig, e);
      return true;
    },
    /** The relay id `pass` vouches for the token's account and character (`who`, its claims) in `room`, or null. */
    open: (pass, who, room, nowS = Math.floor(Date.now() / 1000)) => openGsPass(key, pass, { s: who?.s, ci: who?.ci ?? null, room, nowS }, subtle),
  };
}
