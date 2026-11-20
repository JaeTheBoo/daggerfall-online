// settings/settingsText.js against crates/dfo-rulesc/src/systems/settings/text.rs: fixtures/rulesc/a_settings_text.json.
import { SETTINGS_LABELS, SETTINGS_INFO } from '../../../src/systems/settings/settingsText.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
add('labels', [], Object.entries(SETTINGS_LABELS));
add('info', [], Object.entries(SETTINGS_INFO));
for (const k of ['gamePlay', 'nope', 'automap']) add('lookup', [k], [SETTINGS_LABELS[k] ?? null, SETTINGS_INFO[k] ?? null]);
console.log(`a_settings_text: ${write('a_settings_text.json')} cases`);
