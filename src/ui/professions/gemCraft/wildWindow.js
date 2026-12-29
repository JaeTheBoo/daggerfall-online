// @ts-check
// The window of a gem that rolled Wild: three Strong affixes, of which the player keeps one. The craft waits for the
// answer. A window that closes without one leaves the piece with the first of the three.
import { affixLabel } from '../../../systems/loot/lootRarity.js';
import { t } from '../../../systems/textManager.js';
import { element } from '../../domElement.js';
import { openStationWindow } from '../stationWindow.js';

/** The window closes this long before the service would refuse the choice, in seconds. */
const EARLY_S = 5;

/**
 * Asks for one Wild gem's affix.
 * @param {{ offers: readonly any[], nth: number, of: number, leftS: number, page: Element | null }} asked
 * @returns {Promise<number | null>} the place of the affix kept, or null where the window closed without a choice
 */
function askOne({ offers, nth, of, leftS, page }) {
  return new Promise((resolve) => {
    /** @type {number | null} */
    let kept = null;
    /** @type {any} */
    let timer = 0;
    const list = element('div', 'wild-offers');
    const buttons = offers.map((offer, place) => {
      const button = element('button', 'act wild-offer', affixLabel(offer));
      button.type = 'button';
      button.onclick = () => {
        if (!shown.isSettled()) return;
        kept = place;
        shown.close();
      };
      return button;
    });
    list.append(...buttons);
    const shown = openStationWindow({
      title:
        of > 1
          ? t('prof.wild.title.many', 'A Wild gem ({nth} of {of})', { nth, of })
          : t('prof.wild.title', 'A Wild gem'),
      body: list,
      shape: 'wild',
      notes: [t('prof.wild.note', 'Choose the affix your piece keeps. All three are Strong.')],
      stops: () => buttons,
      page,
      canLeave: false,
      onClosed: () => {
        clearTimeout(timer);
        resolve(kept);
      },
    });
    timer = setTimeout(shown.close, Math.max(0, leftS - EARLY_S) * 1000);
  });
}

/**
 * Asks for the affix of each Wild gem of a craft's answer, one after another.
 * @param {any} data the service's answer: `gems.wild`, each with its `offers`, and `gems.wildLeftS`, the seconds left to choose
 * @param {Element | null} page what the windows stand over
 * @returns {Promise<number[] | null>} the picks, or null where a window closed without one
 */
export async function chooseWild(data, page) {
  const { wild, wildLeftS } = data.gems;
  /** @type {number[]} */
  const picks = [];
  for (const { offers } of wild) {
    const kept = await askOne({ offers, nth: picks.length + 1, of: wild.length, leftS: wildLeftS, page });
    if (kept === null) return null;
    picks.push(kept);
  }
  return picks;
}
