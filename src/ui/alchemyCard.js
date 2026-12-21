// @ts-check
// An item's alchemy on its card. A mixed bottle's effects and an ingredient's are boxes one under another, a helpful one
// green, a harmful one red and "?" for one the reader cannot read yet: a bottle's with magnitude and duration, the
// unread ones last, and "Named by its maker" under a named one; an ingredient's each from the Alchemy rank that reveals
// it. An apparatus shows its quality. The words are systems/mixShown.js's; this file only draws them.
import {
  mixedPotionLines,
  mixNamedLine,
  ingredientEffectsSeen,
  mixEffectName,
  apparatusCardLine,
} from '../systems/mixShown.js';
import { mixEffectById } from '../net/mixLaw.js';

/** @param {string} tag @param {string|null} [cls] @param {string|null} [text] */
const el = (tag, cls = null, text = null) => {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text != null) n.textContent = text;
  return n;
};

/**
 * An effect as a card shows it: "?" until read, then green if it helps and red if it harms.
 * @param {string|null} text its words, null while unread @param {boolean} [harmful]
 */
function effectBox(text, harmful = false) {
  if (text == null) return el('span', 'alch-box hid', '?');
  return el('span', harmful ? 'alch-box harm' : 'alch-box good', text);
}

/** The block for `item`'s card, or null for an item with no alchemy to say. @param {any} item */
export function alchemyCard(item) {
  const potion = mixedPotionLines(item);
  if (potion) {
    const block = el('div', 'alch alch-boxes');
    for (const line of potion.lines) block.append(effectBox(line.hidden ? null : line.text, line.harmful));
    if (potion.named) block.append(el('p', 'alch-named', mixNamedLine()));
    return block;
  }
  const tool = apparatusCardLine(item?.templateIndex);
  if (tool) {
    const block = el('div', 'alch');
    block.append(el('p', 'alch-fx', tool));
    return block;
  }
  const seen = ingredientEffectsSeen(item?.templateIndex);
  if (!seen) return null;
  const block = el('div', 'alch alch-boxes');
  for (const id of seen) block.append(id ? effectBox(mixEffectName(id), mixEffectById(id)?.harmful === true) : effectBox(null));
  return block;
}
