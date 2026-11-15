// @ts-check
// Appeals: what banned and muted players wrote, and staff's answer. Granting lifts the sanction; upholding leaves it.
// Whoever made a ban may take it back, and another member must be the one to uphold it.
import { make, fill, say, when, ago, sureButton } from './panelDom.js';
import { refusalText } from './panelApi.js';

/** One appeal as a card. @param {any} appeal @param {(grant: boolean, answer: string, said: Element) => void} answer */
function appealCard(appeal, answer) {
  const said = make('p', { class: 'said', role: 'alert' });
  const words = make('textarea', { class: 'input', rows: 2, maxlength: '500', placeholder: 'The answer the player reads (optional)', 'aria-label': 'Answer' });
  const stands = appeal.sanction ? `${appeal.sanction.kind} until ${when(appeal.sanction.until)}${appeal.sanction.reason ? ` (${appeal.sanction.reason})` : ''}` : 'the sanction has ended';
  const open = appeal.status === 'open';
  return make('div', { class: 'card' },
    make('div', { class: 'row' },
      make('a', { href: `#/player/${appeal.player}` }, appeal.name),
      make('span', { class: `chip${open ? ' medium' : appeal.status === 'granted' ? ' good' : ''}` }, appeal.status),
      make('span', { class: 'note' }, `${appeal.kind}, sent ${ago(appeal.createdAt)}; ${stands}`),
      appeal.mine ? make('span', { class: 'chip' }, 'your decision') : null),
    make('p', { class: 'quote' }, appeal.text),
    open
      ? make('div', null, words, make('div', { class: 'row' },
        sureButton('Grant: lift it', () => answer(true, words.value, said), { cls: 'btn primary' }),
        appeal.mine ? null : sureButton('Uphold: it stands', () => answer(false, words.value, said), { cls: 'btn' }),
        make('a', { class: 'btn', href: `#/case/${appeal.player}` }, 'Record')), said)
      : make('p', { class: 'note' }, `${appeal.answeredBy ?? 'Staff'} answered ${when(appeal.answeredAt)}${appeal.answer ? `: ${appeal.answer}` : '.'}`));
}

/** The appeals. @param {{ call: (path: string, body?: object) => Promise<any> }} ctx @param {Record<string, string>} query */
export function appealsView(ctx, query) {
  const all = query.all === '1';
  const list = make('div');
  const top = make('p', { class: 'said' });
  const load = async () => {
    const answer = await ctx.call('/v1/staff/appeals', { all });
    if (!answer.ok) return say(top, refusalText(answer), 'bad');
    say(top, answer.data.appeals.length ? '' : all ? 'No appeals yet.' : 'No appeals are waiting.');
    return fill(list, ...answer.data.appeals.map((/** @type {any} */ appeal) =>
      appealCard(appeal, async (grant, words, said) => {
        const done = await ctx.call('/v1/staff/appeal/answer', { id: appeal.id, grant, answer: words });
        if (!done.ok) return say(said, refusalText(done), 'bad');
        return load();
      })));
  };
  load();
  return make('div', null, make('h1', null, 'Appeals'),
    make('div', { class: 'row' }, top, make('span', { class: 'grow' }), make('a', { class: 'btn', href: all ? '#/appeals' : '#/appeals?all=1' }, all ? 'Waiting only' : 'Answered too')),
    list);
}
