// @ts-check
// A save may hold a province start the game no longer offers. Its load takes that quest off the machine as if it had
// never run, its letter leaving the pack with it, and hands the commission over in its place, the seal still broken
// if the player had broken it. The player keeps their place in the story and their writ to Daggerfall.
import { HAND_START_QUEST, isRetiredStartName } from './starts.js';
import { dropQuestQuietly } from '../quest/storyRepair.js';
import { Symbol as QuestSymbol } from '../quest/symbol.js';

/** The task a start's commission sets when its seal is broken, asked by the name the quest files it under. */
const SEAL_BROKEN = new QuestSymbol('_opened_');

/**
 * Retires every running province start on `machine` and hands the commission over in their place.
 * @param {any} machine the quest machine, its save restored
 * @returns {{ retired: number, handed: boolean }} how many starts were retired, and whether the commission was handed
 */
export function retireProvinceStarts(machine) {
  const running = [...(machine?.quests?.values?.() ?? [])].filter(
    (quest) => quest && !quest.questComplete && !quest.questTombstoned && isRetiredStartName(quest.questName),
  );
  if (!running.length) return { retired: 0, handed: false };
  const sealWasBroken = running.some((quest) => quest.getTask?.(SEAL_BROKEN)?.getTriggerValue?.() === true);
  for (const quest of running) dropQuestQuietly(machine, quest);
  let handed = null;
  try {
    handed = machine.startQuestByName(HAND_START_QUEST);
  } catch (e) {
    // a start that throws costs the commission, never the load around it
    console.warn('[starts] the commission was not handed over in place of a retired start', e);
  }
  if (handed && sealWasBroken) handed.getTask(SEAL_BROKEN)?.setTriggerValue(true);
  return { retired: running.length, handed: !!handed };
}
