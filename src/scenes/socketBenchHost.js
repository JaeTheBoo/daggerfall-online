// @ts-check
// The player's hand at the Sockets tab of the jeweler's bench (ui/professions/gemCraft/socketTab.js): the pack's pieces a
// socket can be tried for, its Socket Kits, and a try by hand or with one. The account service decides a try, and its
// answer is laid on the piece with the service's word, so the character's home takes the change. A kit leaves the pack
// inside the realm's hold, in the batch that takes it out of the character's record, and comes back on a refusal.
import { socketGoods, socketKitOf } from '../net/socketLaw.js';
import { professionName } from '../net/professionLaw.js';
import { movedFirstText } from '../net/bagLaw.js';
import { itemLongName } from '../systems/item/itemInfo.js';
import { isLocked } from '../systems/item/itemLock.js';
import { GEM_NAMES } from '../systems/loot/gemGrades.js';
import { nextSocket, socketRefusal } from '../systems/loot/socketCraft.js';
import { madeSocketed } from '../systems/madeWords.js';
import { craftDoorPresses, craftSettled } from '../systems/item/craftDoor.js';
import { noteAct } from '../systems/questlines/qlActs.js';
import { realmGoldAct } from '../systems/realmSaves.js';
import { isSocketKit } from '../systems/socketKitItems.js';
import { setSpecialGem, specialGemsFor } from '../systems/specialGems/specialGemSet.js';
import { gemSetRefused, gemSetText } from '../systems/specialGems/specialGemWords.js';
import { specialGemOf } from '../net/specialGemLaw.js';
import { t } from '../systems/textManager.js';
import { oddsWords } from '../ui/professions/gemCraft/socketWords.js';
import { packHold, sameHands } from './benchHands.js';
import { workRefusalText } from './stationFeeHost.js';

/** A piece the tab lists: its next socket, or null with `why` it has none now.
 *  @typedef {{ item: any, id: string, name: string, next: ReturnType<typeof nextSocket>, why: ReturnType<typeof socketRefusal> }} SocketPiece */
/** A try's answer to the page. @typedef {{ ok: boolean, text: string, opened?: boolean }} SocketAnswer */

/** What a kit's refusals say, where the service's word is every crafted piece's. @type {Readonly<Record<string, () => string>>} */
const KIT_REFUSALS = Object.freeze({
  'prof-no-piece': () => t('prof.sockets.kit.used', 'That Socket Kit was used already, so it leaves your pack.'),
  'prof-piece-busy': () =>
    t('prof.sockets.kit.busy', 'That Socket Kit is on the market or on its way to somebody, so it cannot be used.'),
  'prof-piece-gone': () => t('prof.sockets.kit.gone', 'That Socket Kit is not loose in your pack.'),
});

/** What a try came to, with the odds of the next one. @param {any} item @param {any} data the service's answer */
function triedText(item, data) {
  const pays =
    data.xp > 0
      ? ` ${t('prof.sockets.pays', '(+{xp} {profession} experience)', { xp: data.xp, profession: professionName('jewelcrafting') })}`
      : '';
  if (data.opened)
    return `${t('prof.sockets.opened', 'Your {piece} has a new open socket.', { piece: itemLongName(item) })}${pays}`;
  const next = nextSocket(item);
  const failed = t('prof.sockets.failed', 'The try failed. The next one has a chance of {odds}.', {
    odds: next ? oddsWords(next) : '',
  });
  const gem = GEM_NAMES[data.kept];
  const back = gem ? ` ${t('prof.sockets.kept', 'You get the {gem} back.', { gem })}` : '';
  return `${failed}${back}${pays}`;
}

/**
 * @param {{ book: any, player: any, session: any, atBench: () => boolean, checkpoint: () => any, changed: () => void,
 *   isKept: (provenance: string) => boolean }} host the professions' book, the player's entity, the realm session or
 *  null, whether the player stands at a jeweler's bench, the save's checkpoint and its word that the pack changed, and
 *  whether a market act holds a piece
 */
