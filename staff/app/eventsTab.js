// The Events tab: the world's staff events on the map, and the events an Aedra can start.
import { h } from './dom.js';

/** The tab, empty until it is built. */
export function createEventsTab() {
  return { el: h('p', { class: 'quiet', text: 'Events are on their way.' }), start() {}, stop() {}, refresh() {} };
}
