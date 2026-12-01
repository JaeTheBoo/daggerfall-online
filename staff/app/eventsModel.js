// The Events tab's view models: an event's timer, its facts and its marker, the start form's body and its first fault,
// the town search and the map click's snap. Pure: nothing here touches the document, the network or the clock. The
// form is checked with the event law the service checks it with (staffEventLaw.js), so a refusal is seen before sending.
import {
  staffEventFault,
  staffEventGo,
  STAFF_EVENT_TOTAL_MIN,
  STAFF_EVENT_TOTAL_MAX,
  STAFF_EVENT_METER_MIN,
  STAFF_EVENT_METER_MAX,
  STAFF_EVENT_KINDS_MAX,
  STAFF_BOSS_SIZE_MIN,
  STAFF_BOSS_SIZE_MAX,
  STAFF_BOSS_SIZE_DEFAULT,
  STAFF_BOSS_HEALTH_MIN,
  STAFF_BOSS_HEALTH_MAX,
  STAFF_BOSS_HEALTH_DEFAULT,
  STAFF_BOSS_HP_MAX,
  STAFF_EVENT_LONGEST_MS,
  STAFF_EVENT_AREA,
  TB_INVASION,
  TB_DRAGON,
} from '../../src/net/staffEvent/staffEventLaw.js';
import { familyOfEvent, invasionWaveOf } from '../../src/net/staffEvent/toyboxEvent.js';
import { INVASION_FAMILIES, INVASION_WAVES } from '../../src/systems/toybox/toyboxLaw.js';
import { KIND_NAME } from './monsterKinds.js';

/** The kinds of event an Admin may start here, in the list's order. */
export const START_KINDS = Object.freeze([
  { key: 'staff', words: 'Staff event', about: 'Packs of monsters you choose, a kill meter and a mini boss.' },
  { key: 'invasion', words: 'Invasion', about: 'Ten waves of one monster family, then their lord. It begins ten minutes after it is started.' },
  { key: 'dragon', words: 'Dragon Attack', about: 'The Dwarven Dragon comes down on a town. It begins ten minutes after it is started.' },
  { key: 'abyss', words: 'Abyss Dungeon', about: 'A Hollow rises now on a lane where none stands. Players must find it.' },
]);
/** The invasion families, as the toybox offers them. */
export const FAMILIES = INVASION_FAMILIES.map((family) => ({ key: family.id, words: family.label }));

/** Each kind's colour on the map. */
export const EVENT_COLOURS = Object.freeze({ staff: '#e8c547', invasion: '#f0603a', dragon: '#b98cf0' });

/** The form's bounds, the event law's own. */
export const FORM_BOUNDS = Object.freeze({
  kindsMost: STAFF_EVENT_KINDS_MAX,
  total: [STAFF_EVENT_TOTAL_MIN, STAFF_EVENT_TOTAL_MAX],
  meter: [STAFF_EVENT_METER_MIN, STAFF_EVENT_METER_MAX],
  size: [STAFF_BOSS_SIZE_MIN, STAFF_BOSS_SIZE_MAX],
  healthTimes: [STAFF_BOSS_HEALTH_MIN, STAFF_BOSS_HEALTH_MAX],
  healthExact: [0, STAFF_BOSS_HP_MAX],
  minutes: [0, STAFF_EVENT_LONGEST_MS / 60000],
});

/** A new staff event's form: Orcs, thirty of them, a meter of twelve, an Orc Warlord at twice its size, an hour. */
export const STAFF_FORM_DEFAULTS = Object.freeze({
  kinds: Object.freeze([7, 12, 21]),
  total: 30,
  meter: 12,
  boss: 24,
  size: STAFF_BOSS_SIZE_DEFAULT,
  healthTimes: STAFF_BOSS_HEALTH_DEFAULT,
  healthExact: 0,
  endsOnBoss: true,
  minutes: 60,
});

/** How near a town a map click must fall to stand at that town, in map pixels. */
export const SNAP_PIXELS = 12;

