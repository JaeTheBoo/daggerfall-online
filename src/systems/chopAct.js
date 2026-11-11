// @ts-check
// LOGGING'S ACT: the Wood-Axe at a tree, a machine the host feeds a frame at a time. Pure: the host hands in the
// frame's time, whether attack was pressed this frame, and where the look meets the trunk now (`contact`,
// scenes/gatherContact.js trunkContact: on the wood or not, the height up it and the bearing round it).
//
//   THE CUT. A blow lands where it was aimed. The first blow on the wood opens the cut there. A blow in the cut - near
//   its height and on its side of the trunk (professionLaw notchReach) - deepens it and counts as two chops, a Clean
//   Cut; a blow elsewhere on the wood scars the bark and counts as one; a swing at the air counts nothing and wears
//   nothing. The tree takes chopsFor(tier) chops, creaks at half and falls on the last. Every chop a Clean Cut is the
//   clean act; each Clean Cut is a Heartwood chance, the service's (the report's `cuts`, bounded there by cutsMax).
//
// Gentle acts land every blow wherever it is aimed, each worth one, with no clean act. Esc (the host's `cancel`) ends
// it with nothing lost. A chop counts on its press and lands on its swing's hit frame (`landsIn`), and the machine
// counts the blows landed (`landed`), the one clock the host and the ear feel a blow on.
import { CHOP_ACT, chopsFor, notchReach } from '../net/professionLaw.js';
import { MELEE_HIT_SHARE } from '../characters/weaponStates.js';

/** The swing still to run once its blow has landed (s): the hit frame is MELEE_HIT_SHARE in. */
const CHOP_REST_S = CHOP_ACT.swingS * (1 - MELEE_HIT_SHARE);

/** The shortest turn between two bearings round the trunk, radians. */
const turn = (a, b) => {
  let d = (a - b) % (2 * Math.PI);
  if (d > Math.PI) d -= 2 * Math.PI;
  if (d < -Math.PI) d += 2 * Math.PI;
  return Math.abs(d);
};

/** Whether a blow at `contact` lands in `notch` (`{ h, a }`), `reach` metres of height either way. */
export const inNotch = (notch, contact, reach) =>
  !!notch && !!contact && Math.abs(contact.h - notch.h) <= reach && turn(contact.a, notch.a) <= CHOP_ACT.arc;

/**
 * @param {{ tier: number, rank?: number, band?: number, lumberjack?: boolean, gentle?: boolean }} o `band` the
 *   Wood-Axe's attribute band's widening (professionLaw woodAxeBand)
 */
export function createChopAct({ tier, rank = 0, band = 1, lumberjack = false, gentle = false }) {
  const need = chopsFor(tier, lumberjack);
  const st = {
    kind: 'chop',
    need,
    points: 0,
    chops: 0,
    cuts: 0,
    misses: 0,
    done: false,
    cancelled: false,
    gentle,
    /** how near the cut's height a chop still lands in it (m) */
    reach: notchReach(rank, band),
    /** the cut, once opened: its height up the trunk and its bearing round it; and how deep it is, 0 to 1 */
    notch: /** @type {{ h: number, a: number } | null} */ (null),
    depth: 0,
    /** where the look meets the trunk now, and where the blow in the air lands (the chips fly from there) */
    contact: /** @type {any} */ (null),
    at: /** @type {number[] | null} */ (null),
    /** the swing under way, and the last blow: in the cut, on the wood, or at the air; the blows landed */
    swing: 0,
    last: /** @type {null|'clean'|'plain'|'miss'} */ (null),
    landed: 0,
    /** the tree has creaked (half its chops) - the ear says it once */
    creaked: false,
  };

  return {
    state: st,
    /** How far the act has come, 0 to 1 - the chops' count against the tree's. */
    get progress() {
      return Math.min(1, st.points / st.need);
    },
    /** Whether a blow now would land in the cut - the hint says so. */
    get inBand() {
      return !gentle && !!st.contact?.on && (!st.notch || inNotch(st.notch, st.contact, st.reach));
    },
    /** The swing's phase, 0 (none) to 1 (just struck) - the hand draws the chop's frames by it. */
    get swing() {
      return st.swing > 0 ? st.swing / CHOP_ACT.swingS : 0;
    },
    /** Seconds until the swing under way lands its blow - 0 once it has, or with none under way. */
    get landsIn() {
      return Math.max(0, st.swing - CHOP_REST_S);
    },
    /**
     * One frame. `attack` - attack pressed this frame (an edge); `contact` - where the look meets the trunk now.
     * @param {number} dt @param {{ attack?: boolean, contact?: { on: boolean, h: number, a: number, point?: number[] } | null }} input
     */
    tick(dt, { attack = false, contact = null } = {}) {
      const aloft = st.swing > CHOP_REST_S;
      st.swing = Math.max(0, st.swing - dt); // the last swing runs out past the end, so its blow lands
      if (aloft && !(st.swing > CHOP_REST_S)) st.landed++; // counted before a press can begin the next swing
      if (st.done || st.cancelled) return;
      st.contact = contact;
      if (!attack || st.swing > 0) return;
      st.swing = CHOP_ACT.swingS;
      st.at = contact?.point ? [...contact.point] : null;
      if (!gentle && contact && !contact.on) {
        st.misses++;
        st.last = 'miss';
        return;
      }
      const opens = !st.notch && !!contact?.on;
      const clean = !gentle && !!contact?.on && (opens || inNotch(st.notch, contact, st.reach)); // no word of where: plain
      if (opens && contact) st.notch = { h: contact.h, a: contact.a }; // the cut is drawn where it opened, gentle or not
      st.chops++;
      st.points += clean ? 2 : 1;
      if (clean) st.cuts++;
      st.last = clean ? 'clean' : 'plain';
      st.depth = Math.min(1, st.points / st.need);
      if (!st.creaked && st.points >= st.need * CHOP_ACT.creakAt) st.creaked = true;
      if (st.points >= st.need) st.done = true;
    },
    /** Esc: ended, nothing lost. */
    cancel() {
      st.cancelled = true;
    },
    /** The act's report, once it is done: `{ chops, cuts, clean }` - clean when every chop was a Clean Cut. */
    report() {
      if (!st.done) return null;
      return { chops: st.chops, cuts: st.cuts, clean: !gentle && st.cuts === st.chops };
    },
  };
}
