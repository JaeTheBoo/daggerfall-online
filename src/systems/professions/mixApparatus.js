// @ts-check
// The apparatus a mixer mixes with, as the Mix page shows them and the host asks for them: the best of each kind the
// pack holds, and a station's Apprentice Mortar and Pestle where the mixer has none of its own. The account service
// reads the pack off the realm record, so a pack whose apparatus changed since the last save that landed is saved
// before the mix is asked.
import { mixApparatusOf, mixToolOf, mixToolsOf, mixToolsSame } from '../../net/mixLaw.js';
import { getLocalizedItemName, t } from '../textManager.js';

/** The four kinds, in the order the page names them. */
const KINDS = Object.freeze(['mortar', 'alembic', 'retort', 'calcinator']);

/** The tools `items` mix with: the best of each kind, and a station's Mortar lent where `station`. */
export const packTools = (/** @type {unknown} */ items, station = false) => mixToolsOf(mixApparatusOf(items), station);

/**
 * The best apparatus of each kind among `held` templates, in the kinds' order: the first of the highest quality.
 * @param {readonly number[]} held
 * @returns {import('../../net/mixTables.js').MixTool[]}
 */
export function bestApparatus(held) {
  /** @typedef {import('../../net/mixTables.js').MixTool} MixTool */
  const tools = /** @type {MixTool[]} */ (held.map(mixToolOf).filter((tool) => tool != null));
  return KINDS.flatMap((kind) => {
    const best = tools
      .filter((tool) => tool.kind === kind)
      .reduce((a, b) => (!a || b.quality > a.quality ? b : a), /** @type {MixTool | null} */ (null));
    return best ? [best] : [];
  });
}

/**
 * The page's line of the apparatus a mix uses: the pack's best of each kind, and the station's Apprentice Mortar and
 * Pestle first where the pack holds no Mortar and Pestle. @param {readonly number[]} held @param {boolean} station
 */
export function mixToolsLine(held, station) {
  const best = bestApparatus(held);
  const names = best.map((tool) => getLocalizedItemName(tool.template, tool.name));
  if (station && !best.some((tool) => tool.kind === 'mortar'))
    names.unshift(t('prof.page.mix.lent', "the station's Apprentice Mortar and Pestle"));
  return t('prof.page.mix.tools', 'Apparatus: {list}.', { list: names.join(', ') });
}

/** Why a mix away from a station is refused: no Mortar and Pestle in the pack. */
export const mixNoMortarText = () =>
  t('prof.mix.noMortar', 'Away from an alchemy station, mixing needs a Mortar and Pestle in your pack.');

/** The tools of a save's pack, or null for no save or one that does not parse. @param {string | null} text */
function savedTools(text) {
  if (!text) return null;
  try {
    return packTools(JSON.parse(text)?.items);
  } catch {
    return null;
  }
}

/**
 * Whether the realm's record lacks the pack's apparatus: its last landed save (`session.landedText`) mixes with other
 * tools than `items` do, or none has landed yet. False with no realm session. Each landing is parsed once.
 * @param {{ landedText: string | null } | null | undefined} session
 * @returns {(items: unknown) => boolean}
 */
export function createRecordLacks(session) {
  /** @type {string | null | undefined} */
  let text;
  /** @type {ReturnType<typeof packTools> | null} */
  let tools = null;
  return (items) => {
    if (!session) return false;
    const now = session.landedText ?? null;
    if (now !== text) {
      text = now;
      tools = savedTools(now);
    }
    return !tools || !mixToolsSame(tools, packTools(items));
  };
}
