// @ts-check
// A gathering tool's picture on the enhanced pack's tool slots and on the lists of tools for them.
import { element } from '../domElement.js';
import { itemPicture } from '../menu/menuPicture.js';
import { fittedImg } from '../textureCanvas.js';

/** An item's picture in its box, which stays empty until the picture lands and `wake` is told.
 *  @param {any} item @param {number} box the side of the square it is fitted to @param {() => void} wake */
export function toolPicture(item, box, wake) {
  const holder = element('span', 'gather-picture');
  const picture = itemPicture(item, { box, onReady: wake });
  if (picture) holder.append(fittedImg(picture));
  return holder;
}
