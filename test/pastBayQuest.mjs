// @ts-check
// A quest whose fixed dungeon lies past the Bay, for the tests of quest places off MAPS.BSA's table: the lair's pixel,
// map id and one block with its item and spawn markers, its Quests-Places row, and the quest in DFU's text form.
import { addIntoQuestTables } from '../src/systems/quest/tables.js';
import { SPAWN, ITEM } from './fb1004dTowns.mjs';

/** The lair's pixel: Skyrim, north-east of the Bay's table, where TESA8's clone writes a lair's row. */
export const LAIR_PX = Object.freeze({ x: 1203, y: -88 });
/** The lair's map id, in the lane TESA8's lairs take. */
export const LAIR_MAP_ID = ((0x340 << 20) | 0x80000 | 12345) >>> 0;

/** An editor flat of `record` at a block position. */
const editorFlat = (record, x, y, z) => ({
  type: 3,
  position: record,
  xPos: x,
  yPos: y,
  zPos: z,
  resources: { flatResource: { textureArchive: 199, textureRecord: record } },
});
/** The lair's one block: a quest item marker and a spawn marker. */
export const LAIR_BLOCK = Object.freeze({
  position: 0,
  rdbBlock: { objectRootList: [{ rdbObjects: [editorFlat(ITEM, 800, -40, 1200), editorFlat(SPAWN, 200, -40, 300)] }] },
});

/** The lair's row in Quests-Places: a dungeon's p1 is its location id plus one (Place.cs SetupFixedLocation). */
const LAIR_PLACE_ROW = `PastBayLair, 0x${((LAIR_MAP_ID & 0xffff) + 1).toString(16)}, 0x0001, -1`;

/** A quest with a fixed dungeon past the Bay and a Bay city beside it, in DFU's text form. */
export const PAST_BAY_QUEST = Object.freeze([
  'Quest: _PASTBAY',
  'DisplayName: A Letter Past the Bay',
  'QRC:',
  '',
  'QuestLogEntry:  [1010]',
  '%qdt:',
  ' The letter I am to find lies in',
  ' __lair_.',
  '',
  'Message:  1030',
  '<ce>                 A sealed letter.',
  '',
  'QBN:',
  'Item _letter_ letter used 1030',
  '',
  'Place _lair_ permanent PastBayLair',
  'Place _daggerfall_ permanent DaggerfallCity1',
  '',
  '--\tQuest start-up:',
  '\tplace item _letter_ at _lair_',
  '\tlog 1010 step 0',
]);

/** Lays the lair's row into Quests-Places (once, however often asked). Call after the tables load. */
export function addPastBayPlaceRow() {
  addIntoQuestTables({ places: [{ line: LAIR_PLACE_ROW, unlessKey: 'PastBayLair' }] });
}

/**
 * Starts the quest past the Bay on `machine`.
 * @param {any} machine a quest machine whose world holds the lair
 * @returns {any} the quest
 */
export function startPastBayQuest(machine) {
  const quest = machine.parseQuestForLists([...PAST_BAY_QUEST], 0, {});
  machine.startQuestImmediate(quest);
  return quest;
}
