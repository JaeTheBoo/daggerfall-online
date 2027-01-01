// @ts-check
// What a crafted thing's card says of its making, above its powers: a piece's quality, maker and points, a Socket Kit's
// one try, an imprint gem's or a special gem's power, and the special gems set in a piece. The pack's cards and the
// classic windows' tips read the same lines.
import { pieceLines } from '../../net/recipeLaw.js';
import { craftedJewelPoints } from '../../systems/enchanting.js';
import { socketKitLines } from '../../systems/socketKitItems.js';
import { imprintGemLines } from '../../systems/loot/imprintGemWords.js';
import { setGemCardLines, specialGemLines, unknownGemLines } from '../../systems/specialGems/specialGemWords.js';

/** The lines, or none for a thing nobody crafted. @param {any} item @returns {string[]} */
export const craftedLines = (item) => [
  ...pieceLines(item, craftedJewelPoints(item)),
  ...socketKitLines(item),
  ...imprintGemLines(item),
  ...specialGemLines(item),
  ...unknownGemLines(item),
  ...setGemCardLines(item),
];
