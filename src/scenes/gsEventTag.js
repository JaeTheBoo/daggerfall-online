// The world event a held foe is of, as its ask names it (net/gsWire.js readGsStand `ek`, `er`). A raid's raider and
// a staff event's monster carry their event's key from the spawner that stood them (systems/raidingParties.js
// `raidKey`); a star's foe its star and the wave it was stood for (`eventTag`, scenes/starfall/starfallHost.js), and
// its master its naming (`eventChief`). The game server tells the event's ledger on the relay each tagged foe it kills (net/eventKillLaw.js),
// so the ledger can count the server's kills in place of this page's word.
import { eventTagOk } from '../net/eventKillLaw.js';

/** The tag of a foe of a world event, or null for any other foe. */
export const eventTagOf = (f) => (eventTagOk(f?.eventTag) ? f.eventTag : eventTagOk(f?.raidKey) ? f.raidKey : null);

/** What an ask says of a foe's event: its tag, and `er` 1 where this page calls it the event's chief. A mini boss
 *  and a raid's leader are chiefs by marks the server holds itself, so they name none here. */
export function eventAsk(f) {
  const ek = eventTagOf(f);
  // an event whose chief wears no mark the server holds (a star's master) names it here
  return ek ? { ek, ...(f.eventChief === true ? { er: 1 } : {}) } : {};
}

/** A foe's event as one word, to tell when it changes after its ask. */
export const eventKey = (f) => JSON.stringify(eventAsk(f));

/** Whether my own held foe was tagged, or its tag changed, since its ask: the server's copy carries the old word,
 *  so it is let go and asked for again. */
export const eventRetagged = (f) => f._gsOwn === true && !f.dead && f._gsEvent != null && eventKey(f) !== f._gsEvent;

/** The foes whose first ask was held back, once each. */
const waited = new WeakSet();

/**
 * Whether a foe's ask waits one report. An event's spawner tags its foe just after the foe stands, and the pool
 * asks for a foe as it stands, so the first ask of an untagged foe that no save carries waits for the tag.
 */
export function eventTagAwaited(f) {
  if (!f?.transient || eventTagOf(f) || waited.has(f)) return false;
  waited.add(f);
  return true;
}

/** How long a world event's foe of mine stands on its last health here, waiting for the server to hold it. */
export const EVENT_HOLD_WAIT_MS = 3_000;
/** When each such foe was first kept from dying, since the server last held it. */
const keptSince = new WeakMap();

/**
 * Whether a world event's foe is kept from dying on this page. The server counts an event's kills by the foes it
 * holds, so one that fell here before its hold, or in the gap while it is asked for again, would count for nobody.
 * `soon` says the server is to hold it: asked, or to be asked at the next report. A foe that waited
 * EVENT_HOLD_WAIT_MS, or one the server refused, is the page's to kill.
 */
export function eventHoldKept(f, soon, nowMs) {
  if (!soon || !eventTagOf(f)) return false;
  if (!keptSince.has(f)) keptSince.set(f, nowMs);
  return nowMs - keptSince.get(f) < EVENT_HOLD_WAIT_MS;
}

/** The server holds the foe: a later gap waits afresh. */
export const eventHoldMet = (f) => void keptSince.delete(f);
