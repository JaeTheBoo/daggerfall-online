// @ts-check
// HERBALISM'S ACTS, fed a frame at a time: the time, the use key, attack's edge, and the patch as the eye stands over
// it (`contact`: where the look meets its ground, its plants' or finds' places, the feet). Pure.
//   hand   - a common herb: a kneel of HERB_ACT.commonS, plain.
//   steady - the Sickle reaps the uncut plant nearest the look, one a swing, by attack or the key held. A step among
//            the uncut plants bruises the patch (an Apothecary's Friend's never); unbruised is clean.
//   basket - BASKET_ACT.finds finds lie on the ground: attack takes the one looked at, the key held the nearest; a
//            step onto one crushes it. The report is the finds taken. Only a step harms: feet count once moved stepM.
// Gentle acts complete plainly. An act ended early loses nothing, and the Sickle's plants stand again.
import { HERB_ACT, BASKET_ACT } from '../net/professionLaw.js';
import { firmActMult } from './firmamentLive.js'; // the Firmament's steadier hand (act.herbalism)

/** The spots the Basket's finds may lie at among the leaves: fractions across and into the patch. */
export const BASKET_SPOTS = Object.freeze([
  Object.freeze([0.18, 0.32]),
  Object.freeze([0.5, 0.2]),
  Object.freeze([0.82, 0.36]),
  Object.freeze([0.3, 0.72]),
  Object.freeze([0.7, 0.7]),
]);
/** How long the gathering hand takes over a find, seconds, a Master's quicker (the state's `takeS`): it reaches in,
 *  closes on it and lays it in the Basket (combat/toolForge.js basketHand) - the act's last find too, its hand drawn on
 *  past its end. */
export const BASKET_REACH_S = BASKET_ACT.takeS;

/** The index among `places` (world points, null for one taken) nearest `at` on the ground, within `most` metres. */
function nearest(at, places, most = Infinity) {
  let best = -1,
    bestD = most;
  if (!at || !places) return best;
  places.forEach((place, i) => {
    if (!place) return;
    const metres = Math.hypot(place[0] - at[0], place[2] - at[2]);
    if (metres <= bestD) {
      bestD = metres;
      best = i;
    }
  });
  return best;
}

/** `count` distinct spots of BASKET_SPOTS drawn by `rng`. */
function drawSpots(count, rng) {
  const all = BASKET_SPOTS.map((_, i) => i);
  const out = [];
  while (out.length < count && all.length) out.push(all.splice(Math.floor(rng() * all.length) % all.length, 1)[0]);
  return out;
}

/**
 * @param {{ kind: 'hand'|'steady'|'basket', band?: number, botanist?: boolean, master?: boolean, gentle?: boolean, wet?: boolean,
 *   plants?: number, apothecary?: boolean, rng?: () => number }} o `band` the attribute band; `wet` rain or thunder over
 *   the patch; `plants` the patch's plants for the Sickle; `apothecary` an Apothecary's Friend, whose every herb is
 *   unbruised (the service's rule too)
 */
