// @ts-check
// The trade-offs a character wears, on the pack window's figure: when they wear more than may work at once, a line each
// under the worn sets' (ui/setCard.js), and a press on a sleeping one wakes it in place of the one picked longest ago.
import { t } from '../systems/textManager.js';
import { TRADEOFFS_AT_ONCE } from '../systems/loot/tradeoffPicks.js';
import { chooseTradeoff } from '../systems/loot/tradeoffPowers.js';
import { pickedTradeoffs, wornTradeoffs } from '../systems/loot/tradeoffs.js';
import { tradeoffName, tradeoffWords } from '../systems/loot/tradeoffWords.js';

/**
 * An element of `tag` with a class and its text.
 * @param {string} tag @param {string} className @param {string} [text] @returns {HTMLElement}
 */
function element(tag, className, text) {
  const node = document.createElement(tag);
  node.className = className;
  if (text != null) node.textContent = text;
  return node;
}

/** One trade-off's line: its name, whether it works, and what it does under the pointer. */
function tradeoffLine(
  /** @type {any} */ wearer,
  /** @type {string} */ id,
  /** @type {boolean} */ works,
  /** @type {() => void} */ onPicked,
) {
  const line = /** @type {HTMLButtonElement} */ (element('button', 'setline tradeoffline'));
  line.type = 'button';
  line.disabled = works;
  line.title = tradeoffWords(id);
  line.append(
    element('span', 'setline-name', tradeoffName(id)),
    element('span', 'setline-stage', works ? t('loot.tradeoff.works', 'Works') : t('loot.tradeoff.sleeps', 'Sleeps')),
  );
  line.onclick = (event) => {
    event.stopPropagation();
    if (chooseTradeoff(wearer, id)) onPicked();
  };
  return line;
}

/**
 * The figure's strip with the trade-offs' lines on it, for a character who wears more than may work at once.
 * @param {any} wearer @param {HTMLElement | null} strip the worn sets' strip, or null with no set worn
 * @param {() => void} onPicked told once a press changed which ones work
 * @returns {HTMLElement | null} the strip to show, or null with nothing on it
 */
export function withTradeoffLines(wearer, strip, onPicked) {
  const worn = wornTradeoffs(wearer);
  if (worn.length <= TRADEOFFS_AT_ONCE) return strip;
  const working = pickedTradeoffs(wearer);
  const shown = strip ?? element('div', 'setstrip');
  const count = TRADEOFFS_AT_ONCE;
  shown.append(
    element(
      'p',
      'tradeoff-head',
      t('loot.tradeoff.pick', 'Only {count} trade-offs work at once. Choose yours.', { count }),
    ),
    ...worn.map((id) => tradeoffLine(wearer, id, working.includes(id), onPicked)),
  );
  return shown;
}
