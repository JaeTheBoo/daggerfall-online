// @ts-check
// The card packs as realm acts (net/realm/actKinds.js cardPackBuy, cardPackOpen): a pack bought at a tavern's counter
// or card table, and a pack opened from one of the character's lists. Each rule is the pack's own function
// (cardSources.js), run by the judge on the home's copy of the character, and an opening is drawn on the home's seed
// (`a.r`), which no page knows ahead. The judge reads what the rule moved in the lists (net/realm/craftBook.js) and
// the home lays it on its save, so the pack and its cards are the server's and the page shows the answer.
import { seededRolls } from '../seededRolls.js';
import { sessionSeed } from '../../net/realm/actKinds.js';
import { actPlaceOf } from '../actPlace.js';
import { CRAFT_LISTS } from '../../net/realm/craftBook.js';
import { buyCardPack, openCardPack } from './cardSources.js';
import { isCardPack } from '../iliac/iliacItems.js';
import { SERVICE_BUILDINGS } from '../serviceActs.js';
import { skillValue, SKILLS } from '../skills.js';
import { liveStat } from '../statMods.js';
import { t } from '../textManager.js';

const DONE = Object.freeze({ ok: true, text: '' });
const refused = () => ({ ok: false, text: t('realm.act.refused', 'The realm refused this change. Try again later.') });
const unheld = () => ({
  ok: false,
  text: t('realm.service.unheld', 'The realm does not hold one of those pieces yet. Try again in a moment.'),
});
const poor = () => ({ ok: false, text: t('realm.service.poor', 'You do not have enough gold.') });

/** The buyer's haggle at a counter, as the tavern's windows read it (scenes/worldModes.js cardHaggle). @param {any} entity */
export const packHaggleOf = (entity) => ({
  mercantile: skillValue(entity, SKILLS.Mercantile),
  personality: entity?.stats?.personality == null ? 50 : liveStat(entity, 'personality'),
});

/**
 * A pack bought where the home seated the act: a building, and a tavern where the game's files say what stands
 * there. The counter's quality is the files' where they hold one, else the page's (`q`). @param {any} entity @param {any} a
 */
function packBuyRule(entity, a) {
  const place = actPlaceOf(a);
  const b = place ? place.building : null;
  if (place === false || (place && (place.kind !== 'interior' || (b && b.type !== SERVICE_BUILDINGS.tavern))))
    return refused();
  const quality = Number.isSafeInteger(b?.quality) ? /** @type {number} */ (b?.quality) : a.q;
  return buyCardPack(entity, { quality, skills: packHaggleOf(entity) }).ok ? DONE : poor();
}

/** A pack opened off list `w`: the first pack it holds, its cards into that list. @param {any} entity @param {any} a */
function packOpenRule(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const list = entity?.[CRAFT_LISTS[/** @type {keyof typeof CRAFT_LISTS} */ (a.w)]];
  const pack = Array.isArray(list) ? list.find((/** @type {any} */ it) => isCardPack(it) && !it.questItem) : null;
  if (!pack) return unheld();
  return openCardPack(pack, list, { rolls: seededRolls(`craft:cardPackOpen:${a.r}`) }) ? DONE : refused();
}

/** The card packs' rules (realmActRules.js ACT_RULES). */
export const CARD_PACK_RULES = Object.freeze({ cardPackBuy: packBuyRule, cardPackOpen: packOpenRule });
