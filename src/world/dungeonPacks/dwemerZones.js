// @ts-check
// Where Dwemer ruins stand past the Bay, by the land's zones (world/tamriel/tamrielBiomes.js). The zones are those of
// the four provinces UESP names ruins in at the time of the game: Morrowind and Skyrim, the Hammerfell of Clan Rourken,
// and the mountains of High Rock. Cyrodiil's were found only in the Fourth Era, and the other provinces have none named.

/** The share of a zone's dungeons that are Dwemer, among those a pack may take: one in twenty. */
export const DWEMER_ZONE_RATE = 0.05;

/** The zones with Dwemer ruins, by key. Rivenspire and Northpoint have none named, so they are not here. */
const DWEMER_ZONES = Object.freeze([
  'morrowindRedMountain',
  'morrowindAshlands',
  'morrowindAscadian',
  'morrowindGrazelands',
  'morrowindBitterCoast',
  'morrowindStonefalls',
  'morrowindDeshaan',
  'morrowindTelvanni',
  'morrowindVelothiFoot',
  'morrowindVelothi',
  'skyrimReach',
  'skyrimTundra',
  'skyrimFrozenCoast',
  'skyrimPeaks',
  'skyrimPinewood',
  'highRockWrothgar',
  'highRockBangkorai',
  'hammerfellAlikr',
  'hammerfellCraglorn',
  'hammerfellDragontail',
  'hammerfellCoast',
]);

/** Each zone's own rate, by key, so one zone can have another than the rest. A zone not named has no ruins.
 *  @type {Readonly<Record<string, number>>} */
export const DWEMER_ZONE_RATES = Object.freeze(Object.fromEntries(DWEMER_ZONES.map((zone) => [zone, DWEMER_ZONE_RATE])));
