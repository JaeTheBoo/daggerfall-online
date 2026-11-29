// The Characters tab: the realm's characters, each one's record, trends and items, and the acts an Aedra can take.
import { h } from './dom.js';

/** The tab, empty until it is built. */
export function createCharactersTab() {
  return { el: h('p', { class: 'quiet', text: 'Characters are on their way.' }), start() {}, stop() {}, refresh() {} };
}
