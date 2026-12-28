// @ts-check
// Shows what a station's press made, in the finished-pieces window (ui/professions/madeBox.js). Each card is the pack's
// own item card, so a new piece reads the same here as it does in the pack. The professions' host hands this to the
// station pages and the Potion Maker (scenes/professionsHost.js).
import { itemCard } from '../enhanced/enhancedInventory.js';
import { element } from '../domElement.js';
import { pictureNode } from '../menu/menuGlyphs.js';
import { openMadeBox } from './madeBox.js';
import { itemsMade, madeCards, madeNotes, madeTitle, storedMade } from './madeItems.js';

/** From the host: the player, and a Stores good's name and picture (`wake` is told when a late one lands).
 *  @typedef {{ entity: any, name: (key: string) => string, picture: (key: string, wake: () => void) => any }} MadeShowHost */

/** What a station's press made: the provider's `answers`, one a craft, of the crafts `asked` for; the station's `word`;
 *  the press to make it `again`; and the `page` the window stands over.
 *  @typedef {{ answers: import('./madeItems.js').MadeAnswer[], asked: number, word: string | null,
 *    again: import('./stationPresses.js').PressAgain | null, page: Element | null }} MadePress */

/** A card that draws itself again when its picture lands late. @param {(wake: () => void) => Node} draw */
function madeCard(draw) {
  const holder = element('li', 'inv-tip made-card');
  const paint = () => holder.replaceChildren(draw(paint));
  paint();
  return holder;
}

/** The card of a siege work, which goes to the Stores and is no item. @param {{ key: string, count: number }} stored
 *  @param {MadeShowHost} host @param {() => void} wake */
function storedCard({ key, count }, { name, picture }, wake) {
  const card = element('div', 'card');
  const image = pictureNode(picture(key, wake), element);
  if (image) {
    const frame = element('div', 'bigicon');
    frame.append(image);
    card.append(frame);
  }
  card.append(element('h3', '', count > 1 ? `${name(key)} x${count}` : name(key)));
  return card;
}

/** Opens the window with what a press made, or nothing where it made nothing. @param {MadePress} press @param {MadeShowHost} host */
export function showMade({ answers, asked, word, again, page }, host) {
  const made = madeCards(itemsMade(answers));
  const stored = storedMade(answers);
  const cards = made.map(({ item }) => madeCard((wake) => itemCard(item, { entity: host.entity }, wake)));
  if (stored) cards.push(madeCard((wake) => storedCard(stored, host, wake)));
  if (!cards.length) return;
  openMadeBox({ title: madeTitle(made, stored?.count), cards, notes: madeNotes({ answers, asked, word }), again, page });
}
