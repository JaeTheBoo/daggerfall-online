// The Settlements tab's view models: the places a search offers, how they are ranked, what a note, a removed note and
// a market listing say in one line, and the words a refusal shows. Pure: nothing here touches the document, the
// network or the clock. Places come from two sources: the Bay's towns read from MAPS.BSA in this browser, and the
// towns a player's game named to the service when it opened that town's notice board, anywhere in Tamriel.
import { REGION_NAMES } from '../../src/formats/mapsTables.js';
import { refusalWords, wholeWords } from './actionsModel.js';

/** The most places the search offers at once. */
export const SUGGESTIONS_MAX = 12;
/** How long typing must pause before the service is asked, ms. */
export const SEARCH_WAIT_MS = 250;
/** The longest search text the service takes, in characters. */
export const SEARCH_TEXT_MAX = 48;
/** The largest map id a notice board takes (an unsigned 32-bit id, src/net/boardLaw.js boardKeyOk). */
const MAP_ID_MAX = 0xffffffff;

/** Why staff pull or remove a market listing (server-account/src/staffRealm.js REMOVE_REASONS). */
export const MARKET_REASONS = Object.freeze([
  { key: 'duplicated', words: 'Duplicated item' },
  { key: 'duped-gold', words: 'Bought with duped gold' },
  { key: 'bug-reward', words: 'Bug reward' },
  { key: 'other', words: 'Other' },
]);

/** This tab's own refusals, in plain words. Any other word is the Characters tab's (refusalWords). */
const SETTLEMENT_REFUSALS = Object.freeze({
  'no-note': 'That note is no longer on the board.',
  'bad-act': 'The service does not know that act.',
  'staff-reason': 'Pick a reason.',
  'staff-note': 'Write a note.',
  'staff-trail': "This piece's trail needs checking first.",
  'discord-again': 'Discord did not confirm your role. Sign in again.',
  'no-listing': 'That listing is no longer on the market.',
  'bad-board': 'That is not a settlement the service knows.',
});

/** A refusal's words on this tab. @param {unknown} error */
export function settlementRefusalWords(error) {
  return typeof error === 'string' && Object.hasOwn(SETTLEMENT_REFUSALS, error) ? SETTLEMENT_REFUSALS[error] : refusalWords(error);
}

/** Whether a value is a notice board's map id. @param {unknown} map */
export const mapIdOk = (map) => Number.isSafeInteger(map) && /** @type {number} */ (map) >= 0 && /** @type {number} */ (map) <= MAP_ID_MAX;

/** A region's name, the Bay's 62 and the nine provinces past it, or '' for none. @param {unknown} region */
export function regionNameOf(region) {
  return Number.isInteger(region) && /** @type {number} */ (region) >= 0 && /** @type {number} */ (region) < REGION_NAMES.length
    ? REGION_NAMES[/** @type {number} */ (region)]
    : '';
}

/**
 * A place the search offers, from a Bay town eventPlaces.js read from MAPS.BSA.
 * @param {{ name: string, region: number, mapId: number, px: number, py: number, kind: string }} town
 */
export function placeOfBayTown(town) {
  return { map: town.mapId, name: town.name, px: town.px, py: town.py, region: town.region, regionName: regionNameOf(town.region), kind: town.kind, seenAt: null };
}

/**
 * A place the search offers, from a row the service answered, or null for a row that is not one. A town past the Bay
 * stands at a pixel outside the Bay's map, so its pixel may be negative.
 * @param {any} row `{ map, name, px, py, region, at }`
 */
export function placeOfServiceRow(row) {
  if (!mapIdOk(row?.map) || typeof row?.name !== 'string' || !row.name.trim()) return null;
  return {
    map: row.map,
    name: row.name.trim(),
    px: Number.isInteger(row.px) ? row.px : null,
    py: Number.isInteger(row.py) ? row.py : null,
    region: Number.isInteger(row.region) ? row.region : null,
    regionName: regionNameOf(row.region),
    kind: null,
    seenAt: Number.isFinite(row.at) ? row.at : null,
  };
}

/** The places in a `/v1/staff/settlement/find` answer, the rows that are not places left out. @param {any} data */
export function placesOfFindAnswer(data) {
  return (Array.isArray(data?.places) ? data.places : []).map(placeOfServiceRow).filter(Boolean);
}