export function createSocketBench({ book, player, session, atBench, checkpoint, changed, isKept }) {
  /** @type {WeakMap<object, string>} the page's own name for a piece that has no id and no record */
  const pageNames = new WeakMap();
  let named = 0;
  /** What tells a piece from the others, for as long as the page lives. @param {any} item @returns {string} */
  const nameOf = (item) => {
    const known = item.uid ?? item.provenance ?? pageNames.get(item);
    if (known) return known;
    named++;
    pageNames.set(item, `piece-${named}`);
    return `piece-${named}`;
  };
  const isHeld = (/** @type {any} */ item) => typeof item.provenance === 'string' && isKept(item.provenance);
  const packNow = () => /** @type {any[]} */ (Array.isArray(player.items) ? player.items : []);
  const awayText = () => t('prof.sockets.away', "You are not at a jeweler's bench any more.");
  const movedText = () => t('prof.sockets.moved', 'That piece has changed. Pick it again.');
  const leftText = () =>
    t('prof.sockets.left', 'Your character changed during the try. Look at its pack and Stores when you return.');

  /** The try as the service reads it, or null where the piece takes none now. @param {any} item */
  function attemptOn(item) {
    if (!packNow().includes(item) || isHeld(item) || socketRefusal(item)) return null;
    const next = /** @type {NonNullable<ReturnType<typeof nextSocket>>} */ (nextSocket(item));
    return { next, asked: { gear: next.gear, nth: next.nth, fails: next.fails, hard: next.isHard } };
  }

  /** An answered try laid on its piece. @param {any} item @param {any} data @returns {SocketAnswer} */
  function laid(item, data) {
    const took = packNow().includes(item) && madeSocketed(item, data);
    changed();
    if (!took)
      return { ok: false, text: t('prof.sockets.lost', 'The try was made, but your piece has changed since then.') };
    noteAct('gem-socketed');
    return { ok: true, opened: data.opened === true, text: triedText(item, data) };
  }

  /** The kits of the pack for one socket that no market act holds and no lock keeps. @param {string} gear @param {number} nth @returns {any[]} */
  const kits = (gear, nth) =>
    packNow().filter((item) => {
      const kit = isSocketKit(item) && !isLocked(item) && !isHeld(item) ? socketKitOf(item) : null;
      return kit?.gear === gear && kit.nth === nth;
    });

  return {
    /** Whether sockets can be tried for now. `wake` is told once if the answer is still to come. @param {() => void} [wake] */
    isOpen: (wake) => book.regional.socketsOpen(wake) === true,

    /** The pack's pieces that take a socket: the ones with a try left first. @returns {SocketPiece[]} */
    pieces() {
      const rows = packNow()
        .filter((item) => item && !isHeld(item))
        .map((item) => ({
          item,
          id: nameOf(item),
          name: itemLongName(item),
          next: nextSocket(item),
          why: socketRefusal(item),
        }))
        .filter(({ why }) => why !== 'not');
      return [...rows.filter(({ why }) => !why), ...rows.filter(({ why }) => why)];
    },
    kits,
    /** The special gems of the pack that a piece takes now. @param {any} item */
    gemsFor: (item) => specialGemsFor(item, packNow().filter((gem) => !isHeld(gem))),

    /** Sets a special gem in a piece for good. The realm sets it where it holds the character. @param {any} item @param {any} gem
     *  @returns {Promise<SocketAnswer>} */
    setGem(item, gem) {
      const words = gemSetText(itemLongName(item), /** @type {any} */ (specialGemOf(gem)));
      const { gemSet } = craftDoorPresses({
        payer: () => player,
        gemSet: (/** @type {any} */ piece, /** @type {any} */ held) => setSpecialGem(piece, held, player),
      });
      return new Promise((resolve) => {
        craftSettled(gemSet(item, gem), (done) => {
          if (done?.ok) {
            noteAct('gem-socketed');
            changed();
          }
          resolve(done?.ok ? { ok: true, text: words } : { ok: false, text: gemSetRefused(done ?? {}) });
        });
      });
    },

    /** A try by hand, with the gem and the ore the jeweler picked. @param {any} item @param {{ gem: string, ore: string | null }} picked
     *  @returns {Promise<SocketAnswer>} */
    async tryByHand(item, { gem, ore }) {
      if (!atBench()) return { ok: false, text: awayText() };
      const attempt = attemptOn(item);
      if (!attempt) return { ok: false, text: movedText() };
      const isSame = sameHands(player);
      const goods = socketGoods(attempt.next.attempt, gem, ore) ?? [];
      const r = await book.socket({ ...attempt.asked, gem, ore }, { on: nameOf(item), goods });
      if (r?.elsewhere || !isSame()) return { ok: false, text: leftText() };
      if (!r?.ok) return { ok: false, text: `${workRefusalText(r)}${movedFirstText(r)}` };
      return laid(item, r.data);
    },

    /** A try with the first of the pack's kits for the piece's next socket. @param {any} item @returns {Promise<SocketAnswer>} */
    async tryWithKit(item) {
      if (!atBench()) return { ok: false, text: awayText() };
      const attempt = attemptOn(item);
      const kit = attempt && session ? kits(attempt.next.gear, attempt.next.nth)[0] : null;
      if (!attempt || !kit) return { ok: false, text: movedText() };
      const isSame = sameHands(player);
      const { takeOut, putBack } = packHold(packNow(), [kit]);
      const r = await realmGoldAct({
        session,
        checkpoint: () => {
          if (isSame()) checkpoint();
        },
        reserve: () => putBack,
        call: (realm) => {
          if (!isSame()) return Promise.resolve({ ok: false, error: 'elsewhere', elsewhere: true });
          takeOut();
          return book.socket({ ...attempt.asked, kit: kit.provenance }, { on: nameOf(item), realm });
        },
      });
      if (r?.elsewhere || !isSame()) return { ok: false, text: leftText() };
      if (!r?.ok) {
        // the service has no such kit: it was used, and the answer that said so was lost
        if (r?.error === 'prof-no-piece') {
          takeOut();
          changed();
        }
        return { ok: false, text: KIT_REFUSALS[r?.error]?.() ?? workRefusalText(r) };
      }
      takeOut();
      if (!r.data) {
        book.refresh({ force: true }).catch(() => {});
        changed();
        return {
          ok: false,
          text: t('prof.sockets.unheard', 'The Socket Kit was used, but its answer was lost on the way.'),
        };
      }
      return laid(item, r.data);
    },
  };
}
