// @ts-check
// A CHAT TAB'S OPTIONS: its name and the kinds of line it shows, in a popup over the chat box. The `+` beside the tabs
// opens it empty for a new tab; a tab's Options opens it filled. Nothing is kept until Save; Cancel and Escape close it
// with nothing changed. The panel (ui/chatPanel.js) places it in the box, routes its keys and keeps what Save hands it.
//
// Not a DFU member: Daggerfall Unity has no chat.
import { CHAT_VIEW_KINDS, CHAT_VIEW_NAME_MAX, chatKindLabel, cleanViewName, cleanViewKinds, viewNameRefusal } from '../net/chatViews.js';
import { t } from '../systems/textManager.js';

/**
 * The popup. `onSave({ name, kinds }, editingId)` keeps a tab - `editingId` is the tab's id, or null for a new tab -
 * and `onClose()` is told whenever the popup goes, saved or not.
 * @param {{ doc: Document, onSave: (fields: { name: string, kinds: string[] }, editingId: string|null) => void, onClose?: (() => void)|null }} options
 */
export function createChatTabDialog({ doc, onSave, onClose = null }) {
  const make = (tag, className, text = null) => {
    const node = doc.createElement(tag);
    node.className = className;
    if (text != null) node.textContent = text;
    return node;
  };
  const root = make('div', 'dfchat-tabdlg');
  root.setAttribute('role', 'dialog');
  root.setAttribute('aria-modal', 'true');
  const heading = make('div', 'dfchat-tabdlg-title');
  heading.id = 'dfchat-tabdlg-title';
  root.setAttribute('aria-labelledby', heading.id);
  const nameLabel = make('label', 'dfchat-tabdlg-label');
  const nameField = /** @type {HTMLInputElement} */ (make('input', 'dfchat-tabdlg-name'));
  nameField.type = 'text';
  nameField.maxLength = CHAT_VIEW_NAME_MAX;
  nameField.autocomplete = 'off';
  nameField.spellcheck = false;
  const nameWord = make('span', 'dfchat-tabdlg-word');
  nameLabel.append(nameWord, nameField);
  const refusal = make('div', 'dfchat-tabdlg-why');
  refusal.setAttribute('aria-live', 'polite');
  const kindsHeading = make('div', 'dfchat-tabdlg-word');
  const kindsBox = make('div', 'dfchat-tabdlg-kinds');
  kindsBox.setAttribute('role', 'group');
  /** @type {Map<string, { box: HTMLInputElement, word: HTMLElement }>} */
  const kindBoxes = new Map();
  for (const kind of CHAT_VIEW_KINDS) {
    const row = make('label', 'dfchat-tabdlg-kind');
    row.dataset.tab = kind;
    const box = /** @type {HTMLInputElement} */ (make('input', 'dfchat-tabdlg-check'));
    box.type = 'checkbox';
    box.value = kind;
    const word = make('span', 'dfchat-chan');
    word.dataset.tab = kind;
    row.append(box, word);
    kindsBox.append(row);
    kindBoxes.set(kind, { box, word });
  }
  // Save stands at the bottom right, Cancel beside it
  const actions = make('div', 'dfchat-tabdlg-actions');
  const cancelButton = make('button', 'dfchat-rowbtn dfchat-tabdlg-cancel');
  const saveButton = make('button', 'dfchat-rowbtn dfchat-tabdlg-save');
  cancelButton.setAttribute('type', 'button');
  saveButton.setAttribute('type', 'button');
  actions.append(cancelButton, saveButton);
  root.append(heading, nameLabel, refusal, kindsHeading, kindsBox, actions);

  let isOpen = false;
  let editingId = /** @type {string|null} */ (null);

  /** Save is pressable once the tab has a name; the filter's word is said when Save is pressed. */
  const paintSave = () => {
    /** @type {HTMLButtonElement} */ (saveButton).disabled = !cleanViewName(nameField.value);
  };
  const close = () => {
    if (!isOpen) return false;
    isOpen = false;
    root.className = 'dfchat-tabdlg';
    refusal.textContent = '';
    onClose?.();
    return true;
  };
  const save = () => {
    if (!isOpen) return false;
    const why = viewNameRefusal(nameField.value);
    if (why) {
      refusal.textContent = why;
      nameField.focus?.();
      return false;
    }
    const kinds = cleanViewKinds([...kindBoxes].filter(([, entry]) => entry.box.checked).map(([kind]) => kind));
    const wasEditing = editingId;
    close();
    onSave({ name: cleanViewName(nameField.value), kinds }, wasEditing);
    return true;
  };
  /**
   * Open for `view` (its Options) or for a new tab (null), the name field focused. The words are read now, in the
   * player's language.
   * @param {{ id: string, name: string, kinds: string[] }|null} view
   */
  const open = (view) => {
    editingId = view?.id ?? null;
    heading.textContent = view ? t('net.chat.tabOptions', 'Tab options') : t('net.chat.tabNew', 'New chat tab');
    nameWord.textContent = t('net.chat.tabName', 'Name');
    kindsHeading.textContent = t('net.chat.tabShows', 'Show in this tab');
    kindsBox.setAttribute('aria-label', kindsHeading.textContent);
    cancelButton.textContent = t('net.chat.tabCancel', 'Cancel');
    saveButton.textContent = t('net.chat.tabSave', 'Save');
    nameField.value = view?.name ?? '';
    for (const [kind, entry] of kindBoxes) {
      entry.box.checked = !!view?.kinds.includes(kind);
      entry.word.textContent = chatKindLabel(kind);
    }
    refusal.textContent = '';
    paintSave();
    isOpen = true;
    root.className = 'dfchat-tabdlg on';
    nameField.focus?.();
  };
  /** The popup's controls, in the order a Tab walks them. */
  const controls = [nameField, ...[...kindBoxes.values()].map((entry) => entry.box), cancelButton, saveButton];
  /** The controls a Tab walks now - the walk stays inside the popup while it is open. */
  const walkOrder = () => controls.filter((node) => !(/** @type {HTMLButtonElement} */ (node).disabled));
  /** The next control from `from` (Shift: the one before), round the popup. */
  const walk = (from, backward) => {
    const order = walkOrder();
    const at = order.indexOf(from);
    const next = order[(at + (backward ? order.length - 1 : 1) + order.length) % order.length];
    next?.focus?.();
  };

  nameField.addEventListener('input', () => { refusal.textContent = ''; paintSave(); });
  cancelButton.addEventListener('click', () => close());
  saveButton.addEventListener('click', () => save());

  return {
    root,
    nameField,
    open,
    close,
    save,
    walk,
    isOpen: () => isOpen,
    /** Whether a node is the popup or one of its controls - the panel routes such a node's keys here. */
    owns: (node) => isOpen && !!node && (node === root || controls.includes(node)),
  };
}
