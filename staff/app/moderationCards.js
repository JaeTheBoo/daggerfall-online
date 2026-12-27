// The Characters tab's moderation cards: the struck and the banned accounts, the member's watchlist, a direct chat
// with one player, an account's staff notes, and the watch that toasts when a player presses OK on a message. Each
// reads and acts through the tab's staff session; the service checks each act and writes it in the audit log.
import { h, fill } from './dom.js';
import { actedWords } from './actionsModel.js';
import {
  NOTE_MAX, DIRECT_CHAT_MAX, DIRECT_CHAT_POLL_MS, WATCH_POLL_MS, MESSAGE_POLL_MS, MESSAGE_WAIT_MS,
  moderationRefusalWords, struckLine, bannedLine, watchEventWords, watchRows, noteByline, directLineView, directChatFault, messageOutcome,
} from './moderationModel.js';

/** The most watchlist events the card lists. */
const WATCH_EVENTS_SHOWN = 20;

/** A line that says there is nothing to show, or why. @param {string} words */
export const quiet = (words) => h('p', { class: 'quiet', text: words });
/** A card: its title, what stands beside it, and its body. @param {string} title @param {any[]} besideTitle @param {...any} body */
export const card = (title, besideTitle, ...body) =>
  h('section', { class: 'card' }, h('header', null, h('h2', { text: title }), ...besideTitle), h('div', { class: 'body' }, ...body));

/**
 * @typedef {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void,
 *   toast?: (words: string, options?: { warn?: boolean }) => unknown }} CardDeps
 */

/** An act's refusal on the status bar; answers whether the act was done. @param {CardDeps['setStatus']} setStatus @param {any} answer */
export function refused(setStatus, answer) {
  if (answer.ok) return false;
  setStatus(moderationRefusalWords(answer.error), true);
  return true;
}

/**
 * The struck and the banned accounts, side by side, each where the member may read it (`showStruck`, `showBanned`). A
 * name searches the characters list for that account; a banned account can be unbanned here where the member may
 * (`canUnban`). @param {CardDeps & { onFind: (name: string) => void, showStruck?: boolean, showBanned?: boolean, canUnban?: boolean }} deps
 */
export function createStruckBannedCard({ staff, setStatus, toast, onFind, showStruck = true, showBanned = true, canUnban = true }) {
  const struckRows = h('div', { class: 'items' });
  const bannedRows = h('div', { class: 'items' });
  const struckMore = h('button', { class: 'btn', type: 'button', hidden: true, hint: 'Lists more struck accounts.' }, 'More');
  const bannedMore = h('button', { class: 'btn', type: 'button', hidden: true, hint: 'Lists more banned accounts.' }, 'More');
  let struckNext = null;
  let bannedNext = null;
  const nameButton = (line, findName) =>
    h('button', { class: 'linkish', type: 'button', hint: "Lists this account's characters.", onclick: () => onFind(findName) }, h('b', { text: line.title }));

  async function loadStruck(reset = true) {
    if (reset) fill(struckRows, quiet('Loading.'));
    const answer = await staff.call('/v1/staff/struck', !reset && struckNext ? { from: struckNext } : {});
    if (reset) fill(struckRows);
    if (!answer.ok) {
      struckRows.append(quiet(moderationRefusalWords(answer.error)));
      struckMore.hidden = true;
      return;
    }
    const players = answer.data.players ?? [];
    if (reset && !players.length) struckRows.append(quiet('No account has a strike standing.'));
    for (const row of players) {
      const line = struckLine(row);
      struckRows.append(h('div', { class: 'item' }, h('div', { class: 'line' }, nameButton(line, row.handle || row.name), h('span', { class: 'dim', text: line.facts }))));
    }
    struckNext = answer.data.next ?? null;
    struckMore.hidden = !struckNext;
  }

  async function loadBanned(reset = true) {
    if (reset) fill(bannedRows, quiet('Loading.'));
    const answer = await staff.call('/v1/staff/banned', !reset && bannedNext ? { from: bannedNext } : {});
    if (reset) fill(bannedRows);
    if (!answer.ok) {
      bannedRows.append(quiet(moderationRefusalWords(answer.error)));
      bannedMore.hidden = true;
      return;
    }
    const banned = answer.data.banned ?? [];
    if (reset && !banned.length) bannedRows.append(quiet('No account is banned.'));
    for (const row of banned) {
      const line = bannedLine(row);
      const slot = h('div');
      const unban = h('button', {
        class: 'btn', type: 'button', hint: 'Lets the account play again now. You confirm first.',
        onclick: () => {
          const confirm = h('button', { class: 'btn danger', type: 'button', hint: 'Lifts the ban now.' }, `Unban ${line.title}`);
          confirm.addEventListener('click', async () => {
            confirm.disabled = true;
            const done = await staff.call('/v1/staff/unban', { target: row.id });
            if (refused(setStatus, done)) {
              confirm.disabled = false;
              return;
            }
            setStatus(`Unbanned ${line.title}.`);
            toast?.(`Unbanned ${line.title}.`);
            await loadBanned();
          });
          fill(slot, h('div', { class: 'actform' }, confirm, h('button', { class: 'btn', type: 'button', hint: 'Nothing is sent.', onclick: () => fill(slot) }, 'Cancel')));
        },
      }, 'Unban');
      bannedRows.append(h('div', { class: 'item' }, h('div', { class: 'line' }, nameButton(line, row.handle || row.name), h('span', { class: 'dim', text: line.facts }), ...(canUnban ? [h('span', { class: 'acts' }, unban)] : [])), slot));
    }
    bannedNext = answer.data.next ?? null;
    bannedMore.hidden = !bannedNext;
  }

  struckMore.addEventListener('click', () => loadStruck(false));
  bannedMore.addEventListener('click', () => loadBanned(false));
  const el = h(
    'div',
    { class: 'struckbanned' },
    showStruck ? card('Struck', [h('span', { class: 'dim', text: 'Accounts with a strike standing, the latest first.' })], struckRows, struckMore) : null,
    showBanned ? card('Banned', [h('span', { class: 'dim', text: 'Accounts banned now, the soonest lifted first.' })], bannedRows, bannedMore) : null,
  );
  return { el, load: () => Promise.all([showStruck ? loadStruck() : null, showBanned ? loadBanned() : null]) };
}

