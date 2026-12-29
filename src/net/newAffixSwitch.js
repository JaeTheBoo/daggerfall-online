// @ts-check
// Whether new gear may roll the newer affixes here: the switch `newAffixes` (jewelParts.js) as the account service last
// said it with the gathering tables. A page asks its professions' book (regionalBook.js), and each thread of the game
// server the book it reads the tables from. With no book, and offline, gear rolls them all. The switch stops new rolls
// alone: a piece that has one of these affixes keeps it, and it keeps working.

/** The book this page or thread asks, or none. @type {{ newAffixesOpen: () => boolean } | null} */
let affixBook = null;

/** Names the book this page or thread asks. @param {{ newAffixesOpen: () => boolean } | null} book */
export function setNewAffixBook(book) {
  affixBook = book;
}

/** Whether new gear may roll the newer affixes here now. */
export const newAffixesOpen = () => affixBook?.newAffixesOpen() !== false;
