// @ts-check
// Whether new gear may roll the newer affixes here, and whether tools may roll theirs: the switches `newAffixes` and
// `toolAffixes` (jewelParts.js) as the account service last said them with the gathering tables. A page asks its
// professions' book (regionalBook.js), and each thread of the game server the book it reads the tables from. With no
// book, and offline, gear rolls the newer affixes and a tool none, for only the service can pay what a tool's give. A
// switch stops new rolls alone: a piece that has one of these affixes keeps it, and it keeps working.

/** @typedef {{ newAffixesOpen: () => boolean, toolAffixesOpen?: () => boolean }} AffixBook */

/** The book this page or thread asks, or none. @type {AffixBook | null} */
let affixBook = null;

/** Names the book this page or thread asks. @param {AffixBook | null} book */
export function setNewAffixBook(book) {
  affixBook = book;
}

/** Whether new gear may roll the newer affixes here now. */
export const newAffixesOpen = () => affixBook?.newAffixesOpen() !== false;

/** Whether gathering tools may roll affixes, be made with gems and drop as loot here now. */
export const toolAffixesOpen = () => affixBook?.toolAffixesOpen?.() === true;
