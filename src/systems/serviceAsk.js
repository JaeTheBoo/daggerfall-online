// @ts-check
// The paid services asked of the character's home (serviceActs.js) from their windows: the window shows "Asking the
// realm..." and then the realm's answer, and pays nothing itself. What it says is read from what the record keeps:
// the gold from the home's change, a donation's favour and a summoning's answer from the book, a room from the rooms.
import { doAct, actThroughHome, actAskingText } from './realmActs.js';
import { hudTextWhenShown } from './notify.js';
import { totalGoldAmount } from './court.js';
import { addPermanentScene, interiorSceneName } from './sceneCache.js';
import { donationFavour } from './guild/guildServiceActions.js';
import { rewardBookOf } from '../net/realm/rewardBook.js';
import { groupHeld } from '../net/realm/heldGroups.js';
import { getReputation } from './faction/factionRep.js';

/** Whether the services go through a home now: online, with the character's home answering. */
export const servicesThroughHome = () => actThroughHome();

/** A box of one centred line. @param {string} text */
export const lineBox = (text) => ({ rows: [{ text, center: true }] });
/** The gold an answer paid, as the home moved it, coin and paper: its half holds the change. @param {any} out */
export const paidOf = (out) => -((out?.half?.gold?.c ?? 0) + (out?.half?.gold?.p ?? 0));
/** The book's last answer of a service, as the answer left it on the character. @param {any} entity @param {string} k */
export const bookAnswer = (entity, k) => rewardBookOf(entity?.rewardBook).a[k];

/** The window's own half of a service: nothing but the home's change kept, since the gold and the fields are the
 *  home's. @param {any} [g] */
const NO_HALF = (g = null) => ({ ok: true, text: '', gold: g ?? {} });

/**
 * Act `k` asked through the home from a window: the boxes to show now (the asking box), and the realm's own once it
 * comes, through `said(out)` into `answer(boxes)`. `answer` is false once the window has gone, and a late answer is
 * then said on the HUD's line. `half` is the page's own part of a yes, run as the act lands.
 * @param {any} entity @param {string} k @param {any} a
 * @param {{ said: (out: import('./realmActs.js').ActAnswer) => any[] | null, answer: (boxes: any[]) => boolean, half?: ((g?: any) => any) | null }} o
 */
export function askService(entity, k, a, { said, answer, half = null }) {
  /** @type {any} */
  const asking = { ...lineBox(actAskingText()), waiting: true };
  asking.onClick = () => [asking];
  const tell = (/** @type {import('./realmActs.js').ActAnswer} */ out, /** @type {boolean} */ late) => {
    const boxes = said(out) ?? [];
    const words = boxes[0]?.rows?.map((/** @type {any} */ r) => r.text).join(' ');
    if (!answer(boxes) && late && words) hudTextWhenShown(words);
  };
  doAct(entity, k, a, {
    half: half ?? NO_HALF,
    shown: () => true,
    onLate: (out) => {
      tell(out, true);
      return true;
    },
  }).then(
    (out) => tell(out, false),
    () => tell({ ok: false, text: '' }, false),
  );
  return [asking];
}

/**
 * A donation of `g` gold through the home. The purse too light is the window's own words (`poor`). On a yes the favour
 * is the realm's roll, raised on the page's regard, as reputation is still the page's; `thanks(paid, favour)` makes the
 * boxes from the gold the record kept. @param {any} entity
 * @param {{ g: number, store: any, divine: number, poor: () => any[], thanks: (paid: number, favour: { raised: boolean }) => any[],
 *   answer: (boxes: any[]) => boolean }} o
 */
export function donateThroughHome(entity, { g, store, divine, poor, thanks, answer }) {
  if (totalGoldAmount(entity) < g) return poor();
  const before = store ? getReputation(store, divine) : 0;
  return askService(entity, 'donate', { g, ...(Number.isSafeInteger(divine) ? { v: divine } : {}) }, {
    answer,
    said: (out) => {
      if (!out.ok) return [lineBox(out.text)];
      // where the server holds the guilds its favour came with the answer: the regard it wrote says whether it rose
      if (groupHeld('guilds') && store) return thanks(paidOf(out), { raised: getReputation(store, divine) > before });
      const roll = bookAnswer(entity, 'd');
      const favour = Number.isSafeInteger(roll) && store ? donationFavour(store, divine, paidOf(out), roll) : { raised: false };
      return thanks(paidOf(out), favour);
    },
  });
}

/**
 * A room of `d` days at this tavern through the home: map `m` and building `b` as the page keys its rooms, `q` the
 * quality it priced at, `free` the window's word on a knight's free room, which the realm checks by rank and region.
 * The record's rooms land with the answer; the page holds the room's scene. `done(out)` makes the boxes after a yes.
 * @param {any} entity
 * @param {{ m: number, b: number, d: number, q?: number, free: boolean, sceneCache: any, done: (out: import('./realmActs.js').ActAnswer) => any[] | null,
 *   answer: (boxes: any[]) => boolean }} o
 */
export function rentThroughHome(entity, { m, b, d, q = 0, free, sceneCache, done, answer }) {
  const half = (/** @type {any} */ g = null) => {
    if (sceneCache) addPermanentScene(sceneCache, interiorSceneName(m, b));
    return NO_HALF(g);
  };
  return askService(entity, 'rentRoom', { m, b, d, q, k: free ? 1 : 0 }, {
    half,
    answer,
    said: (out) => (out.ok ? done(out) : [lineBox(out.text)]),
  });
}
