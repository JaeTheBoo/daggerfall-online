// @ts-check
// An Unknown Gem a harvest found, put in the pack: the piece the service's answer names, told to the character's home
// with the word that answer signed. The gathering's book asks it once a harvest, kept ones too (net/profBook.js).
import { addItem } from '../inventory.js';
import { mintUnknownGem } from '../gems.js';
import { madeGiven } from '../madeWords.js';
import { noteGemLesson } from '../specialGems/gemLessons.js';

/**
 * The hand a page gives its book. It answers whether the harvest's answer put a gem in the pack.
 * @param {any} entity the player @param {() => void} changed the save's own soon
 * @returns {(answer: any) => boolean}
 */
export const unknownGemHand = (entity, changed) => (answer) => {
  const found = answer?.unknownGem;
  const item = found ? mintUnknownGem(found.type, found.id) : null;
  if (!item) return false;
  madeGiven(item, answer);
  addItem((entity.items ??= []), item);
  changed();
  noteGemLesson(item);
  return true;
};
