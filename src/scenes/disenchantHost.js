// @ts-check
// The enchanting station's disenchant: the chosen pieces out of the pack and, in one request, into Arcane Essence. All of
// them go or none. Where some cannot, the service names them (net/profBook.js disenchant), and the rest are asked for
// again without them. The station's fee is one payment, a fee for each piece asked for.
import { accountRefusalText } from '../net/accountClient.js';
import { deductGold, totalGoldAmount } from '../systems/court.js';
import { realmGoldAct } from '../systems/realmSaves.js';
import { t } from '../systems/textManager.js';
import { workRefusalText } from './stationFeeHost.js';

/** What a press came to. `gone` are the pieces it took apart, for `gave` in all (null where the answer was lost and they
 *  went) and `paid` gold. `already` left the pack too: an earlier press took them, and its answer never came. `refused`
 *  stay, each with why. `text` is what stopped the press before the rest were asked for.
 *  @typedef {{ gone: string[], already: string[], refused: { provenance: string, text: string }[], paid: number,
 *    gave: { essence: number, kept?: number, xp: number } | null, text: string | null }} DisenchantAnswer */

/** The pieces taken from a pack, each with the place it had. @typedef {{ item: any, at: number }[]} Taken */

/** The pieces named by `provenances` out of `pack`, which stays the same list. @param {any[]} pack
 *  @param {readonly string[]} provenances @returns {Taken} */
function takeFrom(pack, provenances) {
  const wanted = new Set(provenances);
  /** @type {Taken} */
  const taken = [];
  const kept = pack.filter((item, at) => {
    if (!wanted.delete(item?.provenance)) return true;
    taken.push({ item, at });
    return false;
  });
  pack.splice(0, pack.length, ...kept);
  return taken;
}

/** Puts pieces back where they were. @param {any[]} pack @param {Taken} taken */
function putBack(pack, taken) {
  for (const { item, at } of taken) pack.splice(Math.min(at, pack.length), 0, item);
}

/** The pieces named that `pack` does not hold, as the service refuses them. @param {any[]} pack
 *  @param {readonly string[]} provenances */
function missingFrom(pack, provenances) {
  const held = new Set(pack.map((item) => item?.provenance));
  const error = 'prof-piece-gone';
  const refused = provenances.filter((one) => !held.has(one)).map((provenance) => ({ provenance, error }));
  return refused.length ? { ok: false, error, refused } : null;
}

/**
 * The pieces asked for, sorted by what the service said of them: those an earlier press took, its answer lost
 * (`already`), those that stay, each with why, and the `rest` it said nothing of.
 * @param {readonly string[]} asked @param {any} answer
 */
function sorted(asked, answer) {
  /** @type {Map<string, { error: string, why?: string }>} */
  const saidOf = new Map((answer?.refused ?? []).map((/** @type {any} */ one) => [one.provenance, one]));
  const isAlready = (/** @type {string} */ provenance) => saidOf.get(provenance)?.why === 'disenchanted';
  return {
    already: asked.filter(isAlready),
    refused: asked
      .filter((provenance) => saidOf.has(provenance) && !isAlready(provenance))
      .map((provenance) => ({ provenance, text: accountRefusalText(saidOf.get(provenance)?.error) })),
    rest: asked.filter((provenance) => !saidOf.has(provenance)),
  };
}

/** The words for a fee the player cannot pay. @param {{ gold: number, have: number }} cost */
const costText = (cost) =>
  t('prof.page.enchant.cost', 'The enchanter asks {gold, number} gold for them. You carry {have, number}.', cost);
/** The words where another character plays by the time the answer comes. */
const switchedText = () =>
  t('prof.page.enchant.switched', 'Your character changed while disenchanting. Check its Stores when you return.');

/**
 * The station's disenchant as its page presses it.
 * @param {{ playerEntity: any, book: any, fees: { press: Function }, session: any, stationHere: () => { fee: number } | null,
 *   whoPlays: () => string, checkpoint: () => void, changed: () => void }} host `book` the professions book, `fees` the
 *   stations' (stationFeeHost.js), `session` the realm character's or null, `whoPlays` the account and the character
 * @returns {(provenances: readonly string[], told?: (text: string) => void) => Promise<DisenchantAnswer>}
 */