/** The kind of a staged event: `staff`, `invasion` or `dragon`. @param {any} ev */
export const eventKindOf = (ev) => (ev?.tb === TB_INVASION ? 'invasion' : ev?.tb === TB_DRAGON ? 'dragon' : 'staff');

/** An event's kind in words, an invasion with its family. @param {any} ev */
export function eventKindWords(ev) {
  const kind = eventKindOf(ev);
  if (kind === 'invasion') return `Invasion: ${familyOfEvent(ev)?.label ?? 'unknown family'}`;
  return kind === 'dragon' ? 'Dragon Attack' : 'Staff event';
}

/** A span of time in few words: `1 h 05 min`, `4 min 12 s`, `45 s`. @param {number} milliseconds */
export function durationWords(milliseconds) {
  const seconds = Math.max(0, Math.round(milliseconds / 1000));
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const rest = seconds % 60;
  if (hours) return `${hours} h ${String(minutes).padStart(2, '0')} min`;
  if (minutes) return `${minutes} min ${String(rest).padStart(2, '0')} s`;
  return `${rest} s`;
}

/**
 * Where an event stands in its time at `nowMs`: `waiting` (a toybox event before it begins), `running` (with an end),
 * `endless` (it runs until ended) or `over` (its clock ran out), with the milliseconds that count and their words.
 * @param {any} ev @param {number} nowMs
 */
export function eventTimer(ev, nowMs) {
  const begins = staffEventGo(ev);
  if (nowMs < begins) return { phase: 'waiting', milliseconds: begins - nowMs, words: `begins in ${durationWords(begins - nowMs)}` };
  if (!(ev.ue > 0)) return { phase: 'endless', milliseconds: 0, words: 'runs until an Admin ends it' };
  const left = ev.ue - nowMs;
  if (left <= 0) return { phase: 'over', milliseconds: 0, words: 'its time is up' };
  return { phase: 'running', milliseconds: left, words: `${durationWords(left)} left` };
}

/** The rows still on the world: live, or starting. @param {any[]} rows */
export const activeEvents = (rows) => (rows ?? []).filter((row) => row?.state === 'live' || row?.state === 'starting');

/** An event's marker on the map. @param {any} row @param {number} nowMs */
export function eventMarker(row, nowMs) {
  const kind = eventKindOf(row.ev);
  return {
    id: row.id,
    x: row.ev.px,
    y: row.ev.py,
    label: row.ev.nm || 'An unnamed place',
    colour: EVENT_COLOURS[kind],
    live: row.state === 'live',
    tip: [eventKindWords(row.ev), eventTimer(row.ev, nowMs).words],
  };
}

/** The mini boss's state in words. */
const BOSS_WORDS = Object.freeze({ none: 'not called yet', due: 'called, on its way', up: 'up and fighting', fallen: 'fallen' });

/** A monster kind's name, or its number where the page does not know it. @param {number} kind */
export const monsterName = (kind) => KIND_NAME.get(kind) ?? `Kind ${kind}`;

/**
 * An event's facts, as `[label, value]` rows, for its details. `whenWords` names a time in seconds.
 * @param {any} row @param {number} nowMs @param {(seconds: number) => string} whenWords
 */
export function eventFacts(row, nowMs, whenWords) {
  const ev = row.ev;
  const kind = eventKindOf(ev);
  const facts = [
    ['Kind', eventKindWords(ev)],
    ['Place', `${ev.nm || 'An unnamed place'}${ev.loc === STAFF_EVENT_AREA ? ' (a bare spot: a player must stand on this pixel)' : ''}`],
    ['State', row.state],
    ['Time', eventTimer(ev, nowMs).words],
    ['Kills', `${row.kills ?? 0} of ${ev.m}`],
  ];
  if (kind === 'invasion') facts.push(['Wave', `${Math.min(INVASION_WAVES, invasionWaveOf(row.kills ?? 0) + 1)} of ${INVASION_WAVES}`]);
  if (kind === 'staff') {
    facts.push(['Monsters', `${ev.n} of ${ev.mt.map(monsterName).join(', ')}`]);
    facts.push(['Mini boss', `${monsterName(ev.b)}, ${ev.bs}% size, ${ev.hp ? `${ev.hp} health` : `${ev.bh} times its health`}`]);
    facts.push(['Ends when the boss falls', ev.eb ? 'yes' : 'no']);
  }
  facts.push(['Boss', BOSS_WORDS[row.boss] ?? row.boss ?? 'not called yet']);
  facts.push(['Fighting now', String(row.fighters ?? 0)]);
  facts.push(['Started by', row.staff?.name ?? ev.by ?? 'unknown']);
  facts.push(['Started', whenWords(row.at)]);
  return facts;
}

