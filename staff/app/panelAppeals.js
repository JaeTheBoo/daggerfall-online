// @ts-check
// Appeals: what banned and muted players wrote, and staff's answer. Granting lifts the sanction; upholding leaves it.
// Whoever made a ban may take it back, and another member must be the one to uphold it.
import { make, fill, say, when, ago, sureButton } from './panelDom.js';
import { refusalText } from './panelApi.js';

/** What a grant says when the service lifted nothing for it. */
export const NOTHING_LIFTED = 'Granted. Nothing was lifted: a newer sanction stands.';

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

/** The appeals. @param {{ call: (path: string, body?: object) => Promise<any>, session?: () => any }} ctx @param {Record<string, string>} query */
export function appealsView(ctx, query) {
  const all = query.all === '1';
  const list = make('div');
  const more = make('div');
  const top = make('p', { class: 'said' });
  /** The appeals read so far, a page at a time, and what was said of one answered here. */
  let held = /** @type {any[]} */ ([]);
  const notes = /** @type {Map<string, string>} */ (new Map());
  const draw = () => {
    say(top, held.length ? '' : all ? 'No appeals yet.' : 'No appeals are waiting.');
    fill(list, ...inOrder(held).map((appeal) => appealCard(appeal, (grant, words, said) => answer(appeal, grant, words, said), notes.get(appeal.id))));
  };
  const load = async (from = 0) => {
    const page = await ctx.call('/v1/staff/appeals', { all, ...(from ? { from } : {}) });
    if (!page.ok) return say(top, refusalText(page), 'bad');
    // a page asked by its place can repeat a row when a new appeal arrived meanwhile: each appeal is kept once
    const kept = from ? held : [];
    const seen = new Set(kept.map((each) => each.id));
    held = [...kept, ...page.data.appeals.filter((/** @type {any} */ each) => !seen.has(each.id))];
    draw();
    const next = page.data.next;
    return fill(more, next != null ? make('button', { class: 'btn', type: 'button', onclick: () => load(next) }, 'More') : null);
  };
  const answer = async (/** @type {any} */ appeal, /** @type {boolean} */ grant, /** @type {string} */ words, /** @type {Element} */ said) => {
    const done = await ctx.call('/v1/staff/appeal/answer', { id: appeal.id, grant, answer: words });
    if (!done.ok) return say(said, refusalText(done), 'bad');
    await load();
    if (!grant || done.data.lifted !== false) return undefined;
    // The grant lifted nothing, so the card stays on the page with what it was about and what still stands.
    notes.set(appeal.id, NOTHING_LIFTED);
    if (!held.some((each) => each.id === appeal.id)) {
      held = [{ ...appeal, status: 'granted', answer: words.trim() || null, answeredAt: Math.floor(Date.now() / 1000), answeredBy: ctx.session?.()?.handle ?? null }, ...held];
    }
    return draw();
  };
  load();
  return make('div', null, make('h1', null, 'Appeals'),
    make('div', { class: 'row' }, top, make('span', { class: 'grow' }), make('a', { class: 'btn', href: all ? '#/appeals' : '#/appeals?all=1' }, all ? 'Waiting only' : 'Answered too')),
    list, more);
}
