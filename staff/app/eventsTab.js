// The Events tab: the world's staff events and every other world event on the Tamriel map with their timers, an event's
// details (End and Call mini boss for a staff event), and the kinds an Admin can start, each with its options, a town to
// place it at (or a lane, for an Abyss Dungeon) and Start Event. Every act is the staff events route's, which the
// service opens to an Admin alone and writes in its audit log; the page only shows what the service answered.
import { signInLine } from './signInGate.js';
import { h, fill } from './dom.js';
import { createMap } from './mapView.js';
import { refusalWords, doorGate, whenWords, GATE_WORDS } from './actionsModel.js';
import { placeWords } from './worldFrame.js';
import { KIND_GROUPS } from './monsterKinds.js';
import { loadBayTowns, pastBayCities } from './eventPlaces.js';
import { createEventsMock } from './eventsMock.js';
import { worldRows, worldMarker, WORLD_KINDS, abyssLanes, abyssRegions, laneWords } from './worldEvents.js';
import {
  START_KINDS, FAMILIES, FORM_BOUNDS, STAFF_FORM_DEFAULTS, activeEvents, eventMarker, eventFacts, eventKindWords, eventTimer,
  topFighters, placeOfTown, placeOfSpot, townWords, townMatches, snapToTown, nearestTown, staffEventBody, staffEventFormFault,
  toyboxBody, toyboxFault, faultWords, monsterName, eventKindOf, BOSS_CONFIRM_WORDS, startConfirmWords,
} from './eventsModel.js';

/** How often the list is read again while the tab is shown, and how often the timers move, ms. */
const REFRESH_MS = 20_000;
const TICK_MS = 1000;

/**
 * @param {{ data?: any, staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>,
 *   setStatus: (words: string, warn?: boolean) => void, now?: () => number }} deps
 */
