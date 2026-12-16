// The staff page's chat box, its pure part: how a World line reads, what a red line may hold, and the words a refusal
// shows. Pure: nothing here touches the document, the network or the clock. The service checks each red line again.
import { refusalWords } from './actionsModel.js';

/** How often the box reads World chat again, ms. A read is sent as a poll, so it never keeps an idle session alive. */
export const CHAT_POLL_MS = 6000;
/** The most characters a red line holds: chat's own CHAT_MAX (src/net/wire.js). */
export const RED_TEXT_MAX = 240;
/** A reader this close to the newest line, in pixels, follows the new lines. */
export const CHAT_FOLLOW_PX = 8;

/** How far above the newest line a scrolled box stands, in pixels. @param {{ scrollHeight: number, scrollTop: number, clientHeight: number }} box */
export const scrollFromBottom = (box) => Math.max(0, box.scrollHeight - box.scrollTop - box.clientHeight);

/**
 * What one press of Send in red, or Enter, does: shows the question for the line, or says the line when the question
 * already stands for the same words (`asking`), or names what is wrong with it.
 * @param {unknown} value the box's words @param {string} asking the line the standing question shows, or ''
 * @returns {{ fault: string, say: boolean, text: string }}
 */
export function redPress(value, asking) {
  const fault = redTextFault(value);
  if (fault) return { fault, say: false, text: '' };
  const text = String(value).trim();
  return { fault: '', say: !!asking && asking === text, text };
}

/** The chat doors' refusals in plain words; any other is the staff page's own word for it. */
const CHAT_REFUSALS = Object.freeze({
  'chat-text': 'That line is empty, or too long to send in red.',
  'chat-relay': 'The relay did not answer. Try again in a moment.',
  rate: 'Wait a few seconds between red lines.',
});

/** A chat door's refusal in words. @param {unknown} error */
export const chatRefusalWords = (error) => (typeof error === 'string' && CHAT_REFUSALS[error]) || refusalWords(error);

/** What is wrong with a red line before it is sent, or '' when nothing is. @param {unknown} words */
export function redTextFault(words) {
  const text = typeof words === 'string' ? words.trim() : '';
  if (!text) return 'Write a line first.';
  if (text.length > RED_TEXT_MAX) return `A red line holds at most ${RED_TEXT_MAX} characters.`;
  return '';
}

/**
 * A kept World line as the box draws it: its time, who said it (a red line names nobody, as in the game), its words.
 * @param {{ at?: number, name?: string|null, text?: string, red?: boolean }} line @param {string} [locale]
 */
export function chatLineView(line, locale = undefined) {
  const at = Number.isFinite(line?.at) && line.at > 0 ? new Date(line.at) : null;
  return {
    when: at ? at.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' }) : '',
    who: line?.red ? '' : (line?.name || 'Someone'),
    text: typeof line?.text === 'string' ? line.text : '',
    red: line?.red === true,
  };
}

/** A list's print, so a read that brought nothing new draws nothing again. @param {any[]} lines */
export const chatPrint = (lines) => (Array.isArray(lines) && lines.length ? `${lines.length}:${lines[lines.length - 1]?.at}:${lines[0]?.at}` : '');

/** What Send in red asks before the line goes out: the line itself, as everyone online will read it. @param {string} text */
export const redConfirmWords = (text) => `Say "${String(text ?? '').trim()}" in red to every player online?`;
