// @ts-check
// The player's hand at the Unknown Gems tab of the jeweler's bench (ui/professions/gemCraft/unknownTab.js): the pack's
// Unknown Gems and special gems, an Unknown Gem opened, and three special gems traded for an Unknown Gem. The account
// service decides both. The gems leave the pack inside the realm's hold and come back on a refusal, and the new gem goes
// into the pack as soon as the service names it, before the chipping game starts: the game cannot change it.
import { movedFirstText } from '../net/bagLaw.js';
import { professionName } from '../net/professionLaw.js';
import { GEMS_FOR_ONE, REFINE_ESSENCE, REFINE_GOODS, specialGemOf } from '../net/specialGemLaw.js';
import { unknownGemTypeOf } from '../net/unknownGemLaw.js';
import { mintSpecialGem, mintUnknownGem } from '../systems/gems.js';
import { addItem } from '../systems/inventory.js';
import { itemLongName } from '../systems/item/itemInfo.js';
import { isLocked } from '../systems/item/itemLock.js';
import { madeGiven } from '../systems/madeWords.js';
import { realmGoldAct } from '../systems/realmSaves.js';
import { noteGemLesson } from '../systems/specialGems/gemLessons.js';
import { t } from '../systems/textManager.js';
import { packHold, sameHands } from './benchHands.js';
import { workRefusalText } from './stationFeeHost.js';

/** An opened stone for the chipping game: its gem, the seed and the rank its rock comes from, and the request `rid`.
 *  @typedef {{ rid: string, type: string, gemId: string, seed: number, rank: number }} OpenedStone */
/** A press's answer to the page: `stone` for an opening, `made` what the finished window shows.
 *  @typedef {{ ok: boolean, text: string, stone?: OpenedStone, made?: import('../ui/professions/madeItems.js').Made }} RefineAnswer */

/** The bench's host. `book` is the professions' book, `session` the realm's or null, `checkpoint` the save's, `changed`
 *  tells it of the pack, and `isKept` is whether a market act holds a gem by its record.
 * @param {{ book: any, player: any, session: any, atBench: () => boolean, checkpoint: () => any, changed: () => void,
 *   isKept: (provenance: string) => boolean }} host */
