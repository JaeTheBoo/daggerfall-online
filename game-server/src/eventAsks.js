// @ts-check
// Whether a page's ask for a world event's foe is one the event itself stands (restEncounters.js _standRefusal). A
// foe asked with an event's tag is told as that event's kill, so under GS_EVENT_ASKS=server the tag is held only for
// the place, the time, the wave and the kind the event rolled. A fallen star's: the star is down and not yet lost, its
// pixel is in the asker's cell, and the foe is one of the star's own rolls for the wave its tag names (a wave's foes,
// or the master and its circle for wave 0), at any of the defenders' bands. `log` says what `server` would refuse.
import { starOfKillTag, starHeard, STAR_WAVES, STAR_WAVE_MAX, starCircleSize } from '../../src/net/starfall/starfallLaw.js';
import { starWaveFoes, starCircleFoes, starMasterOf } from '../../src/systems/starfall/starCoven.js';
import { eventKindOfTag } from '../../src/net/eventKillLaw.js';
import { worldRoom } from '../../src/net/wire.js';

/** The laws an event's ask is judged by: `page` holds any tag, `log` says a tag the event never rolled, `server` refuses it. */
export const EVENT_ASK_LAWS = Object.freeze(['page', 'log', 'server']);
/** @param {unknown} v */
export const eventAskLawOf = (v) => (v === 'log' || v === 'server' ? v : 'page');
/** The process's law, read at each ask. */
export const eventAskLawNow = () => eventAskLawOf(globalThis.process?.env?.GS_EVENT_ASKS);

const BANDS = [1, 2, 3];
/** The kinds star (n, k) stands for wave `w`: its waves' own rolls, or its master and its circle's for wave 0. */
function starKinds(/** @type {number} */ n, /** @type {number} */ k, /** @type {number} */ w) {
  const kinds = new Set();
  for (const band of BANDS) {
    if (w >= 1) for (const t of starWaveFoes(n, k, w, STAR_WAVE_MAX, band)) kinds.add(t);
    if (w !== 0) continue;
    kinds.add(starMasterOf(band, k).career);
    for (const call of [0, 1]) for (const t of starCircleFoes(n, k, call, starCircleSize(n, true), band)) kinds.add(t);
  }
  return kinds;
}

/**
 * Why the event of `ask` (its tag `ask.event.k`, its kind `ask.t`) never stood such a foe in room `roomKey` at
 * `nowMs` (epoch ms), or null. A tag no rule here reads is held as before.
 * @param {any} ask @param {string} roomKey @param {number} nowMs
 */
export function eventAskWrong(ask, roomKey, nowMs) {
  const tag = ask?.event?.k;
  if (eventKindOfTag(tag) !== 'star') return null;
  const s = starOfKillTag(tag);
  if (!s || s.w > STAR_WAVES) return 'no such wave';
  if (!starHeard(s.n, s.k, nowMs)) return 'no star down';
  if (worldRoom(s.px, s.py) !== roomKey) return 'the star is elsewhere';
  return starKinds(s.n, s.k, s.w).has(ask.t) ? null : 'no foe of the star';
}

/** The refusal of an ask whose event never stood its foe, under `law`, or null; under `log` it is said and held. */
export function eventAskRefusal(/** @type {any} */ ask, /** @type {string} */ roomKey, /** @type {number} */ nowMs, law = eventAskLawNow()) {
  if (law === 'page' || !ask?.event) return null;
  const why = eventAskWrong(ask, roomKey, nowMs);
  if (!why) return null;
  if (law === 'log') {
    console.log(`events: ${roomKey} would refuse ${ask.event.k} kind ${ask.t}: ${why}`);
    return null;
  }
  return why;
}