/**
 * The member's own watchlist: each watched player, playing or not, and what they did lately. Read again every
 * WATCH_POLL_MS while it is shown. @param {CardDeps & { onFind: (name: string) => void }} deps
 */
export function createWatchlistCard({ staff, setStatus, onFind }) {
  const rows = h('div', { class: 'items' }, quiet('Reading your watchlist.'));
  const events = h('div', { class: 'watchevents' });
  const state = h('span', { class: 'dim' });
  let timer = 0;

  async function load({ poll = false } = {}) {
    const [list, happened] = await Promise.all([
      staff.call('/v1/staff/watch', poll ? { poll: true } : {}),
      staff.call('/v1/staff/watch/events', poll ? { poll: true } : {}),
    ]);
    if (!list.ok) {
      fill(rows, quiet(moderationRefusalWords(list.error)));
      fill(events);
      return;
    }
    const eventList = happened.ok ? happened.data.events ?? [] : [];
    const watched = watchRows(list.data.watch ?? [], happened.ok ? happened.data.online ?? [] : [], eventList);
    state.textContent = `${watched.length} of ${list.data.max ?? '?'} watched`;
    fill(rows, ...(watched.length ? [] : [quiet("Nobody is on your watchlist. Watch a player from their character's Actions.")]));
    for (const row of watched) {
      const remove = h('button', {
        class: 'btn', type: 'button', hint: 'Takes the account off your watchlist.',
        onclick: async () => {
          remove.disabled = true;
          const done = await staff.call('/v1/staff/watch/remove', { target: row.sub });
          if (refused(setStatus, done)) {
            remove.disabled = false;
            return;
          }
          setStatus(`${row.name} is off your watchlist.`);
          await load();
        },
      }, 'Stop watching');
      const facts = [row.playing ? 'playing now' : 'not playing', row.events ? `${row.events} lately` : null].filter(Boolean).join(' · ');
      rows.append(h('div', { class: 'item' }, h('div', { class: 'line' },
        h('button', { class: 'linkish', type: 'button', hint: "Lists this account's characters.", onclick: () => onFind(row.name) }, h('b', { text: row.name })),
        h('span', { class: `dim${row.playing ? ' online' : ''}`, text: facts }), h('span', { class: 'acts' }, remove))));
    }
    if (!happened.ok) {
      fill(events, quiet(moderationRefusalWords(happened.error)));
      return;
    }
    const shown = eventList.slice(0, WATCH_EVENTS_SHOWN);
    fill(events, h('h3', { text: 'Lately' }), ...(shown.length ? shown.map((event) => h('div', { class: 'dim', text: watchEventWords(event) })) : [quiet('Nothing in the last day.')]));
  }

  const el = card('Watchlist', [state], rows, events);
  return {
    el,
    load,
    /** Reads the watchlist now and every WATCH_POLL_MS after, until stop. */
    start() {
      if (timer) return;
      load();
      timer = setInterval(() => load({ poll: true }), WATCH_POLL_MS);
    },
    stop() {
      clearInterval(timer);
      timer = 0;
    },
  };
}

