// The Settlements tab: find a settlement anywhere in Tamriel by its name, then read its notice board's notes, the notes
// staff removed from it, and the market listings posted there, with the acts that moderate each. The Bay's towns come
// from MAPS.BSA in this browser; a town past the Bay is found once a player's game has opened its notice board. Every
// act goes through the tab's staff session (staffDoor.js), and the service checks and writes it in the audit log.
import { signInLine } from './signInGate.js';
import { h, fill } from './dom.js';
import { loadBayTowns } from './eventPlaces.js';
import { doorGate, GATE_WORDS, whenWords } from './actionsModel.js';
import {
  SEARCH_WAIT_MS, SEARCH_TEXT_MAX, MARKET_REASONS, MARKET_ACT_WORDS, NOTE_ACT_WORDS, settlementRefusalWords, placeOfBayTown,
  placesOfFindAnswer, mergePlaces, settlementMatches, suggestionWords, settlementBody, shownPlace, noteFacts, removedFacts,
  listingLine, marketActFault, marketActRequest, actDoneWords,
} from './settlementsModel.js';

const quiet = (words) => h('p', { class: 'quiet', text: words });

/**
 * @param {{
 *   staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void,
 *   toast?: (words: string, options?: { warn?: boolean }) => unknown, loadTowns?: () => Promise<any[]>,
 *   wait?: (done: () => void, ms: number) => unknown, stopWaiting?: (timer: any) => void,
 * }} deps `loadTowns` reads the Bay's towns (eventPlaces.js); `wait` and `stopWaiting` are the page's timer
 */
