// The Reports tab: the open chat cases, most urgent first, and one case opened - its chat lines, the reporters' notes,
// the AI check's verdict and the player's strike record - with Claim, Mute, Ban and Dismiss. It reads and acts through
// the tab's staff session (staffDoor.js); the service checks each act and writes it in the staff audit log.
import { signInLine } from './signInGate.js';
import { h, fill } from './dom.js';
import { doorGate, GATE_WORDS, BAN_DAYS, countWords, clickId } from './actionsModel.js';
import {
  REPORTS_POLL_MS, reportsRefusalWords, casesHeadWords, caseRowView, lostLines, caseLineViews, aiWords, recordWords,
  historyLine, muteChoices, muteLengthWords, caseActedWords, levelWords, kindWords, claimWords,
} from './reportsModel.js';

const randomBytes = () => globalThis.crypto.getRandomValues(new Uint8Array(16));
const quiet = (words) => h('p', { class: 'quiet', text: words });

/**
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void,
 *   toast?: (words: string, options?: { warn?: boolean }) => unknown, now?: () => number, pollMs?: number }} deps
 */
export function createReportsTab({ staff, setStatus, toast = () => null, now = () => Date.now(), pollMs = REPORTS_POLL_MS }) {
  const el = h('div', { class: 'page reports' }, quiet('Opening your staff session.'));
  const nowSeconds = () => Math.floor(now() / 1000);
  let opened = false;
  let timer = 0;
  /** The case the page shows (`{ target, caseId }`), or null while the list does. */
  let shownCase = null;
  let sort = 'urgent';
  /** Whether a page past the first is on the list, so a poll never throws the reader's place away. */
  let paged = false;
  /** Each listed case's level by its id: a case's own read does not carry it, the list's ranking does. */
  const levels = new Map();
  const caseLevelOf = (which) => levels.get(which.caseId) ?? 'low';

  const card = (title, besideTitle, ...body) =>
    h('section', { class: 'card' }, h('header', null, h('h2', { text: title }), ...besideTitle), h('div', { class: 'body' }, ...body));

  /** An answer that says the staff session ended shuts the tab; any other refusal is told on the bar. */
  function refused(answer) {
    if (answer.error === 'auth') {
      shut('signin');
      return;
    }
    setStatus(reportsRefusalWords(answer.error), true);
  }

  // ═══ THE LIST ═══

  const headWords = h('span', { class: 'dim' });
  const sortButtons = [
    { key: 'urgent', words: 'Most urgent' },
    { key: 'newest', words: 'Newest' },
  ].map((choice) => h('button', {
    class: 'btn', type: 'button', 'aria-pressed': String(choice.key === sort),
    onclick: () => {
      sort = choice.key;
      for (const button of sortButtons) button.setAttribute('aria-pressed', String(button.dataset.sort === sort));
      loadList();
    },
    'data-sort': choice.key,
  }, choice.words));
  const lostSlot = h('div');
  const listRows = h('div', { class: 'items' });
  let nextPage = null;
  const moreButton = h('button', { class: 'btn', type: 'button', hidden: true, hint: 'Lists more reports.', onclick: () => loadList({ reset: false }) }, 'More');
  const listCard = card('Reports', [headWords, h('span', { class: 'spans' }, ...sortButtons)], lostSlot, listRows, moreButton);

  /** Reads the cases: the first page again, or the next one. A poll keeps no idle session alive. */
  async function loadList({ reset = true, poll = false } = {}) {
    if (poll && paged) return;
    if (reset && !poll) {
      nextPage = null;
      fill(listRows, quiet('Loading.'));
    }
    const answer = await staff.call('/v1/staff/cases', { sort, ...(!reset && nextPage ? { from: nextPage } : {}), ...(poll ? { poll: true } : {}) });
    if (shownCase) return;
    if (!answer.ok) {
      if (answer.error === 'auth') return shut('signin');
      if (reset) fill(listRows, quiet(reportsRefusalWords(answer.error)));
      moreButton.hidden = true;
      return;
    }
    if (reset) {
      paged = false;
      fill(listRows);
      headWords.textContent = casesHeadWords(answer.data);
      const lines = lostLines(answer.data.lost);
      fill(lostSlot, ...(lines.length ? [h('div', { class: 'notice', role: 'status' }, ...lines.map((line) => h('div', { text: line })))] : []));
    } else {
      paged = true;
    }
    const found = Array.isArray(answer.data.cases) ? answer.data.cases : [];
    for (const item of found) levels.set(item.id, item.level);
    if (reset && !found.length) listRows.append(quiet('No report waits for staff.'));
    for (const item of found) listRows.append(caseRow(item));
    nextPage = answer.data.next ?? null;
    moreButton.hidden = !nextPage;
  }

  function caseRow(item) {
    const view = caseRowView(item);
    return h(
      'button',
      { class: 'item pick caserow', type: 'button', onclick: () => openCase({ target: item.target, caseId: item.id }) },
      h('span', { class: `level ${view.level}`, text: view.levelWords }),
      h('b', { text: view.title }),
      h('span', { class: 'dim', text: view.facts }),
      view.claim ? h('span', { class: 'claim', text: view.claim }) : null,
      view.why ? h('span', { class: 'why', text: view.why }) : null,
    );
  }

  function showList() {
    shownCase = null;
    fill(el, listCard);
  }

  // ═══ ONE CASE ═══

  async function openCase(which, { quietly = false } = {}) {
    shownCase = which;
    if (!quietly) fill(el, quiet('Reading the case.'));
    const answer = await staff.call('/v1/staff/case', { target: which.target, case: which.caseId });
    if (shownCase !== which) return;
    if (!answer.ok) {
      if (answer.error === 'auth') return shut('signin');
      fill(el, backButton(), quiet(reportsRefusalWords(answer.error)));
      return;
    }
    const caseView = answer.data.case;
    const record = answer.data.record ?? {};
    const name = caseView.name || caseView.target;
    fill(
      el,
      h('div', { class: 'detail' },
        h('div', { class: 'head' }, backButton(), h('h2', { class: 'title', text: name }), h('span', { class: `level ${caseLevelOf(which)}`, text: levelWords(caseLevelOf(which)) })),
        caseCard(caseView, answer.data.claim),
        linesCard(caseView),
        recordCard(record),
        actsCard(which, caseView, record, answer.data.claim),
      ),
    );
  }

  const backButton = () => h('button', { class: 'btn', type: 'button', hint: 'Shows the reports again.', onclick: () => { showList(); loadList(); } }, 'Back to reports');

  function caseCard(caseView, claim) {
    const fact = (term, ...value) => [h('dt', { text: term }), h('dd', null, ...value)];
    const notes = Array.isArray(caseView.notes) ? caseView.notes : [];
    return card(
      'Case',
      [],
      h('dl', { class: 'facts' },
        ...fact('Player', `${caseView.name ?? '?'}`, h('small', { text: ` ${caseView.target}` })),
        ...fact('Kind', kindWords(caseView.kind)),
        ...fact('Reporters', `${countWords(Number(caseView.reports) || 0, 'reporter')}, ${Number(caseView.credible) || 0} counted`),
        ...fact('Reasons', Array.isArray(caseView.reasons) && caseView.reasons.length ? caseView.reasons.join(', ') : '-'),
        ...fact('AI check', aiWords(caseView.ai), caseView.ai?.reason ? h('div', { class: 'dim', text: caseView.ai.reason }) : ''),
        ...(caseView.auto ? fact('Done already', caseView.auto === 'reports' ? 'muted automatically by the reports' : 'muted automatically by the AI check') : []),
        ...fact('Held', claimWords(claim) || 'nobody holds it'),
      ),
      h('h3', { text: "Reporters' notes" }),
      notes.length ? h('ul', { class: 'history' }, ...notes.map((note) => h('li', { text: note }))) : quiet('No reporter wrote a note.'),
    );
  }

  function linesCard(caseView) {
    const lines = caseLineViews(caseView);
    const rows = lines.map((line) => h(
      'div',
      { class: `chatline${line.own ? ' own' : ''}${line.flagged ? ' flagged' : ''}`, title: line.flagged ? 'The AI check flagged this line.' : '' },
      h('time', { text: line.when }),
      line.tab ? h('span', { class: 'dim', text: `[${line.tab}]` }) : null,
      h('b', { text: `${line.who}:` }),
      h('span', { text: line.text }),
    ));
    return card(
      `Chat lines (${lines.length})`,
      [h('span', { class: 'dim', text: "The reported player's lines are marked. A red line is the one the AI check flagged." })],
      rows.length ? h('div', { class: 'chatlines caselines' }, ...rows) : quiet('The case keeps no lines.'),
    );
  }

  function recordCard(record) {
    const history = Array.isArray(record.history) ? record.history : [];
    return card(
      'Strike record',
      [h('span', { class: 'dim', text: recordWords(record, nowSeconds()) })],
      record.banReason ? h('p', { class: 'dim', text: `Ban reason: ${record.banReason}` }) : null,
      history.length ? h('ul', { class: 'history' }, ...history.map((act) => h('li', { text: historyLine(act) }))) : quiet('No act stands on this account.'),
    );
  }

  // ═══ THE ACTS ═══

  /**
   * A small form: its fields, then Confirm and Cancel. `send` gets the fields' values and answers whether the act was
   * done; the form closes when it was.
   */
  function openForm(slot, fields, confirmWords, send) {
    const confirm = h('button', { class: 'btn danger', type: 'submit' }, confirmWords);
    const form = h('form', { class: 'actform' },
      ...fields.map((field) => h('label', null, field.label, ' ', field.input)),
      confirm,
      h('button', { class: 'btn', type: 'button', hint: 'Closes this form. Nothing is sent.', onclick: () => fill(slot) }, 'Cancel'),
    );
    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      confirm.disabled = true;
      const done = await send(Object.fromEntries(fields.map((field) => [field.label, field.read()])));
      if (done) fill(slot);
      else confirm.disabled = false;
    });
    fill(slot, form);
    fields[0]?.input?.focus?.();
  }
  const reasonField = () => {
    const input = h('input', { type: 'text', maxlength: '200', placeholder: 'What they did' });
    return { label: 'Reason', input, read: () => input.value.trim() };
  };
  const choiceField = (label, choices, picked) => {
    const input = h('select', null, ...choices.map((choice) => h('option', { value: String(choice.key), selected: choice.key === picked }, choice.words)));
    return { label, input, read: () => input.value };
  };

  /**
   * An act's answer: told on the bar and in a toast. A sanction or a dismissal closes the case, so the list is shown
   * again; a claim or its release reads the case again.
   */
  async function acted(answer, act, which, name) {
    if (!answer.ok) {
      refused(answer);
      return false;
    }
    const words = caseActedWords(act, name);
    setStatus(words);
    toast(words);
    if (act === 'claim' || act === 'release') {
      await openCase(which, { quietly: true });
      return true;
    }
    showList();
    await loadList();
    return true;
  }

  function actsCard(which, caseView, record, claim) {
    const slot = h('div');
    const target = caseView.target;
    const name = caseView.name || target;
    const ids = { target, case: caseView.id };
    const claimButton = claim?.mine
      ? h('button', { class: 'btn', type: 'button', hint: 'Gives the case back, so another member can take it.', onclick: async () => acted(await staff.call('/v1/staff/release', ids), 'release', which, name) }, 'Let go')
      : h('button', { class: 'btn', type: 'button', hint: claim ? 'Takes the case from the member who holds it.' : 'Makes the case yours, so other members leave it to you.', onclick: async () => acted(await staff.call('/v1/staff/claim', ids), 'claim', which, name) }, claim ? 'Take over' : 'Claim');
    const mute = h('button', {
      class: 'btn', type: 'button', hint: 'Stops the account speaking in chat for a time, and closes the case. It counts as a strike.',
      onclick: () => {
        const { minutes, picked } = muteChoices(record);
        openForm(slot, [choiceField('For', minutes.map((length) => ({ key: length, words: muteLengthWords(length) })), picked), reasonField()], `Mute ${name}`,
          async (values) => acted(await staff.call('/v1/staff/mute', { ...ids, click: clickId(randomBytes()), minutes: Number(values.For), reason: values.Reason || undefined }), 'mute', which, name));
      },
    }, 'Mute');
    const ban = h('button', {
      class: 'btn danger', type: 'button', hint: 'Shuts the account out of the game for a time, or for good, and closes the case.',
      onclick: () => openForm(slot, [choiceField('For', BAN_DAYS.map((days) => ({ key: days, words: days === 0 ? 'for good' : countWords(days, 'day') })), BAN_DAYS[0]), reasonField()], `Ban ${name}`,
        async (values) => acted(await staff.call('/v1/staff/ban', { ...ids, click: clickId(randomBytes()), days: Number(values.For), reason: values.Reason || undefined }), 'ban', which, name)),
    }, 'Ban');
    const dismiss = h('button', {
      class: 'btn', type: 'button', hint: 'Closes the case with no act on the account.',
      onclick: () => openForm(slot, [], `Dismiss the case on ${name}`, async () => acted(await staff.call('/v1/staff/dismiss', ids), 'dismiss', which, name)),
    }, 'Dismiss');
    return card(
      'Actions',
      [h('span', { class: 'dim', text: 'Mute and Ban close the case. Each act is written in the audit log.' })],
      h('div', { class: 'acts' }, claimButton, mute, ban, dismiss),
      slot,
    );
  }

  // ═══ THE TAB ═══

  function shut(gate) {
    stopPolling();
    opened = false;
    const line = gate === 'signin'
      ? signInLine(staff)
      : h('p', { class: 'gate-line', role: 'status', text: GATE_WORDS[gate] ?? GATE_WORDS.error });
    fill(el, line);
  }

  function startPolling() {
    if (timer) return;
    timer = setInterval(() => { if (!shownCase) loadList({ poll: true }); }, pollMs);
  }
  function stopPolling() {
    clearInterval(timer);
    timer = 0;
  }

  async function start() {
    if (opened) {
      startPolling();
      return;
    }
    const door = await staff.open();
    const gate = doorGate(door);
    if (gate !== 'open') {
      shut(gate);
      return;
    }
    opened = true;
    showList();
    startPolling();
    await loadList();
  }

  return {
    el,
    start,
    refresh: () => (!opened ? start() : shownCase ? openCase(shownCase, { quietly: true }) : loadList()),
    stop: stopPolling,
  };
}
