// @ts-check
// A journey's fare, for the world's fast travel (scenes/world.js fastTravelTo). Through a home the page pays nothing:
// before the journey leaves, while the relay still seats the character where it stands, the realm is asked the
// `journey` act (systems/travel/journeyAct.js), and the line says the gold the record kept. A wagon's leader asks
// before its riders hear of the journey, so the hub knows it when they ask theirs. A journey that leaves and never
// arrives asks the realm's fare back (`journeyBack`). Offline, and with no home, the fare is paid here at departure,
// as Daggerfall's DeductFastTravelGold pays it: the inns from coin, the rest after.
import { doAct, actEntity } from '../systems/realmActs.js';
import { deductGold, deductGoldPieces } from '../systems/court.js';
import { JOURNEY_WAYS } from '../net/realm/actKinds.js';
import { IT_POPUP } from '../systems/immersiveTravel.js';
import { journeyBackText, journeyPaidText } from '../systems/travel/journeyAct.js';
import { playerEntity } from '../characters/playerEntity.js';

/** The way a journey goes: a seat in another's wagon follows it, a driver's or a captain's map is theirs, the rest is
 *  Daggerfall's fast travel. @param {any} pick @param {any} opts @param {any} riders */
export function journeyWayOf(pick, opts, riders) {
  if (typeof pick?.besideAt === 'function' && riders?.seated?.()) return JOURNEY_WAYS.rider;
  if (opts?.immersive === IT_POPUP.seafarer) return JOURNEY_WAYS.seafarer;
  if (opts?.immersive === IT_POPUP.carriage) return JOURNEY_WAYS.carriage;
  return JOURNEY_WAYS.fast;
}

/**
 * The act's arguments for journey `pick` with the window's toggles `opts`, from `origin`.
 * @param {any} pick @param {any} opts @param {{ x: number, y: number }} origin @param {any} riders
 */
export function journeyArgs(pick, opts, origin, riders) {
  const w = journeyWayOf(pick, opts, riders);
  const leads = w !== JOURNEY_WAYS.rider && typeof pick?.besideAt !== 'function' && (riders?.passengers?.().length ?? 0) > 0;
  return {
    to: [pick.pixel.x, pick.pixel.y],
    o: [origin.x, origin.y],
    sp: opts?.speedCautious ? 1 : 0,
    inn: opts?.sleepModeInn ? 1 : 0,
    ship: opts?.travelShip ? 1 : 0,
    w,
    ...(leads ? { rd: 1 } : {}),
  };
}

/**
 * The host's journeys' fares: `ask(pick, opts)` before a journey leaves, answering a fare (`{ paid }`, true when the
 * realm took it) or null when the realm refused it, with its words said; `pay(fare, computed)` at departure, which pays
 * the window's fare when the realm did not; `back(fare, line)` where a journey left and never arrived, which says
 * `line` and asks the realm's fare back.
 * @param {() => { x: number, y: number }} origin the travel window's origin (world.js playerTravelOrigin)
 * @param {{ say: (line: string) => void }} talk @param {() => any} riders the wagon's riders (wagonRiders.js)
 */
export function createJourneyFares(origin, talk, riders) {
  async function ask(/** @type {any} */ pick, /** @type {any} */ opts) {
    const entity = actEntity();
    if (!entity || !pick?.pixel) return { paid: false };
    // the line is made from the home's gold change, so it says what the record kept
    const half = (/** @type {{ c?: number, p?: number } | null} */ g) => ({ ok: true, text: journeyPaidText(-((g?.c ?? 0) + (g?.p ?? 0))) });
    const r = await doAct(entity, 'journey', journeyArgs(pick, opts, origin(), riders()), { half });
    if (!r.ok) {
      talk.say(r.text);
      return null;
    }
    const line = r.half?.text || r.text;
    if (line) talk.say(line);
    return { paid: true };
  }
  function pay(/** @type {{ paid: boolean }} */ fare, /** @type {any} */ computed) {
    if (fare.paid) return;
    deductGoldPieces(playerEntity, computed.piecesCost ?? 0);
    deductGold(playerEntity, computed.totalCost - (computed.piecesCost ?? 0));
  }
  function back(/** @type {{ paid: boolean } | null} */ fare, /** @type {string} */ line) {
    talk.say(line);
    if (!fare?.paid) return;
    const entity = actEntity();
    if (!entity) return;
    doAct(entity, 'journeyBack', {}).then(
      (r) => r.ok && talk.say(journeyBackText()),
      (e) => console.warn('[journey] the fare could not be asked back', e),
    );
  }
  return { ask, pay, back };
}
