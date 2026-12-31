// @ts-check
// Whether new enemies come in bigger packs with more health here: the switch `harderEnemies` (jewelParts.js) as the
// account service last said it with the gathering tables. A page asks its professions' book (regionalBook.js), and each
// thread of the game server the book it reads the tables from. With no book, and offline, they do. An enemy that
// stands already keeps what it was built with, and a dungeon keeps the packs it was filled with.

/** The book this page or thread asks, or none. @type {{ harderEnemiesOpen: () => boolean } | null} */
let enemyBook = null;

/** Names the book this page or thread asks. @param {{ harderEnemiesOpen: () => boolean } | null} book */
export function setHarderEnemiesBook(book) {
  enemyBook = book;
}

/** Whether new enemies are built harder here now. */
export const harderEnemiesOpen = () => enemyBook?.harderEnemiesOpen() !== false;
