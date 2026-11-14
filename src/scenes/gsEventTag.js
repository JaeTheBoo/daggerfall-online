// The world event a held foe is of, as its ask names it (net/gsWire.js readGsStand `ek`, `er`). A raid's raider and
// a staff event's monster carry their event's key from the spawner that stood them (systems/raidingParties.js
// `raidKey`). The game server tells the event's ledger on the relay each tagged foe it kills (net/eventKillLaw.js),
// so the ledger can count the server's kills in place of this page's word.
import { eventTagOk } from '../net/eventKillLaw.js';

/** The tag of a foe of a world event, or null for any other foe. */
export const eventTagOf = (f) => (eventTagOk(f?.raidKey) ? f.raidKey : null);

/** What an ask says of a foe's event: its tag, and `er` 1 where this page calls it the event's chief. A mini boss
 *  and a raid's leader are chiefs by marks the server holds itself, so they name none here. */
export function eventAsk(f) {
  const ek = eventTagOf(f);
  return ek ? { ek } : {};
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
