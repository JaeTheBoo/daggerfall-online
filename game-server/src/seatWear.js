// What a seat's character wears, held by the server (src/systems/wearLaw.js). Its page tells each worn set as it
// changes (`wear`, src/net/gsWear.js). The server judges it on its own copy of the character and lays it there at once,
// so the next roll reads it: the blow's weapon, the guard, the attributes and resistances of what is worn. The home
// hears the set through the feed, and the room's other seats are told what the character wears, read off the copy. A
// set naming a piece the copy lacks (bought a moment ago) waits while the record is read again, and past WEAR_WAIT_MS
// the page lays the server's set back. A slot holding a piece with no id stays as the server holds it. A seat with no
// realm character has no copy: its sets are let go. A seat no relay's pass opened for (seatPassGate.js) proves no id:
// its set waits, and the room is told nothing of it.
import { wearVerdict, wornPieces, layWorn, wornOf } from '../../src/systems/wearLaw.js';
import { kitOf, GS_WEAR_WHY, GS_KITS_MAX } from '../../src/net/gsWear.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { wearLayer, wearPicks } from './seatLayer.js';

/** The hands, whose pieces a swing and a shot are rolled with. */
const HANDS = [EQUIP_SLOTS.RightHand, EQUIP_SLOTS.LeftHand];

/** How long a set naming a piece the sheet does not hold waits for the record read again before it is refused. */
export const WEAR_WAIT_MS = 8000;
/** While it waits, the record is asked again this often. */
export const WEAR_REREAD_MS = 1000;

/**
 * The seat's wear: the set the server laid last (`held`, null until its page told one), that set as its page told it
 * (`told`), the slots its page held a piece with no id in (`keep`), the trade-offs its player picked with it (`picks`),
 * how many it laid (`n`), the set that waits (`wait`), and what a wait reads with: the clock, the record's read again, the room.
 * @param {any} seat
 */
const stateOf = (seat) => (seat.wear ??= { n: 0, held: null, told: [], keep: [], picks: [], gemPicks: [], wait: null, askedAt: -Infinity, laying: false, clock: () => 0, reread: null, room: null });

/**
 * Opens the seat's wear at its welcome: `clock` the seat's, `reread` its record asked again (seatReread.js), `room` the
 * room it sits in. The others of the room are told what it wears, and it is told what they wear.
 * @param {any} seat @param {{ clock: () => number, reread?: (() => unknown) | null, room?: any }} deps
 */
export function wearWelcomed(seat, { clock, reread = null, room = null }) {
  Object.assign(stateOf(seat), { clock, reread, room });
  kitsTo(seat);
  kitTold(seat);
}

/**
 * A seat's `wear` (gsWear.js readGsWear). A newer one takes the place of one that waits.
 * @param {any} seat @param {{ q: number, worn: [string, number][], keep: number[], picks?: string[], gemPicks?: string[] }} wear
 */
export function wearAct(seat, wear) {
  if (!seat.ci) return;
  const w = stateOf(seat);
  w.wait = { q: wear.q, worn: wear.worn, keep: wear.keep, picks: wear.picks ?? [], gemPicks: wear.gemPicks ?? [], at: w.clock() };
  judge(seat);
}

/** The set that waits judged again, as the seat's frames come: laid, refused, or its record asked again. @param {any} seat */
export function wearPump(seat) {
  if (seat?.wear?.wait) judge(seat);
}

/**
 * The seat's sheet was read afresh (seatLayer.js wearLayer): the set the server holds is laid on it again, as the
 * record may predate it, and a set that waits is judged on it.
 * @param {any} seat
 */
export function wornAgain(seat) {
  const w = seat?.wear;
  if (!w || w.laying || !seat.sheet || seat.sheetFrom !== 'record') return;
  if (w.held) {
    wearPicks(seat.sheet, w);
    lay(seat, wornPieces(seat.sheet, w.held), w.keep);
    w.held = wornOf(seat.sheet);
  }
  if (w.wait) judge(seat);
  kitTold(seat);
}

/**
 * The pieces in the seat's hands, where the server holds what its page wears: a swing and a shot are rolled with one
 * of them. They are the pieces the set judged last put in the hands, read off the sheet by id: a bow in the left
 * beside a blade, by the page's Bow Left Hand With Switching, is held so though the sheet's own table cannot. Null
 * where the server holds no wear of the seat, or its page holds a piece with no id in a hand, which the server cannot
 * know: the record's pack then stands (seatHand.js, shots.js).
 * @param {any} seat @returns {any[] | null}
 */