export function createDisenchant({ playerEntity, book, fees, session, stationHere, whoPlays, checkpoint, changed }) {
  /**
   * One request for `asked`, and the pieces it took out of the pack. A realm character's leave its record in the
   * request's own batch: the save is checkpointed first, and the pieces leave the pack as the service is first asked and
   * come back on a refusal. The fee is paid before that hold begins, since the home answers no act inside it.
   * @param {readonly string[]} asked @param {any} press the station's fee @param {any[]} pack @param {() => boolean} isHere
   * @returns {Promise<{ answer: any, taken: Taken }>}
   */
  const ask = async (asked, press, pack, isHere) => {
    if (!session) {
      const answer = await book.disenchant(asked, null, { pay: press.pay });
      return { answer, taken: answer?.ok && !answer.elsewhere && isHere() ? takeFrom(pack, asked) : [] };
    }
    const fee = await book.payDisenchantFee(asked, press.pay);
    if (!fee.ok) return { answer: fee, taken: [] };
    /** @type {Taken} */
    let taken = [];
    let isAsked = false;
    const answer = await realmGoldAct({
      session,
      checkpoint: () => {
        if (isHere()) checkpoint();
      },
      reserve: () => () => {
        putBack(pack, taken);
        taken = [];
      },
      call: async (/** @type {any} */ at) => {
        if (!isHere()) return { ok: false, error: 'elsewhere', elsewhere: true };
        if (!isAsked) {
          const missing = missingFrom(pack, asked);
          if (missing) return missing;
          isAsked = true;
          taken = takeFrom(pack, asked);
        }
        return book.disenchant(asked, at, { pay: press.pay });
      },
    });
    return { answer, taken };
  };

  /** Pays `gold` where no home takes the fees, and answers it. @param {any} press @param {number} gold */
  const pay = (press, gold) => {
    if (gold > 0 && !press.home) deductGold(playerEntity, Math.min(gold, totalGoldAmount(playerEntity)));
    return gold;
  };
  /** The Stores and the track read again, where the answer that moved them was lost. */
  const readAgain = () => book.refresh({ force: true }).catch(() => {});

  return async (provenances, told) => {
    /** @type {DisenchantAnswer} */
    const came = { gone: [], already: [], refused: [], paid: 0, gave: null, text: null };
    const stopped = (/** @type {string} */ text) => ({ ...came, text });
    const pack = playerEntity.items;
    const who = whoPlays();
    const isHere = () => who === whoPlays() && pack === playerEntity.items;
    const station = stationHere();
    if (!station) return stopped(t('prof.page.enchant.notHere', 'You are not at an enchanting station.'));
    const fee = station.fee > 0 ? station.fee : 0;
    const cost = { gold: fee * provenances.length, have: totalGoldAmount(playerEntity) };
    if (cost.gold > cost.have) return stopped(costText(cost));
    let left = [...provenances];
    while (left.length) {
      const press = fees.press('enchant', fee, told, left.length);
      // asked of the pack before the fee, which buys these pieces' own work and no other
      const missing = missingFrom(pack, left);
      const { answer, taken } = missing ? { answer: missing, taken: [] } : await ask(left, press, pack, isHere);
      if (!isHere() || answer?.elsewhere) return stopped(switchedText());
      if (answer?.ok) {
        Object.assign(came, {
          gone: left,
          gave: answer.data ?? null,
          paid: came.paid + pay(press, fee * taken.length),
        });
        if (!answer.data) readAgain();
        changed();
        return came;
      }
      const { already, refused, rest } = sorted(left, answer);
      if (rest.length === left.length) return stopped(workRefusalText(answer));
      if (already.length) {
        // the pack's copy goes, and the fee the lost press owed is paid; through the home its own voucher paid it
        const copies = takeFrom(pack, already).length;
        came.already.push(...already);
        came.paid += press.home ? 0 : pay(press, fee * copies);
        readAgain();
        changed();
      }
      came.refused.push(...refused);
      left = rest;
    }
    return came;
  };
}
