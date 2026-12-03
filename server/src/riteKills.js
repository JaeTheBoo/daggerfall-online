// @ts-check
// The faithful's kills as the game server tells them (src/net/eventKillLaw.js), handed to the circle's cell by the
// room's door (eventKills.js). Each of a circle's faithful carries its circle: its day and its pixel. Under `server` a
// kill is the circle's: the Summoner's breaks the rite and the hub is told, every one of the day's faithful fallen
// opens the cage (gateRite.js foldRiteKill), and each account the server saw strike one of them is among the rite's
// breakers; a word says nothing of who struck or fell (index.js _riteWord). Under `log` the falls and the strikers are
// counted beside the words, and a place that differs is logged once.
import { riteOfKillTag, riteHeard, foldRiteKill, RITE_HELPERS_MAX } from '../../src/net/gate/gateRite.js';
import { isGateDay } from '../../src/net/gate/gateLaw.js';
import { eventKillFresh, eventTally, eventDisagreement } from '../../src/net/eventKillLaw.js';
import { worldRoom, sanitizeName, RITE_CIRCLES_MAX } from './relay.js';
import { eventKillsMode } from './eventKillsMode.js';

/** The circle the ledger keeps at (`px`, `py`), made as a word makes it where none was said yet; null past the cap. */
function circleOf(led, px, py) {
  const k = `${px},${py}`;
  if (led.c[k]) return led.c[k];
  if (Object.keys(led.c).length >= RITE_CIRCLES_MAX) return null;
  return (led.c[k] = { px, py, h: {}, f: 0, at: 0, told: -1 });
}

/** The accounts the game server saw strike a kill's foe: the killing blow's, unless no blow gave the death, and the rest. */
const strikersOf = (/** @type {any} */ kill) => [...new Set([kill.nb === 1 ? null : kill.a, ...kill.w].filter((a) => typeof a === 'string' && a))];

/**
 * The kill's strikers added to `h` (account to name), at most RITE_HELPERS_MAX; a name is the one its socket in this
 * cell carries, else none. Answers how many were added. @param {any} room @param {Record<string, string>} h @param {any} kill
 */
function struck(room, h, kill) {
  let added = 0;
  for (const acct of strikersOf(kill)) {
    if (Object.hasOwn(h, acct) || Object.keys(h).length >= RITE_HELPERS_MAX) continue;
    let name = '';
    for (const [, b] of room._all?.() ?? []) if (b?.sub === acct && typeof b.name === 'string') name = b.name;
    h[acct] = sanitizeName(name);
    added++;
  }
  return added;
}

/** Under `log`: how many of the breakers the words list against how many of them the game server saw strike,
 *  logged once a circle when the two have stood apart. @param {any} c @param {number} d @param {number} now */
function strikersCompared(c, d, now) {
  const seen = eventTally(c).rt?.h ?? {};
  const listed = Object.keys(c.h ?? {});
  const line = eventDisagreement(c, 'who struck', listed.length, listed.filter((a) => Object.hasOwn(seen, a)).length, now);
  if (line) console.log(`[event kills] rite ${d} at ${c.px},${c.py}: ${line}`);
}

/**
 * A word that kept circle `c` (index.js _riteWord): under `log` its breakers are compared with the strikers the game
 * server's kills named. @param {any} room @param {any} c @param {number} d @param {number} now
 */
export async function riteWordCompared(room, c, d, now) {
  if ((await eventKillsMode(room.env, now)) === 'log') strikersCompared(c, d, now);
}

/**
 * The kills of one batch that fell at a circle in `cell`, each once a circle, inside its rite's window. Answers how
 * many were taken.
 * @param {any} room the cell's Room (index.js) @param {string} cell @param {string} producer @param {any[]} kills
 * @param {string} mode `log` or `server` @param {number} now
 */
export async function riteKills(room, cell, producer, kills, mode, now) {
  let taken = 0;
  for (const kill of kills) {
    const t = riteOfKillTag(kill.e);
    if (!t || worldRoom(t.px, t.py) !== cell || !isGateDay(t.d) || !riteHeard(t.d, now)) continue;
    const led = await room._riteLedgerOf(t.d);
    const c = led ? circleOf(led, t.px, t.py) : null;
    if (!c || !eventKillFresh(c, producer, kill)) continue;
    taken++;
    if (mode === 'server') {
      const added = struck(room, c.h, kill);
      const moved = foldRiteKill(c, kill.t, t.d, now);
      await room._riteSave(led);
      if (moved || (added && c.f)) await room._riteTellHub(now);
      continue;
    }
    // the falls and the strikers the server saw, kept apart from the words' and compared with them
    const sk = eventTally(c);
    sk.rt ??= { f: 0, at: 0 };
    foldRiteKill(sk.rt, kill.t, t.d, now);
    struck(room, (sk.rt.h ??= {}), kill);
    for (const [place, page, server] of [['the Summoner', c.f ? 1 : 0, sk.rt.f ? 1 : 0], ['every one', c.cl ? 1 : 0, sk.rt.cl ? 1 : 0]]) {
      const line = eventDisagreement(c, place, page, server, now);
      if (line) console.log(`[event kills] rite ${t.d} at ${t.px},${t.py}: ${line}`);
    }
    strikersCompared(c, t.d, now);
    await room._riteSave(led);
  }
  return taken;
}
