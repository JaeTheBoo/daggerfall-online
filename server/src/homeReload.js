// @ts-check
// A page load on a character its home still holds. A player who reloads, for a new build above all, is back before the
// home lets the character go, so no checkout boots the record. The home has the judge boot it here, as a checkout does,
// so a law that changed while the character was online (a made spell's limit) reaches the record the page is to play.
// A reconnect is no load: its page plays on with the record it has, so the home's stays as that page knows it.
import { heldOf } from '../../src/net/realm/heldClock.js';
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { summaryOwned } from '../../src/net/realm/saveOwners.js';
import { printOf } from './characterHome.js';

/**
 * Held clock `clock` with the marks a boot put on `booted`, the save it answered: the deeds crossed (`dx`) and the
 * fleet carried in (`fx`). Each is put on once and never taken off, so the rest of the clock stays the home's own.
 * @param {any} clock @param {any} booted
 */
function clockBooted(clock, booted) {
  const marks = heldOf(booted.held);
  return { ...clock, ...(marks?.dx === 1 ? { dx: 1 } : {}), ...(marks?.fx === 1 ? { fx: 1 } : {}) };
}

/**
 * The record of the character home `home` holds, booted again for the page that loads. The uses and the coin that wait
 * are folded into the save first, so the boot reads them. The save is written only where the boot moved it: a commit
 * moves the sequence that a page's unsent copy builds on. A judge that is away, or that refuses the record, leaves it
 * as the home holds it: its checkout let it play.
 * @param {any} home the Character
 */
export async function heldRecordBooted(home) {
  const held = home.held;
  if (!held?.owned || held.dead || typeof held.save !== 'string') return;
  await home._foldKept(held);
  const folded = held.save;
  const answer = await home._booted(held.id, folded);
  // a save that moved while the judge read it is newer than the answer, so it stands until the next load
  if (typeof answer !== 'string' || answer === folded || home.held !== held || held.save !== folded) return;
  const booted = JSON.parse(answer);
  held.save = answer;
  held.heldClock = clockBooted(held.heldClock, booted);
  held.summary = summaryOwned(held.summary, booted);
  held.print = printOf(booted, held.summary);
  held.dirty = true;
  held.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  await home._keep(true);
}
