// @ts-check
// THE PORT'S PICTURES' NUMBERS: the pseudo-archive the shipyard and the lighthouse wear (world/portArt.js paints it),
// its winter twin (world/portWinter.js says which records snow lies on) and the records. Kept apart from the painters,
// so the climate's swap (world/climateSwaps.js, which a worker loads) reads them without the painters' imports.

/** The pseudo-archive the port's pictures stand under (the yards' neighbour, merchantYardArt.js YARD_ARCHIVE). */
export const PORT_ARCHIVE = 38231;
/** Its winter twin: the roofs under the snow and the yards' ground in patches. */
export const PORT_WINTER_ARCHIVE = 38230;
/** Its records: the yards' materials at the yards' own records (merchantYardArt.js YARD_REC), then the port's. */
export const PORT_REC = Object.freeze({
  wood: 0,
  plank: 1,
  shingle: 2,
  hay: 3,
  dirt: 4,
  gravel: 5,
  water: 6,
  iron: 7,
  stone: 10,
  whitewash: 11,
  slate: 13,
  glass: 14,
  window: 15,
  rope: 16,
  canvas: 17,
  tar: 18,
  sawdust: 20,
  hull: 21,
  cobble: 22,
  door: 23,
  notices: 24,
  brass: 25,
  signShips: 26,
  signCrew: 27,
  flame: 28,
  embers: 29, // the tower's red bands (12) and its dome's copper (19) went with the age of steam
  greens: 30,
  net: 31,
  seaStone: 32,
  bunting: 33,
  signTavern: 34,
  signChandler: 35,
  fish: 36,
  thatch: 37,
});
