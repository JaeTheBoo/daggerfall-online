// @ts-check
// What the Account page does with its own window: it takes a return from Discord out of the address, hands the
// visitor a file to save, and asks before a leave that would lose the recovery codes.
import { pageParam } from '../../systems/pageQuery.js';
import { discordReturn } from './accountFlows.js';

/** How long a saved file's link and its address are kept after the press, ms. */
export const SAVE_LINK_MS = 1000;

/**
 * Back from Discord, the address carries a word and a ticket. Both are read and taken out of the address at once,
 * so the ticket is in no history entry and no later address.
 * @param {any} win @returns {{ word: string|null, ticket: string|null }}
 */
export function takeDiscordReturn(win) {
  const word = pageParam('discord', win.location.search);
  const back = discordReturn(win.location.hash);
  if (word || back.ticket) {
    const clean = new URL(win.location.href);
    clean.searchParams.delete('discord');
    clean.hash = back.view;
    win.history.replaceState(null, '', `${clean.pathname}${clean.search}${clean.hash}`);
  }
  return { word, ticket: back.ticket };
}

/**
 * The way a file is handed over: a link the page presses for the visitor. The link stands in the page while it is
 * pressed, and its address outlives the press: some browsers need both.
 * @param {any} doc @param {any} win @returns {(name: string, text: string) => void}
 */
export function fileSaver(doc, win) {
  return (name, text) => {
    const link = doc.createElement('a');
    link.href = win.URL.createObjectURL(new win.Blob([text], { type: name.endsWith('.json') ? 'application/json' : 'text/plain' }));
    link.download = name;
    link.hidden = true;
    doc.body.append(link);
    link.click();
    win.setTimeout(() => {
      link.remove();
      win.URL.revokeObjectURL(link.href);
    }, SAVE_LINK_MS);
  };
}

/**
 * Leaving while the recovery codes show would lose them for good, so the browser asks first.
 * @param {any} win @param {() => boolean} codesShown
 */
export function guardCodes(win, codesShown) {
  win.addEventListener('beforeunload', (/** @type {any} */ event) => {
    if (!codesShown()) return;
    event.preventDefault();
    event.returnValue = '';
  });
}
