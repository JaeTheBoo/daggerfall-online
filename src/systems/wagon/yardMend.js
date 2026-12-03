// @ts-check
// The Wagon Yard's mend for its price, asked where a home holds the character's purse and its rules (claims `on` or
// `log`): the `wagonMend` act (wagonMendAct.js), so the gold is the home's change and the wagon's rise to whole is one
// the home was paid for. The page mends the wagon as the act's half, on its yes. Elsewhere the page pays and mends at
// once, as it always did.
import { doAct, actThroughHome } from '../realmActs.js';
import { deathHomeHeld } from '../deathPenalty.js';
import { deductGold } from '../court.js';
import { mendWagon } from './wagonUpkeep.js';
import { PIECE_UID_RE } from '../../net/realm/pieceBookShape.js';
import { t } from '../textManager.js';

const unheldText = () =>
  t('realm.service.unheld', 'The realm does not hold one of those pieces yet. Try again in a moment.');

/**
 * Wagon `w` mended whole for `price`, then `after()`. Answers `{ ok, text }`: through a home, the realm's word.
 * @param {any} entity @param {any} w @param {number} price @param {() => void} [after]
 * @returns {Promise<{ ok: boolean, text: string }>}
 */
export async function yardMend(entity, w, price, after) {
  const mend = () => {
    mendWagon(w);
    after?.();
  };
  if (!actThroughHome() || !deathHomeHeld()) {
    deductGold(entity, price);
    mend();
    return { ok: true, text: '' };
  }
  if (typeof w?.uid !== 'string' || !PIECE_UID_RE.test(w.uid)) return { ok: false, text: unheldText() };
  const r = await doAct(entity, 'wagonMend', { u: w.uid, g: price }, { half: () => mend() });
  return { ok: r.ok, text: r.text };
}