export function wornHands(seat) {
  const w = seat?.wear;
  if (!w?.held || seat.sheetFrom !== 'record' || !seat.sheet || w.keep.some((s) => HANDS.includes(s))) return null;
  const ids = new Set(w.told.filter(([, s]) => HANDS.includes(s)).map(([u]) => u));
  return (Array.isArray(seat.sheet.items) ? seat.sheet.items : []).filter((it) => ids.has(it?.uid));
}

/** The seat left: the others of its room are told the server tells of it no more. @param {any} seat */
export function wearLeft(seat) {
  if (!seat?.wear?.room || !seat.rid) return;
  for (const other of seat.wear.room.players?.values() ?? []) if (other !== seat && !other.left) other.send?.({ t: 'kit', k: [[seat.rid, null]] });
}

/** The set that waits, judged on the sheet now. @param {any} seat */
function judge(seat) {
  const w = seat.wear;
  const act = w.wait;
  // a record still being read is waited for: its read lays the sheet, and the set is judged on it (wornAgain)
  if (seat.sheetFrom !== 'record' || !seat.sheet || seat.unpassed) return;
  const nowMs = w.clock();
  const v = wearVerdict(seat.sheet, act.worn);
  if (!v.ok && v.why === 'unheld') return waited(seat, act, nowMs);
  w.wait = null;
  if (!v.ok) return refuse(seat, act, v.why);
  wearPicks(seat.sheet, act);
  lay(seat, v.bySlot, act.keep);
  w.held = wornOf(seat.sheet);
  w.told = act.worn;
  w.keep = act.keep;
  w.picks = act.picks;
  w.gemPicks = act.gemPicks;
  w.n++;
  seat.send?.({ t: 'worn', q: act.q, ok: 1 });
  // the home lays the server's set on the save it holds (server/src/characterHome.js), so the next room reads it
  seat.events?.onEvent({ ci: seat.ci, k: 'wear', worn: w.held.map(([u, s]) => [u, s]), n: seat.nonce });
  kitTold(seat);
}

/**
 * A set naming a piece the record does not hold: it waits, the record asked again each WEAR_REREAD_MS, and is refused
 * past WEAR_WAIT_MS.
 */
function waited(seat, act, nowMs) {
  const w = seat.wear;
  if (nowMs - act.at >= WEAR_WAIT_MS) {
    w.wait = null;
    return refuse(seat, act, 'unheld');
  }
  if (w.reread && nowMs - w.askedAt >= WEAR_REREAD_MS) {
    w.askedAt = nowMs;
    Promise.resolve(w.reread()).catch(() => null);
  }
}

/** A set refused: the page is told why, and the set the server holds, which it lays back. */
function refuse(seat, act, why) {
  const worn = seat.sheet ? wornOf(seat.sheet) : [];
  seat.send?.({ t: 'worn', q: act.q, ok: 0, why: Math.max(0, GS_WEAR_WHY.indexOf(why)), worn });
  seat.log?.(`wear: ${seat.name} in ${seat.roomKey} was refused a worn set (${why})`);
}

/** A set laid on the seat's sheet, and the online layer laid again over it: a piece's Endurance moves the layer's health. */
function lay(seat, bySlot, keep = []) {
  const w = seat.wear;
  if (!layWorn(seat.sheet, bySlot, keep)) return;
  w.laying = true;
  try {
    wearLayer(seat);
  } finally {
    w.laying = false;
  }
  // and what the set's pieces cast while held, on the seat's magic (seatMagic.js)
  w.room?.foes?.spells?.magic?.wore(seat, w.clock());
}

/** What `seat` wears, read off its copy, for the others of its room. Only a record's sheet is a character's. @param {any} seat */
export function kitTold(seat) {
  const room = seat.wear?.room;
  if (!room || !seat.rid || seat.sheetFrom !== 'record' || !seat.sheet || seat.unpassed) return;
  const frame = { t: 'kit', k: [[seat.rid, kitOf(seat.sheet)]] };
  for (const other of room.players?.values() ?? []) if (other !== seat && !other.left) other.send?.(frame);
}

/** What each other seat of the room wears, told to `seat`, GS_KITS_MAX characters a frame. */
function kitsTo(seat) {
  const room = seat.wear?.room;
  if (!room) return;
  const rows = [];
  for (const other of room.players?.values() ?? []) if (other !== seat && !other.left && other.rid && !other.unpassed && other.sheetFrom === 'record' && other.sheet) rows.push([other.rid, kitOf(other.sheet)]);
  for (let i = 0; i < rows.length; i += GS_KITS_MAX) seat.send?.({ t: 'kit', k: rows.slice(i, i + GS_KITS_MAX) });
}
