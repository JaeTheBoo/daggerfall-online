// The Audit log tab: every staff act and read the service wrote down, newest first, with filters by act, by the
// account acted on and by the staff member who acted. It reads through the tab's staff session (staffDoor.js); the
// service writes this read in the log too.
import { signInLine } from './signInGate.js';
import { h, fill } from './dom.js';
import { doorGate, GATE_WORDS } from './actionsModel.js';
import { AUDIT_PAGE, FILTER_MAX, auditRowView, auditQuery, nextBefore, auditRefusalWords } from './auditModel.js';

const quiet = (words) => h('p', { class: 'quiet', text: words });

/**
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void }} deps
 */
export function createAuditTab({ staff, setStatus }) {
  const el = h('div', { class: 'page audit' }, quiet('Opening your staff session.'));
  let opened = false;
  /** The page after the last one shown, or null. */
  let nextPage = null;
  /** The filters the shown rows were read with, so More reads the same search. */
  let searched = {};

  const filterInput = (placeholder) => h('input', { type: 'text', maxlength: String(FILTER_MAX), placeholder, 'aria-label': placeholder });
  const actInput = filterInput('Act, such as ban');
  const targetInput = filterInput('Account id acted on');
  const actorInput = filterInput('Staff account id');
  const searchForm = h('form', { class: 'lookup auditfilters' }, actInput, targetInput, actorInput,
    h('button', { class: 'btn', type: 'submit', hint: 'Lists the rows that match every box filled in.' }, 'Search'),
    h('button', { class: 'btn', type: 'button', hint: 'Empties the boxes and lists every row.', onclick: () => { actInput.value = ''; targetInput.value = ''; actorInput.value = ''; load(); } }, 'Clear'));
  searchForm.addEventListener('submit', (event) => {
    event.preventDefault();
    load();
  });
  const rows = h('div', { class: 'items auditrows' });
  const moreButton = h('button', { class: 'btn', type: 'button', hidden: true, hint: 'Lists older rows.', onclick: () => load({ reset: false }) }, 'More');
  const listCard = h('section', { class: 'card' },
    h('header', null, h('h2', { text: 'Audit log' }), h('span', { class: 'dim', text: 'Newest first. Reading it is written down too.' }), searchForm),
    h('div', { class: 'body' }, rows, moreButton));

  /** Reads a page: the first for the filters as they stand, or the next one of the shown search. */
  async function load({ reset = true } = {}) {
    if (reset) {
      searched = { act: actInput.value, target: targetInput.value, actor: actorInput.value };
      nextPage = null;
      fill(rows, quiet('Loading.'));
    }
    const answer = await staff.call('/v1/staff/audit', auditQuery(searched, reset ? null : nextPage));
    if (reset) fill(rows);
    if (!answer.ok) {
      if (answer.error === 'auth') return shut('signin');
      rows.append(quiet(auditRefusalWords(answer.error)));
      setStatus(auditRefusalWords(answer.error), true);
      moreButton.hidden = true;
      return;
    }
    const found = Array.isArray(answer.data.rows) ? answer.data.rows : [];
    if (reset && !found.length) rows.append(quiet('No row matches.'));
    for (const row of found) rows.append(auditRow(row));
    nextPage = nextBefore(found, AUDIT_PAGE);
    moreButton.hidden = !nextPage;
  }

  /** A row: a click on the account acted on searches that account. */
  function auditRow(row) {
    const view = auditRowView(row);
    const target = view.targetId
      ? h('button', { class: 'linkish', type: 'button', title: view.targetId, onclick: () => { targetInput.value = view.targetId; load(); } }, view.target)
      : h('span', { text: view.target });
    return h(
      'div',
      { class: `item auditrow ${view.outcome}` },
      h('div', { class: 'line' },
        h('time', { class: 'dim', text: view.when }),
        h('b', { text: view.act, title: view.rawAct }),
        target,
        h('span', { class: 'dim', text: `by ${view.who}${view.role ? `, ${view.role}` : ''}` }),
        h('span', { class: `outcome ${view.outcome}`, text: view.outcomeWords }),
      ),
      view.detail ? h('div', { class: 'detailline dim', text: view.detail, title: view.detailWhole }) : null,
    );
  }

  function shut(gate) {
    opened = false;
    const line = gate === 'signin'
      ? signInLine(staff)
      : h('p', { class: 'gate-line', role: 'status', text: GATE_WORDS[gate] ?? GATE_WORDS.error });
    fill(el, line);
  }

  async function start() {
    if (opened) return;
    const door = await staff.open();
    const gate = doorGate(door);
    if (gate !== 'open') {
      shut(gate);
      return;
    }
    opened = true;
    fill(el, listCard);
    await load();
  }

  return { el, start, refresh: () => (!opened ? start() : load()), stop() {} };
}
