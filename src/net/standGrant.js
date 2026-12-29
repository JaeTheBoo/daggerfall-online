// @ts-check
// A spawn's grant on a page's ask that the game server stand a foe (gsWire.js `stand`). The relay signs which
// members of a stand are elite and each one's champion trait (grantLaw.js). A page shows the grant its foe stands
// on, and the game server then takes an elite's and a champion's mark from the relay's roll, never from the page's
// word. Pure: the page, the game server and the tests run it.
import { validGrant, wireGrant, grantMarksAllow, GRANT_SKEW_MS } from './grantLaw.js';
import { packPay } from '../systems/packGrowth.js';

/** Why an ask that names a mark stands on no good grant, in the order the rule asks them. */
export const STAND_GRANT_REASONS = Object.freeze(['none', 'unsigned', 'owner', 'room', 'expired', 'member', 'marks', 'spent']);

/**
 * The grant a foe stands on, as its ask carries it: `gr` the grant whole and `gi` its member. Nothing for a foe with
 * no signed grant, or with one its relay gave up. The grants' host renews and carries a grant in place, so the foe
 * holds the newest signature. @param {any} f
 */
export function ledGrant(f) {
  const g = f?._grant;
  if (!g || g._dead || typeof g.sg !== 'string' || !Number.isSafeInteger(f._grantI) || f._grantI < 0) return {};
  return { gr: wireGrant(g), gi: f._grantI };
}

/**
 * A stand frame's grant read whole, as `{ gr, i }`, or null: no grant, one of no shape the relay signs, or no
 * member. Whether the relay signed it is the reader's to check. @param {any} frame
 */
export function readStandGrant(frame) {
  const gr = validGrant(frame?.gr);
  if (!gr || typeof gr.sg !== 'string' || !Number.isSafeInteger(frame.gi) || frame.gi < 0) return null;
  return { gr, i: frame.gi };
}

/** What an asked foe pays of its own rewards by the grant it stands on: a grown pack's share, or the whole of them.
 *  @param {{ gr: { n: number, b?: number } } | null | undefined} grant */
export const grantedPay = (grant) => (grant?.gr.b ? packPay(grant.gr.b, grant.gr.n) : 1);

/**
 * The mark of an ask that only a grant gives, by its name, or null for a plain foe: a mini boss, a leader, an
 * elite or a champion. A quest's foe is a plain one whose body is its asker's alone, so it needs none.
 * @param {any} ask
 */
export function standMark(ask) {
  if (ask?.boss) return 'mini boss';
  if (ask?.leader) return 'leader';
  if (ask?.elite === true) return 'elite';
  return ask?.champion != null ? 'champion' : null;
}

/**
 * Why an ask's marks stand on no good grant, or null. `signed` says whether the relay signed a grant; `account` and
 * `rid` are the seat's, `room` its room's key and `nowMs` the wall clock.
 * @param {any} ask
 * @param {{ account: unknown, rid?: unknown, room: string, nowMs: number, signed: (gr: any) => boolean }} at
 * @returns {string|null}
 */
export function standGrantRefusal(ask, { account, rid = null, room, nowMs, signed }) {
  if (!standMark(ask)) return null;
  if (!ask.grant) return 'none';
  const { gr, i } = ask.grant;
  if (!signed(gr)) return 'unsigned';
  // a handed-on grant keeps its first owner's account: its heir is the relay id it was made out to
  const own = gr.a !== '' && gr.a === account;
  const heir = gr.h >= 0 && gr.o === rid;
  if (!own && !heir) return 'owner';
  if (gr.q !== room) return 'room';
  if (!(nowMs <= gr.x + GRANT_SKEW_MS)) return 'expired';
  if (i >= gr.n || (gr.h >= 0 && i !== gr.h)) return 'member';
  // A page crowns a leader after the stand, and a dungeon's search sets its elite's mark: the relay rolled neither.
  // A mini boss is no elite and no champion. Only the street's elite and champion are held to the grant's marks.
  const believed = !!ask.leader || room.startsWith('dungeon:');
  if (!believed && !grantMarksAllow(gr, i, { z: ask.elite === true, cp: ask.champion ?? null })) return 'marks';
  return null;
}
