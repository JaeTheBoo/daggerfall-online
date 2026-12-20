// @ts-check
// The named land past the Bay that is not a city: isles, peaks, a range the mountains' law does not lift, regions and
// a pass. The map letters each once the sheet is in to the Bay's own scale, and a hover on the land near one names it.
// Each stands where Lady Nerevar's map, ESO's zone maps or the lore's own words set it, carried onto these coasts. A peak
// or a range stands on its province's highest cell near that point, so its name sits on the summit the ground raises.
import { namedSummit, reliefStands } from './tamrielRelief.js';
import { LORE_ISLES } from './loreIsles.js';

/** How far (map squares) a peak's summit is sought from its point: near enough that Kand and Assarnibibi find their own. */
export const PEAK_SEEK = 1.5;
/** A range's summit is sought farther: the Moesring stand across northern Solstheim. */
export const RANGE_SEEK = 3;
/** How far (map squares) from a landmark's point a hover on the land names it, by kind. */
/** @type {Readonly<Record<string, number>>} */
export const LANDMARK_REACH = Object.freeze({ isle: 2, peak: 1.2, range: 2.5, region: 2.5, pass: 1.2 });

/**
 * The landmarks, in map squares: `kind` an isle, a peak, a range, a region or a pass, and `province` the land a peak's
 * or a range's summit is sought on.
 * @type {ReadonlyArray<Readonly<{ name: string, kind: string, at: readonly number[], province?: string }>>}
 */
export const LANDMARKS = Object.freeze(
  [
    // isles the heightmap draws
    { name: "Khenarthi's Roost", kind: 'isle', at: [157.2, 202.9] },
    { name: 'Tideholm', kind: 'isle', at: [182.5, 201.1] },
    { name: 'Topal Island', kind: 'isle', at: [185, 190.2] },
    { name: 'Sheogorad', kind: 'isle', at: [215.6, 72.2] },
    { name: 'High Isle', kind: 'isle', at: [56.2, 154.4] },
    { name: 'Systres', kind: 'isle', at: [52.7, 148.6] },
    { name: 'Wasten Coridale', kind: 'isle', at: [46.9, 190.4] },
    { name: 'Eyevea', kind: 'isle', at: [45.8, 182.7] },
    { name: "Isle of N'Gasta", kind: 'isle', at: [65.8, 141.4] },
    // and the isles the lore land raises (loreIsles.js)
    ...LORE_ISLES.map((isle) => ({ name: isle.name, kind: 'isle', at: isle.at })),
    // peaks
    { name: 'Mount Anthor', kind: 'peak', province: 'Skyrim', at: [168.47, 73.99] },
    { name: 'Gnoll Mountain', kind: 'peak', province: 'Imperial', at: [170.5, 110.4] },
    { name: 'Ash Mountain', kind: 'peak', province: 'Morrowind', at: [220.32, 119.74] },
    { name: 'Tormented Spire', kind: 'peak', province: 'Morrowind', at: [208.92, 126.01] },
    { name: 'Mount Kand', kind: 'peak', province: 'Morrowind', at: [226.29, 99.53] },
    { name: 'Mount Assarnibibi', kind: 'peak', province: 'Morrowind', at: [229.36, 98.13] },
    { name: 'Moesring Mountains', kind: 'range', province: 'Skyrim', at: [190.5, 63.5] },
    // regions and a pass
    { name: 'Pale Pass', kind: 'pass', at: [171.98, 104.6] },
    { name: 'Spellscar', kind: 'region', at: [139, 92.5] },
    { name: 'The Scar', kind: 'region', at: [159.72, 168.33] },
  ].map((landmark) => Object.freeze(landmark)),
);

/**
 * Where a landmark's name stands, map squares: a peak's or a range's summit where the relief stands one, else its point.
 * @param {(typeof LANDMARKS)[number]} landmark
 * @returns {[number, number]}
 */
export function landmarkPoint(landmark) {
  const seek = landmark.kind === 'peak' ? PEAK_SEEK : landmark.kind === 'range' ? RANGE_SEEK : 0;
  if (seek && landmark.province && reliefStands()) {
    const summit = namedSummit(landmark.province, landmark.name, [landmark.at], seek);
    if (summit) return summit;
  }
  return [landmark.at[0], landmark.at[1]];
}

/**
 * The landmark a hover on the land names, or null: the nearest whose LANDMARK_REACH holds the point.
 * @param {number} px @param {number} py the point, map squares
 */
export function landmarkAt(px, py) {
  let best = null,
    bestDistance = Infinity;
  for (const landmark of LANDMARKS) {
    const [x, y] = landmarkPoint(landmark);
    const distance = Math.hypot(px - x, py - y);
    if (distance <= LANDMARK_REACH[landmark.kind] && distance < bestDistance) {
      best = landmark;
      bestDistance = distance;
    }
  }
  return best;
}
