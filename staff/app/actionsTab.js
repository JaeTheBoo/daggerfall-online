// The Actions tab: players with strikes, banned players, copied items and held characters, each row with the acts
// staff can take on it, and a look-up of any one account's record. It reads and acts through the tab's staff
// session (staffDoor.js). The service decides every act and writes each in its audit log; the page shows its answer.
import { h, fill } from './dom.js';
import {
  MUTE_MINUTES, BAN_DAYS, TAKE_REASONS, TRAIL_FINDINGS, refusalWords, doorGate, whenWords, countWords, standingWords,
  accountActs, pieceActs, pieceView, holdWords, clickId,
} from './actionsModel.js';

/** The words on each act's button. */
const ACT_WORDS = Object.freeze({
  mute: 'Mute',
  ban: 'Ban',
  unban: 'Unban',
  unmute: 'Lift mute',
  trail: 'Check trail',
  take: 'Remove',
  unhold: 'Lift hold',
});

/** The one line each door refusal shows in place of the tab. */
const GATE_WORDS = Object.freeze({
  'not-staff': 'Your account is on no staff list, so this tab is shut.',
  'no-door': 'This service opens no staff door for this page.',
  offline: 'The account service did not answer. Try again in a moment.',
  error: 'The account service refused the staff door. Try again in a moment.',
});

const randomBytes = () => globalThis.crypto.getRandomValues(new Uint8Array(16));

/**
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void, now?: () => number }} deps
 */
