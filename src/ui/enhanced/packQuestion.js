// @ts-check
// A question over the pack that is asked before something is gone for good: its lines, the press that does it and Keep.
// Y does it. Keep, N, Enter, Escape (a pad's B) and a press beside the card lose nothing, and Keep has the focus.
import { t } from '../../systems/textManager.js';
import { element } from '../domElement.js';

/** A line of the question, plain or with a class of its own. @typedef {string | { text: string, className: string }} QuestionLine */

/** The keys that keep. */
const KEEP_KEYS = new Set(['Escape', 'Enter']);
const KEEP_CODES = new Set(['KeyN', 'NumpadEnter']);

/**
 * What a question is: its look's class `kind`, what a screen reader calls it, its lines, and the word and the deed of the
 * press that does it, which runs once the question is gone. `guard` stops the second click of a pair from pressing it,
 * and `close` is the pack's own way to take the question down.
 * @typedef {{ kind: string, label: string, lines: QuestionLine[], yes: string, onYes: () => void,
 *   guard: (button: HTMLElement) => HTMLElement, close: () => void }} PackQuestion */
/** Puts a question on the page: answers it, and `off`, which stops its listeners.
 *  @param {PackQuestion} question @returns {{ node: HTMLElement, off: () => void }} */
export function openPackQuestion({ kind, label, lines, yes, onYes, guard, close }) {
  const node = element('div', `inv-info inv-dismantle ${kind}`);
  node.setAttribute('role', 'alertdialog');
  node.setAttribute('aria-label', label);
  node.setAttribute('aria-modal', 'true');
  const words = element('div', 'inv-info-box');
  for (const line of lines)
    words.append(
      typeof line === 'string' ? element('p', 'center', line) : element('p', `center ${line.className}`, line.text),
    );
  const doIt = element('button', 'act primary', yes);
  const act = () => {
    close();
    onYes();
  };
  doIt.onclick = (event) => {
    event?.stopPropagation?.();
    act();
  };
  const keep = element('button', 'act', t('inventory.destroy.keep', 'Keep'));
  keep.onclick = (event) => {
    event?.stopPropagation?.();
    close();
  };
  const presses = element('div', 'acts');
  presses.append(guard(doIt), keep);
  const card = element('div', 'card');
  card.append(words, presses);
  node.append(card);
  document.body.append(node);
  keep.focus?.({ preventScroll: true });

  const onPointer = (/** @type {PointerEvent} */ event) => {
    // the question's root is the dimmed screen itself, so a press on it is beside the card
    if (event.target !== node && node.contains(/** @type {Node} */ (event.target))) return;
    event.stopPropagation();
    close();
  };
  const onKey = (/** @type {KeyboardEvent} */ event) => {
    const isYes = event.code === 'KeyY';
    if (!isYes && !KEEP_KEYS.has(event.key) && !KEEP_CODES.has(event.code)) return;
    event.preventDefault();
    event.stopPropagation();
    if (isYes) act();
    else close();
  };
  // laid after the press that asked, or that press would answer it
  const laid = setTimeout(() => {
    document.addEventListener('pointerdown', onPointer, true);
    document.addEventListener('keydown', onKey, true);
  }, 0);
  return {
    node,
    off() {
      clearTimeout(laid);
      document.removeEventListener('pointerdown', onPointer, true);
      document.removeEventListener('keydown', onKey, true);
    },
  };
}
