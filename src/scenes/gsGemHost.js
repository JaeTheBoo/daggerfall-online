// @ts-check
// The page's half of its player's special gems in a game server's room (game-server/src/seatGems.js). The server says
// what the gems did there (net/gemWire.js): the page draws it, keeps the counts and times it needs by it, and lands what
// a gem did to the player's sworn Revenant, whose health is the page's. What only the page knows goes up the same way.
import { GEM_WORDS_MS, readGemShows } from '../net/gemWire.js';
import { placeInRoom, placeOnPage } from '../net/roomPlace.js';
import { nearestSwornStanding } from '../systems/revenant/revenantCompanions.js';
import { GEM_EFFECTS } from '../systems/specialGems/effectNumbers.js';
import { gemNow } from '../systems/specialGems/foeHolds.js';
import { setGemLink } from '../systems/specialGems/gemLink.js';
import { showGem } from '../systems/specialGems/gemStage.js';
import { gemStateOf } from '../systems/specialGems/gemState.js';
import { workingEffects } from '../systems/specialGems/workingGems.js';
import { landOnSworn } from './specialGemHost.js';

/** The gems that reach the sworn Revenant, whose place the server is told while one of them works. */
const REACH_SWORN = Object.freeze(['bodyguard', 'healingLight', 'sharedDraught', 'soulLantern']);

/** @typedef {import('../systems/specialGems/gemState.js').GemState} GemState */
/** @typedef {import('../net/gemWire.js').GemShowWire} GemShowWire */

/** What a show says of a count or a time that the page keeps as well, by its effect.
 *  @type {Readonly<Record<string, (state: GemState, show: { count: number, until: number }) => void>>} */
const KEPT = Object.freeze({
  circlingStones: (state, { count }) => (state.stones.count = count),
  constellation: (state, { count, until }) => (state.stars = { count, until }),
  // the last charge spends them all
  staticCharge: (state, { count }) => (state.charges = count % GEM_EFFECTS.staticCharge.blows),
  overflow: (state, { count }) => (state.overflow = count),
  giantForm: (state, { until }) => (state.giant.until = until),
  dustVeil: (state, { until }) => (state.dustUntil = until),
  decoy: (state, { until }) => (state.copyUntil = until),
  afterimage: (state, { until }) => (state.copyUntil = until),
});

/**
 * `send` puts a frame on the game server's socket. `entity` is the player, `body` its place on the page, `frameOf` the
 * room's frame, and `heldBy` the page's foe of a held one's number.
 * @param {any} modes the world's mode machine
 * @param {{ send: (frame: object) => boolean, entity: any, body: () => number[] | null, now?: () => number,
 *   frameOf: () => import('../net/roomPlace.js').RoomFrame, heldBy: (number: number) => any }} io
 */
export function createGsGemHost(modes, { send, entity, body, frameOf, heldBy, now = () => performance.now() }) {
  let isLive = false;
  let saidAt = -Infinity;
  /** Whether the server was last told of a sworn Revenant that stands. */
  let swornTold = false;

  /** The page's record of an enemy by its number on the frame: a room's own from 0, an encounter's under 0. */
  const foeBy = (/** @type {number} */ number) => {
    const scene = modes?.mode === 'dungeon' ? modes.dungeonCtx : null;
    const foes = scene?.foes ?? [];
    if (number < 0) return heldBy(-number) ?? foes.find((/** @type {any} */ foe) => foe?._encId === -number) ?? null;
    const own = foes.find((/** @type {any} */ foe) => foe?._surI === number);
    return own ?? (number < (scene?._layoutFoes ?? foes.length) ? foes[number] : null) ?? null;
  };

  /** Plays one show. @param {GemShowWire} show */
  const play = ({ e, i, o, p, n, s, el, r }) => {
    if (r !== undefined) landOnSworn(r);
    KEPT[e]?.(gemStateOf(entity), { count: n ?? 0, until: gemNow() + (s ?? 0) });
    const known = body();
    showGem(e, {
      foe: i === undefined ? undefined : foeBy(i),
      foes: o?.map(foeBy).filter(Boolean),
      at: (p && known && placeOnPage(frameOf(), p, known)) || undefined,
      count: n,
      seconds: s,
      element: el,
    });
  };

  /** Tells the server where the sworn Revenant stands while a gem reaches it, and once that none does. */
  const tellSworn = () => {
    const effects = workingEffects(entity);
    const sworn = REACH_SWORN.some((effect) => effects.has(effect)) ? nearestSwornStanding() : null;
    const place = sworn ? placeInRoom(frameOf(), sworn.ai.feet) : null;
    if (!place && !swornTold) return;
    if (send({ t: 'gem', e: 'sworn', ...(place ? { p: place, h: sworn.entity.maxHealth } : {}) })) swornTold = !!place;
  };

  return {
    /** The welcome's word: the server runs the fights of this room, or it does not. @param {boolean} on */
    welcome(on) {
      isLive = on;
      swornTold = false;
      setGemLink(on ? (word) => send({ t: 'gem', ...word }) : null);
    },
    /** One `gem` frame. @param {any} frame */
    hear(frame) {
      if (isLive) for (const show of readGemShows(frame)) play(show);
    },
    /** Each frame of the page. */
    pump() {
      if (!isLive || now() - saidAt < GEM_WORDS_MS) return;
      saidAt = now();
      tellSworn();
    },
    /** The socket closed. */
    stop() {
      isLive = false;
      setGemLink(null);
    },
  };
}
