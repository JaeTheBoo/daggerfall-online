// @ts-check
// ═══════════════════════════════════════════════════════════════════
// PROF12 (2026-10-02, Mac: "2 and 4") - A BREW'S POTIONS AS DFU'S OWN
// ITEMS (bible/06-Systems/Professions-Arc.md 9.3, 37): the potions the
// alchemy station's brew makes, minted into the pack as DFU's own maker
// mints one - ItemBuilder.CreatePotion (systems/loot/loot.js createPotion: the
// Glass Bottle carrying its recipe's key, the recipe's price and its
// bottle's picture) - so a brewed Healing IS Daggerfall's Healing: it
// stacks, drinks (DrinkPotion's bundle, potions.js) and sells as DFU's.
//
// A POTENT potion (9.3: "+25% magnitude, named so") carries the port's
// own `potent` field (itemFields.js - its share, 25 or a Master
// Alchemist's 40): its name says so (itemInfo.js itemNameParts), its
// magnitudes are raised as it is drunk (scenes/hostMagic.js drinkPotion,
// alchemyLaw potentEffect - AUDIT PROF12 A3: its duration, and its chance
// where it has one, for the fourteen whose magnitude is DFU's default),
// it stacks only with its own share
// (inventory.js), and - DECIDED - it is worth its share more.
//
// No provenance: a potion is DFU's own consumable and stacks; it is no
// crafted piece the market mints again (NOT YET - Professions-Arc 37).
// ═══════════════════════════════════════════════════════════════════
import { createPotion } from './loot/loot.js';
import { potionById, potentOk, potentLasts, potentAble } from '../net/alchemyLaw.js';
import {
  mixRecordOfGood,
  mixKeyOf,
  mixNameOf,
  mixPictureOf,
  mixGoodOf,
  mixGoodOk,
  mixRecordOk,
} from '../net/mixLaw.js';
import { mixPotionName } from './mixShown.js';
import { t } from './textManager.js';
import { professionName } from '../net/professionLaw.js';

/** What the station says of a brew whose answer did not come (smithItems.js's kept words' shape). */
export const BREW_KEPT_TEXT =
  'The cauldron bubbled, but no word came back. The brew is kept and will be bottled when word comes.';
/** The potions a brew's answer makes (`{ potion, count, potent }`), each DFU's own potion - or none for an answer that
 *  names no potion. */
export function brewItems(data) {
  const p = potionById(data?.potion);
  if (!p) return [];
  const n = Number.isSafeInteger(data?.count) ? Math.max(1, Math.min(3, data.count)) : 1;
  const potent = potentOk(data?.potent) && potentAble(p) ? data.potent : 0; // AUDIT PROF-541 B3: never a Potent Cure - its name and worth +25% for nothing
  const out = [];
  for (let i = 0; i < n; i++) {
    const it = createPotion(p.key);
    if (potent) {
      it.potent = potent;
      it.value = Math.round(((Number(it.value) || 0) * (100 + potent)) / 100);
    }
    out.push(it);
  }
  return out;
}

/**
 * A mix's potion as its made word's good names it (net/mixLaw.js mixGoodOf): DFU's Glass Bottle carrying the potion's
 * own record (`mix`), a key hashed from it so it stacks only with its own kind, its maker's name or its first effect's,
 * DFU's bottle picture for that effect, and the worth the service gave it. Null for a good no mix makes.
 * @param {unknown} good
 */
export function mixedPotionOf(good) {
  const record = mixRecordOfGood(good);
  if (!record) return null;
  return {
    ...createPotion(mixKeyOf(record)),
    mix: record,
    name: mixNameOf(record),
    value: /** @type {number} */ (/** @type {unknown[]} */ (good)[4]),
    worldTextureRecord: mixPictureOf(record),
  };
}

/** What a brew says: "You brewed 2 Potent Potions of Healing (+25% magnitude)" - AUDIT PROF12 A3: a potion whose
 *  magnitude is DFU's default "(lasts 25% longer)" (alchemyLaw potentLasts). */
