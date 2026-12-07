// @ts-check
// Every card on the staff page folds: a button at the head of its header, or its title, hides the rest of the card,
// and the cards a member folded stay folded in this browser. The tabs build their cards themselves, many anew on
// each read, so the buttons are added here as cards appear, never by each tab.
import { h } from './dom.js';

/** Where this browser keeps the folded cards' titles, and the most it keeps. */
export const FOLDED_KEY = 'dfo-staff-folded';
export const FOLDED_MOST = 200;
/** A card the page draws with a header and a title. */
const CARD_HEADER = '.card > header';

/** A card's key from its title: its words, with counts taken out, so "Items (12)" folds with "Items (3)". @param {unknown} title */
export function foldKeyOf(title) {
  return String(title ?? '').replace(/\d[\d,.]*/g, '').replace(/\(\s*\)/g, '').replace(/\s+/g, ' ').trim().toLowerCase();
}

/** The folded cards' keys this browser keeps. @param {Storage | null} storage @returns {Set<string>} */
export function keptFolds(storage) {
  try {
    const list = JSON.parse(storage?.getItem(FOLDED_KEY) ?? '[]');
    return new Set(Array.isArray(list) ? list.filter((key) => typeof key === 'string' && key) : []);
  } catch {
    return new Set();
  }
}

/** Keeps the folded cards' keys, the latest FOLDED_MOST. @param {Storage | null} storage @param {Set<string>} folded */
export function keepFolds(storage, folded) {
  try {
    storage?.setItem(FOLDED_KEY, JSON.stringify([...folded].slice(-FOLDED_MOST)));
  } catch {
    // a browser that keeps nothing unfolds every card on the next load
  }
}

/**
 * Gives every card in `root` its fold button, now and as cards appear, each folded as this browser last left it.
 * Answers the function that stops watching for new cards.
 * @param {HTMLElement} root @param {{ storage?: Storage | null }} [deps]
 */
export function wireFolds(root, { storage = null } = {}) {
  const folded = keptFolds(storage);
  const keyOf = (/** @type {Element} */ card) => foldKeyOf(card.querySelector(':scope > header > h2')?.textContent);

  /** @param {Element} card @param {boolean} fold */
  function setFold(card, fold) {
    card.classList.toggle('folded', fold);
    const button = card.querySelector(':scope > header > .fold');
    const title = card.querySelector(':scope > header > h2')?.textContent ?? 'this card';
    button?.setAttribute('aria-expanded', String(!fold));
    button?.setAttribute('aria-label', `${fold ? 'Show' : 'Hide'} ${title}`);
    if (button instanceof globalThis.HTMLElement) button.dataset.hint = fold ? 'Show this card' : 'Hide this card';
  }
  /** @param {Element} card */
  function toggle(card) {
    const fold = !card.classList.contains('folded');
    setFold(card, fold);
    const key = keyOf(card);
    if (!key) return;
    folded.delete(key);
    if (fold) folded.add(key);
    keepFolds(storage, folded);
  }
  function equip() {
    for (const header of root.querySelectorAll(CARD_HEADER)) {
      if (header.querySelector(':scope > .fold') || !header.querySelector(':scope > h2')) continue;
      const card = /** @type {Element} */ (header.parentElement);
      header.prepend(h('button', { class: 'fold', type: 'button', onclick: () => toggle(card) }));
      setFold(card, folded.has(keyOf(card)));
    }
  }
  // a title is the bigger thing to press
  root.addEventListener('click', (event) => {
    const title = event.target instanceof globalThis.Element ? event.target.closest(`${CARD_HEADER} > h2`) : null;
    if (title?.parentElement?.parentElement) toggle(title.parentElement.parentElement);
  });
  // only an HTML element can be a card: the maps add SVG by the thousand, and those are passed over
  const watcher = new globalThis.MutationObserver((records) => {
    if (records.some((record) => [...record.addedNodes].some((node) => node instanceof globalThis.HTMLElement))) equip();
  });
  watcher.observe(root, { childList: true, subtree: true });
  equip();
  return () => watcher.disconnect();
}
