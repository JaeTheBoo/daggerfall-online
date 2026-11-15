// @ts-check
// Reports: the open cases most urgent first, and one case with its chat lines, the account's record and the acts.
// Every act is the service's own (Mute, Ban, Dismiss, the claim); the panel only asks.
import { make, fill, say, when, ago, sureButton, clickId, NOTHING_DONE } from './panelDom.js';
import { tableNode } from './panelRender.js';
import { refusalText } from './panelApi.js';
import { toolLink } from './panelTools.js';

/** The minutes each Mute button asks: the ladder's rungs (src/net/safety/safetyLaw.js LADDER_MIN). */
export const MUTE_MINUTES = Object.freeze([30, 24 * 60, 7 * 24 * 60]);
/** The days each Ban button asks; 0 is a ban with no end. */
export const BAN_DAYS = Object.freeze([1, 7, 30, 0]);

/** Minutes as staff say them. @param {number} minutes */
export const minutesWord = (minutes) => (minutes % 1440 === 0 ? `${minutes / 1440} d` : minutes % 60 === 0 ? `${minutes / 60} h` : `${minutes} min`);

export { clickId };

/** A case's row in the list. @param {any} each */
function caseRow(each) {
  const claim = each.claim ? make('span', { class: `chip${each.claim.mine ? ' good' : ''}` }, each.claim.mine ? 'yours' : `held by ${each.claim.name ?? 'staff'}`) : null;
  return make('tr', null,
    make('td', null, make('span', { class: `chip ${each.level}` }, each.level)),
    make('td', null, make('a', { href: `#/case/${each.target}` }, each.name)),
    make('td', null, (each.why ?? []).join(' · ')),
    make('td', null, String(each.reports), each.credible ? ` (${each.credible} credible)` : ''),
    make('td', null, each.kind),
    make('td', null, ago(each.openedAt)),
    make('td', null, claim));
}

/** The list of open cases. @param {{ call: (path: string, body?: object) => Promise<any> }} ctx @param {Record<string, string>} query */
export function reportsView(ctx, query) {
  const body = make('tbody');
  const said = make('p', { class: 'said' });
  const more = make('div');
  const sort = query.sort === 'newest' ? 'newest' : 'urgent';
  const load = async (from = 0) => {
    const answer = await ctx.call('/v1/staff/cases', { sort, from });
    if (!answer.ok) return say(said, refusalText(answer), 'bad');
    const { cases, next, total, high, lost } = answer.data;
    if (!from) fill(body);
    body.append(...cases.map(caseRow));
    say(said, total ? `${high} high of ${total} open.` : 'No open cases.');
    if (lost?.length) say(said, `${said.textContent} An Admin took ${lost.map((/** @type {any} */ each) => each.name).join(', ')} from you.`);
    return fill(more, next != null ? make('button', { class: 'btn', type: 'button', onclick: () => load(next) }, 'More') : null);
  };
  load();
  return make('div', null,
    make('h1', null, 'Reports'),
    make('div', { class: 'row' }, said, make('span', { class: 'grow' }),
      make('a', { class: 'btn', href: sort === 'urgent' ? '#/reports?sort=newest' : '#/reports' }, sort === 'urgent' ? 'Newest first' : 'Most urgent first')),
    make('div', { class: 'scroll' }, make('table', { class: 'table' },
      make('thead', null, make('tr', null, ...['Level', 'Player', 'Why', 'Reports', 'Kind', 'Opened', 'Claim'].map((head) => make('th', null, head)))), body)),
    more);
}

/** An account's record: its strikes, what stands, the next rung, and its last acts. @param {any} record */
export function recordNode(record) {
  const stands = [];
  if (record.bannedUntil) stands.push(`Banned until ${when(record.bannedUntil)}${record.banReason ? ` (${record.banReason})` : ''}.`);
  if (record.mutedUntil) stands.push(`Muted until ${when(record.mutedUntil)}.`);
  const next = record.next === 'ban' ? 'a ban' : `a ${minutesWord(record.next)} mute`;
  return make('div', null,
    make('p', null, `${record.strikes} ${record.strikes === 1 ? 'strike' : 'strikes'} in the window. The ladder's next rung is ${next}. `, stands.join(' ')),
    record.history?.length ? tableNode(record.history, { columns: ['at', 'kind', 'until', 'reason', 'by', 'voided'] }) : make('p', { class: 'note' }, 'No acts on record.'));
}

/**
 * One case, by its account. With no open case, the account's record alone, and the acts that need none.
 * @param {{ call: (path: string, body?: object) => Promise<any>, go: (hash: string) => void }} ctx @param {string} target
 */
