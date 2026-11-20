// quest/localizedQuest.js parseLocalizedQuest against crates/dfo-rulesc/src/systems/quest/localized.rs:
// fixtures/rulesc/a_localized_quest.json. The static messages table is the vendored DFU one (vendor/dfu-quests); the
// translations are made up.
import { readFileSync } from 'node:fs';
import { loadQuestTables } from '../../../src/systems/quest/tables.js';
import { parseLocalizedQuest } from '../../../src/systems/quest/localizedQuest.js';
import { rulescCases } from './cases.mjs';

const table = readFileSync(new URL('../../../vendor/dfu-quests/Tables/Quests-StaticMessages.txt', import.meta.url), 'utf8');
loadQuestTables({ 'Quests-StaticMessages': table });
const { add, write } = rulescCases();

const docs = [
  [],
  ['Quest: A0C00Y10', 'DisplayName: The Duel', 'QRC:', '', 'QuestorOffer:  [1000]', '<ce> Will you fight?', '', '<ce> Say yes.', '',
    'RefuseQuest:  [1001]', 'No then.\r', '', 'Message:  1010', 'line one', '', '', 'Message: 1011', 'tail', 'QBN:', 'Message: 1012', 'x'],
  ['displayname: Lower Case', 'qrc:', 'Message: +0020', 'a', '-- comment', 'Message: 21'],
  ['DisplayName: Dup', 'QRC:', 'Message: 5', 'a', '', 'Message: 5', 'b'],
  ['DisplayName: Bad', 'QRC:', 'Message: five', 'a'],
  ['DisplayName: Two colons: here', 'QRC:'],
  ['DisplayName: Unknown', 'QRC:', 'NotAMessage: 3', 'skipped', 'Message: 7', 'kept', '  ', 'still'],
  ['DisplayName: Colon', 'QRC:', 'Message: 7', 'a: b', 'Message: 8'],
  ['  DisplayName:   Spaced  ', 'Message: 9', 'not in qrc', 'QRC:', 'Message:\t 10 ', 'yes'],
  ['DisplayName: Big', 'QRC:', 'Message: 99999999999999999999', 'big', 'Message: -0', 'zero'],
  ['DisplayName: Empty body', 'QRC:', 'Message: 3', '', 'Message: 4', 'four'],
];
const run = (lines) => {
  try {
    const r = parseLocalizedQuest(lines);
    return r && { displayName: r.displayName, messages: [...r.messages] };
  } catch (e) {
    return { err: e.message };
  }
};
for (const d of docs) add('parseLocalizedQuest', [d], run(d));
console.log(`a_localized_quest: ${write('a_localized_quest.json')} cases`);
