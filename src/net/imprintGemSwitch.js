// @ts-check
// Whether imprint gems can be made and set here: the switch `imprintGems` (jewelParts.js) as the account service last
// said it with the gathering tables. A page asks its professions' book (regionalBook.js). A thread of the game server's
// judge holds the last word its main thread read. With no word, and offline, they can. A piece that has a power keeps it.

/** What this page or thread asks. @type {(() => boolean) | null} */
let askSwitch = null;

/** Names what this page or thread asks, or null for nothing. @param {(() => boolean) | null} ask */
export function setImprintGemSwitch(ask) {
  askSwitch = ask;
}

/** Whether imprint gems can be made and set here now. */
export const imprintGemsOpen = () => askSwitch?.() !== false;