/** The top fighters, `[name, kills]`, best first. @param {any} row */
export const topFighters = (row) => (Array.isArray(row?.top) ? row.top.map(([name, kills]) => [String(name), Number(kills) || 0]) : []);

/**
 * A place an event can stand at, from a town of the places list: a Bay town as itself, a city past the Bay as a bare
 * spot at its pixel. @param {any} town
 */
export function placeOfTown(town) {
  const area = town.loc === STAFF_EVENT_AREA || !!town.past;
  return { rg: town.region, loc: area ? STAFF_EVENT_AREA : town.loc, px: town.px, py: town.py, nm: town.name, ct: area ? 0 : 1, area, past: !!town.past };
}

/** A bare spot at a map pixel, named as the map names it, in the region of the town nearest it. */
export function placeOfSpot(x, y, words, region = 0) {
  return { rg: region, loc: STAFF_EVENT_AREA, px: x, py: y, nm: words, ct: 0, area: true, past: false };
}

/** A town's words in the list: its name, its kind and its region. @param {any} town */
export const townWords = (town) => `${town.name}, ${town.kind}, ${town.regionName}${town.past ? ' (bare spot)' : ''}`;

/**
 * The towns a typed name finds: names that begin with it first, then names that hold it, each group by name.
 * @param {string} query @param {any[]} towns @param {number} [most]
 */
export function townMatches(query, towns, most = 10) {
  const wanted = String(query ?? '').trim().toLowerCase();
  if (!wanted) return [];
  const begins = [];
  const holds = [];
  for (const town of towns) {
    const name = town.name.toLowerCase();
    if (name.startsWith(wanted)) begins.push(town);
    else if (name.includes(wanted)) holds.push(town);
  }
  const byName = (first, second) => first.name.localeCompare(second.name) || first.regionName.localeCompare(second.regionName);
  return [...begins.sort(byName), ...holds.sort(byName)].slice(0, most);
}

/**
 * The town a map click falls nearest, within `radius` map pixels, or null. The Bay's towns are its own exact ones.
 * @param {number} x @param {number} y @param {any[]} towns @param {number} [radius]
 */
export function snapToTown(x, y, towns, radius = SNAP_PIXELS) {
  let nearest = null;
  let nearestDistance = Infinity;
  for (const town of towns) {
    const distance = Math.hypot(town.px - x, town.py - y);
    if (distance < nearestDistance) {
      nearest = town;
      nearestDistance = distance;
    }
  }
  return nearest && nearestDistance <= radius ? { town: nearest, distance: nearestDistance } : null;
}

/** The town nearest a pixel at any distance, or null: a bare spot takes its region. */
export function nearestTown(x, y, towns) {
  return snapToTown(x, y, towns, Infinity)?.town ?? null;
}

/**
 * A staff event's body for `/v1/staff/event` from the form and the place.
 * @param {typeof STAFF_FORM_DEFAULTS} form @param {ReturnType<typeof placeOfTown>} place
 */
export function staffEventBody(form, place) {
  return {
    op: 'start',
    ev: {
      rg: place.rg,
      loc: place.loc,
      px: place.px,
      py: place.py,
      nm: place.nm,
      ct: place.ct,
      mt: [...form.kinds],
      n: form.total,
      m: form.meter,
      b: form.boss,
      bs: form.size,
      bh: form.healthTimes,
      hp: form.healthExact,
      eb: form.endsOnBoss ? 1 : 0,
      mins: form.minutes,
    },
  };
}