export function caseView(ctx, target) {
  const root = make('div');
  const said = make('p', { class: 'said', role: 'alert' });
  // One act at a time: a press while the service is being asked is not sent. The one-time id is made when the acts
  // are drawn and made again after each answered act, so one press can never be two acts.
  let busy = false;
  let click = clickId();
  const act = async (/** @type {string} */ path, /** @type {object} */ body, /** @type {string} */ done) => {
    if (busy) return undefined;
    busy = true;
    say(said, 'Asking.');
    const answer = await ctx.call(path, { target, ...body });
    busy = false;
    if (!answer.ok) return say(said, refusalText(answer), 'bad');
    click = clickId();
    await load();
    return answer.data?.repeat === true ? say(said, NOTHING_DONE, 'bad') : say(said, done, 'good');
  };
  const load = async () => {
    let answer = await ctx.call('/v1/staff/case', { target });
    const closed = !answer.ok && answer.error === 'no-case';
    if (closed) answer = await ctx.call('/v1/staff/strikes', { target });
    if (!answer.ok) return fill(root, make('p', { class: 'said bad' }, refusalText(answer)));
    const { record, claim } = answer.data;
    const open = answer.data.case ?? null;
    const reason = make('input', { class: 'input', placeholder: 'Reason the player is shown (optional)', maxlength: '200', 'aria-label': 'Ban reason' });
    const acts = make('div', { class: 'card' },
      make('h2', null, 'Act'),
      make('div', { class: 'row' },
        ...MUTE_MINUTES.map((minutes) => make('button', { class: 'btn', type: 'button', onclick: () => act('/v1/staff/mute', { case: open?.id ?? null, click, minutes }, `Muted for ${minutesWord(minutes)}.`) }, `Mute ${minutesWord(minutes)}`)),
        record.mutedUntil ? make('button', { class: 'btn', type: 'button', onclick: () => act('/v1/staff/mute', { case: open?.id ?? null, click, minutes: 0 }, 'The mute is lifted.') }, 'Lift mute') : null),
      reason,
      make('div', { class: 'row' },
        ...BAN_DAYS.map((days) => sureButton(days ? `Ban ${days} d` : 'Ban for good', () => act('/v1/staff/ban', { case: open?.id ?? null, click, days, reason: reason.value.trim() || undefined }, 'Banned.'))),
        record.bannedUntil ? sureButton('Unban', () => act('/v1/staff/unban', {}, 'The ban is lifted.'), { cls: 'btn' }) : null),
      open ? make('div', { class: 'row' },
        claim?.mine
          ? make('button', { class: 'btn', type: 'button', onclick: () => act('/v1/staff/release', {}, 'Released.') }, 'Release')
          : make('button', { class: 'btn', type: 'button', onclick: () => act('/v1/staff/claim', {}, 'The case is yours.') }, claim ? `Take from ${claim.name ?? 'staff'}` : 'Claim'),
        sureButton('Dismiss the case', () => act('/v1/staff/dismiss', { case: open.id }, 'Dismissed.'), { cls: 'btn' })) : null,
      said);
    const lines = open
      ? make('ul', { class: 'lines' }, ...open.lines.map((/** @type {any} */ line) =>
        make('li', { class: line.sub === target ? 'theirs' : '' }, make('span', { class: 'who' }, `${when(line.at)} ${line.tab ?? ''} ${line.name}`), line.text)))
      : null;
    return fill(root,
      make('p', null, make('a', { href: '#/reports' }, 'Reports'), ' / ', make('a', { href: `#/player/${target}` }, record.name)),
      make('h1', null, record.name, ' ', open ? make('span', { class: 'chip' }, open.kind) : make('span', { class: 'chip' }, 'no open case')),
      make('div', { class: 'cols' },
        make('div', null,
          open ? make('div', { class: 'card' }, make('h2', null, `Reported lines (${open.lines.length})`),
            make('p', { class: 'note' }, `${open.reports} reports, ${open.credible} credible. ${open.reasons.join(', ')}`),
            ...(open.notes ?? []).map((/** @type {string} */ note) => make('p', { class: 'note' }, `Reporter's note: ${note}`)),
            open.ai ? make('p', { class: 'note' }, `Reviewer: ${JSON.stringify(open.ai)}`) : null, lines) : null,
          make('div', { class: 'card' }, make('h2', null, 'Record'), recordNode(record))),
        make('div', null, acts,
          make('div', { class: 'card' }, make('h2', null, 'More'),
            make('div', { class: 'row' },
              make('a', { class: 'btn', href: `#/player/${target}` }, 'Player card'),
              make('a', { class: 'btn', href: toolLink('/v1/staff/message', { target }) }, 'Message on screen'),
              make('a', { class: 'btn', href: toolLink('/v1/staff/notes', { target }) }, 'Notes'),
              make('a', { class: 'btn', href: `#/eyes?sub=${target}` }, 'Eyes'))))));
  };
  load();
  return root;
}