export function brewedText(data) {
  const p = potionById(data?.potion);
  if (!p) return 'You brewed nothing.';
  const n = Number.isSafeInteger(data?.count) ? data.count : 1;
  const potent = potentOk(data?.potent) && potentAble(p); // AUDIT PROF-541 B3
  return `You brewed ${n === 1 ? 'a' : n} ${potent ? 'Potent ' : ''}${n === 1 ? 'Potion' : 'Potions'} of ${p.name}${potent ? (potentLasts(p) ? ` (lasts ${data.potent}% longer)` : ` (+${data.potent}% magnitude)`) : ''}`;
}

/** What the station says of a mix whose answer did not come: it is kept, and its potions come with the answer. */
export const mixKeptText = () =>
  t(
    'mix.said.kept',
    'The mix is ground, but no word came back. It is kept, and its potions are bottled when word comes.',
  );

/** The bottles a mix's answer makes (`{ record, made, worth }`): `made` of its potion, or none. @param {any} data */
export function mixItems(data) {
  if (!mixRecordOk(data?.record)) return [];
  const good = mixGoodOf(data.record, data.made, data.worth);
  if (!mixGoodOk(good)) return [];
  const out = [];
  for (let i = 0; i < data.made; i++) {
    const it = mixedPotionOf(good);
    if (it) out.push(it);
  }
  return out;
}

/** The potions a brew's or a mix's answer makes, or null for an answer that is neither. @param {any} data */
export function potionsMadeOf(data) {
  if (typeof data?.potion === 'string') return brewItems(data);
  return data?.record !== undefined && Number.isSafeInteger(data?.tries) ? mixItems(data) : null;
}

const counted = (/** @type {unknown} */ v) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) > 0 ? /** @type {number} */ (v) : 0;

/**
 * What a mix says: the potions made and their name, the tries that did not come out, a Brewer's second potions and
 * the ingredients Frugal kept. @param {any} data the service's answer
 */
export function mixedText(data) {
  const made = counted(data?.made),
    failed = counted(data?.failed),
    tries = counted(data?.tries);
  if (!made) return t('mix.said.none', 'No potion came out of the mix.');
  const name = mixRecordOk(data?.record) ? mixPotionName(data.record) : '';
  const twice = Math.max(0, made - (tries - failed));
  const units = tries * (Array.isArray(data?.keys) ? data.keys.length : 0);
  const spent = Array.isArray(data?.spent) ? data.spent.reduce((sum, n) => sum + counted(n), 0) : units;
  const kept = Math.max(0, units - spent);
  return [
    t('mix.said.made', 'You mixed {n, plural, one {a potion} other {# potions}}: {name}.', { n: made, name }),
    failed ? t('mix.said.failed', '{n, plural, one {One try} other {# tries}} did not come out.', { n: failed }) : '',
    twice ? t('mix.said.twice', '{n, plural, one {One potion} other {# potions}} came out twice.', { n: twice }) : '',
    kept
      ? t('mix.said.frugal', 'Frugal kept {n, plural, one {an ingredient} other {# ingredients}}.', { n: kept })
      : '',
  ]
    .filter(Boolean)
    .join(' ');
}

/** What a brew's or a mix's potions say as they go in the pack. @param {any} data */
export const potionsMadeText = (data) => (typeof data?.potion === 'string' ? `${brewedText(data)}.` : mixedText(data));

/** What the station says of a mix answered: its potions, its XP, the effects it found and the fee paid. @param {any} data
 *  @param {number} [fee] the Alchemist's gold this press paid */
export function mixDoneText(data, fee = 0) {
  const xp = counted(data?.xp),
    found = counted(data?.found);
  return [
    mixedText(data),
    t('mix.said.xp', '+{xp} {profession} experience.', { xp, profession: professionName('alchemy') }),
    found ? t('mix.said.found', 'You found {n, plural, one {a new effect} other {# new effects}}.', { n: found }) : '',
    fee > 0 ? t('mix.said.fee', 'You paid the alchemist {fee} gold.', { fee }) : '',
  ]
    .filter(Boolean)
    .join(' ');
}
