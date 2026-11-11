// @ts-check
// MINING'S ACT: the Pick-Axe at a vein or a boulder, a machine the host feeds a frame at a time. Pure: the host hands
// in the frame's time, whether attack was pressed this frame, and where the look meets the rock now (`contact`,
// scenes/gatherContact.js faceContact: on the rock or not, and how far its point is from the rock's heart, degrees).
//
//   THE CRACK. A strike lands where it was aimed. The rock cracks from its heart, and the crack spreads with every
//   strike as the eye sees it (systems/veinCrack.js). A strike in the crack - within professionLaw crackReach of the
//   heart, a reach that grows as the crack spreads - widens it and counts double; a strike elsewhere on the rock chips
//   it and counts once; a swing that misses the rock counts nothing and wears nothing. A node takes strikesFor(tier).
//   Every strike in the crack is the clean finish (the clean act; Cut Stone at a boulder), and each is a gem chance,
//   the service's (the report's `glints`, bounded there by glintsMax).
//
// Gentle acts land every strike wherever it is aimed, each counted once, with no clean finish and no gem. Esc ends it
// with nothing lost. A strike counts on its press and lands on its swing's hit frame (`landsIn`, `landed`), as a chop.
import { MINE_ACT, strikesFor, crackReach } from '../net/professionLaw.js';
import { MELEE_HIT_SHARE } from '../characters/weaponStates.js';

/** The swing still to run once its blow has landed (s): the hit frame is MELEE_HIT_SHARE in. */
const MINE_REST_S = MINE_ACT.swingS * (1 - MELEE_HIT_SHARE);

/**
 * @param {{ tier: number, band?: number, master?: boolean, gentle?: boolean }} o `band` the Pick-Axe's attribute band's
 *   widening (professionLaw pickAxeBand)
 */
export function createMineAct({ tier, band = 1, master = false, gentle = false }) {
  const need = strikesFor(tier);
  const st = {
    kind: 'mine',
    need,
    points: 0,
    strikes: 0,
    glints: 0,
    misses: 0,
    done: false,
    cancelled: false,
    gentle,
    /** how far the crack has spread, 0 to 1, and how far from the heart a strike lands in it now (degrees) */
    share: 0,
    reach: crackReach(0, band, master),
    /** where the look meets the rock now, and where the strike in the air lands (the chunks fly from there) */
    contact: /** @type {{ on: boolean, off: number, point?: number[] } | null} */ (null),
    at: /** @type {number[] | null} */ (null),
    swing: 0,
    landed: 0,
    /** the last strike: in the crack, on the rock, or at the air */
    last: /** @type {null|'glint'|'plain'|'miss'} */ (null),
  };

  return {
    state: st,
    /** How far the act has come, 0 to 1 - the strikes' count against the node's. */
    get progress() {
      return Math.min(1, st.points / st.need);
    },
    /** Whether a strike now would land in the crack - the hint says so. */
    get inBand() {
      return !gentle && !!st.contact?.on && st.contact.off <= st.reach;
    },
    /** The swing's phase, 0 (none) to 1 (just struck) - the hand draws the strike's frames by it. */
    get swing() {
      return st.swing > 0 ? st.swing / MINE_ACT.swingS : 0;
    },
    /** Seconds until the swing under way lands its blow - 0 once it has, or with none under way. */
    get landsIn() {
      return Math.max(0, st.swing - MINE_REST_S);
    },
    /**
     * One frame. `attack` - attack pressed this frame (an edge); `contact` - where the look meets the rock now.
     * @param {number} dt @param {{ attack?: boolean, contact?: { on: boolean, off: number, point?: number[] } | null }} input
     */
    tick(dt, { attack = false, contact = null } = {}) {
      const aloft = st.swing > MINE_REST_S;
      st.swing = Math.max(0, st.swing - dt); // the last swing runs out past the end, so its blow lands
      if (aloft && !(st.swing > MINE_REST_S)) st.landed++; // counted before a press can begin the next swing
      if (st.done || st.cancelled) return;
      st.contact = contact;
      if (!attack || st.swing > 0) return;
      st.swing = MINE_ACT.swingS;
      st.at = contact?.point ? [...contact.point] : null;
      if (!gentle && contact && !contact.on) {
        st.misses++;
        st.last = 'miss';
        return;
      }
      const inCrack = !gentle && !!contact?.on && contact.off <= st.reach; // no word of where it lands: plain
      st.strikes++;
      st.points += inCrack ? 2 : 1;
      if (inCrack) st.glints++;
      st.last = inCrack ? 'glint' : 'plain';
      st.share = Math.min(1, st.points / st.need);
      st.reach = crackReach(st.share, band, master);
      if (st.points >= st.need) st.done = true;
    },
    /** Esc: ended, nothing lost. */
    cancel() {
      st.cancelled = true;
    },
    /** The act's report, once it is done: `{ strikes, glints, clean }` - clean when every strike was in the crack. */
    report() {
      if (!st.done) return null;
      return { strikes: st.strikes, glints: st.glints, clean: !gentle && st.glints === st.strikes };
    },
  };
}
