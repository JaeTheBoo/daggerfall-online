// @ts-check
// The small form an act opens under its button: its fields, then Confirm and Cancel. The Characters and Reports tabs
// and the Trade holds card ask every act through it.
import { h, fill } from './dom.js';
import { BAN_DAYS, countWords } from './actionsModel.js';

/** The longest text a field takes where its caller names no bound. */
const TEXT_MAX = 500;
/** The longest reason the service keeps (server-account/src/sanctions.js REASON_MAX). */
const REASON_MAX = 200;

/** @typedef {{ label: string, input: HTMLElement, read: () => any }} FormField */

/**
 * Opens a form in `slot`. `send` gets the fields' values by their labels and answers whether the act was done; the form
 * closes when it was. @param {HTMLElement} slot @param {FormField[]} fields @param {string} confirmWords
 * @param {(values: Record<string, any>) => Promise<boolean>} send @param {HTMLElement[]} [before] what stands above the fields
 */
export function openForm(slot, fields, confirmWords, send, before = []) {
  const confirm = h('button', { class: 'btn danger', type: 'submit' }, confirmWords);
  const form = h(
    'form',
    { class: 'actform' },
    ...before,
    ...fields.map((field) => h('label', null, field.label, ' ', field.input)),
    confirm,
    h('button', { class: 'btn', type: 'button', hint: 'Closes this form. Nothing is sent.', onclick: () => fill(slot) }, 'Cancel'),
  );
  form.addEventListener('submit', async (/** @type {Event} */ event) => {
    event.preventDefault();
    confirm.disabled = true;
    const done = await send(Object.fromEntries(fields.map((field) => [field.label, field.read()])));
    if (done) fill(slot);
    else confirm.disabled = false;
  });
  fill(slot, form);
  fields[0]?.input?.focus?.();
}

/** A line of text. @param {string} label @param {string} [placeholder] @param {number} [most] @returns {FormField} */
export function textField(label, placeholder = '', most = TEXT_MAX) {
  const input = h('input', { type: 'text', maxlength: String(most), placeholder });
  return { label, input, read: () => input.value.trim() };
}

/** A whole number, 1 or more. @param {string} label @returns {FormField} */
export function numberField(label) {
  const input = h('input', { type: 'number', min: '1', step: '1', inputmode: 'numeric' });
  return { label, input, read: () => Number(input.value) };
}

/** One of `choices`, `picked` at first. @param {string} label @param {{ key: string|number, words: string }[]} choices @param {string|number} picked @returns {FormField} */
export function choiceField(label, choices, picked) {
  const input = h('select', null, ...choices.map((choice) => h('option', { value: String(choice.key), selected: choice.key === picked }, choice.words)));
  return { label, input, read: () => input.value };
}

/** Why a player is struck, muted, banned or frozen: `Reason`. */
export const reasonField = () => textField('Reason', 'What they did', REASON_MAX);

/** Why staff do what they do, for staff alone: `Note`. */
export const noteField = () => textField('Note', 'Why');

/** How long a ban runs, in days: `For`, read as a word the caller makes a number (0 is for good). */
export const banLengthField = () => choiceField('For', BAN_DAYS.map((days) => ({ key: days, words: days === 0 ? 'for good' : countWords(days, 'day') })), BAN_DAYS[0]);
