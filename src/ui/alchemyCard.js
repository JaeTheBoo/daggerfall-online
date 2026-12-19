// @ts-check
// An item's alchemy on its card: a mixed bottle's effects, each with its magnitude and duration and a harmful one in
// red, and "Named by its maker" under a named one; an apparatus' quality; an ingredient's effects as boxes, each shown
// from the Alchemy rank that reveals it and "?" until then. The words are systems/mixShown.js's; this file only draws
// them.
import {
  mixedPotionLines,
  mixNamedLine,
  ingredientEffectsSeen,
  mixEffectName,
  apparatusCardLine,
} from '../systems/mixShown.js';

/** @param {string} tag @param {string|null} [cls] @param {string|null} [text] */
const el = (tag, cls = null, text = null) => {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text != null) n.textContent = text;
  return n;
};

/** The block for `item`'s card, or null for an item with no alchemy to say. @param {any} item */
export function alchemyCard(item) {
  const potion = mixedPotionLines(item);
  if (potion) {
    const block = el('div', 'alch');
    for (const line of potion.lines) block.append(el('p', line.harmful ? 'alch-fx harm' : 'alch-fx', line.text));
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
  for (const id of seen) block.append(el('span', id ? 'alch-box' : 'alch-box hid', id ? mixEffectName(id) : '?'));
  return block;
}
