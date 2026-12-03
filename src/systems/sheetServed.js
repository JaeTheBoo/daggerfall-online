// @ts-check
// Whether the character's home rolls the sheet music a kill drops (server/src/homeSheets.js): where it does, the page
// rolls none of its own (musicBox.js sheetForKill) and says the home's sheet when it is told. A leaf, with no imports.

let served = false;
/** The home holds the rules (`on`), or there is none. @param {boolean} on */
export const setSheetsServed = (on) => {
  served = on === true;
};
/** Whether the home rolls a kill's sheet. */
export const sheetsServed = () => served;
