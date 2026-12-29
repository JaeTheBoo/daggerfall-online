// @ts-check
// The eight trade-offs in words: what each gives and what it takes, as an item's card and the crafting screens say it.
import { t } from '../textManager.js';

/** Each trade-off's line, its name first and then a colon, read in the player's language when a card draws it. @type {Readonly<Record<string, () => string>>} */
const WORDS = Object.freeze({
  glassEdge: () => t('loot.tradeoff.glassEdge', 'Glass Edge: +15% weapon damage, but you take 10% more damage'),
  overchannel: () =>
    t('loot.tradeoff.overchannel', 'Overchannel: +15% spell damage, but your spells cost 25% more magicka'),
  heavySet: () => t('loot.tradeoff.heavySet', 'Heavy Set: the biggest hits do 20% less, but you run 10% slower'),
  bloodPrice: () =>
    t('loot.tradeoff.bloodPrice', 'Blood Price: double health leech, but no natural health regeneration'),
  longFuse: () =>
    t('loot.tradeoff.longFuse', 'Long Fuse: 30% of each hit comes over 6 seconds, but healing on you is 20% weaker'),
  gambler: () => t('loot.tradeoff.gambler', 'Gambler: your hits do 60% to 150% of their normal damage'),
  bloodCasting: () =>
    t(
      'loot.tradeoff.bloodCasting',
      'Blood Casting: with no magicka left, spells cost health, but you have 20% less magicka',
    ),
  bloodOath: () =>
    t(
      'loot.tradeoff.bloodOath',
      'Blood Oath: your sworn Revenant takes 20% of each hit. If it falls, you lose 20% of your health for 30 seconds',
    ),
});

/** A trade-off's line on a card, or '' for one the game does not know. @param {string} id */
export const tradeoffWords = (id) => WORDS[id]?.() ?? '';

/** A trade-off's name, which its line starts with. @param {string} id */
export const tradeoffName = (id) => tradeoffWords(id).split(/\s*[:：]/)[0];