/**
 * The search's places, one a map id. A Bay town keeps the name and pixel its MAPS.BSA row gives, since that is the
 * game's own; the service's row adds when a game last named it.
 * @param {ReturnType<typeof placeOfBayTown>[]} bayPlaces @param {ReturnType<typeof placeOfServiceRow>[]} servicePlaces
 */
export function mergePlaces(bayPlaces, servicePlaces) {
  const byMap = new Map();
  for (const place of bayPlaces) if (place && mapIdOk(place.map) && !byMap.has(place.map)) byMap.set(place.map, place);
  for (const place of servicePlaces) {
    if (!place) continue;
    const kept = byMap.get(place.map);
    if (kept) byMap.set(place.map, { ...kept, seenAt: place.seenAt ?? kept.seenAt });
    else byMap.set(place.map, place);
  }
  return [...byMap.values()];
}

/**
 * The places a search text names: those whose name begins with it first, then those holding it, each by name and then
 * region. Case does not count. None for an empty text.
 * @template {{ name: string, regionName: string }} Place @param {unknown} query @param {Place[]} places @param {number} [most]
 */
export function settlementMatches(query, places, most = SUGGESTIONS_MAX) {
  const wanted = String(query ?? '').trim().toLowerCase();
  if (!wanted) return [];
  const begins = [];
  const holds = [];
  for (const place of places) {
    const name = place.name.toLowerCase();
    if (name.startsWith(wanted)) begins.push(place);
    else if (name.includes(wanted)) holds.push(place);
  }
  const byName = (first, second) => first.name.localeCompare(second.name) || first.regionName.localeCompare(second.regionName);
  return [...begins.sort(byName), ...holds.sort(byName)].slice(0, most);
}

/** A suggestion's line: the name, then its region and kind where known. @param {{ name: string, regionName: string, kind: string|null }} place */
export function suggestionWords(place) {
  return [place.name, place.regionName, place.kind].filter(Boolean).join(' · ');
}

/** What `/v1/staff/settlement` is asked for a place: its map id, and its pixel when it has one. @param {{ map: number, px: number|null, py: number|null }} place */
export function settlementBody(place) {
  const pixel = Number.isInteger(place.px) && Number.isInteger(place.py) ? { px: place.px, py: place.py } : {};
  return { map: place.map, ...pixel };
}

/**
 * The place a settlement's answer shows: the one picked, its name, pixel and region filled from the service's own row
 * where the pick lacked them.
 * @param {{ map: number, name: string, px: number|null, py: number|null, region: number|null, regionName: string }} picked @param {any} answer
 */
export function shownPlace(picked, answer) {
  const told = answer?.place ?? null;
  const px = Number.isInteger(picked.px) ? picked.px : Number.isInteger(told?.px) ? told.px : null;
  const py = Number.isInteger(picked.py) ? picked.py : Number.isInteger(told?.py) ? told.py : null;
  const region = Number.isInteger(picked.region) ? picked.region : Number.isInteger(told?.region) ? told.region : null;
  return { ...picked, name: picked.name || told?.name || `Map ${picked.map}`, px, py, region, regionName: regionNameOf(region) };
}

/** A count with its noun: `1 report`, `3 reports`. */
const countWords = (count, noun) => `${count} ${noun}${count === 1 ? '' : 's'}`;

/** The marks a board note wears: hidden by its reports, or restored by staff. @param {any} note */
export function noteMarks(note) {
  if (note?.hidden) return ['Hidden by reports'];
  if (note?.restored) return ['Restored'];
  return [];
}

/**
 * A board note's facts in one line: its author, when it was posted and runs out, and its reports.
 * @param {any} note @param {(seconds: number) => string} whenWordsOf
 */
export function noteFacts(note, whenWordsOf) {
  const reports = Number.isFinite(note?.reports) && note.reports > 0 ? countWords(note.reports, 'report') : null;
  return [
    `by ${note?.authorName || note?.author || '?'}`,
    whenWordsOf(note?.at) ? `posted ${whenWordsOf(note.at)}` : null,
    whenWordsOf(note?.expiresAt) ? `runs out ${whenWordsOf(note.expiresAt)}` : null,
    reports,
    ...noteMarks(note),
  ].filter(Boolean).join(' · ');
}

