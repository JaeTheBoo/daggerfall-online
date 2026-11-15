// @ts-check
// Appeals: what banned and muted players wrote, and staff's answer. Granting lifts the sanction; upholding leaves it.
// Whoever made a ban may take it back, and another member must be the one to uphold it.
import { make, fill, say, when, ago, sureButton } from './panelDom.js';
import { refusalText } from './panelApi.js';

/** What is said of a grant that lifted nothing. */
const NEWER_STANDS = 'Nothing was lifted: a newer sanction stands.';
/** What a grant says when the service lifted nothing for it. */
export const NOTHING_LIFTED = `Granted. ${NEWER_STANDS}`;
/** How often the whole list is read again, at most, when it changed while its pages were read. */
export const REREADS_MAX = 2;
/** The pages one read of the whole list asks for, at most. */
export const LIST_PAGES_MAX = 20;

/**
 * What the top of the view says of an answer just made, with the player's name. The card it was pressed on sorts
 * below the waiting ones, off the screen when many wait.
 * @param {any} appeal @param {boolean} grant @param {boolean} lifted whether the service lifted the sanction
 */
export function outcomeText(appeal, grant, lifted) {
  if (!grant) return `Upheld for ${appeal.name}.`;
  return `Granted for ${appeal.name}. ${lifted ? `The ${appeal.kind} is lifted.` : NEWER_STANDS}`;
}

/**
 * What an appeal is about, and what stands against the account now. They are said apart: a newer sanction may stand
 * in the place of the one the player appealed, and a grant lifts only the one appealed.
 * @param {any} appeal
 */
export function aboutText(appeal) {
  const now = appeal.sanction;
  const stands = now ? `a ${now.kind} until ${when(now.until)}${now.reason ? ` (${now.reason})` : ''}` : 'nothing';
  return `About the ${appeal.kind} that stood when it was sent, ${when(appeal.createdAt)}. Stands now: ${stands}.`;
}

/** The appeals in the order staff read them: the waiting ones oldest first, then the answered as the service lists them. @param {any[]} appeals */
export function inOrder(appeals) {
  const waiting = appeals.filter((each) => each.status === 'open').sort((a, b) => a.createdAt - b.createdAt);
  return [...waiting, ...appeals.filter((each) => each.status !== 'open')];
}

/** One appeal as a card. `note` is said under an answered card. @param {any} appeal @param {(grant: boolean, answer: string, said: Element) => void} answer @param {string} [note] */
function appealCard(appeal, answer, note = '') {
  const said = make('p', { class: 'said', role: 'alert' });
  const words = make('textarea', { class: 'input', rows: 2, maxlength: '500', placeholder: 'The answer the player reads (optional)', 'aria-label': 'Answer' });
  const open = appeal.status === 'open';
  return make('div', { class: 'card', 'data-appeal': appeal.id },
    make('div', { class: 'row' },
      make('a', { href: `#/player/${appeal.player}` }, appeal.name),
      make('span', { class: `chip${open ? ' medium' : appeal.status === 'granted' ? ' good' : ''}` }, appeal.status),
      make('span', { class: 'note' }, `sent ${ago(appeal.createdAt)}`),
      appeal.mine ? make('span', { class: 'chip' }, 'your decision') : null),
    make('p', { class: 'note about' }, aboutText(appeal)),
    make('p', { class: 'quote' }, appeal.text),
    open
      ? make('div', null, words, make('div', { class: 'row' },
        sureButton('Grant: lift it', () => answer(true, words.value, said), { cls: 'btn primary' }),
        appeal.mine ? null : sureButton('Uphold: it stands', () => answer(false, words.value, said), { cls: 'btn' }),
        make('a', { class: 'btn', href: `#/case/${appeal.player}` }, 'Record')), said)
      : make('div', null,
        make('p', { class: 'note' }, `${appeal.answeredBy ?? 'Staff'} answered ${when(appeal.answeredAt)}${appeal.answer ? `: ${appeal.answer}` : '.'}`),
        note ? make('div', { class: 'row' }, make('p', { class: 'said bad', role: 'alert' }, note), make('a', { class: 'btn', href: `#/case/${appeal.player}` }, 'Record')) : null));
}

/**
 * Whether the pages read are the list as it stands. A page starts after the last appeal of the page before, so no
 * appeal is passed over. One answered between two pages is still held as it was read, and one that waits again
 * comes twice and is kept once: the waiting ones held then differ from the count that waits, or the count moved.
 * @param {any[]} rows @param {unknown[]} totals the count that waited, as each page said it
 */
export function listStands(rows, totals) {
  if (!totals.length || !totals.every((each) => Number.isFinite(each))) return true;
  return totals.every((each) => each === totals[0]) && rows.filter((each) => each.status === 'open').length === totals[0];
}

