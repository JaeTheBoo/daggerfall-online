// @ts-check
// LOGGING'S ACT: the Wood-Axe at a tree, fed a frame at a time - the time, attack's edge, and where the look meets the
// trunk (`contact`, scenes/gatherContact.js trunkContact). Pure. The first blow on the wood opens the cut there; a blow
// in the cut (near its height and side, professionLaw notchReach) deepens it and counts two, a Clean Cut and a
// Heartwood chance; elsewhere on the wood it counts one; at the air nothing, and it wears nothing. The tree takes
// chopsFor(tier) chops, creaks at half and falls on the last; every chop a Clean Cut is the clean act. A chop counts on
// its press and lands on its swing's hit frame (`landsIn`, `landed` - the one clock the host and the ear feel it on).
// Gentle acts land every blow, each worth one, with no clean act. Esc ends it with nothing lost.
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
      st.swing = Math.max(0, st.swing - Math.max(0, Number(dt) || 0)); // the last swing runs out past the end, so its blow lands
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
