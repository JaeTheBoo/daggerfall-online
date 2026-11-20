// DFU's text databases from a translation pack (crates/dfo-sysb/src/sw/text_databases.rs): textDatabases.js on
// pack documents set in the text core, good, odd and broken.
import * as td from '../../../src/systems/textDatabases.js';
import { setLocale, setLocaleDocuments } from '../../../src/systems/textManager.js';
import { PACK_KIND } from '../../../src/systems/translationPacks.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const docs = [
  null,
  'schema: *key,text\nYes, Oui\nNo, Non\n- a comment\n5, cinq\nOK,  d\'accord  \n',
  'schema: *key,text,hint\r\nSave, Sauver, s\r\nLoad, Charger, l',
  'schema: *key,label\nYes, Oui',
  'no schema here\nYes, Oui',
  '',
  'schema: *key,text\nYes, Oui // a note\nYes, Encore\n',
];
const keys = ['Yes', 'No', 5, 'OK', 'Save', 'Load', 'Missing', '', 'yes'];
const quiet = console.log;
docs.forEach((doc, d) => {
  setLocaleDocuments('fr', doc == null ? [] : [[`${PACK_KIND.TEXT_TABLE}:GameSettings`, doc]]);
  setLocale(d % 2 ? 'fr' : 'fr-CA');
  console.log = () => {};
  const has = td.hasDatabase('GameSettings');
  const rows = keys.map((k) => [td.hasText('GameSettings', k), td.getText('GameSettings', k), td.databaseText('GameSettings', k, 'EN'), td.gameSettingsText(k, 'en2')]);
  console.log = quiet;
  c.add('textDb', [doc, keys.map(String)], [has, rows]);
});
setLocale('en');
console.log(`sysb sw_textdb: ${c.write('sw_textdb.json')} cases`);
