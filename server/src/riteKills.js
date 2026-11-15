// @ts-check
// The faithful's kills as the game server tells them (src/net/eventKillLaw.js), handed to the circle's cell by the
// room's door (eventKills.js). Each of a circle's faithful carries its circle: its day and its pixel. Under `server` a
// kill is the circle's: the Summoner's breaks the rite and the hub is told, and every one of the day's faithful fallen
// opens the cage (gateRite.js foldRiteKill); a word says who struck and nothing of who fell (index.js _riteWord). Under
// `log` the falls are counted beside the words, and a place that differs is logged once.
import { riteOfKillTag, riteHeard, foldRiteKill } from '../../src/net/gate/gateRite.js';
import { isGateDay } from '../../src/net/gate/gateLaw.js';
import { eventKillFresh, eventTally, eventDisagreement } from '../../src/net/eventKillLaw.js';
import { worldRoom, RITE_CIRCLES_MAX } from './relay.js';

/** The circle the ledger keeps at (`px`, `py`), made as a word makes it where none was said yet; null past the cap. */
function circleOf(led, px, py) {
  const k = `${px},${py}`;
  if (led.c[k]) return led.c[k];
  if (Object.keys(led.c).length >= RITE_CIRCLES_MAX) return null;
  return (led.c[k] = { px, py, h: {}, f: 0, at: 0, told: -1 });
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
      const moved = foldRiteKill(c, kill.t, t.d, now);
      await room._riteSave(led);
      if (moved) await room._riteTellHub(now);
      continue;
    }
    // the falls the server saw, kept apart from the words' and compared with them
    const sk = eventTally(c);
    sk.rt ??= { f: 0, at: 0 };
    foldRiteKill(sk.rt, kill.t, t.d, now);
    for (const [place, page, server] of [['the Summoner', c.f ? 1 : 0, sk.rt.f ? 1 : 0], ['every one', c.cl ? 1 : 0, sk.rt.cl ? 1 : 0]]) {
      const line = eventDisagreement(c, place, page, server, now);
      if (line) console.log(`[event kills] rite ${t.d} at ${t.px},${t.py}: ${line}`);
    }
    await room._riteSave(led);
  }
  return taken;
}