export function createSettlementsTab({
  staff, setStatus, toast = () => null, loadTowns = () => loadBayTowns(),
  wait = (done, ms) => setTimeout(done, ms), stopWaiting = (timer) => clearTimeout(timer),
}) {
  const el = h('div', { class: 'page settlements' }, quiet('Opening your staff session.'));
  let opened = false;
  /** The Bay's places from MAPS.BSA, and every place the service has answered, by map id. */
  let bayPlaces = [];
  const servicePlaces = new Map();
  /** The suggestions shown now, and the one the arrow keys picked. */
  let shownSuggestions = [];
  let activeIndex = -1;
  let searchTimer = null;
  /** Each search asked of the service counts up, so an answer to an older one is dropped. */
  let searchCount = 0;
  /** The place the page shows, or null. */
  let shownPlaceNow = null;

  const card = (title, besideTitle, ...body) =>
    h('section', { class: 'card' }, h('header', null, h('h2', { text: title }), ...besideTitle), h('div', { class: 'body' }, ...body));

  // ═══ THE SEARCH ═══

  const searchBox = h('input', {
    type: 'search', placeholder: 'A settlement name', maxlength: String(SEARCH_TEXT_MAX), autocomplete: 'off',
    role: 'combobox', 'aria-autocomplete': 'list', 'aria-expanded': 'false', 'aria-controls': 'settlement-suggestions', 'aria-label': 'Settlement',
  });
  const suggestionList = h('div', { class: 'suggestions', role: 'listbox', id: 'settlement-suggestions' });
  const townsLine = h('p', { class: 'dim', text: "Reading the Bay's towns." });
  const searchForm = h('form', { class: 'lookup' }, searchBox, h('button', { class: 'btn', type: 'submit', hint: 'Opens the settlement with this name.' }, 'Open'));
  const searchCard = card('Settlements', [searchForm], townsLine, suggestionList);
  const view = h('div', { class: 'detail' });

  const allPlaces = () => mergePlaces(bayPlaces, [...servicePlaces.values()]);

  function drawSuggestions() {
    shownSuggestions = settlementMatches(searchBox.value, allPlaces());
    if (activeIndex >= shownSuggestions.length) activeIndex = shownSuggestions.length - 1;
    searchBox.setAttribute('aria-expanded', String(shownSuggestions.length > 0));
    fill(
      suggestionList,
      ...shownSuggestions.map((place, index) =>
        h('button', {
          type: 'button', class: 'suggestion', role: 'option', 'aria-selected': String(index === activeIndex),
          onclick: () => pick(place),
        }, suggestionWords(place)),
      ),
    );
    if (searchBox.value.trim() && !shownSuggestions.length) suggestionList.append(quiet('No settlement found by that name yet.'));
  }

  /** The service asked for the places a name begins with, once typing pauses; an older search's answer is dropped. */
  function askService() {
    stopWaiting(searchTimer);
    const query = searchBox.value.trim();
    if (!query) return;
    searchTimer = wait(async () => {
      const asked = ++searchCount;
      const answer = await staff.call('/v1/staff/settlement/find', { q: query });
      if (asked !== searchCount) return;
      if (!answer.ok) {
        setStatus(settlementRefusalWords(answer.error), true);
        return;
      }
      for (const place of placesOfFindAnswer(answer.data)) servicePlaces.set(place.map, place);
      drawSuggestions();
    }, SEARCH_WAIT_MS);
  }

  searchBox.addEventListener('input', () => {
    activeIndex = -1;
    drawSuggestions();
    askService();
  });
  searchBox.addEventListener('keydown', (event) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      if (!shownSuggestions.length) return;
      const step = event.key === 'ArrowDown' ? 1 : -1;
      activeIndex = (activeIndex + step + shownSuggestions.length) % shownSuggestions.length;
      drawSuggestions();
    } else if (event.key === 'Escape') {
      fill(suggestionList);
      shownSuggestions = [];
      searchBox.setAttribute('aria-expanded', 'false');
    }
  });
  searchForm.addEventListener('submit', (event) => {
    event.preventDefault();
    const chosen = shownSuggestions[activeIndex] ?? settlementMatches(searchBox.value, allPlaces())[0];
    if (chosen) pick(chosen);
    else setStatus('No settlement found by that name yet.', true);
  });

  function pick(place) {
    searchBox.value = place.name;
    fill(suggestionList);
    shownSuggestions = [];
    activeIndex = -1;
    searchBox.setAttribute('aria-expanded', 'false');
    showSettlement(place);
  }

  async function readBayTowns() {
    let towns = [];
    try {
      towns = await loadTowns();
    } catch {
      towns = [];
    }
    bayPlaces = towns.filter((town) => Number.isSafeInteger(town?.mapId)).map(placeOfBayTown);
    townsLine.textContent = bayPlaces.length
      ? `${bayPlaces.length.toLocaleString('en-US')} Bay towns from MAPS.BSA. A town past the Bay is found once a player opens its board.`
      : "No MAPS.BSA here, so only towns a player has opened a board in are found. Use Set ARENA2 folder, at the top, for the Bay's towns.";
    if (searchBox.value.trim()) drawSuggestions();
  }

  // ═══ ONE SETTLEMENT ═══

  async function showSettlement(place, { quietly = false } = {}) {
    shownPlaceNow = place;
    if (!quietly) fill(view, quiet(`Reading ${place.name}.`));
    const answer = await staff.call('/v1/staff/settlement', settlementBody(place));
    if (shownPlaceNow !== place) return;
    if (!answer.ok) {
      fill(view, quiet(settlementRefusalWords(answer.error)));
      return;
    }
    const shown = shownPlace(place, answer.data);
    fill(
      view,
      placeCard(shown),
      notesCard(place, answer.data.notes),
      removedCard(answer.data.removed),
      marketCard(place, answer.data.listings),
    );
  }

  function placeCard(place) {
    const fact = (term, value) => [h('dt', { text: term }), h('dd', { text: value })];
    return card(
      place.name,
      [],
      h(
        'dl',
        { class: 'facts' },
        ...fact('Region', place.regionName || '-'),
        ...fact('Map pixel', Number.isInteger(place.px) && Number.isInteger(place.py) ? `${place.px}, ${place.py}` : 'not known'),
        ...fact('Map id', String(place.map)),
        ...(place.seenAt ? fact('Named by a game', whenWords(place.seenAt)) : []),
      ),
    );
  }

  /** An act's answer: said on the bar and in a toast, and the settlement read again when it was done. */
  async function acted(place, answer, doneWords) {
    if (!answer.ok) {
      setStatus(settlementRefusalWords(answer.error), true);
      return false;
    }
    setStatus(doneWords);
    toast(doneWords);
    if (shownPlaceNow === place) await showSettlement(place, { quietly: true });
    return true;
  }

  /** A confirm step in `slot`: what the act does, then the act's button and Cancel. */
  function confirmStep(slot, words, buttonWords, danger, send) {
    const confirm = h('button', { class: `btn${danger ? ' danger' : ''}`, type: 'button' }, buttonWords);
    confirm.addEventListener('click', async () => {
      confirm.disabled = true;
      if (await send()) fill(slot);
      else confirm.disabled = false;
    });
    fill(slot, h('div', { class: 'actform', role: 'alert' }, h('p', { text: words }), confirm, h('button', { class: 'btn', type: 'button', hint: 'Nothing is sent.', onclick: () => fill(slot) }, 'Cancel')));
    confirm.focus?.();
  }

  function notesCard(place, notes) {
    const list = Array.isArray(notes) ? notes : [];
    const rows = list.map((note) => {
      const slot = h('div');
      const subject = note.subject || 'A note with no subject';
      const moderate = (act) => async () =>
        acted(place, await staff.call('/v1/staff/board/moderate', { id: note.id, act }), actDoneWords(act === 'remove' ? 'note-remove' : 'note-restore', subject));
      const restore = note.hidden
        ? h('button', { class: 'btn', type: 'button', hint: NOTE_ACT_WORDS.restore, onclick: () => confirmStep(slot, NOTE_ACT_WORDS.restore, 'Restore note', false, moderate('restore')) }, 'Restore')
        : null;
      const remove = h('button', { class: 'btn danger', type: 'button', hint: NOTE_ACT_WORDS.remove, onclick: () => confirmStep(slot, NOTE_ACT_WORDS.remove, 'Remove note', true, moderate('remove')) }, 'Remove');
      return h(
        'div',
        { class: `item${note.hidden ? ' flagged' : ''}` },
        h('div', { class: 'line' }, h('b', { text: subject }), h('span', { class: 'dim', text: noteFacts(note, whenWords) }), h('span', { class: 'acts' }, restore, remove)),
        note.body ? h('p', { class: 'notebody', text: note.body }) : null,
        slot,
      );
    });
    return card(`Board notes (${list.length})`, [], rows.length ? h('div', { class: 'items' }, ...rows) : quiet('No note is on this board.'));
  }

  function removedCard(removed) {
    const list = Array.isArray(removed) ? removed : [];
    const rows = list.map((note) =>
      h(
        'div',
        { class: 'item' },
        h('div', { class: 'line' }, h('b', { text: note.subject || 'A note with no subject' }), h('span', { class: 'dim', text: removedFacts(note, whenWords) })),
        note.body ? h('p', { class: 'notebody', text: note.body }) : null,
      ),
    );
    return card(
      `Removed notes (${list.length})`,
      [h('span', { class: 'dim', text: 'The last 30 days.' })],
      rows.length ? h('div', { class: 'items' }, ...rows) : quiet('No note was removed from this board in the last 30 days.'),
    );
  }

  /** Pull or Remove's form: the reason, a note, then the act. */
  function marketForm(place, slot, listing, act) {
    const reason = h('select', null, h('option', { value: '' }, 'Pick a reason'), ...MARKET_REASONS.map((choice) => h('option', { value: choice.key }, choice.words)));
    const note = h('input', { type: 'text', maxlength: '500', placeholder: 'Why' });
    const confirm = h('button', { class: `btn${act === 'remove' ? ' danger' : ''}`, type: 'submit' }, act === 'pull' ? 'Pull listing' : 'Remove listing');
    const what = listingLine(listing, whenWords).title;
    const form = h(
      'form',
      { class: 'actform' },
      h('p', { text: MARKET_ACT_WORDS[act] }),
      h('label', null, 'Reason ', reason),
      h('label', null, 'Note ', note),
      confirm,
      h('button', { class: 'btn', type: 'button', hint: 'Closes this form. Nothing is sent.', onclick: () => fill(slot) }, 'Cancel'),
    );
    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      const fault = marketActFault(reason.value, note.value);
      if (fault) {
        setStatus(settlementRefusalWords(fault), true);
        return;
      }
      confirm.disabled = true;
      const request = marketActRequest(act, listing.id, reason.value, note.value);
      const done = await acted(place, await staff.call(request.path, request.body), actDoneWords(act === 'pull' ? 'market-pull' : 'market-remove', what));
      if (done) fill(slot);
      else confirm.disabled = false;
    });
    fill(slot, form);
    reason.focus?.();
  }

  function marketCard(place, listings) {
    const list = Array.isArray(listings) ? listings : [];
    const rows = list.map((listing) => {
      const slot = h('div');
      const line = listingLine(listing, whenWords);
      return h(
        'div',
        { class: 'item' },
        h(
          'div',
          { class: 'line' },
          h('b', { text: line.title }),
          h('span', { class: 'dim', text: line.facts }),
          h(
            'span',
            { class: 'acts' },
            h('button', { class: 'btn', type: 'button', hint: MARKET_ACT_WORDS.pull, onclick: () => marketForm(place, slot, listing, 'pull') }, 'Pull'),
            h('button', { class: 'btn danger', type: 'button', hint: MARKET_ACT_WORDS.remove, onclick: () => marketForm(place, slot, listing, 'remove') }, 'Remove'),
          ),
        ),
        slot,
      );
    });
    return card(
      `Market (${list.length})`,
      [h('span', { class: 'dim', text: 'Open listings and auctions posted at this board.' })],
      rows.length ? h('div', { class: 'items' }, ...rows) : quiet('Nothing is for sale at this board.'),
    );
  }

  // ═══ THE TAB ═══

  function shut(gate) {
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
    fill(el, searchCard, view);
    fill(view, quiet('Type a settlement name to read its board and market.'));
    searchBox.focus?.();
    await readBayTowns();
  }

  return {
    el,
    start,
    refresh: () => (!opened ? start() : shownPlaceNow ? showSettlement(shownPlaceNow, { quietly: true }) : readBayTowns()),
    stop() {
      stopWaiting(searchTimer);
      searchTimer = null;
    },
  };
}