export function createActionsTab({ staff, setStatus, now = () => Date.now() }) {
  const el = h('div', { class: 'page actions' }, h('p', { class: 'quiet', text: 'Opening your staff session.' }));
  const nowSeconds = () => Math.floor(now() / 1000);
  let role = null;
  let opened = false;

  /** A card with a title, things beside the title, and a body. */
  const card = (title, besideTitle, ...body) =>
    h('section', { class: 'card' }, h('header', null, h('h2', { text: title }), ...besideTitle), h('div', { class: 'body' }, ...body));

  /** An act's answer: told on the bar, and every list read again when it was done. */
  async function acted(answer, doneWords, after) {
    if (!answer.ok) {
      setStatus(refusalWords(answer.error), true);
      return false;
    }
    setStatus(doneWords);
    await after?.();
    await reloadAll();
    return true;
  }

  /**
   * A small form under a row: its fields, then Confirm and Cancel. `send` gets the fields' values and answers the
   * service's word; the form closes when the act is done.
   * @param {HTMLElement} slot @param {{ label: string, input: HTMLElement, read: () => any }[]} fields
   * @param {string} confirmWords @param {(values: Record<string, any>) => Promise<boolean>} send
   */
  function openForm(slot, fields, confirmWords, send) {
    const confirm = h('button', { class: 'btn danger', type: 'submit' }, confirmWords);
    const form = h(
      'form',
      { class: 'actform' },
      ...fields.flatMap((field) => [h('label', null, field.label, ' ', field.input)]),
      confirm,
      h('button', { class: 'btn', type: 'button', onclick: () => fill(slot) }, 'Cancel'),
    );
    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      confirm.disabled = true;
      const values = Object.fromEntries(fields.map((field) => [field.label, field.read()]));
      const done = await send(values);
      if (done) fill(slot);
      else confirm.disabled = false;
    });
    fill(slot, form);
    fields[0]?.input?.focus?.();
  }

  const textField = (label, placeholder = '') => {
    const input = h('input', { type: 'text', maxlength: '500', placeholder });
    return { label, input, read: () => input.value.trim() };
  };
  const choiceField = (label, choices, picked) => {
    const input = h('select', null, ...choices.map((choice) => h('option', { value: String(choice.key), selected: choice.key === picked }, choice.words)));
    return { label, input, read: () => input.value };
  };

  // ═══ ACCOUNTS: mute, ban, unban, lift a mute ═══

  /** The form for one act on an account. @param {string} act @param {any} account @param {HTMLElement} slot */
  function accountForm(act, account, slot) {
    const target = account.id;
    const name = account.name ?? target;
    if (act === 'mute') {
      const suggested = MUTE_MINUTES.includes(account.nextMinutes) ? account.nextMinutes : MUTE_MINUTES[1];
      const minutes = choiceField('For', MUTE_MINUTES.map((value) => ({ key: value, words: minuteWords(value) })), suggested);
      const reason = textField('Reason', 'What they did');
      openForm(slot, [minutes, reason], `Mute ${name}`, async (values) =>
        acted(await staff.call('/v1/staff/mute', { target, click: clickId(randomBytes()), minutes: Number(values.For), reason: values.Reason || undefined }), `Muted ${name}.`),
      );
    } else if (act === 'ban') {
      const days = choiceField('For', BAN_DAYS.map((value) => ({ key: value, words: value === 0 ? 'for good' : countWords(value, 'day') })), BAN_DAYS[0]);
      const reason = textField('Reason', 'What they did');
      openForm(slot, [days, reason], `Ban ${name}`, async (values) =>
        acted(await staff.call('/v1/staff/ban', { target, click: clickId(randomBytes()), days: Number(values.For), reason: values.Reason || undefined }), `Banned ${name}.`),
      );
    } else if (act === 'unban') {
      openForm(slot, [], `Unban ${name}`, async () => acted(await staff.call('/v1/staff/unban', { target }), `Unbanned ${name}.`));
    } else if (act === 'unmute') {
      const reason = textField('Reason', 'Why the mute ends');
      openForm(slot, [reason], `Lift ${name}'s mute`, async (values) =>
        acted(await staff.call('/v1/staff/mute', { target, click: clickId(randomBytes()), minutes: 0, reason: values.Reason || undefined }), `Lifted ${name}'s mute.`),
      );
    }
  }

  /** An account's row: its name, its strikes and standing, its acts, and a slot for an act's form. */
  function accountRow(account, extraFacts = []) {
    const slot = h('div');
    const facts = [
      Number.isFinite(account.strikes) ? countWords(account.strikes, 'strike') : null,
      standingWords(account, nowSeconds()),
      ...extraFacts,
    ].filter(Boolean);
    const acts = accountActs(account, nowSeconds()).map((act) =>
      h('button', { class: `btn${act === 'ban' ? ' danger' : ''}`, type: 'button', onclick: () => accountForm(act, account, slot) }, ACT_WORDS[act]),
    );
    const record = h('button', { class: 'btn', type: 'button', onclick: () => lookup.show(account.name ?? account.id) }, 'Record');
    return h(
      'div',
      { class: 'item' },
      h('div', { class: 'line' }, h('b', { text: account.name ?? account.id }), h('span', { class: 'dim', text: facts.join(' · ') })),
      h('div', { class: 'acts' }, record, ...acts),
      slot,
    );
  }

  // ═══ COPIED ITEMS: check a piece's trail, then remove it from the character holding the copy ═══

  function pieceForm(act, piece, slot) {
    const view = pieceView(piece);
    if (act === 'trail') {
      const found = choiceField('Found', TRAIL_FINDINGS, piece.trail?.found ?? 'copier');
      const note = textField('Note', 'What the trail showed');
      openForm(slot, [found, note], 'Write it down', async (values) => {
        if (!values.Note) {
          setStatus(refusalWords('staff-note'), true);
          return false;
        }
        return acted(await staff.call('/v1/staff/contested/trail', { uid: piece.uid, char: piece.copy?.char, found: values.Found, note: values.Note }), `Trail written for ${view.title}.`);
      });
    } else if (act === 'take') {
      fill(slot, h('p', { class: 'quiet', text: 'Reading the piece on the character.' }));
      const ask = { id: piece.copy.char, key: piece.uid, trail: true };
      staff.call('/v1/staff/item/take', ask).then((look) => {
        if (!look.ok) {
          fill(slot, h('p', { class: 'quiet', text: refusalWords(look.error) }));
          return;
        }
        const seen = look.data;
        const pieceName = seen.piece?.name ?? view.title;
        const reason = choiceField('Reason', TAKE_REASONS, 'duplicated');
        const note = textField('Note', 'Why it goes');
        openForm(slot, [reason, note], `Remove from ${seen.character?.name ?? view.copyHolder}`, async (values) =>
          acted(await staff.call('/v1/staff/item/take', { ...ask, confirm: true, reason: values.Reason, note: values.Note, seq: seen.seq }), `Removed ${pieceName}. It is kept 30 days.`),
        );
        slot.prepend(h('p', { class: 'dim', text: `${pieceName}, worth ${seen.worth ?? '?'} gold${seen.playing ? '. They are playing now' : ''}.` }));
      });
    }
  }

  function pieceRow(piece) {
    const view = pieceView(piece);
    const slot = h('div');
    const acts = role === 'admin' ? pieceActs(piece).map((act) => h('button', { class: `btn${act === 'take' ? ' danger' : ''}`, type: 'button', onclick: () => pieceForm(act, piece, slot) }, ACT_WORDS[act])) : [];
    return h(
      'div',
      { class: 'item' },
      h('div', { class: 'line' }, h('b', { text: view.title }), h('span', { class: `level-${view.level}`, text: view.level }), h('span', { class: 'dim', text: `found ${view.found}` })),
      h('div', { class: 'dim', text: `Copy held by ${view.copyHolder}. First held by ${view.firstHolder}.` }),
      h('div', { class: 'why', text: `${view.trail}${view.why ? ` · ${view.why}` : ''}` }),
      h('div', { class: 'acts' }, ...acts),
      slot,
    );
  }

  // ═══ HELD CHARACTERS: lift a trade hold ═══

  function heldRow(character) {
    const slot = h('div');
    const lift = h('button', {
      class: 'btn', type: 'button',
      onclick: () => {
        const note = textField('Note', 'Why the hold ends');
        openForm(slot, [note], `Lift ${character.name}'s hold`, async (values) =>
          acted(await staff.call('/v1/staff/trade-unhold', { id: character.id, note: values.Note || undefined }), `Lifted ${character.name}'s hold.`),
        );
      },
    }, ACT_WORDS.unhold);
    const facts = [character.account?.name ? `account ${character.account.name}` : null, holdWords(character.held), character.since ? `since ${whenWords(character.since)}` : null, character.playing ? 'playing now' : null].filter(Boolean);
    return h(
      'div',
      { class: 'item' },
      h('div', { class: 'line' }, h('b', { text: character.name }), h('span', { class: `level-${character.level ?? 'medium'}`, text: character.level ?? '' }), h('span', { class: 'dim', text: facts.join(' · ') })),
      Array.isArray(character.why) && character.why.length ? h('div', { class: 'why', text: character.why.join(' · ') }) : null,
      h('div', { class: 'acts' }, lift),
      slot,
    );
  }

  // ═══ THE LISTS ═══

  /**
   * One paged list in a card. `cursor` is the body field a route takes its next page in.
   * @param {{ title: string, path: string, rowsOf: (data: any) => any[], render: (row: any) => HTMLElement, empty: string, adminOnly?: boolean, body?: () => object, cursor?: string, besideTitle?: HTMLElement[] }} spec
   */
  function createList({ title, path, rowsOf, render, empty, adminOnly = false, body = () => ({}), cursor = 'from', besideTitle = [] }) {
    const rows = h('div', { class: 'items' });
    const more = h('button', { class: 'btn', type: 'button', hidden: true, onclick: () => load(false) }, 'More');
    const cardEl = card(title, besideTitle, rows, more);
    let next = null;
    async function load(reset = true) {
      if (adminOnly && role !== 'admin') {
        fill(rows, h('p', { class: 'quiet', text: 'Only an Admin can see this list.' }));
        more.hidden = true;
        return;
      }
      if (reset) {
        next = null;
        fill(rows, h('p', { class: 'quiet', text: 'Loading.' }));
      }
      const answer = await staff.call(path, { ...body(), ...(!reset && next ? { [cursor]: next } : {}) });
      if (reset) fill(rows);
      if (!answer.ok) {
        rows.append(h('p', { class: 'quiet', text: refusalWords(answer.error) }));
        more.hidden = true;
        return;
      }
      const found = rowsOf(answer.data) ?? [];
      if (reset && !found.length) rows.append(h('p', { class: 'quiet', text: empty }));
      for (const row of found) rows.append(render(row));
      next = answer.data?.next ?? null;
      more.hidden = !next;
    }
    return { el: cardEl, load };
  }

  const struck = createList({
    title: 'Players with strikes',
    path: '/v1/staff/struck',
    rowsOf: (data) => data.players,
    render: (row) => accountRow(row, [row.lastAt ? `last ${row.lastKind ?? 'strike'} ${whenWords(row.lastAt)}` : null]),
    empty: 'No account has a strike standing.',
  });
  const banned = createList({
    title: 'Banned',
    path: '/v1/staff/banned',
    rowsOf: (data) => (data.banned ?? []).map((row) => ({ ...row, mutedUntil: 0 })),
    render: (row) => accountRow(row, [row.banReason ? `reason: ${row.banReason}` : null, row.bannedBy?.name ? `by ${row.bannedBy.name}` : null]),
    empty: 'No account is banned.',
  });
  const uncheckedOnly = h('input', { type: 'checkbox', checked: true, onchange: () => pieces.load() });
  const pieces = createList({
    title: 'Copied items',
    path: '/v1/staff/contested',
    rowsOf: (data) => data.pieces,
    render: pieceRow,
    empty: 'No copied piece is waiting.',
    adminOnly: true,
    cursor: 'before',
    body: () => ({ open: uncheckedOnly.checked }),
    besideTitle: [h('label', { class: 'dim' }, uncheckedOnly, ' Unchecked only')],
  });
  const held = createList({
    title: 'Characters on hold',
    path: '/v1/staff/trade-holds',
    rowsOf: (data) => data.characters,
    render: heldRow,
    empty: 'No character is held from trading.',
    adminOnly: true,
  });

  // ═══ ONE ACCOUNT'S RECORD ═══

  const lookup = (() => {
    const input = h('input', { type: 'text', placeholder: 'A name or an account id', maxlength: '64' });
    const result = h('div', { class: 'items' });
    let shown = null;
    async function show(name) {
      const asked = String(name ?? '').trim();
      if (!asked) return;
      input.value = asked;
      shown = asked;
      fill(result, h('p', { class: 'quiet', text: 'Reading the record.' }));
      const answer = await staff.call('/v1/staff/strikes', /^[A-Za-z0-9_-]{10,40}$/.test(asked) && !/\s/.test(asked) ? { target: asked, name: asked } : { name: asked });
      if (!answer.ok) {
        fill(result, h('p', { class: 'quiet', text: refusalWords(answer.error) }));
        return;
      }
      const record = answer.data.record ?? answer.data;
      const account = { ...record, id: record.target, nextMinutes: Number.isFinite(record.next) ? record.next : null, next: record.next === 'ban' ? 'ban' : 'mute' };
      const history = (record.history ?? []).map((act) =>
        h('li', { text: [whenWords(act.at), act.kind, act.until && act.kind !== 'unban' && act.kind !== 'unmute' ? `until ${whenWords(act.until)}` : null, act.reason, act.by ? `by ${act.by}` : null, act.voided ? 'voided' : null].filter(Boolean).join(' · ') }),
      );
      fill(result, accountRow(account), history.length ? h('ul', { class: 'history' }, ...history) : h('p', { class: 'quiet', text: 'No act on record.' }));
    }
    const form = h('form', { class: 'lookup' }, input, h('button', { class: 'btn', type: 'submit' }, 'Look up'));
    form.addEventListener('submit', (event) => {
      event.preventDefault();
      show(input.value);
    });
    return { el: card('Find a player', [form], result), show, reload: () => (shown ? show(shown) : null) };
  })();

  async function reloadAll() {
    await Promise.all([struck.load(), banned.load(), pieces.load(), held.load(), lookup.reload()]);
  }

  function shut(gate) {
    const line = gate === 'signin'
      ? h('p', { class: 'gate-line', role: 'status' }, 'Sign in to the game in this browser first. ', h('a', { href: '../enter/' }, 'Sign in'))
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
    role = door.data.role;
    const signOut = h('button', {
      class: 'btn', type: 'button',
      onclick: async () => {
        await staff.signOut();
        opened = false;
        fill(el, h('p', { class: 'gate-line', role: 'status', text: 'Signed out of staff. Open this tab again to sign back in.' }));
      },
    }, 'Sign out of staff');
    const roleWords = role === 'admin' ? 'Admin' : 'Moderator';
    fill(
      el,
      h('div', { class: 'notice' }, h('span', { text: `Staff: ${door.data.handle}, ${roleWords}. Every act here is written in the staff audit log. ` }), signOut),
      lookup.el,
      h('div', { class: 'grid' }, struck.el, banned.el, pieces.el, held.el),
    );
    await reloadAll();
  }

  return { el, start, refresh: () => (opened ? reloadAll() : start()), stop() {} };
}

/** A mute's length in words: 15 min, 4 h, 1 day, 7 days. */
function minuteWords(minutes) {
  if (minutes < 60) return `${minutes} min`;
  if (minutes < 1440) return `${minutes / 60} h`;
  return countWords(minutes / 1440, 'day');
}