export function createRefineBench({ book, player, session, atBench, checkpoint, changed, isKept }) {
  const packNow = () => /** @type {any[]} */ (Array.isArray(player.items) ? player.items : []);
  /** The pack's gems of a kind that no lock and no market act keeps. @param {(item: any) => unknown} isOne */
  const looseGems = (isOne) =>
    packNow().filter(
      (item) => typeof item?.provenance === 'string' && isOne(item) && !isLocked(item) && !isKept(item.provenance),
    );
  const paidText = (/** @type {number} */ xp) =>
    xp > 0
      ? t('prof.sockets.pays', '(+{xp} {profession} experience)', { xp, profession: professionName('jewelcrafting') })
      : '';

  /** The gem an answer names, put in the pack once: an answer may come both to the press and to `settle`.
   *  @param {any} data @returns {any} the item, or null */
  function given(data) {
    const alreadyHere = packNow().find((item) => item?.provenance === data.record);
    if (alreadyHere) return alreadyHere;
    const item = data.gem ? mintSpecialGem(data.gem, data.record) : mintUnknownGem(data.type, data.record);
    if (!item) return null;
    madeGiven(item, data);
    addItem((player.items ??= []), item);
    noteGemLesson(item);
    return item;
  }

  const leftText = () =>
    t('prof.refine.left', 'Your character changed during the work. Look at its pack and Stores when you return.');

  /** Asks the service for a work that uses gems up, with the gems out of the pack while it answers.
   *  @param {readonly any[]} gems @param {(realm: any) => Promise<any>} ask @returns {Promise<{ data?: any, text: string }>} */
  async function worked(gems, ask) {
    const isSame = sameHands(player);
    const { takeOut, putBack } = packHold(packNow(), gems);
    const r = await realmGoldAct({
      session,
      checkpoint: () => {
        if (isSame()) checkpoint();
      },
      reserve: () => putBack,
      call: (realm) => {
        if (!isSame()) return Promise.resolve({ ok: false, error: 'elsewhere', elsewhere: true });
        takeOut();
        return ask(realm);
      },
    });
    if (r?.elsewhere || !isSame()) return { text: leftText() };
    if (!r?.ok) {
      // an earlier work used these up, and its answer was lost
      const usedUp = gems.filter((gem) => r?.gone?.includes(gem.provenance));
      if (usedUp.length) {
        packHold(packNow(), usedUp).takeOut();
        changed();
      }
      return { text: workRefusalText(r) };
    }
    takeOut();
    if (r.data) return { data: { ...r.data, rid: r.rid ?? null }, text: '' };
    changed();
    return {
      text: t(
        'prof.refine.unheard',
        'The work was done, but its answer was lost on the way. Open this page again to get your gem.',
      ),
    };
  }

  const made = (/** @type {any} */ item, /** @type {any} */ data) => ({
    items: [item],
    stored: null,
    xp: Number(data.xp) || 0,
    profession: professionName('jewelcrafting'),
  });
  const away = () => ({ ok: false, text: t('prof.sockets.away', "You are not at a jeweler's bench any more.") });
  const moved = () => ({ ok: false, text: t('prof.refine.moved', 'Those gems are not all in your pack any more.') });

  return {
    /** Whether Unknown Gems can be opened now. `wake` is told once if the answer is still to come. @param {() => void} [wake] */
    isOpen: (wake) => book.regional.unknownGemsOpen(wake) === true,
    /** How many Unknown Gems of a type the player can use. @param {string} type */
    unknownHeld: (type) => looseGems((item) => unknownGemTypeOf(item) === type).length,
    /** The special gems of the pack that are not set in a piece. @returns {any[]} */
    specialGems: () => looseGems(specialGemOf),
    /** Whether opened gems whose answer was lost came now, and puts them in the pack. @returns {Promise<boolean>} */
    async settle() {
      const isSame = sameHands(player);
      const answered = await book.settleWorks((/** @type {any} */ data) => {
        if (isSame()) given(data);
      });
      if (answered && isSame()) changed();
      return answered > 0;
    },

    /** Opens one Unknown Gem of a type. The special gem goes into the pack, and the answer has its stone to chip.
     *  @param {string} type @returns {Promise<RefineAnswer>} */
    async open(type) {
      if (!atBench()) return away();
      const gemNow = () => (session ? looseGems((item) => unknownGemTypeOf(item) === type)[0] : null);
      if (!gemNow()) return moved();
      const isSame = sameHands(player);
      // what the Stores lack goes in before the record is held: a put-in needs a save, and none goes during the hold
      const goods = await book.ensureInStores(REFINE_GOODS, { work: true });
      if (!isSame()) return { ok: false, text: leftText() };
      if (!goods.ok) return { ok: false, text: `${workRefusalText(goods)}${movedFirstText(goods)}` };
      const gem = gemNow();
      if (!gem) return { ok: false, text: `${moved().text}${movedFirstText(goods)}` };
      const { data, text } = await worked([gem], (realm) => book.refine(gem.provenance, { realm }));
      const item = data ? given(data) : null;
      if (!item) return { ok: false, text };
      changed();
      return {
        ok: true,
        text: paidText(data.xp),
        stone: { rid: data.rid, type: data.type, gemId: data.gem, seed: data.seed, rank: data.rank },
        made: made(item, data),
      };
    },

    /** The Essence of a clean opening, claimed with its blows. @param {string} rid @param {number[][]} blows
     *  @returns {Promise<RefineAnswer>} */
    async claim(rid, blows) {
      const r = await book.refineClean(rid, blows);
      return r?.ok
        ? {
            ok: true,
            text: t('prof.refine.clean', 'Not one slip: {n} Arcane Essence came back to your Stores.', {
              n: REFINE_ESSENCE,
            }),
          }
        : { ok: false, text: workRefusalText(r) };
    },

    /** Three special gems for one Unknown Gem of a type. @param {readonly any[]} gems @param {string} type
     *  @returns {Promise<RefineAnswer>} */
    async trade(gems, type) {
      if (!atBench()) return away();
      const loose = looseGems(specialGemOf);
      if (!session || gems.length !== GEMS_FOR_ONE || !gems.every((gem) => loose.includes(gem))) return moved();
      const ids = gems.map((gem) => gem.provenance);
      const { data, text } = await worked(gems, (realm) => book.swapGems(ids, type, { realm }));
      const item = data ? given(data) : null;
      if (!item) return { ok: false, text };
      changed();
      return {
        ok: true,
        text: t('prof.refine.traded', 'Three gems became one {gem}.', { gem: itemLongName(item) }),
        made: made(item, data),
      };
    },
  };
}
