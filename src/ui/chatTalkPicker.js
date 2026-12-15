// @ts-check
// WHERE A LINE GOES: the channel the player types in, named in its colour beside the chat field. A press opens the
// channels the player can talk in now; a choice is the host's to make (it joins Trade or LFG when asked for one). The
// panel (ui/chatPanel.js) places the button and the list, routes their keys and paints the name each time it changes.
//
// Not a DFU member: Daggerfall Unity has no chat.
import { t } from '../systems/textManager.js';

/**
 * The picker. `list()` is the host's channels the player can talk in now, `[{ id, label, title? }]`; `onPick(id)` is
 * told a choice; `onClose()` whenever the list goes.
 * @param {{ doc: Document, list: () => { id: string, label: string, title?: string }[], onPick: (id: string) => void, onClose?: (() => void)|null }} options
 */
export function createChatTalkPicker({ doc, list, onPick, onClose = null }) {
  const make = (tag, className, text = null) => {
    const node = doc.createElement(tag);
    node.className = className;
    if (text != null) node.textContent = text;
    return node;
  };
  const button = make('button', 'dfchat-talk');
  button.setAttribute('type', 'button');
  button.setAttribute('aria-haspopup', 'true');
  button.setAttribute('aria-expanded', 'false');
  const menu = make('div', 'dfchat-talk-menu');
  menu.setAttribute('role', 'group');

  let isOpen = false;
  let current = /** @type {string|null} */ (null);
  let painted = '';
  /** @type {HTMLElement[]} */
  let rows = [];

  const setOpen = (open) => {
    const was = isOpen;
    isOpen = !!open;
    if (isOpen) {
      menu.setAttribute('aria-label', t('net.chat.talkMenu', 'Chat in'));
      rows = (list() ?? []).map((channel) => {
        const row = make('button', 'dfchat-talk-row', channel.label);
        row.setAttribute('type', 'button');
        row.dataset.ch = channel.id;
        row.setAttribute('aria-pressed', channel.id === current ? 'true' : 'false');
        if (channel.title) row.title = channel.title;
        row.addEventListener('click', () => { setOpen(false); onPick(channel.id); });
        return row;
      });
      menu.replaceChildren(...rows);
    } else {
      rows = [];
      menu.replaceChildren();
    }
    menu.className = isOpen ? 'dfchat-talk-menu on' : 'dfchat-talk-menu';
    button.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    if (was && !isOpen) onClose?.();
  };
  button.addEventListener('click', () => setOpen(!isOpen));

  /**
   * The button as the channel stands: its name in the channel's colour (the sheet reads `data-ch`), and where it
   * reaches a hover away. Written only on a change.
   * @param {string|null} channelId @param {string} label @param {string} [title]
   */
  const paint = (channelId, label, title = '') => {
    const key = `${channelId}|${label}|${title}`;
    if (key === painted) return;
    painted = key;
    current = channelId;
    if (channelId) button.dataset.ch = channelId;
    else delete button.dataset.ch;
    button.textContent = label;
    button.title = title || t('net.chat.talkTitle', 'The chat your lines go to. Click to choose another.');
    button.setAttribute('aria-label', t('net.chat.talkLabel', 'Chat in {name}', { name: label }));
  };
  /** Up and Down walk the open list, round it; the list's first row takes the focus when it opens from the keyboard. */
  const step = (from, backward) => {
    if (!rows.length) return;
    const at = rows.indexOf(from);
    const next = at < 0 ? (backward ? rows.length - 1 : 0) : (at + (backward ? rows.length - 1 : 1)) % rows.length;
    rows[next].focus?.();
  };

  return {
    button,
    menu,
    paint,
    open: () => setOpen(true),
    close: () => setOpen(false),
    isOpen: () => isOpen,
    step,
    /** Whether a node is the button or a row of the open list - the panel routes such a node's keys here. */
    owns: (node) => !!node && (node === button || rows.includes(node)),
  };
}
