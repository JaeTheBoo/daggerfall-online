// @ts-check
// DEEDS: the Stats rail's Deeds page — only the account service's Record and time played.
import { deedsSections } from '../systems/deeds.js';
import { t } from '../systems/textManager.js';

/** The rail's row, always shown. */
export const DEEDS_PAGE_SECTIONS = Object.freeze([Object.freeze(['deeds', 'Deeds'])]);
export const deedsPageShown = () => true;

let _flow = /** @type {any} */ (null);

/** A fresh visit: drop the account read so the next draw asks again. */
export function resetDeedsPage() {
  _flow = null;
}

/** Start (or reuse) the host's account flow; null where the host hands none. */
function deedsAccount(kit, rerender) {
  if (_flow || typeof kit?.account !== 'function') return _flow;
  const flow = kit.account(() => {
    if (_flow === flow) rerender();
  });
  _flow = flow;
  Promise.resolve()
    .then(() => flow.start?.())
    .catch(() => {});
  return flow;
}

/**
 * @param {HTMLElement} detail
 * @param {{ el: Function, divider: Function, account?: Function, wake?: Function }} kit
 */
export function drawDeedsPage(detail, kit) {
  const makeEl = kit.el;
  const divider = kit.divider;
  const wake = typeof kit.wake === 'function' ? kit.wake : () => {};
  const flow = deedsAccount(kit, wake);
  const account = flow?.stage === 'in' ? flow.account : null;
  const sections = deedsSections({ account });
  if (!sections.length) {
    detail.append(divider(t('pause.stats.deeds', 'Deeds')));
    const waiting = flow && flow.stage !== 'in' && flow.stage !== 'out';
    detail.append(
      makeEl(
        'p',
        'px-note',
        waiting
          ? t('pause.deeds.reading', 'Asking the counting-house...')
          : t('pause.deeds.needAccount', 'Sign in to see time played and your Record.'),
      ),
    );
    return;
  }
  for (const sec of sections) {
    detail.append(divider(sec.title));
    // one row a line (not px-statgrid's multi-column auto-fit — long Record values wrap over neighbours)
    for (const [label, value] of sec.rows) {
      const row = makeEl('div', 'px-stat');
      row.append(makeEl('span', 'k', label), makeEl('span', 'v', value));
      detail.append(row);
    }
  }
}
