// The Enchanting Station's cards for the tests: crafted pieces as the anvil mints them, the cards found by name, and the
// two presses a player makes.
import { later } from './craftStation.mjs';
import { mintPiece } from '../src/systems/smithItems.js';
import { SETTLE_MS } from '../src/ui/professions/stationWindow.js';
import { _enchantForTests } from '../src/ui/professions/profPages.js';

/** Longer than the field waits after a key before it reads the search. */
const SEARCH_READ_MS = 150;
/** How often a run is looked at, and how many times at most. */
const LOOK_MS = 5;
const LOOKS = 400;

let minted = 0;
/** A crafted piece of `recipe`, its provenance the service's id unless one is named. @param {string} recipe
 *  @param {string} [provenance] */
export function craftedPiece(recipe, provenance) {
  minted += 1;
  const id = provenance ?? (0xa0 + minted).toString(16).padStart(16, '0');
  return mintPiece({ recipe, quality: 1, seed: minted, maker: 'Ysolde' }, id);
}

/** What the host answers a press that took `gone` apart, or anything `more` says of it (scenes/disenchantHost.js).
 *  @param {readonly string[]} gone @param {Partial<import('../src/scenes/disenchantHost.js').DisenchantAnswer>} [more] */
export const pressAnswer = (gone, more = {}) => ({
  gone: [...gone],
  already: [],
  refused: [],
  paid: 0,
  gave: null,
  text: null,
  ...more,
});

/** Waits until the station's run is over. */
export async function runDone() {
  for (let looks = 0; looks < LOOKS && _enchantForTests().run; looks++) await later(LOOK_MS);
  await later();
}

/** The station's list on a page a test drew. @param {() => any} root the page's root, drawn anew with every redraw */
export function disenchantBench(root) {
  const words = (node, selector) => node.querySelectorAll(selector).map((one) => one.textContent);
  const cards = () => [...root().querySelectorAll('.dis-card')];
  const nameOf = (card) => card.querySelector('.packpick-name').textContent;
  const button = (name) =>
    [...root().querySelectorAll('button')].find((one) => one.getAttribute('data-focus') === `disenchant|${name}`) ??
    null;
  const card = (name) => cards().find((one) => nameOf(one) === name) ?? null;
  const press = (name) => button(name).click();
  /** The first press, and the second as late as the button asks. */
  const pressTwice = () => {
    press('go');
    _enchantForTests().armedAt -= SETTLE_MS;
    press('go');
  };
  return {
    cards,
    card,
    button,
    press,
    pressTwice,
    names: () => cards().map(nameOf),
    /** What a card says it gives. */
    gives: (name) => words(card(name), '.dis-gives').join(''),
    /** Why a card is greyed, and what would be lost with it. */
    warnings: (name) => words(card(name), '.packpick-why'),
    isChosen: (name) => card(name).getAttribute('aria-pressed') === 'true',
    choose: (...names) => {
      for (const name of names) card(name).click();
    },
    /** Types a search over the cards, and waits until it is read. */
    search: async (typed) => {
      const field = root().querySelector('.dis-bench').querySelector('input');
      field.value = typed;
      field.oninput();
      await later(SEARCH_READ_MS);
    },
    /** The lines over the button. */
    said: () => words(root().querySelector('.dis-said'), 'p'),
    /** What the last run came to. */
    words: () => words(root(), '.prof-word'),
  };
}
