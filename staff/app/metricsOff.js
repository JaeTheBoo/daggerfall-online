// @ts-check
// The Metrics tab of a service that keeps no metrics (STAFF_METRICS off, so every metrics door answers 404). The tab
// stays for the members who hold it, saying why it is empty and where it is turned on, so it never just vanishes.
import { h } from './dom.js';

/** What the tab says, and, for a member who can change settings, where to go. @param {boolean} canSet */
export function metricsOffWords(canSet) {
  return {
    why: "This server keeps no metrics. Its STAFF_METRICS setting is off, so the servers count nothing.",
    how: canSet
      ? 'Turn STAFF_METRICS on in Settings, under Needs a restart. The servers restart to take it.'
      : 'An Admin turns STAFF_METRICS on in Settings.',
  };
}

/**
 * @param {{ staff: { may: (grant: string) => boolean }, openTab?: (key: string) => void }} deps
 */
export function createMetricsOffTab({ staff, openTab = () => {} }) {
  const canSet = staff.may('settings');
  const words = metricsOffWords(canSet);
  const el = h(
    'div',
    { class: 'page' },
    h(
      'section',
      { class: 'card' },
      h('header', null, h('h2', { text: 'Metrics are off' })),
      h(
        'div',
        { class: 'body' },
        h('p', { text: words.why }),
        h('p', { class: 'dim', text: words.how }),
        canSet ? h('button', { class: 'btn', type: 'button', hint: 'Open the Settings tab', onclick: () => openTab('settings') }, 'Open Settings') : null,
      ),
    ),
  );
  return { el };
}
