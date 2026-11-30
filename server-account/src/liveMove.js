// @ts-check
// A staff act on a realm character in play reaches its player at once. The act moved the record and cleared its
// lease, so the home holding the character can never commit again; without a word it would keep playing the old
// save, piece and gold included, until that refusal. The service tells the relay, and the home lets the character
// go: its page goes to the title screen, and the next join reads the record as staff left it.
import { pushLaw } from './sanctions.js';
import { signingKey } from './signing.js';
import { mintServiceMoveOrder } from '../../src/net/identityToken.js';

/**
 * Tells the relay that `row`'s record moved to `seq` under staff's hand, when the row held a lease (a player may hold
 * the character in a home). Answers whether a home let a checkout go: true sent its player to the title screen.
 * @param {{ subtle: SubtleCrypto, nowS: number }} ctx
 * @param {any} env
 * @param {{ id: string, player: string, lease?: unknown }} row the character's row as read before the act
 * @param {number} seq the record's sequence after the act
 */
export async function tellServiceMove({ subtle, nowS }, env, row, seq) {
  if (!row?.lease || typeof row.player !== 'string' || !Number.isSafeInteger(seq)) return false;
  const key = await signingKey(env, subtle);
  if (!key) return false;
  const at = Math.max(nowS, Math.floor(Date.now() / 1000));
  const order = await mintServiceMoveOrder({ s: row.player, ci: row.id, sq: seq }, key, { subtle, nowS: at });
  let live = false;
  const went = await pushLaw(env, (url, init) => globalThis.fetch(url, init), order, (said) => {
    live = said?.live === true;
  });
  return went && live;
}
