// @ts-check
// An enemy that a special gem holds shows it: ice while it is frozen, stone while it is petrified, grey while time runs
// slow for it, and a touch of rime while the frost bites. The colour is the flat's own wash (render/renderer.js batch
// `tint` and `dye`), and the flat gets back what it had when the hold ends.
import { foeHeldBy } from '../systems/specialGems/foeHolds.js';

/** How often the enemies are looked at, in seconds: as often as the effects' own pictures change. */
const LOOKS_EVERY_S = 1 / 12;
/** The wash of each hold, and how far it is the flat's colour, the strongest hold first. Above 1 it brightens. */
const COLOURS = Object.freeze(
  /** @type {const} */ ([
    ['stone', Object.freeze([1.12, 1.1, 1.04]), 1],
    ['frozen', Object.freeze([0.85, 1.25, 1.7]), 1],
    ['slippedMoment', Object.freeze([0.92, 0.92, 0.96]), 1],
    ['frostbite', Object.freeze([0.8, 1.02, 1.35]), 0.55],
  ]),
);

/**
 * @param {{ foes: () => any[], turnsToStone: (foe: any) => void }} scene the enemies near, and what to show as one turns
 *   to stone or back
 */
export function createGemFoeColours({ foes, turnsToStone }) {
  /** What each washed flat had before, and the hold it shows. @type {Map<any, { foe: any, kind: string, tint: any, dye: any }>} */
  const washed = new Map();
  let since = 0;

  /** Gives a flat back what it had. @param {any} batch */
  const restore = (batch) => {
    const { tint, dye } = /** @type {any} */ (washed.get(batch));
    Object.assign(batch, { tint, dye });
    washed.delete(batch);
  };

  /** @param {any} foe @param {any} batch */
  const wash = (foe, batch) => {
    const colour = COLOURS.find(([kind]) => foeHeldBy(foe.entity, kind));
    const kept = washed.get(batch);
    if ((colour?.[0] ?? null) === (kept?.kind ?? null)) return;
    if (colour?.[0] === 'stone' || kept?.kind === 'stone') turnsToStone(foe);
    if (kept) restore(batch);
    if (!colour) return;
    const [kind, tint, dye] = colour;
    washed.set(batch, { foe, kind, tint: batch.tint, dye: batch.dye });
    Object.assign(batch, { tint, dye });
  };

  return {
    /** @param {number} dt */
    step(dt) {
      since += dt;
      if (since < LOOKS_EVERY_S) return;
      since = 0;
      const seen = new Set();
      for (const foe of foes()) {
        if (!foe.batch) continue;
        seen.add(foe.batch);
        wash(foe, foe.batch);
      }
      // a fallen enemy's flat, or one that left, gets its own colours back too
      for (const batch of [...washed.keys()]) if (!seen.has(batch)) restore(batch);
    },
    clear() {
      for (const batch of [...washed.keys()]) restore(batch);
    },
  };
}
