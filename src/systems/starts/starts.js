// @ts-check
// THE START: the quest a new character begins in, and the main quest it hands on to. A leaf the quest machine, the
// questlines and the world's start host read; it reads nothing. DFU starts _BRISIEN in Privateer's Hold, its clock
// running from the first tick (Task.cs:257-262). Here the Hold runs a quest of our own in DFU's text form (quests/).
// Every start quest keeps one contract: it ends with the commission, a quest letter whose use sets `_opened_`; opening
// it is the player's own act, so no clock runs before it; opened, it orders the player to the city of Daggerfall, and
// there it starts _BRISIEN and ends. _BRISIEN's own wake popup is taken out (quest/questPatches.js).

/** The one start a new character takes: Privateer's Hold, the wreck, and the commission the tide carried in. */
export const BAY_START_QUEST = '_STARTIB';
/** The start of a character born outside the Hold (a family's heir at its seat, the fixed city's bench, a dev boot):
 *  the commission in their pack from the first moment. */
export const HAND_START_QUEST = '_STARTHD';
/** The starts a character is still given: the Hold's, and the commission in hand. */
export const LIVE_START_QUESTS = Object.freeze([BAY_START_QUEST, HAND_START_QUEST]);
/** The province starts the game no longer offers. A save may still hold one; its load hands the commission over in its
 *  place (systems/starts/retiredStarts.js). Named here so the restored quest is the main quest's until it is retired. */
export const RETIRED_START_QUESTS = Object.freeze([
  '_STARTSK',
  '_STARTMW',
  '_STARTIC',
  '_STARTBM',
  '_STARTEL',
  '_STARTVW',
  '_STARTSU',
]);

/** Every start quest a save may hold, by name: the Hold's, the commission in hand, and the retired provinces'. */
export const START_QUESTS = Object.freeze([...LIVE_START_QUESTS, ...RETIRED_START_QUESTS]);

/** The main quest's opener, as DFU ships it - the quest a start's commission starts in the city of Daggerfall. */
export const MAIN_QUEST_OPENER = '_BRISIEN';

/** A quest name in upper case, as C#'s IsProtectedQuest compares them. */
const upperName = (questName) => String(questName ?? '').toUpperCase();

/**
 * Is `questName` a start's quest? By the quest's own name, as the machine's protected list and the main quest's test
 * read one (case-insensitive).
 * @param {unknown} questName
 * @returns {boolean}
 */
export const isStartQuestName = (questName) => START_QUESTS.includes(upperName(questName));

/**
 * Is `questName` a province start the game no longer offers? (case-insensitive)
 * @param {unknown} questName
 * @returns {boolean}
 */
export const isRetiredStartName = (questName) => RETIRED_START_QUESTS.includes(upperName(questName));

/**
 * THE WRIT: does this start's commission carry the Crown's writ of passage to Daggerfall? The commission in hand does,
 * as its letter says; the Hold's does not, as it is to be opened in the Iliac Bay alone.
 * @param {unknown} questName
 * @returns {boolean}
 */
export const carriesWrit = (questName) => upperName(questName) === HAND_START_QUEST;
