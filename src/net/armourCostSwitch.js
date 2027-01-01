// @ts-check
// Whether worn armour makes spells cost more here: the switch `spellCost` (jewelParts.js) as the account service last
// said it with the gathering tables. A page asks its professions' book (regionalBook.js), and each thread of the game
// server the book it reads the tables from, so a page and the server price a cast alike. With no book, before its first
// answer and offline, armour adds nothing.

/** The book this page or thread asks, or none. @type {{ spellCostOpen: () => boolean } | null} */
let costBook = null;

/** Names the book this page or thread asks. @param {{ spellCostOpen: () => boolean } | null} book */
export function setArmourCostBook(book) {
  costBook = book;
}

/** Whether worn armour adds spell cost here now. */
export const armourCostOn = () => costBook?.spellCostOpen() === true;
