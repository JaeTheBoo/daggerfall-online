// @ts-check
// The apparatus a mixer mixes with, as the Potion Maker shows them and the host asks for them: the best of each kind
// the pack holds unless the mixer chooses another, and a station's Apprentice Mortar and Pestle where the mixer uses
// none of its own. The account service reads the pack off the realm record, so a pack whose apparatus changed since
// the last save that landed is saved before the mix is asked.
import { mixApparatusOf, mixToolOf, mixToolsOf, mixToolsSame } from '../../net/mixLaw.js';
import { t } from '../textManager.js';

/** The tools `items` mix with: the best of each kind, and a station's Mortar lent where `station`. */
export const packTools = (/** @type {unknown} */ items, station = false) => mixToolsOf(mixApparatusOf(items), station);

/** Why a mix away from a station is refused: no Mortar and Pestle in the pack. */
export const mixNoMortarText = () =>
  t('prof.mix.noMortar', 'Away from an alchemy station, mixing needs a Mortar and Pestle in your pack.');

/** The apparatus of a save's pack, or null for no save or one that does not parse. @param {string | null} text */
function savedApparatus(text) {
  if (!text) return null;
  try {
    return mixApparatusOf(JSON.parse(text)?.items);
  } catch {
    return null;
  }
}

/**
 * Whether the realm's record lacks the pack's apparatus: its last landed save (`session.landedText`) mixes with other
 * tools than `items` do, or lacks one of `use`, the apparatus chosen, or none has landed yet. False with no realm
 * session. Each landing is parsed once.
 * @param {{ landedText: string | null } | null | undefined} session
 * @returns {(items: unknown, use?: readonly number[] | null) => boolean}
 */
export function createRecordLacks(session) {
  /** @type {string | null | undefined} */
  let text;
  /** @type {number[] | null} */
  let saved = null;
  return (items, use = null) => {
    if (!session) return false;
    const now = session.landedText ?? null;
    if (now !== text) {
      text = now;
      saved = savedApparatus(now);
    }
    if (!saved) return true;
    const held = /** @type {number[]} */ (saved);
    return use ? !use.every((template) => held.includes(template)) : !mixToolsSame(mixToolsOf(held), packTools(items));
  };
}

/**
 * The apparatus of `kind` a mixer may choose among `held` templates: each one once, the best first.
 * @param {readonly number[]} held @param {string} kind @returns {import('../../net/mixTables.js').MixTool[]}
 */
export function apparatusOfKind(held, kind) {
  /** @type {import('../../net/mixTables.js').MixTool[]} */
  const out = [];
  for (const template of held) {
    const tool = mixToolOf(template);
    if (tool?.kind === kind && !out.includes(tool)) out.push(tool);
  }
  return out.sort((a, b) => b.quality - a.quality);
}
