// @ts-check
// THE WORLD'S START: where a new character's story begins, in the open world's host (a module the host wires, owning
// its state, as scenes/fishHost.js does). A new game boots in Privateer's Hold (world.js's classic start cell, the
// `?classic` boot), and the Hold's quest starts there. A character the boot stood anywhere else (a family's heir at its
// seat, a dev boot) is handed the commission at once. `then(questName)` is the host's own OnStartGame (world.js
// questInitAtGameStart: the quests, the welcome tour).
//
// THE WRIT: the commission in hand, opened, is the Crown's writ of passage to the city of Daggerfall (`writ`).
import {
  BAY_START_QUEST,
  HAND_START_QUEST,
  MAIN_QUEST_OPENER,
  carriesWrit,
  isStartQuestName,
} from '../systems/starts/starts.js';
import { retireProvinceStarts } from '../systems/starts/retiredStarts.js';
import { gameStartQuests } from './quest/questBridge.js';
import { SPINE, SPINE_CURSE } from '../systems/quest/mainSpine.js';
import { Symbol as QuestSymbol } from '../systems/quest/symbol.js';
import { REGION_NAMES } from '../formats/mapsFile.js';

/** The city a commission sends its bearer to, and the port its writ is honoured for. */
export const WRIT_PORT = Object.freeze({ name: 'Daggerfall', region: 'Daggerfall' });
/** The task a start's commission sets when its seal is broken - asked as a Symbol, so by the name Quest files it under
 *  (quest.js getTask reads the symbol's inner name; a raw '_opened_' never matches one). */
const OPENED = new QuestSymbol('_opened_');
/** The main story's own quests: one of them on the table means the story has begun. */
const STORY_QUESTS = Object.freeze([MAIN_QUEST_OPENER, SPINE, SPINE_CURSE]);

/**
 * @param {{ params: URLSearchParams, machine: () => any }} host
 *   `params` - the boot's address (`classic`: the boot stood the Hold); `machine` - the quest machine
 */
export function createStartsHost(host) {
  const { params, machine } = host;
  /** The Hold's quest where the boot stood the Hold; the commission in hand anywhere else. */
  const startQuest = () => (params.has('classic') ? BAY_START_QUEST : HAND_START_QUEST);

  /** Settled once the story has begun (`then` has run) - what a birth online waits on before its first save (world.js
   *  realmBirth: the realm's first checkpoint is the character where their story begins, its quest running). */
  /** @type {(value?: any) => void} */
  let settle = () => {};
  const settled = new Promise((resolve) => {
    settle = resolve;
  });
  let begun = false;
  /** Begins the story once a character: `then(questName)` with the start this boot takes. */
  function begin(then) {
    if (begun) return;
    begun = true;
    try {
      then(startQuest());
    } finally {
      settle();
    }
  }

  /** THE WRIT: is `port` the one an opened commission sends its bearer to? (passageHost.js `writ`) While the start runs:
   *  an ended start stays a week among the machine's quests, tombstoned, its seal still broken; and only a commission
   *  that is a writ (starts.js carriesWrit - not the Hold's). */
  function writ(port) {
    if (port?.name !== WRIT_PORT.name || REGION_NAMES[port.region] !== WRIT_PORT.region) return false;
    for (const quest of machine?.()?.quests?.values?.() ?? []) {
      if (!quest || quest.questComplete || quest.questTombstoned || !carriesWrit(quest.questName)) continue;
      if (quest.getTask?.(OPENED)?.getTriggerValue?.()) return true;
    }
    return false;
  }

  /** A load restored the machine (world.js, its two load doors), the whole save landed. A province start the game no
   *  longer offers is retired, the commission handed over in its place. A character saved before their story began
   *  holds no story at all (no start, no curse, no _BRISIEN, no backbone, no court step) and is handed the commission,
   *  the curse beside it, as every new game's. A save from before the story was kept says nothing of it (storyLegacy)
   *  and is left alone. Answers true: the game's start is the save's now (world.js _questStarted). */
  function restored() {
    const questMachine = machine?.();
    if (!questMachine) return true;
    retireProvinceStarts(questMachine);
    const storyBegun =
      questMachine.storyLegacy ||
      (questMachine.storyStarted?.size ?? 0) > 0 ||
      questMachine.spine?.opened === true ||
      questMachine.spine?.ran === true ||
      [...(questMachine.quests?.values?.() ?? [])].some(
        (quest) =>
          isStartQuestName(quest?.questName) || STORY_QUESTS.includes(String(quest?.questName ?? '').toUpperCase()),
      );
    if (!storyBegun) for (const name of gameStartQuests(HAND_START_QUEST)) questMachine.startQuestByName(name);
    return true;
  }

  return { begin, settled, writ, restored };
}
