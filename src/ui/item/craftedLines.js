// @ts-check
// What a crafted thing's card says of its making, above its powers: a piece's quality, maker and points, and a Socket
// Kit's one try. The pack's cards and the classic windows' tips read the same lines.
import { pieceLines } from '../../net/recipeLaw.js';
import { craftedJewelPoints } from '../../systems/enchanting.js';
import { socketKitLines } from '../../systems/socketKitItems.js';

/** The lines, or none for a thing nobody crafted. @param {any} item @returns {string[]} */
export const craftedLines = (item) => [...pieceLines(item, craftedJewelPoints(item)), ...socketKitLines(item)];