export function createEventsTab({ data = null, staff, setStatus, now = () => Date.now() }) {
  const el = h('div', { class: 'page events' }, h('p', { class: 'quiet', text: 'Opening your staff session.' }));
  let mock = null;
  /** A staff events request: the service's, or the tab's own made-up list on a page that shows made-up numbers. */
  const call = async (path, body = {}) => (mock ? (mock.answer(path, body) ?? { ok: false, error: 'not-found', status: 404 }) : staff.call(path, body));

  let opened = false;
  let rows = [];
  let selectedId = null;
  let towns = [];
  let place = null;
  let startKind = 'staff';
  let family = FAMILIES[0].key;
  const form = { ...STAFF_FORM_DEFAULTS, kinds: [...STAFF_FORM_DEFAULTS.kinds] };
  let refreshTimer = 0;
  let tickTimer = 0;
  /** The hub's world and the seats' battles, as the last read answered them. */
  let world = null;
  let seats = [];
  /** The kinds shown on the map and in the list: the staff events, and each world kind. */
  const STAFF_EVENTS_KIND = 'staffevents';
  const shownKinds = new Set([STAFF_EVENTS_KIND, ...WORLD_KINDS.map((kind) => kind.key)]);
  let abyssLane = null;
  let abyssRegion = -2;
  /** A world row's id as the tab keeps it, apart from the staff events' own ids. */
  const worldId = (row) => `w:${row.id}`;
  const shownWorldRows = (nowMs) => worldRows(world, seats, towns, nowMs).filter((row) => shownKinds.has(row.kind));
  const worldRowOf = (id) => worldRows(world, seats, towns, now()).find((item) => worldId(item) === id) ?? null;

  const map = createMap({
    onPick: (pick) => {
      if (pick.type === 'marker') select(pick.marker.id);
    },
    onPlace: (worldX, worldY) => placeAt(worldX, worldY),
  });

  // ═══ THE LIVE EVENTS: the map's markers, the list beside it, and the picked one's details ═══

  const liveCount = h('span', { class: 'dim' });
  const relayWord = h('span', { class: 'dim' });
  const liveList = h('div', { class: 'items' });
  const detail = h('div', { class: 'eventdetail' });
  /** The picked event's time, moved each second without drawing its details again (an open confirm stays open). */
  let detailTime = null;
  /** The picked event's data as last drawn: a timed read that changed nothing leaves its details as they are. */
  let drawnDetail = '';

  /** The markers and the list, with their timers as they stand now. */
  function renderMarkersAndList() {
    const nowMs = now();
    const active = shownKinds.has(STAFF_EVENTS_KIND) ? activeEvents(rows) : [];
    const others = shownWorldRows(nowMs);
    const markers = [...active.map((row) => eventMarker(row, nowMs)), ...others.map(worldMarker).filter(Boolean)];
    map.setMarkers(markers);
    map.setPicked(selectedId ? { type: 'marker', marker: markers.find((marker) => marker.id === selectedId) } : null);
    liveCount.textContent = `${active.length} staff ${active.length === 1 ? 'event' : 'events'}, ${others.length} other`;
    const staffRows = active.map((row) =>
      h(
        'button',
        { class: `item eventrow${row.id === selectedId ? ' picked' : ''}`, type: 'button', onclick: () => select(row.id) },
        h('b', { text: row.ev.nm || 'An unnamed place' }),
        h('span', { class: 'dim', text: ` ${eventKindWords(row.ev)}, ${eventTimer(row.ev, nowMs).words}` }),
      ),
    );
    const worldButtons = others.map((row) =>
      h(
        'button',
        { class: `item eventrow worldrow${worldId(row) === selectedId ? ' picked' : ''}`, type: 'button', onclick: () => select(worldId(row)) },
        h('i', { class: 'swatch', style: { background: WORLD_KINDS.find((kind) => kind.key === row.kind)?.colour ?? '' } }),
        h('b', { text: row.title }),
        h('span', { class: 'dim', text: ` ${row.timer.words}${Number.isFinite(row.x) ? '' : ' (no place on the map)'}` }),
      ),
    );
    fill(
      liveList,
      ...(staffRows.length || worldButtons.length ? [...staffRows, ...worldButtons] : [h('p', { class: 'quiet', text: 'No event is on the world now.' })]),
    );
  }

  function renderLive() {
    renderMarkersAndList();
    renderDetail();
  }

  /** Each second: the timers alone. */
  function tick() {
    renderMarkersAndList();
    const row = rows.find((item) => item.id === selectedId);
    if (row && detailTime) detailTime.textContent = eventTimer(row.ev, now()).words;
    const other = selectedId?.startsWith('w:') ? worldRowOf(selectedId) : null;
    if (other && detailTime) detailTime.textContent = other.timer.words;
  }

  function renderDetail() {
    if (selectedId?.startsWith('w:')) {
      renderWorldDetail();
      return;
    }
    const row = rows.find((item) => item.id === selectedId);
    drawnDetail = row ? JSON.stringify(row) : '';
    detailTime = null;
    if (!row) {
      fill(detail, h('p', { class: 'quiet', text: 'Click an event on the map or in the list to see it.' }));
      return;
    }
    const facts = eventFacts(row, now(), (seconds) => whenWords(seconds));
    const fighters = topFighters(row);
    const active = row.state === 'live' || row.state === 'starting';
    const confirmSlot = h('div');
    const acts = [];
    if (row.state === 'live' && eventKindOf(row.ev) === 'staff')
      acts.push(h('button', { class: 'btn', type: 'button', hint: 'Calls a mini boss into this event. You confirm first.', onclick: () => fill(confirmSlot, confirmRow(confirmSlot, BOSS_CONFIRM_WORDS, 'Call mini boss', () => act('boss', row))) }, 'Call mini boss'));
    if (active)
      acts.push(
        h('button', {
          class: 'btn danger', type: 'button', hint: 'Ends this event for every player. You confirm first.',
          onclick: () => fill(confirmSlot, confirmRow(confirmSlot, 'End this event for every player now?', 'End event', () => act('end', row))),
        }, 'End event'),
      );
    fill(
      detail,
      h('h3', { text: row.ev.nm || 'An unnamed place' }),
      h(
        'dl',
        { class: 'facts' },
        ...facts.flatMap(([label, value]) => {
          const cell = h('dd', { text: value });
          if (label === 'Time') detailTime = cell;
          return [h('dt', { text: label }), cell];
        }),
      ),
      fighters.length
        ? h('div', null, h('h3', { text: 'Top fighters' }), h('ol', { class: 'history' }, ...fighters.map(([name, kills]) => h('li', { text: `${name}, ${kills} kills` }))))
        : null,
      acts.length ? h('div', { class: 'acts' }, ...acts) : null,
      confirmSlot,
    );
  }

  /** A world event's details: what it is, where, its time, and the facts the hub gave. Staff end none of these. */
  function renderWorldDetail() {
    const row = worldRowOf(selectedId);
    drawnDetail = row ? JSON.stringify(row) : '';
    detailTime = null;
    if (!row) {
      fill(detail, h('p', { class: 'quiet', text: 'That event is over.' }));
      return;
    }
    const timeCell = h('dd', { text: row.timer.words });
    detailTime = timeCell;
    fill(
      detail,
      h('h3', { text: row.title }),
      h(
        'dl',
        { class: 'facts' },
        h('dt', { text: 'Kind' }),
        h('dd', { text: row.kindWords }),
        h('dt', { text: 'Where' }),
        h('dd', { text: row.where }),
        h('dt', { text: 'Time' }),
        timeCell,
        ...row.facts.flatMap(([label, value]) => [h('dt', { text: label }), h('dd', { text: value })]),
      ),
      h('p', { class: 'dim', text: 'The game runs this event on its own clock. Staff can watch it here, not end it.' }),
    );
  }

  function select(id) {
    selectedId = id;
    if (id?.startsWith('w:')) {
      const other = worldRowOf(id);
      if (other && Number.isFinite(other.x)) map.focusOn(other.x, other.y);
    } else {
      const row = rows.find((item) => item.id === id);
      if (row) map.focusOn(row.ev.px, row.ev.py);
    }
    renderLive();
  }

  /** End an event, or call its mini boss, and read the list again. @param {'end'|'boss'} op @param {any} row */
  /**
   * A second step every player-facing act asks for: what it does, the act's own button, and Cancel. Either empties the
   * slot. @param {HTMLElement} slot @param {string} words @param {string} yesWords @param {() => void} onYes
   */
  function confirmRow(slot, words, yesWords, onYes) {
    return h(
      'div',
      { class: 'actform', role: 'alert' },
      h('span', { text: words }),
      h('button', { class: 'btn danger', type: 'button', onclick: () => { fill(slot); onYes(); } }, yesWords),
      h('button', { class: 'btn', type: 'button', hint: 'Nothing is sent.', onclick: () => fill(slot) }, 'Cancel'),
    );
  }

  async function act(op, row) {
    const answer = await call('/v1/staff/event', { op, id: row.id });
    if (!answer.ok) {
      setStatus(refusalWords(answer.error), true);
      return;
    }
    setStatus(op === 'end' ? `Ended the event at ${row.ev.nm}.` : `Called a mini boss at ${row.ev.nm}.`);
    await load();
  }

  /** The events, read again. `poll` keeps a timed read from counting as the member being there. */
  async function load({ poll = false } = {}) {
    const answer = await call('/v1/staff/events', poll ? { poll: true } : {});
    if (!answer.ok) {
      setStatus(refusalWords(answer.error), true);
      return;
    }
    rows = Array.isArray(answer.data?.events) ? answer.data.events : [];
    world = answer.data?.world ?? null;
    seats = Array.isArray(answer.data?.seats) ? answer.data.seats : [];
    relayWord.textContent = answer.data?.relay === false ? 'The relay did not answer: the states may be old.' : '';
    const picked = selectedId?.startsWith('w:') ? worldRowOf(selectedId) : rows.find((item) => item.id === selectedId);
    if (poll && (picked ? JSON.stringify(picked) : '') === drawnDetail) tick();
    else renderLive();
    if (startKind === 'abyss' && !poll) renderOptions();
  }

  // ═══ START AN EVENT: the kind, its options, its place, and Start Event ═══

  const kindButtons = new Map();
  const about = h('p', { class: 'dim' });
  const options = h('div', { class: 'eventoptions' });
  const locationInput = h('input', { type: 'text', placeholder: 'Type a town, or click the map', maxlength: '48', autocomplete: 'off', 'aria-label': 'Location' });
  const suggestions = h('div', { class: 'suggestions', role: 'listbox' });
  const placeLine = h('p', { class: 'placeline' });
  const faultLine = h('p', { class: 'fault', role: 'status' });
  const startButton = h('button', { class: 'btn start', type: 'button', hint: 'Shows the event and its place. You confirm before it starts.', onclick: () => askStart() }, 'Start Event');
  const startConfirm = h('div');
  const locationField = h('div', { class: 'field wide location' }, h('span', { text: 'Location' }), locationInput, suggestions);

  const numberField = (label, value, [least, most], onChange) => {
    const input = h('input', { type: 'number', min: String(least), max: String(most), step: '1', value: String(value) });
    input.addEventListener('input', () => {
      onChange(Number.isFinite(input.valueAsNumber) ? Math.trunc(input.valueAsNumber) : NaN);
      check();
    });
    return h('label', { class: 'field' }, h('span', { text: label }), input);
  };
  const kindSelect = (picked) =>
    h(
      'select',
      null,
      ...KIND_GROUPS.map((group) =>
        h('optgroup', { label: group.group }, ...group.kinds.map(([kind, name]) => h('option', { value: String(kind), selected: kind === picked }, name))),
      ),
    );

  function renderOptions() {
    for (const [key, button] of kindButtons) button.setAttribute('aria-pressed', String(key === startKind));
    about.textContent = START_KINDS.find((kind) => kind.key === startKind)?.about ?? '';
    locationField.hidden = startKind === 'abyss';
    placeLine.hidden = startKind === 'abyss';
    if (startKind === 'abyss') {
      const lanes = abyssLanes(world);
      if (abyssLane == null || !lanes.some((choice) => choice.lane === abyssLane)) abyssLane = lanes.find((choice) => !choice.standing)?.lane ?? lanes[0]?.lane ?? null;
      const laneSelect = h('select', null, ...lanes.map((choice) => h('option', { value: String(choice.lane), selected: choice.lane === abyssLane }, `${choice.words}${choice.standing ? ' (one stands)' : ''}`)));
      const regionSelect = h('select', null, ...(abyssLane == null ? [] : abyssRegions(abyssLane)).map((choice) => h('option', { value: String(choice.key), selected: choice.key === abyssRegion }, choice.words)));
      laneSelect.addEventListener('change', () => {
        abyssLane = Number(laneSelect.value);
        abyssRegion = -2;
        renderOptions();
      });
      regionSelect.addEventListener('change', () => {
        abyssRegion = Number(regionSelect.value);
        check();
      });
      fill(
        options,
        lanes.length
          ? h('label', { class: 'field wide' }, h('span', { text: 'Lane' }), laneSelect)
          : h('p', { class: 'quiet', text: 'The relay did not say its lanes. Refresh in a moment.' }),
        lanes.length ? h('label', { class: 'field wide' }, h('span', { text: 'Where it rises' }), regionSelect) : null,
      );
    } else if (startKind === 'dragon') {
      fill(options, h('p', { class: 'quiet', text: 'A dragon attack has no options.' }));
    } else if (startKind === 'invasion') {
      const select = h('select', null, ...FAMILIES.map((choice) => h('option', { value: choice.key, selected: choice.key === family }, choice.words)));
      select.addEventListener('change', () => {
        family = select.value;
        check();
      });
      fill(options, h('label', { class: 'field' }, h('span', { text: 'Monster family' }), select));
    } else {
      const chips = h('div', { class: 'chips' });
      const drawChips = () =>
        fill(
          chips,
          ...form.kinds.map((kind) =>
            h('span', { class: 'chip' }, monsterName(kind), h('button', { type: 'button', 'aria-label': `Take out ${monsterName(kind)}`, onclick: () => {
              form.kinds = form.kinds.filter((chosen) => chosen !== kind);
              drawChips();
              check();
            } }, '×')),
          ),
        );
      drawChips();
      const addSelect = kindSelect(form.kinds[0]);
      const addButton = h('button', { class: 'btn', type: 'button', hint: 'Adds this kind of monster to the event.', onclick: () => {
        const kind = Number(addSelect.value);
        if (!form.kinds.includes(kind) && form.kinds.length < FORM_BOUNDS.kindsMost) form.kinds = [...form.kinds, kind];
        drawChips();
        check();
      } }, 'Add');
      const bossSelect = kindSelect(form.boss);
      bossSelect.addEventListener('change', () => {
        form.boss = Number(bossSelect.value);
        check();
      });
      const endsOnBoss = h('input', { type: 'checkbox', checked: form.endsOnBoss });
      endsOnBoss.addEventListener('change', () => {
        form.endsOnBoss = endsOnBoss.checked;
        check();
      });
      fill(
        options,
        h('div', { class: 'field wide' }, h('span', { text: `Monster kinds (up to ${FORM_BOUNDS.kindsMost})` }), chips, h('div', { class: 'acts' }, addSelect, addButton)),
        numberField('Total monsters', form.total, FORM_BOUNDS.total, (value) => (form.total = value)),
        numberField('Kill meter', form.meter, FORM_BOUNDS.meter, (value) => (form.meter = value)),
        h('label', { class: 'field wide' }, h('span', { text: 'Mini boss' }), bossSelect),
        numberField('Boss size %', form.size, FORM_BOUNDS.size, (value) => (form.size = value)),
        numberField('Boss health, times its kind', form.healthTimes, FORM_BOUNDS.healthTimes, (value) => (form.healthTimes = value)),
        numberField('Or exact boss health (0 for none)', form.healthExact, FORM_BOUNDS.healthExact, (value) => (form.healthExact = value)),
        numberField('Minutes (0 runs until ended)', form.minutes, FORM_BOUNDS.minutes, (value) => (form.minutes = value)),
        h('label', { class: 'field check' }, endsOnBoss, h('span', { text: 'It ends when the mini boss falls' })),
      );
    }
    check();
  }

  /** The place's words, and the warning a bare spot carries. */
  function renderPlace() {
    if (!place) {
      placeLine.textContent = '';
      map.setPending(null);
      return;
    }
    const words = place.past
      ? `${place.nm} is past the Bay. Its town is the game's own, so the event stands at a bare spot near it. A player must stand on that exact pixel for it to run.`
      : place.area
        ? `A bare spot at ${place.px}, ${place.py} (${place.nm}). A player must stand on this exact pixel for the event to run.`
        : `${place.nm}: the event covers the whole town.`;
    placeLine.textContent = words;
    placeLine.classList.toggle('warn', place.area);
    map.setPending({ x: place.px, y: place.py, label: place.nm });
  }

  /** The current form's first fault, shown, and Start Event let only when there is none. A change asks again. */
  function check() {
    fill(startConfirm);
    if (startKind === 'abyss') {
      const lane = abyssLanes(world).find((choice) => choice.lane === abyssLane);
      faultLine.textContent = !lane ? 'Pick a lane.' : lane.standing ? 'An Abyss Dungeon stands on that lane already.' : '';
      startButton.disabled = !lane || lane.standing;
      return;
    }
    const fault = startKind === 'staff' ? staffEventFormFault(form, place, now()) : toyboxFault(startKind, family, place);
    faultLine.textContent = faultWords(fault);
    startButton.disabled = !!fault;
  }

  function choosePlace(next) {
    place = next;
    locationInput.value = next ? next.nm : '';
    fill(suggestions);
    renderPlace();
    check();
  }

  /** A map click: the nearest town within reach, or a bare spot with the warning. */
  function placeAt(worldX, worldY) {
    if (!opened) return;
    const snapped = snapToTown(worldX, worldY, towns);
    if (snapped) choosePlace(placeOfTown(snapped.town));
    else choosePlace(placeOfSpot(worldX, worldY, placeWords(worldX, worldY), nearestTown(worldX, worldY, towns)?.region ?? 0));
  }

  locationInput.addEventListener('input', () => {
    const found = townMatches(locationInput.value, towns);
    fill(
      suggestions,
      ...found.map((town) =>
        h('button', { type: 'button', class: 'suggestion', role: 'option', onclick: () => {
          choosePlace(placeOfTown(town));
          map.focusOn(town.px, town.py);
        } }, townWords(town)),
      ),
    );
  });
  locationInput.addEventListener('keydown', (event) => {
    if (event.key !== 'Enter') return;
    event.preventDefault();
    const first = townMatches(locationInput.value, towns)[0];
    if (first) {
      choosePlace(placeOfTown(first));
      map.focusOn(first.px, first.py);
    }
  });

  /** Start Event says what it starts and where, and starts it only on the second press. */
  function askStart() {
    check();
    if (startButton.disabled) return;
    fill(startConfirm, confirmRow(startConfirm, startConfirmWords(startKind, place, laneWords(abyssLane)), 'Start', () => startEvent()));
  }

  async function startEvent() {
    check();
    if (startButton.disabled) return;
    startButton.disabled = true;
    if (startKind === 'abyss') {
      const raised = await call('/v1/staff/event', { op: 'abyss', lane: abyssLane, region: abyssRegion });
      if (!raised.ok) {
        setStatus(refusalWords(raised.error), true);
        check();
        return;
      }
      setStatus(`An Abyss Dungeon rises in ${laneWords(abyssLane)}.`);
      world = raised.data?.world ?? world;
      await load();
      return;
    }
    const body = startKind === 'staff' ? staffEventBody(form, place) : toyboxBody(startKind, family, place);
    const answer = await call('/v1/staff/event', body);
    if (!answer.ok) {
      setStatus(refusalWords(answer.error), true);
      check();
      return;
    }
    const startedWords = START_KINDS.find((kind) => kind.key === startKind)?.words ?? 'The event';
    setStatus(`${startedWords} started at ${place.nm}.`);
    selectedId = answer.data?.event?.id ?? null;
    choosePlace(null);
    await load();
  }

  const startCard = h(
    'aside',
    { class: 'card startcard' },
    h('header', null, h('h2', { text: 'Start an event' })),
    h(
      'div',
      { class: 'body' },
      h('div', { class: 'acts kindlist' }, ...START_KINDS.map((kind) => {
        const button = h('button', { class: 'btn', type: 'button', onclick: () => {
          startKind = kind.key;
          renderOptions();
        } }, kind.words);
        kindButtons.set(kind.key, button);
        return button;
      })),
      about,
      options,
      locationField,
      placeLine,
      faultLine,
      startButton,
      startConfirm,
    ),
  );

  const filterBox = (key, words, colour) => {
    const box = h('input', { type: 'checkbox', checked: shownKinds.has(key) });
    box.addEventListener('change', () => {
      if (box.checked) shownKinds.add(key);
      else shownKinds.delete(key);
      renderLive();
    });
    return h('label', { class: 'filter' }, box, h('i', { class: 'swatch', style: { background: colour } }), words);
  };
  const filters = h(
    'div',
    { class: 'filters', role: 'group', 'aria-label': 'Kinds of event shown' },
    filterBox(STAFF_EVENTS_KIND, 'Staff events', '#e8c547'),
    ...WORLD_KINDS.map((kind) => filterBox(kind.key, kind.words, kind.colour)),
  );

  function shut(gate) {
    const line =
      gate === 'signin'
        ? signInLine(staff)
        : h('p', { class: 'gate-line', role: 'status', text: GATE_WORDS[gate] ?? GATE_WORDS.error });
    fill(el, line);
  }

  function startTimers() {
    stopTimers();
    tickTimer = setInterval(tick, TICK_MS);
    refreshTimer = setInterval(() => load({ poll: true }), REFRESH_MS);
  }
  function stopTimers() {
    clearInterval(tickTimer);
    clearInterval(refreshTimer);
  }

  async function start() {
    if (opened) {
      startTimers();
      return;
    }
    const door = await staff.open();
    const gate = doorGate(door);
    if (gate !== 'open') {
      shut(gate);
      return;
    }
    opened = true;
    mock = data?.mock?.() ? createEventsMock(now) : null;
    fill(
      el,
      h('div', { class: 'notice' }, h('span', { text: `Staff: ${door.data.handle}. Starting and ending events is for an Admin, and each act is written in the staff audit log.` })),
      h(
        'div',
        { class: 'eventsgrid' },
        h(
          'section',
          { class: 'card eventsmapcard' },
          h('header', null, h('h2', { text: 'Events on the world' }), liveCount, relayWord),
          filters,
          map.el,
          h('div', { class: 'body eventsbelow' }, h('div', { class: 'liveevents' }, liveList), detail),
        ),
        startCard,
      ),
    );
    renderOptions();
    renderPlace();
    towns = [...(await loadBayTowns()), ...pastBayCities()];
    if (!towns.some((town) => !town.past)) setStatus('The Bay\'s towns come from the game. Use Set ARENA2 folder, at the top, to search them.', true);
    await load();
    startTimers();
  }

  return { el, start, stop: stopTimers, refresh: () => (opened ? load() : start()) };
}
