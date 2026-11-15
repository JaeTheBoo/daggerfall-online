// @ts-check
// The questor faction a quest's take may name where the regard of the twenty-two is the server's: the faction the game
// itself would have handed the script to. A script on a guild's list is a quest of that guild group, which the game
// gives only a questor whose faction is of that group (QuestListsManager.GetGuildQuest); one on a social list goes to a
// questor of that social group (GetSocialQuest). A prince's summoning is offered by the coven that called him
// (daedraSummoning.js). Any other script on no list (the story, a questline's step) is started with no questor: a
// faction named for it stands only where a success's regard on it raises none of the twenty-two.
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { QuestListsManager } from '../../src/systems/quest/questLists.js';
import { guildGroupOfFaction } from '../../src/systems/guild/guilds.js';
import { createFactionRep, changeReputation, getReputation } from '../../src/systems/faction/factionRep.js';
import { QUEST_SUCCESS_REP } from '../../src/systems/quest/questRepute.js';
import { GUILD_REP_FACTIONS } from '../../src/net/realm/guildReps.js';
import { DAEDRA } from '../../src/systems/daedraSummoning.js';
import { GUILD_GROUPS } from '../../src/formats/factionFile.js';

/** The princes' quests, which a coven offers. */
const SUMMONINGS = new Set(DAEDRA.map((d) => d.quest));

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
/** Where the game's quest lists are: DFU's two, then each mod's. */
const LIST_DIRS = Object.freeze(['vendor/dfu-quests/Tables', 'vendor/roleplay-realism/Quests', 'vendor/warm-ashes-ships/Quests', 'vendor/foraging/Quests']);

/** @type {QuestListsManager | null} every list, read once a thread */
let lists = null;
/** The quest lists, read off the disk as the page reads them (scenes/quest/questData.js). @param {string} root */
function listsOf(root) {
  if (lists) return lists;
  /** @type {Map<string, string>} */
  const text = new Map();
  for (const rel of LIST_DIRS) {
    const abs = join(root, rel);
    if (!existsSync(abs)) continue;
    for (const f of readdirSync(abs)) {
      const m = /^QuestList-(.+)\.txt$/i.exec(f);
      if (m) text.set(m[1], readFileSync(join(abs, f), 'utf8').replace(/^﻿/, ''));
    }
  }
  const q = new QuestListsManager({ readListTable: (/** @type {string} */ n) => text.get(n) ?? null });
  for (const n of text.keys()) if (n !== 'Classic' && n !== 'DFU') q._loadQuestList(n);
  lists = q;
  return q;
}

/** Whether a success's regard on faction `f` raises any of the twenty-two, on a store fresh from `dict`.
 *  @param {Map<number, any>} dict @param {number} f */
function raisesHeld(dict, f) {
  const store = createFactionRep(dict);
  const before = GUILD_REP_FACTIONS.map((g) => getReputation(store, g));
  changeReputation(store, f, QUEST_SUCCESS_REP, true);
  return GUILD_REP_FACTIONS.some((g, i) => getReputation(store, g) > before[i]);
}

/**
 * The questor faction script `s`'s take keeps of the page's `f`: `f` where the game would hand the script to a
 * questor of it, else 0, which gives no success's regard. With no faction book there is no telling: 0.
 * @param {string} s @param {unknown} f @param {Map<number, any> | null} dict @param {string} [root]
 */
export function questorOf(s, f, dict, root = ROOT) {
  if (!dict || !Number.isSafeInteger(f) || !dict.has(/** @type {number} */ (f))) return 0;
  const id = /** @type {number} */ (f);
  const meta = listsOf(root).findQuestMeta(s);
  if (meta?.scope === 'guild') return guildGroupOfFaction(dict, id) === meta.group ? id : 0;
  if (meta?.scope === 'social') return dict.get(id)?.sgroup === meta.group ? id : 0;
  if (SUMMONINGS.has(s) && guildGroupOfFaction(dict, id) === GUILD_GROUPS.Witches) return id;
  return raisesHeld(dict, id) ? 0 : id;
}
