// @ts-check
// A home's quest gold kept for its steps (src/net/realm/questKept.js), paid the moment its take's record holds them:
// after the game server's kill, a seat, or the quest's piece packed. It is paid as the claim book pays the page's own
// ask (claimBook.js claimsWorked), and told as one numbered change, so the page asks nothing again.
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { claimsWorked } from '../../src/net/realm/claimBook.js';
import { GOLD_CHANGE_MOST } from '../../src/net/realm/homeChange.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { questClaimsDue } from '../../src/net/realm/questKept.js';
import { questPiecesLaid } from './homeQuestPieces.js';
import { metricsGold } from './homeMetrics.js';

/**
 * The kept quest claims of held character `h` whose steps are on its record, paid, stored and told. Only where the
 * home holds the rules (`mode` `on`) is a claim kept. Answers the coin paid.
 * @param {any} home the Character @param {any} h @param {string} mode the home's claims
 */
export async function questGoldDue(home, h, mode) {
  // a kept piece is laid first: a reward's steps may ask for it packed
  await questPiecesLaid(home, h, mode);
  const o = h?.owned;
  if (mode !== 'on' || !o || h.dead || typeof h.save !== 'string') return 0;
  const held = /** @type {any} */ (heldOf(h.heldClock) ?? newHeld());
  const { book, due } = questClaimsDue(held.qb ?? null, o.rooms ?? []);
  if (!due.length) return 0;
  const lv = home._fieldsOf(h).level;
  const level = Number.isSafeInteger(lv) && lv >= 1 ? lv : 1;
  const w = claimsWorked({ ...held, qb: book }, h.flags, due, { level, rooms: o.rooms ?? [] });
  // coin past what one change carries pays nothing yet, and the claims stay kept
  if (w.c > 0 && !(Number.isSafeInteger(o.pc + w.c) && o.pc + w.c <= GOLD_CHANGE_MOST)) return 0;
  h.heldClock = w.held;
  h.flags = w.flags;
  const told = w.c > 0 ? home._change(o, { c: w.c }) : null;
  o.pc += w.c;
  h.dirty = true;
  h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  console.log(`gains: ${h.id} ${mode} quest gold kept and paid ${w.c}: ${due.map((c) => c.key).join(' ')}`);
  metricsGold(home, 'in', 'quest', w.c);
  await home._keepLight();
  if (told) home._tell({ t: 'own', ...told });
  await home._arm();
  return w.c;
}
