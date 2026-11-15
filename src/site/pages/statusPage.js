// @ts-check
// The Server status page's entry: it asks the service now, and again each minute.
import { startSite } from '../siteShell.js';
import { statusWords } from '../words/statusPageWords.js';
import { siteGet, siteServiceBase } from '../siteApi.js';
import { statusWord, statusLine, onlineLine, drawDays } from '../statusView.js';

/** How often the page asks again, ms. */
export const STATUS_ASK_EVERY_MS = 60_000;

/** Lay one answer over the page. @param {any} doc @param {any} status @param {string|null} error */
export function showStatus(doc, status, error) {
  const line = statusLine(status, error);
  const sum = doc.getElementById('status-line');
  if (sum) {
    sum.textContent = line.text;
    sum.className = `state ${line.cls}`.trim();
  }
  for (const [id, state] of [['status-accounts', status ? status.accounts : status === null && error === 'offline' ? 'down' : 'unknown'], ['status-relay', status ? status.relay : 'unknown']]) {
    const cell = doc.getElementById(id);
    if (!cell) continue;
    const word = statusWord(String(state));
    cell.textContent = word.text;
    cell.className = `state ${word.cls}`.trim();
  }
  const online = doc.getElementById('status-online');
  if (online) {
    const said = onlineLine(status);
    online.textContent = said ?? '';
    online.hidden = !said;
  }
  const history = doc.getElementById('status-days');
  const none = doc.getElementById('status-none');
  if (history && none) none.hidden = drawDays(doc, history, status?.days ?? []) > 0;
}

if (typeof document !== 'undefined') {
  startSite({ words: { status: statusWords } }).then(({ storage }) => {
    const doc = document;
    doc.getElementById('status-off')?.remove();
    const ask = async () => {
      const answer = await siteGet('/v1/site/status', { base: siteServiceBase(storage) });
      showStatus(doc, answer.ok ? answer.data : null, answer.ok ? null : (answer.error ?? null));
    };
    ask();
    setInterval(ask, STATUS_ASK_EVERY_MS);
  });
}
