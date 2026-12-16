// The Characters tab's Trade holds card: every character a trade hold stands on now, the latest held first, a page at a
// time. Its hold explains itself on hover. A name opens the character's page, and its buttons lift the hold, or strike
// or ban the account. It reads and acts through the tab's staff session; the service checks and audits each act.
import { h, fill } from './dom.js';
import { actedWords, clickId } from './actionsModel.js';
import { moderationRefusalWords } from './moderationModel.js';
import { card, quiet, refused } from './moderationCards.js';
import { openForm, reasonField, noteField, banLengthField } from './actForm.js';
import { HOLDS_PAGE, heldLine, heldActs, strikeStep, pageWords, lastPageFrom } from './tradeHoldsModel.js';

/** The words and the hint on each act's button. */
const ACTS = Object.freeze({
  lift: { words: 'Lift hold', hint: 'Lets this character trade again. You confirm first.' },
  strike: { words: 'Strike', hint: 'Gives the account its next strike: a mute, or a ban past the last mute. You see which first.' },
  ban: { words: 'Ban', hint: 'Shuts the account out of the game for a time, or for good. It counts as a strike.' },
});

const randomBytes = () => globalThis.crypto.getRandomValues(new Uint8Array(16));

/**
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void,
 *   toast?: (words: string, options?: { warn?: boolean }) => unknown, may: (grant: string) => boolean, onOpen: (characterId: string) => unknown,
 *   onActed?: () => unknown, now?: () => number }} deps `onOpen` shows a character's page; `onActed` reads the other lists again after an act
 */
export function createTradeHoldsCard({ staff, setStatus, toast = () => null, may, onOpen, onActed = () => null, now = () => Date.now() }) {
  const rows = h('div', { class: 'items' }, quiet('Loading.'));
  const place = h('span', { class: 'dim', role: 'status' });
  const previous = h('button', { class: 'btn', type: 'button', hint: 'Shows the holds before these.', onclick: () => load(Math.max(0, from - HOLDS_PAGE)) }, 'Previous');
  const next = h('button', { class: 'btn', type: 'button', hint: 'Shows the holds after these.', onclick: () => load(from + HOLDS_PAGE) }, 'Next');
  const pager = h('div', { class: 'pager', hidden: true }, previous, next, place);
  const nowSeconds = () => Math.floor(now() / 1000);
  /** The shown page's first row in the list. */
  let from = 0;
  /** Counts each read, so an answer to an older one is dropped. */
  let ask = 0;

  /** Reads one page of the holds, the shown one unless another is asked for. */
  async function load(at = from) {
    const asked = ++ask;
    previous.disabled = true;
    next.disabled = true;
    const answer = await staff.call('/v1/staff/trade-holds', { held: true, sort: 'newest', size: HOLDS_PAGE, from: at });
    if (asked !== ask) return;
    if (!answer.ok) {
      fill(rows, quiet(moderationRefusalWords(answer.error)));
      pager.hidden = true;
      return;
    }
    const { characters, total } = answer.data;
    // the holds of the last page were lifted while it was shown
    if (!characters.length && at > 0) {
      await load(lastPageFrom(total));
      return;
    }
    from = at;
    fill(rows, ...(characters.length ? characters.map(heldRow) : [quiet('No character is in a trade hold.')]));
    place.textContent = pageWords(from, characters.length, total);
    pager.hidden = total <= HOLDS_PAGE;
    previous.disabled = from === 0;
    next.disabled = answer.data.next == null;
  }

  /** Sends an act; done, it is told on the bar and in a toast, and the lists are read again. */
  async function act(path, body, doneWords) {
    const answer = await staff.call(path, body);
    if (refused(setStatus, answer)) return false;
    setStatus(actedWords(doneWords, answer.data));
    toast(doneWords);
    await Promise.all([load(), onActed()]);
    return true;
  }

  function heldRow(row) {
    const line = heldLine(row, nowSeconds());
    const account = row.account.name;
    const target = row.account.id;
    const slot = h('div');
    const forms = {
      lift: () => openForm(slot, [noteField()], `Lift ${line.title}'s trade hold`,
        (values) => act('/v1/staff/trade-unhold', { id: row.id, note: values.Note || undefined }, `${line.title} may trade again.`),
        [h('p', { class: 'dim', text: 'It also excuses what the server found, clears the law strikes and refills the allowance.' })]),
      strike: () => {
        const step = strikeStep(row);
        // one id for this form, so a press sent twice is one strike
        const click = clickId(randomBytes());
        openForm(slot, [reasonField()], `Strike ${account}`, (values) => act(step.path, { target, click, ...step.body, reason: values.Reason || undefined }, `Struck ${account}.`),
          [h('p', { text: step.words })]);
      },
      ban: () => {
        const click = clickId(randomBytes());
        openForm(slot, [banLengthField(), reasonField()], `Ban ${account}`, (values) => act('/v1/staff/ban', { target, click, days: Number(values.For), reason: values.Reason || undefined }, `Banned ${account}.`));
      },
    };
    const buttons = heldActs(row, nowSeconds(), may).map((key) =>
      h('button', { class: `btn${key === 'ban' ? ' danger' : ''}`, type: 'button', hint: ACTS[key].hint, onclick: () => forms[key]() }, ACTS[key].words));
    return h(
      'div',
      { class: 'item' },
      h(
        'div',
        { class: 'line' },
        h('button', { class: 'linkish', type: 'button', hint: "Opens this character's page.", onclick: () => onOpen(row.id) }, h('b', { text: line.title })),
        h('span', { class: 'holdname', tabindex: '0', role: 'note', hint: line.explained, text: line.hold }),
        h('span', { class: 'dim', text: line.facts }),
        h('span', { class: 'acts' }, ...buttons),
      ),
      slot,
    );
  }

  const el = card('Trade holds', [h('span', { class: 'dim', text: 'Characters that cannot trade now, the latest held first.' })], rows, pager);
  return { el, load };
}