/** The appeals. @param {{ call: (path: string, body?: object) => Promise<any>, session?: () => any }} ctx @param {Record<string, string>} query */
export function appealsView(ctx, query) {
  const all = query.all === '1';
  const list = make('div');
  const more = make('div');
  const top = make('p', { class: 'said' });
  const told = make('p', { class: 'said', role: 'status' });
  /** The appeals read so far, the count each page said waits, and the place of the page after them. */
  let held = /** @type {any[]} */ ([]);
  let totals = /** @type {unknown[]} */ ([]);
  let following = /** @type {object|null} */ (null);
  /** The reads asked so far: an answer to any but the last is not drawn. */
  let turn = 0;
  /** What was said of an appeal answered here. */
  const notes = /** @type {Map<string, string>} */ (new Map());
  const draw = () => {
    say(top, held.length ? '' : all ? 'No appeals yet.' : 'No appeals are waiting.');
    fill(list, ...inOrder(held).map((appeal) => appealCard(appeal, (grant, words, said) => answer(appeal, grant, words, said), notes.get(appeal.id))));
    const next = following;
    fill(more, next != null ? make('button', { class: 'btn', type: 'button', onclick: () => load(next) }, 'More') : null);
  };
  /** One page read and added to `kept`, each appeal once. Null where the service refused, which the view then says. */
  const readPage = async (/** @type {any[]} */ kept, /** @type {object|null} */ from) => {
    const page = await ctx.call('/v1/staff/appeals', { all, ...(from ? { from } : {}) });
    if (!page.ok) {
      say(top, refusalText(page), 'bad');
      return null;
    }
    const seen = new Set(kept.map((each) => each.id));
    return { rows: [...kept, ...page.data.appeals.filter((/** @type {any} */ each) => !seen.has(each.id))], next: /** @type {object|null} */ (page.data.next ?? null), total: page.data.total };
  };
  /** The list read from its start, `most` pages of it, and again while it changes under the read. Null where refused. */
  const readWhole = async (/** @type {number} */ most) => {
    let read = null;
    for (let tries = 0; tries < REREADS_MAX; tries++) {
      let rows = /** @type {any[]} */ ([]);
      const counts = [];
      let next = /** @type {object|null} */ (null);
      for (let i = 0; i < most && (i === 0 || next != null); i++) {
        const page = await readPage(rows, next);
        if (!page) return null;
        rows = page.rows;
        counts.push(page.total);
        next = page.next;
      }
      read = { rows, counts, next };
      if (next != null || listStands(rows, counts)) break;
    }
    return read;
  };
  const load = async (/** @type {object|null} */ from = null) => {
    const mine = ++turn;
    const page = await readPage(from ? held : [], from);
    if (!page) return undefined;
    let read = { rows: page.rows, counts: from ? [...totals, page.total] : [page.total], next: page.next };
    // the last page is where a list that moved under the read shows: it is read again, as far as it was read before
    if (read.next == null && !listStands(read.rows, read.counts)) read = (await readWhole(Math.min(read.counts.length + 1, LIST_PAGES_MAX))) ?? read;
    if (mine !== turn) return undefined;
    held = read.rows;
    totals = read.counts;
    following = read.next;
    return draw();
  };
  const answer = async (/** @type {any} */ appeal, /** @type {boolean} */ grant, /** @type {string} */ words, /** @type {Element} */ said) => {
    const done = await ctx.call('/v1/staff/appeal/answer', { id: appeal.id, grant, answer: words });
    if (!done.ok) return say(said, refusalText(done), 'bad');
    const lifted = done.data.lifted !== false;
    await load();
    say(told, outcomeText(appeal, grant, lifted), !grant || lifted ? 'good' : 'bad');
    told.scrollIntoView?.({ block: 'center' });
    if (!grant || lifted) return undefined;
    // The grant lifted nothing, so the card stays on the page with what it was about and what still stands.
    notes.set(appeal.id, NOTHING_LIFTED);
    if (!held.some((each) => each.id === appeal.id)) {
      held = [{ ...appeal, status: 'granted', answer: words.trim() || null, answeredAt: Math.floor(Date.now() / 1000), answeredBy: ctx.session?.()?.handle ?? null }, ...held];
    }
    return draw();
  };
  load();
  return make('div', null, make('h1', null, 'Appeals'), told,
    make('div', { class: 'row' }, top, make('span', { class: 'grow' }), make('a', { class: 'btn', href: all ? '#/appeals' : '#/appeals?all=1' }, all ? 'Waiting only' : 'Answered too')),
    list, more);
}