export function createHerbAct({
  kind,
  band = 1,
  botanist = false,
  master = false,
  gentle = false,
  wet = false,
  plants = 1,
  apothecary = false,
  rng = Math.random,
}) {
  // the Firmament's `act.herbalism` makes the steps among the plants surer (1 with no tree in force)
  const sky = firmActMult('herbalism');
  const trample =
    (HERB_ACT.trampleM * (wet ? HERB_ACT.wet : 1)) / ((botanist ? HERB_ACT.botanist : 1) * Math.max(0.5, band) * sky);
  const total = Math.max(1, plants | 0);
  const takeS = BASKET_ACT.takeS * (master ? 0.8 : 1);
  // a steadier hand finds a find with the look a little off it
  const lookM = BASKET_ACT.lookM * Math.max(0.5, band) * sky;
  const st = {
    kind,
    t: 0,
    length: kind === 'hand' ? HERB_ACT.commonS : kind === 'steady' ? total : BASKET_ACT.finds,
    done: false,
    cancelled: false,
    bruised: false,
    gentle,
    trample,
    lookM,
    /** the Sickle: the plants reaped (their indices among the host's marks, in the order cut), the swing under way and
     *  the plant it is reaping */
    plants: total,
    reaped: /** @type {number[]} */ ([]),
    swing: 0,
    reaping: -1,
    /** the reaps the hook has bitten (its leaves thrown from the plant cut), and where the last one was, the world's */
    landed: 0,
    at: /** @type {number[]|null} */ (null),
    /** the Basket: where its finds lie (indices among BASKET_SPOTS), which are taken, and the hand over the last one */
    lying: kind === 'basket' ? drawSpots(BASKET_ACT.finds, rng) : [],
    taken: /** @type {boolean[]} */ ([]),
    crushed: /** @type {boolean[]} */ ([]),
    finds: 0,
    takeS,
    hits: /** @type {boolean[]} */ ([]),
    reach: 0,
    reachSpot: -1,
    /** the spot the look is on now; and where the crosshair stands on the patch and the marks as the eye sees them
     *  (scenes/gatherMarks.js onGround), degrees - the reticle's, never the act's to score */
    looking: -1,
    /** where the feet stood as the act began, and whether they have stepped since: only a step does harm */
    from: /** @type {number[]|null} */ (null),
    stepped: false,
    aim: /** @type {{ yaw: number, pitch: number }|null} */ (null),
    points: /** @type {ReadonlyArray<ReadonlyArray<number>>|null} */ (null),
  };
  st.taken = st.lying.map(() => false);
  st.crushed = st.lying.map(() => false);
  /** Whether the feet, having stepped, stand within the trample's reach of `place`. */
  const underfoot = (place, feet) =>
    !gentle && st.stepped && !!feet && !!place && Math.hypot(place[0] - feet[0], place[2] - feet[2]) < trample;
  const swingS = HERB_ACT.reapS;

  return {
    state: st,
    /** How far the act has come, 0 to 1. */
    get progress() {
      if (kind === 'hand') return Math.min(1, st.t / st.length);
      if (kind === 'steady') return Math.min(1, st.reaped.length / total);
      return Math.min(1, st.finds / BASKET_ACT.finds);
    },
    /** The hand's reach over a find (the Basket), or the Sickle's swing over its plant: 1 as it begins, 0 once done -
     *  past the act's end for the last, so the hand that took it is drawn to the end. */
    get swing() {
      if (kind === 'basket') return st.reach > 0 ? st.reach / takeS : 0;
      return st.swing > 0 ? st.swing / swingS : 0;
    },
    /**
     * One frame. `held` - the use key held; `attack` - attack pressed this frame (an edge); `contact` - the patch as the
     * eye stands over it: `look` where the look meets its ground, `places` its plants' or its finds' places (the host's
     * marks, in their order), `feet` the player's feet; `aim` and `points` the crosshair and the marks as the eye sees
     * them, for the reticle. Answers the act's state.
     * @param {number} dt seconds
     * @param {{ held?: boolean, attack?: boolean, contact?: { look?: number[]|null, places?: Array<number[]|null>, feet?: number[]|null } | null,
     *   aim?: { yaw: number, pitch: number }|null, points?: ReadonlyArray<ReadonlyArray<number>>|null }} input
     */
    tick(dt, { held = true, attack = false, contact = null, aim = null, points = null } = {}) {
      const step = Math.max(0, Math.min(0.25, Number(dt) || 0));
      st.reach = Math.max(0, st.reach - step);
      st.swing = Math.max(0, st.swing - step);
      if (st.done || st.cancelled) return st;
      st.t += step;
      st.aim = aim;
      st.points = Array.isArray(points) ? points : null;
      if (kind === 'hand') {
        if (st.t >= st.length) st.done = true;
        return st;
      }
      const places = contact?.places ?? [];
      const look = contact?.look ?? null;
      const feet = contact?.feet ?? null;
      if (feet && !st.from) st.from = [feet[0], feet[1], feet[2]];
      if (feet && st.from && Math.hypot(feet[0] - st.from[0], feet[2] - st.from[2]) >= HERB_ACT.stepM)
        st.stepped = true;
      if (kind === 'steady') {
        const standing = places.map((place, i) => (st.reaped.includes(i) ? null : place));
        if (!apothecary && standing.some((place) => underfoot(place, feet))) st.bruised = true;
        st.looking = nearest(look, standing);
        if (st.swing > 0 || !(attack || held)) return st;
        const plant = st.looking >= 0 ? st.looking : standing.findIndex(Boolean);
        if (plant < 0 && places.length) return st;
        st.swing = swingS;
        st.reaping = plant;
        st.reaped.push(plant < 0 ? st.reaped.length : plant);
        st.at = plant >= 0 && places[plant] ? [places[plant][0], places[plant][1], places[plant][2]] : null;
        st.landed++; // the hook bites as it is swung: the plant goes under, its leaves thrown
        if (st.reaped.length >= total) st.done = true;
        return st;
      }
      // the Basket: a step onto a find crushes it; a find the look is on, or the nearest to it while the key is held
      st.lying.forEach((spot, i) => {
        if (!st.taken[i] && !st.crushed[i] && underfoot(places[spot], feet)) st.crushed[i] = true;
      });
      if (st.lying.every((_, i) => st.taken[i] || st.crushed[i])) {
        st.done = true;
        return st;
      }
      const lying = st.lying.map((spot, i) => (st.taken[i] || st.crushed[i] ? null : (places[spot] ?? null)));
      const on = nearest(look, lying, lookM);
      st.looking = on >= 0 ? st.lying[on] : -1;
      if (st.reach > 0) return st;
      const take = attack && on >= 0 ? on : held || gentle ? (on >= 0 ? on : nearest(look, lying)) : -1;
      if (take < 0 && !(gentle && lying.some(Boolean))) return st; // a gentle search runs its course
      const which = take >= 0 ? take : lying.findIndex(Boolean);
      if (which < 0) return st;
      st.taken[which] = true;
      st.hits.push(true);
      st.finds++;
      st.reach = takeS;
      st.reachSpot = st.lying[which];
      if (st.lying.every((_, i) => st.taken[i] || st.crushed[i])) st.done = true;
      return st;
    },
    /** Esc: the act ends with nothing lost. */
    cancel() {
      if (!st.done) st.cancelled = true;
      return st;
    },
    /** The report a finished act's harvest carries (the service reads it, bounded): the Sickle's `{ clean, bruised }`,
     *  the Basket's `{ finds }`, a hand's plain. Null before the end or after a cancel. */
    report() {
      if (!st.done || st.cancelled) return null;
      if (kind === 'basket') return { finds: gentle ? 0 : st.finds };
      if (kind === 'steady') return { clean: !gentle && !st.bruised, bruised: !gentle && st.bruised };
      return { clean: false, bruised: false };
    },
  };
}
