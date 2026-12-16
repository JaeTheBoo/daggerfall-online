// The Characters tab: World chat, then the realm's characters in play now (the rest behind a toggle) with how many play,
// read again while the list is shown, then the watchlist and the struck and banned accounts; and one character's page
// - a direct chat while they play, its record, its trends, the acts the member can take on it and its account, its trade
// holds, the account's staff notes, and every piece it owns with Hold, Release and Revoke. Each card, fact and act
// stands only where the member's grants name it (staffDoor.js `may`), so the page never asks a door the service would
// refuse. The service checks each act and writes it in the staff audit log.
import { signInLine } from './signInGate.js';
import { h, fill } from './dom.js';
import { placeWords } from './worldFrame.js';
import { trendCard } from './trendChart.js';
import { createChatBox } from './chatBox.js';
import { createStruckBannedCard, createWatchlistCard, createDirectChatCard, createNotesCard, createMessageWatch, messageSentWords } from './moderationCards.js';
import { RENAME_KINDS, RENAME_MAX, renameBody, moderationRefusalWords } from './moderationModel.js';
import { holdFacts, holdHistoryLine } from './tradeHoldsModel.js';
import {
  MUTE_MINUTES, FREEZE_MINUTES, BAN_DAYS, TREND_DAYS, MESSAGE_MAX, TRAIL_FINDINGS, trailNeeded, actedWords, refusalWords, doorGate, GATE_WORDS, whenWords, countWords,
  wholeWords, standingWords, holdWords, clickId, characterLine, locationWords, characterActs, itemCardLines, trendGraphs, memberWords,
  transferWords, ACT_HINTS, CHARACTERS_POLL_MS, inPlayWords, aurumAmountOk, aurumAskWords,
} from './actionsModel.js';

/** The words on each act's button. */
const ACT_WORDS = Object.freeze({
  ban: 'Ban',
  unban: 'Unban',
  mute: 'Mute',
  unmute: 'Lift mute',
  freeze: 'Freeze',
  unfreeze: 'Unfreeze',
  message: 'Message',
  signout: 'Sign out',
  tradehold: 'Trade hold',
  unhold: 'Lift trade hold',
  gold: 'Remove gold',
  silver: 'Remove silver',
  aurum: 'Give Aurum',
  rename: 'Rename',
  transfer: 'Transfer',
  watch: 'Watch',
  unwatch: 'Stop watching',
});
/** The acts that take something from a player, drawn red. */
const HEAVY_ACTS = new Set(['ban', 'freeze', 'gold', 'silver', 'transfer']);
/** The acts the Trade holds card draws, beside what they change. The Actions card draws the rest. */
const HOLD_ACTS = new Set(['tradehold', 'unhold']);

const randomBytes = () => globalThis.crypto.getRandomValues(new Uint8Array(16));
const quiet = (words) => h('p', { class: 'quiet', text: words });
const minuteWords = (minutes) => (minutes < 60 ? `${minutes} min` : minutes < 1440 ? `${minutes / 60} h` : countWords(minutes / 1440, 'day'));

/**
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void,
 *   toast?: (words: string, options?: { warn?: boolean }) => unknown, now?: () => number, listPollMs?: number }} deps
 */
