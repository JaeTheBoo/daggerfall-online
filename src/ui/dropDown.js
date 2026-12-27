// @ts-check
// A drop-down list the page draws itself. The browser's own hands its list to the system, which on some systems draws
// every choice in one font and one color, and may run it off the screen.
import { element } from './domElement.js';

/** The list that stands open, with what shuts it and gives its button the focus. One at a time: a list shuts when the
 *  focus leaves it. @type {{ list: HTMLElement, leave: () => void } | null} */
let openList = null;

/** Whether a list stands open on the page. */
export const isDropDownOpen = () => !!openList?.list.isConnected;
/** Shut the open list with nothing picked: what Escape means while there is one. */
export const closeDropDown = () => openList?.leave();

/**
 * @typedef {object} DropDown
 * @property {string} name what it chooses @property {readonly { id: string, words: string }[]} choices
 * @property {string | null} picked the choice worn now, or null @property {string} unpicked the words for null
 * @property {(node: HTMLElement, id: string) => void} dress has a choice's words look like what it is
 * @property {(id: string) => void} pick told the choice pressed @property {string} focusKey its `data-focus`
 */

/** The list's style, for the sheet of the page it stands on. */
export const DROP_DOWN_CSS = `
.drop { position: relative; max-width: 100%; }
.drop-button { display: flex; align-items: center; justify-content: space-between; gap: 12px; width: 250px; max-width: 100%; min-height: 40px;
  padding: 6px 12px; font: inherit; font-size: 17px; color: #d8cfae; cursor: pointer;
  background: rgba(12,14,18,0.6); border: 2px solid rgba(125,116,96,0.55); }
.drop-button::after { content: ''; flex: none; width: 8px; height: 8px; margin-top: -4px; border: solid currentColor; border-width: 0 2px 2px 0; rotate: 45deg; }
.drop-button:hover, .drop-button:focus-visible, .drop-button[aria-expanded="true"] { border-color: #c08a3e; outline: none; }
.drop-words, .drop-option { font-size-adjust: 0.5; line-height: 1.2; letter-spacing: 0; overflow-wrap: anywhere; }
.drop-list { position: absolute; right: 0; top: calc(100% + 2px); z-index: 1; display: flex; flex-direction: column; width: 290px; max-width: 78vw;
  max-height: 340px; overflow-y: auto; overscroll-behavior: contain; background: rgb(12,14,18); border: 2px solid #c08a3e; }
.drop-list[hidden] { display: none; }
.drop-option { flex: none; min-height: 38px; padding: 6px 12px; font: inherit; font-size: 17px; text-align: left; color: #d8cfae; cursor: pointer;
  background: none; border: 0; border-bottom: 1px solid rgba(125,116,96,0.18); }
.drop-option:hover, .drop-option:focus { background: rgba(192,138,62,0.25); outline: none; }
.drop-option[aria-selected="true"] { color: rgb(243,239,44); }
`;

/** @param {DropDown} menu @returns {HTMLElement} */
export function dropDown({ name, choices, picked, unpicked, dress, pick, focusKey }) {
  const box = element('div', 'drop');
  const button = element('button', 'drop-button');
  button.type = 'button';
  button.dataset.focus = focusKey;
  button.setAttribute('aria-haspopup', 'listbox');
  button.setAttribute('aria-expanded', 'false');
  const current = choices.find((choice) => choice.id === picked);
  const words = element('span', 'drop-words', current?.words ?? unpicked);
  if (current) dress(words, current.id);
  button.setAttribute('aria-label', `${name}: ${words.textContent}`);
  button.append(words);
  const list = element('div', 'drop-list');
  list.setAttribute('role', 'listbox');
  list.setAttribute('aria-label', name);
  list.hidden = true;
  // the list scrolls on its own: no window under it takes the wheel
  list.addEventListener('wheel', (e) => e.stopPropagation(), { passive: true });

  const option = (/** @type {{ id: string, words: string }} */ choice) => {
    const node = element('button', 'drop-option', choice.words);
    node.type = 'button';
    node.dataset.focus = focusKey;
    node.setAttribute('role', 'option');
    node.setAttribute('aria-selected', String(choice.id === picked));
    dress(node, choice.id);
    node.onclick = () => {
      leave();
      pick(choice.id);
    };
    return node;
  };
  const options = () => /** @type {HTMLElement[]} */ ([...list.children]);
  function open() {
    // made when it is first opened: a choice's look may be a file to fetch
    if (!list.children.length) list.append(...choices.map(option));
    list.hidden = false;
    openList = { list, leave };
    button.setAttribute('aria-expanded', 'true');
    (options().find((node) => node.getAttribute('aria-selected') === 'true') ?? options()[0])?.focus();
  }
  function close() {
    list.hidden = true;
    if (openList?.list === list) openList = null;
    button.setAttribute('aria-expanded', 'false');
  }
  function leave() {
    button.focus(); // before the list is hidden with the focus in it: a repaint then finds where the focus was
    close();
  }
  button.onclick = () => (list.hidden ? open() : close());
  box.addEventListener('focusout', (e) => {
    if (!box.contains(/** @type {Node | null} */ (e.relatedTarget))) close();
  });
  box.addEventListener('keydown', (e) => {
    if (list.hidden) {
      if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
      open();
    } else {
      const nodes = options();
      const at = nodes.indexOf(/** @type {HTMLElement} */ (e.target));
      /** @type {Record<string, () => void>} */
      const moves = {
        ArrowDown: () => nodes[Math.min(at + 1, nodes.length - 1)].focus(),
        ArrowUp: () => nodes[Math.max(at - 1, 0)].focus(),
        Home: () => nodes[0].focus(),
        End: () => nodes[nodes.length - 1].focus(),
      };
      if (!moves[e.key]) return;
      moves[e.key]();
    }
    // the key was the list's: it does not scroll the page under it
    e.preventDefault();
    e.stopPropagation();
  });
  box.append(button, list);
  return box;
}