/**
 * A direct chat with one player in play: the thread's lines, and a line sent that only they read, pink, in their
 * Staff chat tab. The first line opens the thread. Read again every DIRECT_CHAT_POLL_MS while it is shown.
 * @param {CardDeps & { target: string, name: string }} deps
 */
export function createDirectChatCard({ staff, setStatus, target, name }) {
  const lines = h('div', { class: 'chatlines directlines', role: 'log', 'aria-live': 'polite' }, quiet('Reading the chat.'));
  const input = h('input', { type: 'text', maxlength: String(DIRECT_CHAT_MAX), placeholder: `A line only ${name} reads`, 'aria-label': `A line only ${name} reads` });
  const send = h('button', { class: 'btn', type: 'submit', hint: `Sends the line to ${name} alone.` }, 'Send');
  const form = h('form', { class: 'chatsend' }, input, send);
  const state = h('span', { class: 'dim' });
  const closeButton = h('button', { class: 'btn', type: 'button', hidden: true, hint: 'Ends this chat for you and the player.' }, 'Close chat');
  let timer = 0;
  let open = false;
  let shownPrint = '';

  async function load({ poll = false } = {}) {
    const answer = await staff.call('/v1/staff/chat', poll ? { target, poll: true } : { target });
    if (!answer.ok) {
      state.textContent = moderationRefusalWords(answer.error);
      return;
    }
    open = answer.data.open === true;
    closeButton.hidden = !open || answer.data.why === 'freeze';
    state.textContent = answer.data.frozen ? 'Frozen: this chat is the only one they can use.' : open ? (answer.data.playerIn ? 'Open.' : 'Open. They join when your first line reaches them.') : 'No chat open.';
    const list = [...(answer.data.lines ?? [])].reverse();
    const print = list.map((line) => line.id).join(',');
    if (print === shownPrint) return;
    shownPrint = print;
    const following = lines.scrollTop + lines.clientHeight >= lines.scrollHeight - 8;
    fill(lines, ...(list.length ? list.map((line) => {
      const view = directLineView(line, name);
      return h('div', { class: `chatline${view.staff ? ' staffsaid' : ''}` }, h('time', { text: view.when }), h('b', { text: `${view.who}:` }), h('span', { text: view.text }));
    }) : [quiet('No lines yet.')]));
    if (following) lines.scrollTop = lines.scrollHeight;
  }

  form.addEventListener('submit', async (event) => {
    event.preventDefault();
    const fault = directChatFault(input.value);
    if (fault) {
      setStatus(fault, true);
      return;
    }
    send.disabled = true;
    // a closed thread is opened first; the player joins on the line itself
    if (!open) {
      const opened = await staff.call('/v1/staff/talk', { target });
      if (refused(setStatus, opened)) {
        send.disabled = false;
        return;
      }
    }
    const said = await staff.call('/v1/staff/chat-send', { target, text: input.value.trim() });
    send.disabled = false;
    if (refused(setStatus, said)) return;
    input.value = '';
    setStatus(said.data?.live === false ? `Saved. ${name} reads it when their game next asks.` : `Said to ${name}.`);
    await load();
  });
  closeButton.addEventListener('click', async () => {
    closeButton.disabled = true;
    const closed = await staff.call('/v1/staff/chat-close', { target });
    closeButton.disabled = false;
    if (refused(setStatus, closed)) return;
    setStatus(`Closed the chat with ${name}.`);
    await load();
  });

  const el = card('Direct chat', [state, closeButton], h('p', { class: 'dim', text: `Only ${name} sees these lines, in pink, in their Staff chat tab.` }), lines, form);
  return {
    el,
    /** Reads the thread now and every DIRECT_CHAT_POLL_MS after, until stop. */
    start() {
      if (timer) return;
      load();
      timer = setInterval(() => load({ poll: true }), DIRECT_CHAT_POLL_MS);
    },
    stop() {
      clearInterval(timer);
      timer = 0;
    },
  };
}