/**
 * The first field of a staff event the law would refuse, in its word, or null: checked as the service checks it, with
 * a stand-in id, start and name of the service's own.
 * @param {typeof STAFF_FORM_DEFAULTS} form @param {ReturnType<typeof placeOfTown> | null} place @param {number} nowMs
 */
export function staffEventFormFault(form, place, nowMs) {
  if (!place) return 'place';
  const { ev } = staffEventBody(form, place);
  const minutes = ev.mins;
  if (!Number.isSafeInteger(minutes) || minutes < FORM_BOUNDS.minutes[0] || minutes > FORM_BOUNDS.minutes[1]) return 'runs';
  const at = nowMs;
  return staffEventFault({ ...ev, id: 'checkform00', at, ue: minutes ? at + minutes * 60000 : 0, fb: 0, by: 'staff' });
}

/** An invasion's or a dragon attack's body for `/v1/staff/event`. @param {'invasion'|'dragon'} kind @param {string|null} family @param {any} place */
export function toyboxBody(kind, family, place) {
  return {
    op: 'toybox',
    kind,
    city: { rg: place.rg, loc: place.loc, px: place.px, py: place.py, nm: place.nm },
    ...(kind === 'invasion' ? { family } : {}),
  };
}

/** Why an invasion or a dragon attack cannot start there, or null: it comes down on a town of the Bay. */
export function toyboxFault(kind, family, place) {
  if (!place) return 'place';
  if (place.area) return 'town';
  if (kind === 'invasion' && !FAMILIES.some((choice) => choice.key === family)) return 'family';
  return null;
}

/** A refused field's words, for the form. */
const FIELD_WORDS = Object.freeze({
  place: 'Choose a town, or click the map.',
  town: 'Choose a town of the Iliac Bay. This event cannot come down on a bare spot.',
  region: 'The place has no region the service knows.',
  pixel: 'The place is off the map.',
  monsters: `Choose 1 to ${STAFF_EVENT_KINDS_MAX} monster kinds.`,
  total: `The monsters must number ${STAFF_EVENT_TOTAL_MIN} to ${STAFF_EVENT_TOTAL_MAX}.`,
  meter: 'The kill meter must be at least 1 and no more than the monsters.',
  boss: 'Choose a mini boss.',
  size: `The boss size must be ${STAFF_BOSS_SIZE_MIN}% to ${STAFF_BOSS_SIZE_MAX}%.`,
  health: `Boss health is ${STAFF_BOSS_HEALTH_MIN} to ${STAFF_BOSS_HEALTH_MAX} times, or an exact amount up to ${STAFF_BOSS_HP_MAX}.`,
  runs: `It runs 0 to ${STAFF_EVENT_LONGEST_MS / 60000} minutes. 0 runs until it is ended.`,
  family: 'Choose a monster family.',
});

/** A form fault's words, or the law's own word. @param {string|null} fault */
export const faultWords = (fault) => (fault ? (FIELD_WORDS[fault] ?? `The event law refuses its ${fault}.`) : '');

/** What Call mini boss asks before it sends. */
export const BOSS_CONFIRM_WORDS = 'Call a mini boss into this event now?';

/**
 * What Start Event asks before it sends: the event and its place, or the lane an Abyss Dungeon rises on.
 * @param {string} kindKey @param {{ nm?: string }|null} place @param {string} laneName
 */
export function startConfirmWords(kindKey, place, laneName) {
  if (kindKey === 'abyss') return `Raise an Abyss Dungeon in ${laneName} now? Every player online sees it.`;
  const kind = START_KINDS.find((each) => each.key === kindKey)?.words ?? 'The event';
  return `Start ${kind} at ${place?.nm ?? 'this place'} now? Every player online sees it.`;
}