export function createCharactersTab({ staff, setStatus, toast = () => null, now = () => Date.now(), listPollMs = CHARACTERS_POLL_MS }) {
  const el = h('div', { class: 'page characters' }, quiet('Opening your staff session.'));
  const may = (/** @type {string} */ grant) => staff.may(grant);
  // World chat at the top of both views: read while the tab is open, a red line said from it
  const chat = may('world-chat') ? createChatBox({ staff, setStatus, canSayRed: may('red-line') }) : null;
  // a name in the watchlist or the struck and banned lists finds that account's characters
  const findAccount = (name) => {
    searchBox.value = name;
    showList();
    loadList();
  };
  const watchlist = may('watchlist') ? createWatchlistCard({ staff, setStatus, onFind: findAccount }) : null;
  const struckBanned = may('struck') || may('banned')
    ? createStruckBannedCard({ staff, setStatus, toast, onFind: findAccount, showStruck: may('struck'), showBanned: may('banned'), canUnban: may('unban') })
    : null;
  const messageWatch = createMessageWatch({ staff, setStatus, toast });
  /** The direct chat the character page shows, read while it is shown. */
  let directChat = null;
  const nowSeconds = () => Math.floor(now() / 1000);
  let opened = false;
  /** The character the page shows, or null while the list does. */
  let shownId = null;
  let trendDays = TREND_DAYS[1];

  const card = (title, besideTitle, ...body) =>
    h('section', { class: 'card' }, h('header', null, h('h2', { text: title }), ...besideTitle), h('div', { class: 'body' }, ...body));

  /**
   * A small form: its fields, then Confirm and Cancel. `send` gets the fields' values and answers whether the act was
   * done; the form closes when it was. @param {HTMLElement} slot @param {{ label: string, input: HTMLElement, read: () => any }[]} fields
   * @param {string} confirmWords @param {(values: Record<string, any>) => Promise<boolean>} send @param {HTMLElement[]} [before]
   */
  function openForm(slot, fields, confirmWords, send, before = []) {
    const confirm = h('button', { class: 'btn danger', type: 'submit' }, confirmWords);
    const form = h(
      'form',
      { class: 'actform' },
      ...before,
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
  const textField = (label, placeholder = '', most = 500) => {
    const input = h('input', { type: 'text', maxlength: String(most), placeholder });
    return { label, input, read: () => input.value.trim() };
  };
  const numberField = (label) => {
    const input = h('input', { type: 'number', min: '1', step: '1', inputmode: 'numeric' });
    return { label, input, read: () => Number(input.value) };
  };
  const choiceField = (label, choices, picked) => {
    const input = h('select', null, ...choices.map((choice) => h('option', { value: String(choice.key), selected: choice.key === picked }, choice.words)));
    return { label, input, read: () => input.value };
  };

  /** An act's answer: told on the bar, and the character read again when it was done. */
  async function acted(answer, doneWords) {
    if (!answer.ok) {
      setStatus(moderationRefusalWords(answer.error), true);
      return false;
    }
    setStatus(actedWords(doneWords, answer.data));
    toast(doneWords);
    if (shownId) await showCharacter(shownId, { quietly: true });
    return true;
  }

  // ═══ THE LIST ═══

  const searchBox = h('input', { type: 'search', placeholder: 'A character or account name', maxlength: '32' });
  const inactiveToggle = h('input', { type: 'checkbox', onchange: () => loadList() });
  const listRows = h('div', { class: 'items' });
  const moreButton = h('button', { class: 'btn', type: 'button', hidden: true, hint: 'Lists the next characters below these.', onclick: () => loadList(false) }, 'More');
  const searchButton = h('button', { class: 'btn', type: 'submit', hint: 'Lists every character with this name, in play or not, and every character of an account with this name.' }, 'Search');
  const searchForm = h('form', { class: 'lookup' }, searchBox, searchButton);
  searchForm.addEventListener('submit', (event) => {
    event.preventDefault();
    loadList();
  });
  const inPlayCount = h('span', { class: 'inplay', role: 'status' });
  const listCard = card('Characters', [inPlayCount, h('label', { class: 'dim' }, inactiveToggle, ' Show inactive characters'), searchForm], listRows, moreButton);
  let nextPage = null;
  // What the list shows: the search and the toggle as they were sent, not as a member is changing them. The poll
  // asks the same again, so it never runs a search the member has not sent.
  let listAsked = { query: '', inactive: false };
  /** Counts each fresh read of the list, so an answer to an older one is dropped. */
  let listAsk = 0;
  let listBusy = false;
  /** The pages shown. The poll draws the first page again only while it is the one shown, so More's pages stay. */
  let pagesShown = 0;
  /** The first page as drawn, so a poll that finds nothing new draws nothing. */
  let listPrint = '';
  let listTimer = 0;

  const listBody = () => ({
    inactive: listAsked.inactive,
    ...(listAsked.query ? { q: listAsked.query } : {}),
  });
  const listPrintOf = (data) => JSON.stringify([(data.characters ?? []).map((row) => [row.id, characterLine(row)]), data.next ?? null, data.searched === true]);
  const listLine = (row) => {
    const line = characterLine(row);
    return h('button', { class: 'item pick', type: 'button', onclick: () => showCharacter(row.id) }, h('b', { text: line.title }), h('span', { class: 'dim', text: line.facts }));
  };
  const showInPlay = (count) => {
    inPlayCount.textContent = inPlayWords(count);
  };

  /** Draws the list's first page from an answer. */
  function drawFirstPage(data) {
    const found = data.characters ?? [];
    const searched = data.searched === true;
    const empty = searched ? 'No character or account has that name.' : listAsked.inactive ? 'No other character matches.' : 'No character is in play right now.';
    fill(
      listRows,
      searched ? quiet('Every character the search names, in play or not.') : null,
      found.length ? null : quiet(empty),
      ...found.map(listLine),
    );
    listPrint = listPrintOf(data);
    pagesShown = 1;
    nextPage = data.next ?? null;
    moreButton.hidden = !nextPage;
  }

  /** Reads the list: its first page afresh (`reset`), or the next page below the ones shown. */
  async function loadList(reset = true) {
    const ask = reset ? ++listAsk : listAsk;
    if (reset) {
      listAsked = { query: searchBox.value.trim(), inactive: inactiveToggle.checked };
      nextPage = null;
      fill(listRows, quiet('Loading.'));
    }
    listBusy = true;
    const answer = await staff.call('/v1/staff/characters', { ...listBody(), ...(!reset && nextPage ? { from: nextPage } : {}) });
    if (ask !== listAsk) return;
    listBusy = false;
    if (!answer.ok) {
      if (reset) {
        // the next read that is answered draws the list over the refusal
        fill(listRows);
        listPrint = '';
        pagesShown = 1;
      }
      listRows.append(quiet(refusalWords(answer.error)));
      moreButton.hidden = true;
      return;
    }
    showInPlay(answer.data.inPlay);
    if (reset) {
      drawFirstPage(answer.data);
      return;
    }
    listRows.append(...(answer.data.characters ?? []).map(listLine));
    pagesShown += 1;
    nextPage = answer.data.next ?? null;
    moreButton.hidden = !nextPage;
  }

  /** The list read again as players come and go, sent as a poll so it never keeps an idle session alive. */
  async function pollList() {
    if (!opened || shownId || listBusy || !pagesShown) return;
    const ask = listAsk;
    const answer = await staff.call('/v1/staff/characters', { ...listBody(), poll: true });
    if (ask !== listAsk || shownId || listBusy || !answer.ok) return;
    showInPlay(answer.data.inPlay);
    if (pagesShown === 1 && listPrintOf(answer.data) !== listPrint) drawFirstPage(answer.data);
  }
  const startListPoll = () => {
    if (!listTimer) listTimer = setInterval(() => pollList(), listPollMs);
  };
  const stopListPoll = () => {
    clearInterval(listTimer);
    listTimer = 0;
  };

  // ═══ ONE CHARACTER ═══

  const detailView = h('div', { class: 'detail' });
  const tip = h('div', { class: 'tip', hidden: true });

  function stopDirectChat() {
    directChat?.stop();
    directChat = null;
  }

  /** Fills the tab under its notice and World chat, and puts the chat's reader back where they stood. */
  function show(...below) {
    fill(el, notice(), chat?.el ?? null, ...below);
    chat?.pin();
  }

  function showList() {
    shownId = null;
    stopDirectChat();
    show(listCard, watchlist?.el ?? null, struckBanned?.el ?? null);
    watchlist?.start();
    struckBanned?.load();
    startListPoll();
  }

  /** A door's answer, or a refusal never asked of the service where the member's grants do not open the door. */
  const callIf = (/** @type {string} */ grant, /** @type {string} */ path, body = {}) =>
    (may(grant) ? staff.call(path, body) : Promise.resolve({ ok: false, error: 'staff-grant' }));

  async function showCharacter(id, { quietly = false } = {}) {
    shownId = id;
    watchlist?.stop();
    stopListPoll();
    if (!quietly) show(h('p', { class: 'quiet', text: 'Reading the character.' }));
    const [record, items, trends, holds, watched] = await Promise.all([
      staff.call('/v1/staff/character', { id }),
      callIf('items', '/v1/staff/character/items', { id }),
      callIf('trends', '/v1/staff/character/trends', { id, days: trendDays }),
      callIf('trade-hold', '/v1/staff/character/holds', { id }),
      callIf('watchlist', '/v1/staff/watch'),
    ]);
    if (shownId !== id) return;
    if (!record.ok) {
      show(backButton(), quiet(refusalWords(record.error)));
      return;
    }
    const account = record.data.account;
    const watching = watched.ok && (watched.data.watch ?? []).some((row) => row.sub === account.id);
    // the direct chat stands while the player is online (a frozen player is held in the game), and keeps its lines
    // across a re-read of the page
    const online = account.online === true || record.data.standing?.frozenUntil > nowSeconds();
    if (!online || !may('direct-chat')) stopDirectChat();
    else if (!directChat || directChat.target !== account.id) {
      stopDirectChat();
      directChat = { target: account.id, ...createDirectChatCard({ staff, setStatus, target: account.id, name: account.name }) };
      directChat.start();
    }
    const notes = may('staff-notes') ? createNotesCard({ staff, setStatus, toast, target: account.id, canAdd: may('add-note') }) : null;
    notes?.load();
    fill(
      detailView,
      h('div', { class: 'head' }, backButton(), h('h2', { class: 'title', text: record.data.character.name })),
      directChat?.el ?? null,
      factsCard(record.data),
      may('trends') ? trendsCard(id, trends) : null,
      actionsCard(id, record.data, { watching }),
      may('trade-hold') ? tradeHoldsCard(id, record.data, holds) : null,
      notes?.el ?? null,
      may('items') ? itemsCard(id, items) : null,
      tip,
    );
    show(detailView);
  }

  const backButton = () => h('button', { class: 'btn', type: 'button', hint: 'Shows the character list again.', onclick: () => backToList() }, 'Back to characters');
  /** The list again, read at once: players came and went while the character was shown. */
  function backToList() {
    showList();
    pollList();
  }

  /** One fact of a card's list: its term, then its value. */
  const fact = (term, ...value) => [h('dt', { text: term }), h('dd', null, ...value)];

  /** The acts' buttons, each opening its form. @param {string[]} acts @param {Record<string, () => unknown>} forms */
  const actButtons = (acts, forms) =>
    acts.map((act) => h('button', { class: `btn${HEAVY_ACTS.has(act) ? ' danger' : ''}`, type: 'button', hint: ACT_HINTS[act], onclick: () => forms[act]() }, ACT_WORDS[act]));

  function factsCard(record) {
    const character = record.character;
    const levels = [character.claimedLevel != null ? `${character.claimedLevel} by its save` : null, character.trustedLevel != null ? `${character.trustedLevel} as the judge trusts` : null]
      .filter(Boolean).join(', ');
    // the basic record every member who reads the list sees: owner, last online, playing, location, level and created
    const basic = [
      ...fact('Owner', `${record.account.name}`, h('small', { text: ` ${record.account.id}` })),
      ...fact('Last online', record.account.online ? 'online now' : whenWords(record.account.lastOnline) || 'never'),
      ...fact('Playing', character.playing ? 'yes, in play now' : 'no'),
      ...fact('Location', locationWords(record.location, placeWords), record.location?.key ? h('small', { text: ` ${record.location.key}` }) : ''),
      ...fact('Level', levels || '-'),
      ...fact('Created', whenWords(character.createdAt) || '-'),
    ];
    if (!may('full-record') || record.limited) return card('Record', [], h('dl', { class: 'facts' }, ...basic));
    const standing = standingWords(record.standing, nowSeconds());
    return card(
      'Record',
      [],
      h(
        'dl',
        { class: 'facts' },
        ...basic,
        ...fact('Class and race', [character.className, character.race].filter(Boolean).join(', ') || '-'),
        ...fact('Last saved', whenWords(character.savedAt) || '-'),
        ...fact('Gold', record.gold ? `${wholeWords(record.gold.purse)} in the purse, ${wholeWords(record.gold.banks)} in banks` : 'no save to read'),
        ...fact('Wealth', `${wholeWords(character.wealth)} gold, as the judge counts it`),
        ...fact('Renown', `level ${record.renown.level}, ${wholeWords(record.renown.xp)} xp`),
        ...fact('Silver', `${wholeWords(record.silver.balance)}, the account's`),
        ...fact('Strikes', `${countWords(record.standing.strikes, 'strike')} on the account, ${countWords(character.lawStrikes ?? 0, 'law strike')} on the character`),
        ...fact('Standing', standing || 'in good standing'),
        ...fact('Trade', character.held ? holdWords(character.held) : 'free to trade'),
        ...(character.dead ? fact('Dead', whenWords(character.deadAt) || 'yes', character.deadWhy ? ` (${character.deadWhy})` : '') : []),
      ),
    );
  }

  function trendsCard(id, trends) {
    const dayButtons = TREND_DAYS.map((days) =>
      h('button', { class: 'btn', type: 'button', 'aria-pressed': String(days === trendDays), hint: `Shows the last ${countWords(days, 'day')}.`, onclick: () => { trendDays = days; showCharacter(id, { quietly: true }); } }, `${days} d`),
    );
    if (!trends.ok) return card('Trends', dayButtons, quiet(refusalWords(trends.error)));
    const window = { from: trends.data.from * 1000, to: now() };
    return card('Trends', [h('span', { class: 'spans' }, ...dayButtons)], h('div', { class: 'graphs' }, ...trendGraphs(trends.data).map((graph) => trendCard(graph, window))));
  }

  // ═══ TRADE HOLDS ═══

  /** Whether the character may trade, why not and what ends it, the hold laid or lifted, and the holds before it. The
   *  buttons read the record, so they stand where the holds' own read was refused. */
  function tradeHoldsCard(id, record, holds) {
    const slot = h('div');
    const name = record.character.name;
    const noteField = () => textField('Note', 'Why');
    const forms = {
      tradehold: () => openForm(slot, [noteField()], `Hold ${name} from trading`, async (values) => acted(await staff.call('/v1/staff/trade-hold', { id, note: values.Note || undefined }), `${name} is held from trading.`)),
      unhold: () => openForm(slot, [noteField()], `Lift ${name}'s trade hold`, async (values) => acted(await staff.call('/v1/staff/trade-unhold', { id, note: values.Note || undefined }), `${name} may trade again.`),
        [h('p', { class: 'dim', text: 'It also excuses what the server found, clears the law strikes and refills the allowance.' })]),
    };
    const buttons = actButtons(characterActs(record, nowSeconds(), { may }).filter((act) => HOLD_ACTS.has(act)), forms);
    const acts = [h('div', { class: 'acts' }, ...buttons), slot];
    if (!holds.ok) return card('Trade holds', [], quiet(refusalWords(holds.error)), ...acts);
    const history = holds.data.history.map((line) => {
      const words = holdHistoryLine(line);
      return h('div', { class: 'item' }, h('div', { class: 'line' }, h('b', { text: words.title }), h('span', { class: 'dim', text: words.facts })));
    });
    return card(
      'Trade holds',
      [],
      h('dl', { class: 'facts' }, ...holdFacts(holds.data, nowSeconds()).flatMap(([term, words]) => fact(term, words))),
      ...acts,
      h('h3', { text: `The last ${countWords(holds.data.historyDays, 'day')}` }),
      history.length ? h('div', { class: 'items' }, ...history) : quiet('No hold was laid or lifted.'),
      h('p', { class: 'dim', text: 'A hold that ends at a clean save leaves no line here.' }),
    );
  }

  // ═══ PIECES: Hold, Release, Revoke ═══

  function itemsCard(id, items) {
    if (!items.ok) return card('Items', [], quiet(refusalWords(items.error)));
    const { seq } = items.data;
    const rows = items.data.items.map((item) => {
      const slot = h('div');
      const hold = h('button', {
        class: 'btn', type: 'button', hint: 'Takes the piece from the character and keeps it, until Release gives it back.',
        onclick: () => {
          const note = textField('Note', 'Why it is held');
          openForm(slot, [note], `Hold ${item.name}`, async (values) =>
            acted(await staff.call('/v1/staff/item/hold', { id, at: [item.li, item.i], seq, note: values.Note }), `${item.name} is on hold.`),
          );
        },
      }, 'Hold');
      const revoke = h('button', { class: 'btn danger', type: 'button', hint: 'Removes the piece for good. You see what it is worth first.', onclick: () => revokeForm(id, item, seq, slot) }, 'Revoke');
      const facts = [item.where, item.slot != null ? 'equipped' : null, item.count > 1 ? `x${wholeWords(item.count)}` : null, `${wholeWords(item.worth)} gold`, item.locked ? 'marked a copy' : null]
        .filter(Boolean).join(' · ');
      const row = h('div', { class: 'item' }, h('div', { class: 'line' }, h('b', { text: item.name ?? 'A nameless piece' }), h('span', { class: 'dim', text: facts }), h('span', { class: 'acts' }, hold, revoke)), slot);
      row.addEventListener('pointermove', (event) => showTip(event, item));
      row.addEventListener('pointerleave', () => { tip.hidden = true; });
      return row;
    });
    const heldRows = items.data.held.map((held) => {
      const slot = h('div');
      const release = h('button', {
        class: 'btn', type: 'button', hint: 'Gives the held piece back to the character, unequipped.',
        onclick: () => {
          const note = textField('Note', 'Why it comes back');
          openForm(slot, [note], `Release ${held.name}`, async (values) =>
            acted(await staff.call('/v1/staff/item/release', { evidence: held.evidence, note: values.Note }), `${held.name} is back, unequipped.`),
          );
        },
      }, 'Release');
      return h('div', { class: 'item' }, h('div', { class: 'line' }, h('b', { text: held.name ?? 'A nameless piece' }), h('span', { class: 'dim', text: `held ${whenWords(held.at)} by ${held.by ?? '?'}: ${held.note}` }), h('span', { class: 'acts' }, release)), slot);
    });
    return card(
      `Items (${items.data.items.length})`,
      [items.data.playing ? h('span', { class: 'dim', text: 'In play now: an act ends their session.' }) : null],
      rows.length ? h('div', { class: 'items' }, ...rows) : quiet(items.data.saved ? 'The character owns no piece.' : 'No save to read.'),
      h('h3', { text: 'On hold' }),
      heldRows.length ? h('div', { class: 'items' }, ...heldRows) : quiet('No piece is on hold.'),
    );
  }

  function showTip(event, item) {
    const box = detailView.getBoundingClientRect();
    tip.replaceChildren(h('b', { text: item.name ?? 'A nameless piece' }), ...itemCardLines(item).map((line) => h('div', { text: line })));
    tip.hidden = false;
    tip.style.left = `${Math.min(event.clientX - box.left + 14, box.width - 270)}px`;
    tip.style.top = `${event.clientY - box.top + 12}px`;
  }

  async function revokeForm(id, item, seq, slot) {
    fill(slot, quiet('Reading the piece on the character.'));
    const look = await staff.call('/v1/staff/item/revoke', { id, at: [item.li, item.i] });
    if (!look.ok) {
      fill(slot, quiet(refusalWords(look.error)));
      return;
    }
    const warning = h('p', { class: 'warning', text: 'Revoke removes this piece from the player for good. It can never be put back.' });
    const seen = h('p', { class: 'dim', text: `${look.data.piece?.name ?? item.name}, worth ${wholeWords(look.data.worth)} gold${look.data.contested ? ', and the ledger contests it' : ''}.` });
    const note = textField('Note', 'Why it goes for good');
    // a copy mark of this character's own needs its trail written before the service takes the revoke
    const needsTrail = trailNeeded(look.data, id);
    const trail = choiceField('Trail found', TRAIL_FINDINGS, 'copier');
    openForm(slot, needsTrail ? [trail, note] : [note], 'Revoke for good', async (values) => {
      if (!values.Note) {
        setStatus(refusalWords('staff-note'), true);
        return false;
      }
      if (needsTrail) {
        const checked = await staff.call('/v1/staff/contested/trail', { uid: look.data.key, char: id, found: values['Trail found'], note: values.Note });
        if (!checked.ok) {
          setStatus(refusalWords(checked.error), true);
          return false;
        }
      }
      return acted(
        await staff.call('/v1/staff/item/revoke', { id, at: [item.li, item.i], seq: look.data.seq ?? seq, confirm: true, note: values.Note, ...(look.data.contested ? { trail: true } : {}) }),
        `${item.name} is gone for good.`,
      );
    }, needsTrail ? [warning, seen, h('p', { class: 'dim', text: 'The ledger marks this character with a copy of it. Say what its trail showed.' })] : [warning, seen]);
  }

  // ═══ ACTS ON THE CHARACTER AND ITS ACCOUNT ═══

  function actionsCard(id, record, { watching = false } = {}) {
    const slot = h('div');
    const target = record.account.id;
    const name = record.character.name;
    const reasonField = () => textField('Reason', 'What they did');
    const noteField = () => textField('Note', 'Why');
    const forms = {
      ban: () => openForm(slot, [choiceField('For', BAN_DAYS.map((days) => ({ key: days, words: days === 0 ? 'for good' : countWords(days, 'day') })), BAN_DAYS[0]), reasonField()], `Ban ${record.account.name}`,
        async (values) => acted(await staff.call('/v1/staff/ban', { target, click: clickId(randomBytes()), days: Number(values.For), reason: values.Reason || undefined }), `Banned ${record.account.name}.`)),
      unban: () => openForm(slot, [], `Unban ${record.account.name}`, async () => acted(await staff.call('/v1/staff/unban', { target }), `Unbanned ${record.account.name}.`)),
      mute: () => openForm(slot, [choiceField('For', MUTE_MINUTES.map((minutes) => ({ key: minutes, words: minuteWords(minutes) })), MUTE_MINUTES[1]), reasonField()], `Mute ${record.account.name}`,
        async (values) => acted(await staff.call('/v1/staff/mute', { target, click: clickId(randomBytes()), minutes: Number(values.For), reason: values.Reason || undefined }), `Muted ${record.account.name}.`)),
      unmute: () => openForm(slot, [reasonField()], `Lift the mute`,
        async (values) => acted(await staff.call('/v1/staff/mute', { target, click: clickId(randomBytes()), minutes: 0, reason: values.Reason || undefined }), 'The mute is lifted.')),
      freeze: () => openForm(slot, [choiceField('For', FREEZE_MINUTES.map((minutes) => ({ key: minutes, words: minuteWords(minutes) })), FREEZE_MINUTES[1]), reasonField()], `Freeze ${record.account.name}`,
        async (values) => acted(await staff.call('/v1/staff/freeze', { target, minutes: Number(values.For), reason: values.Reason }), `Froze ${record.account.name}.`)),
      unfreeze: () => openForm(slot, [], `Unfreeze ${record.account.name}`, async () => acted(await staff.call('/v1/staff/unfreeze', { target }), `Unfroze ${record.account.name}.`)),
      message: () => openForm(slot, [textField('Message', 'What they read on screen', MESSAGE_MAX)], 'Send', async (values) => {
        const answer = await staff.call('/v1/staff/message', { target, text: values.Message });
        if (answer.ok) messageWatch.watch(answer.data?.message?.id, target, record.account.name);
        return acted(answer, messageSentWords(answer.data));
      }),
      signout: () => openForm(slot, [], `Sign ${record.account.name} out everywhere`, async () => acted(await staff.call('/v1/staff/player/signout', { target }), `Signed ${record.account.name} out.`)),
      gold: () => openForm(slot, [numberField('Gold'), noteField()], `Remove gold from ${name}`, async (values) => {
        const answer = await staff.call('/v1/staff/character/gold', { id, amount: values.Gold, seq: record.character.seq, note: values.Note });
        return acted(answer, `Removed ${wholeWords(answer.data?.removed ?? values.Gold)} gold. The purse holds ${wholeWords(answer.data?.purse)}.`);
      }, [h('p', { class: 'dim', text: 'From the purse, never below nothing.' })]),
      silver: () => openForm(slot, [numberField('Silver'), noteField()], `Remove silver from ${record.account.name}`, async (values) => {
        const answer = await staff.call('/v1/staff/marks/remove', { target, amount: values.Silver, note: values.Note });
        return acted(answer, `Removed ${wholeWords(answer.data?.removed ?? values.Silver)} silver. The account holds ${wholeWords(answer.data?.balance)}.`);
      }, [h('p', { class: 'dim', text: "From the account's silver, never below nothing." })]),
      rename: () => {
        const kind = choiceField('Rename', RENAME_KINDS, 'character');
        const newName = textField('New name', '', RENAME_MAX);
        openForm(slot, [kind, newName], 'Rename', async (values) => {
          const asked = renameBody({ kind: values.Rename, to: values['New name'], accountId: target, characterId: id });
          if (asked.fault) {
            setStatus(asked.fault, true);
            return false;
          }
          const was = asked.body.char ? name : record.account.name;
          return acted(await staff.call('/v1/staff/player/rename', asked.body), `Renamed ${was} to ${asked.body.to}.`);
        }, [h('p', { class: 'dim', text: 'For a name that breaks the rules. Staff and title names cannot change here.' })]);
      },
      transfer: () => openForm(slot, [textField('To account', 'Account name or id', 64)], 'Look', async (values) => {
        if (!values['To account']) {
          setStatus(refusalWords('no-player'), true);
          return false;
        }
        const look = await staff.call('/v1/staff/character/transfer', { id, to: values['To account'] });
        if (!look.ok) {
          setStatus(moderationRefusalWords(look.error), true);
          return false;
        }
        transferForm(id, look.data, slot);
        return false;
      }, [h('p', { class: 'dim', text: 'Moves the character with its homes, goods and history. Silver stays with its account.' })]),
      aurum: () => openForm(slot, [numberField('Aurum')], 'Look', async (values) => {
        if (!aurumAmountOk(values.Aurum)) {
          setStatus(refusalWords('bad-amount'), true);
          return false;
        }
        const look = await staff.call('/v1/staff/aurum/give', { target, amount: values.Aurum });
        if (!look.ok) {
          setStatus(moderationRefusalWords(look.error), true);
          return false;
        }
        aurumForm(target, look.data, slot);
        return false;
      }, [h('p', { class: 'dim', text: `To ${record.account.name}'s account, shared by its characters. You confirm the amount next.` })]),
      watch: async () => acted(await staff.call('/v1/staff/watch/add', { target }), `${record.account.name} is on your watchlist.`),
      unwatch: async () => acted(await staff.call('/v1/staff/watch/remove', { target }), `${record.account.name} is off your watchlist.`),
    };
    const buttons = actButtons(characterActs(record, nowSeconds(), { watched: watching, may }).filter((act) => !HOLD_ACTS.has(act)), forms);
    if (!buttons.length) return null;
    return card('Actions', [h('span', { class: 'dim', text: 'Each one is checked by the service and written in the audit log.' })], h('div', { class: 'acts' }, ...buttons), slot);
  }

  /** A Transfer's second step: what the service said it would do, then Confirm with a note, or only why it cannot. */
  function transferForm(id, preview, slot) {
    const words = transferWords(preview);
    const said = [h('p', { text: words.summary }), h('p', { class: 'dim', text: words.room }), h('p', { class: 'dim', text: words.rows })];
    if (preview.character?.playing) said.push(h('p', { class: 'warning', text: 'In play now: the transfer ends their session.' }));
    if (preview.refusals?.length) {
      const reasons = preview.refusals.map((word) => h('p', { class: 'warning', text: moderationRefusalWords(word) }));
      fill(slot, ...said, ...reasons, h('button', { class: 'btn', type: 'button', hint: 'Closes this. Nothing moves.', onclick: () => fill(slot) }, 'Close'));
      return;
    }
    openForm(slot, [textField('Note', 'Why it moves')], `Transfer to ${preview.to.name}`, async (values) => {
      if (!values.Note) {
        setStatus(refusalWords('staff-note'), true);
        return false;
      }
      const answer = await staff.call('/v1/staff/character/transfer', { id, to: preview.to.id, seq: preview.character.seq, note: values.Note, confirm: true });
      return acted(answer, `${preview.character.name} now belongs to ${preview.to.name}.`);
    }, said);
  }

  /** Give Aurum's second step: the amount and the balances the service read, a warning, then Give with a note. */
  function aurumForm(target, preview, slot) {
    const words = aurumAskWords(preview);
    const name = preview.account?.name ?? 'The account';
    // one id for this question, so a press sent twice gives once
    const click = clickId(randomBytes());
    const said = [h('p', { text: words.ask }), h('p', { class: 'dim', text: words.balance }), h('p', { class: 'warning', role: 'alert', text: words.warning })];
    openForm(slot, [textField('Note', 'Why it is given')], `Give ${wholeWords(preview.amount)} Aurum`, async (values) => {
      if (!values.Note) {
        setStatus(refusalWords('staff-note'), true);
        return false;
      }
      const answer = await staff.call('/v1/staff/aurum/give', { target, amount: preview.amount, note: values.Note, click, confirm: true });
      const given = answer.data?.again
        ? `That gift was given already. ${name} holds ${wholeWords(answer.data?.balance)} Aurum.`
        : `Gave ${wholeWords(answer.data?.given)} Aurum to ${name}. It holds ${wholeWords(answer.data?.balance)} now.`;
      return acted(answer, given);
    }, said);
  }

  // ═══ THE TAB ═══

  function notice() {
    const who = staff.who();
    const signOut = h('button', {
      class: 'btn', type: 'button', hint: 'Ends your staff session. Every staff tab asks you to sign in again.',
      onclick: async () => {
        await staff.signOut();
        chat?.stop();
        stopListPoll();
        opened = false;
        fill(el, h('p', { class: 'gate-line', role: 'status', text: 'Signed out of staff. Open this tab again to sign back in.' }));
      },
    }, 'Sign out of staff');
    return h('div', { class: 'notice' }, h('span', { text: `Staff: ${who?.handle ?? '?'}, ${memberWords(who)}. Every act here is written in the staff audit log. ` }), signOut);
  }

  function shut(gate) {
    const line = gate === 'signin'
      ? signInLine(staff)
      : h('p', { class: 'gate-line', role: 'status', text: GATE_WORDS[gate] ?? GATE_WORDS.error });
    fill(el, line);
  }

  async function start() {
    if (opened) {
      chat?.start();
      if (shownId) directChat?.start();
      else {
        watchlist?.start();
        startListPoll();
        pollList();
      }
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
    chat?.start();
    await loadList();
  }

  /** The list view read again: its cards and the characters. */
  const refreshList = () => Promise.all([struckBanned?.load(), watchlist?.load(), loadList()]);

  return {
    el,
    start,
    refresh: () => (!opened ? start() : shownId ? showCharacter(shownId, { quietly: true }) : refreshList()),
    stop() {
      chat?.stop();
      watchlist?.stop();
      stopListPoll();
      stopDirectChat();
    },
  };
}