/** An account's staff notes, newest first, and a box to add one where the member may (`canAdd`). @param {CardDeps & { target: string, canAdd?: boolean }} deps */
export function createNotesCard({ staff, setStatus, toast, target, canAdd = true }) {
  const rows = h('div', { class: 'items' }, quiet('Reading the notes.'));
  const more = h('button', { class: 'btn', type: 'button', hidden: true, hint: 'Shows older notes.' }, 'Older notes');
  const text = h('textarea', { rows: '2', maxlength: String(NOTE_MAX), placeholder: 'What staff should know about this player', 'aria-label': 'A new staff note' });
  const add = h('button', { class: 'btn', type: 'submit', hint: 'Adds the note. Every member who reads staff notes sees it.' }, 'Add');
  const form = h('form', { class: 'noteadd' }, text, add);
  let next = null;

  async function load(reset = true) {
    const answer = await staff.call('/v1/staff/notes', !reset && next ? { target, before: next } : { target });
    if (reset) fill(rows);
    if (!answer.ok) {
      rows.append(quiet(moderationRefusalWords(answer.error)));
      more.hidden = true;
      return;
    }
    const notes = answer.data.notes ?? [];
    if (reset && !notes.length) rows.append(quiet('No staff note on this account.'));
    for (const note of notes) rows.append(h('div', { class: 'item note' }, h('div', { class: 'dim', text: noteByline(note) }), h('div', { class: 'notetext', text: note.text })));
    next = answer.data.next ?? null;
    more.hidden = !next;
  }

  form.addEventListener('submit', async (event) => {
    event.preventDefault();
    const words = text.value.trim();
    if (!words) {
      setStatus(moderationRefusalWords('note-text'), true);
      return;
    }
    add.disabled = true;
    const answer = await staff.call('/v1/staff/notes/add', { target, text: words });
    add.disabled = false;
    if (refused(setStatus, answer)) return;
    text.value = '';
    setStatus('Note added.');
    toast?.('Note added.');
    await load();
  });
  more.addEventListener('click', () => load(false));

  const el = card('Staff notes', [h('span', { class: 'dim', text: 'Every staff member reads these. The player never does.' })], canAdd ? form : null, rows, more);
  return { el, load };
}

/**
 * The watch on sent messages: each one's state read every MESSAGE_POLL_MS until the player presses OK (a toast says
 * so) or MESSAGE_WAIT_MS pass. It runs whatever tab is shown, so the toast finds the member anywhere on the page.
 * @param {CardDeps & { now?: () => number }} deps
 */
export function createMessageWatch({ staff, toast, setStatus, now = () => Date.now() }) {
  /** @type {Map<string, { target: string, name: string, until: number }>} */
  const waiting = new Map();
  let timer = 0;

  async function check() {
    for (const [id, message] of [...waiting]) {
      if (now() > message.until) {
        waiting.delete(id);
        continue;
      }
      const answer = await staff.call('/v1/staff/messages', { target: message.target, poll: true });
      if (!answer.ok) continue;
      const found = (answer.data.messages ?? []).find((row) => row.id === id);
      const outcome = messageOutcome(found, message.name);
      if (!outcome.done) continue;
      waiting.delete(id);
      toast?.(outcome.words, { warn: outcome.warn });
      setStatus(outcome.words, outcome.warn);
    }
    if (!waiting.size) {
      clearInterval(timer);
      timer = 0;
    }
  }

  return {
    /** Starts watching one sent message. @param {string} id @param {string} target @param {string} name */
    watch(id, target, name) {
      if (typeof id !== 'string' || !id) return;
      waiting.set(id, { target, name, until: now() + MESSAGE_WAIT_MS });
      if (!timer) timer = setInterval(check, MESSAGE_POLL_MS);
    },
    /** How many messages are still waiting for their OK. */
    waiting: () => waiting.size,
    check,
  };
}

/** A sent message's words on the status bar, with the act's own `live` note. @param {any} data */
export const messageSentWords = (data) => actedWords('The message is on its way. You get a toast when they press OK.', data);