/**
 * A removed note's facts in one line: its author, who removed it and when, and until when the copy is kept.
 * @param {any} removed @param {(seconds: number) => string} whenWordsOf
 */
export function removedFacts(removed, whenWordsOf) {
  return [
    `by ${removed?.authorName || removed?.author || '?'}`,
    `removed by ${removed?.removedBy?.name || removed?.removedBy?.id || '?'}${whenWordsOf(removed?.removedAt) ? ` ${whenWordsOf(removed.removedAt)}` : ''}`,
    whenWordsOf(removed?.until) ? `kept until ${whenWordsOf(removed.until)}` : null,
  ].filter(Boolean).join(' · ');
}

/** The currency a listing is priced in, as the staff page says it: Marks are silver. @param {unknown} currency */
const currencyWords = (currency) => (currency === 'gold' ? 'gold' : currency === 'marks' ? 'silver' : '');

/** What a market listing sells, in a few words. @param {any} listing */
export function listingWhatWords(listing) {
  const itemName = typeof listing?.item?.name === 'string' && listing.item.name ? listing.item.name : null;
  let what;
  if (listing?.kind === 'material') what = listing.material ? String(listing.material) : 'Materials';
  else if (listing?.kind === 'item') what = itemName ?? 'An item';
  else what = itemName ?? (listing?.material ? String(listing.material) : 'A crafted piece');
  return listing?.type === 'auction' ? `Auction: ${what}` : what;
}

/**
 * A market listing in one line: what it sells as its title, then its units, price, seller and reports.
 * @param {any} listing @param {(seconds: number) => string} whenWordsOf
 */
export function listingLine(listing, whenWordsOf) {
  const units = Number.isFinite(listing?.units) && listing.units > 1 ? `x${wholeWords(listing.units)}` : null;
  const money = currencyWords(listing?.currency);
  const price = Number.isFinite(listing?.price)
    ? `${listing?.type === 'auction' ? 'bid ' : ''}${wholeWords(listing.price)}${money ? ` ${money}` : ''}${listing?.kind === 'material' && listing?.type !== 'auction' ? ' each' : ''}`
    : null;
  const reports = Number.isFinite(listing?.reports) && listing.reports > 0 ? countWords(listing.reports, 'report') : null;
  const ends = whenWordsOf(listing?.endsAt) ? `ends ${whenWordsOf(listing.endsAt)}` : null;
  return {
    title: listingWhatWords(listing),
    facts: [units, price, `seller ${listing?.sellerName || listing?.seller || '?'}`, ends, reports].filter(Boolean).join(' · '),
  };
}

/** What Pull and Remove do to a listing, said before the member confirms. */
export const MARKET_ACT_WORDS = Object.freeze({
  pull: 'Pull ends the listing. Its goods go back to the seller.',
  remove: 'Remove ends the listing. Staff keep its goods for 30 days.',
});

/** What Remove and Restore do to a note, said before the member confirms. */
export const NOTE_ACT_WORDS = Object.freeze({
  remove: 'Remove takes this note off the board. Staff keep a copy for 30 days.',
  restore: 'Restore shows this note again, whatever its reports say.',
});

/** Why a market act's form cannot go yet, as a refusal word, or null. @param {unknown} reason @param {unknown} note */
export function marketActFault(reason, note) {
  if (!MARKET_REASONS.some((choice) => choice.key === reason)) return 'staff-reason';
  if (typeof note !== 'string' || !note.trim()) return 'staff-note';
  return null;
}

/** The route and body a market act sends. @param {'pull'|'remove'} act @param {string} listing @param {string} reason @param {string} note */
export function marketActRequest(act, listing, reason, note) {
  return { path: act === 'pull' ? '/v1/staff/market/pull' : '/v1/staff/market/remove', body: { listing, reason, note: note.trim() } };
}

/**
 * The words said when an act is done.
 * @param {'note-remove'|'note-restore'|'market-pull'|'market-remove'} act @param {string} what the note's subject or the listing's words
 */
export function actDoneWords(act, what) {
  if (act === 'note-remove') return `Removed the note "${what}". A copy is kept for 30 days.`;
  if (act === 'note-restore') return `Restored the note "${what}".`;
  if (act === 'market-pull') return `Pulled ${what}. Its goods go back to the seller.`;
  return `Removed ${what}. Staff keep its goods for 30 days.`;
}
