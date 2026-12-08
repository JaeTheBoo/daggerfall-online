// The account service's config names nobody: every name list in server-account/wrangler.toml is blank, because the
// box's secrets file fills them, and the made-up lists the tests read fill only lists the config declares.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { NAME_LISTS, configWithNameLists, listInConfig } from '../nameLists.mjs';

const ACCOUNT_CONFIG = readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8');
const LIST_LINE = /^([A-Z][A-Z0-9_]*_HANDLES|DISCORD_MODERATORS|OWNER_KEYS) = "([^"]*)"\r?$/gm;

test('NAME-LISTS the account config names nobody: every name list is declared, and blank (mutants: a handle in a list)', () => {
  const lists = [...ACCOUNT_CONFIG.matchAll(LIST_LINE)];
  assert.ok(lists.length >= 20, `the lists are read: ${lists.length}`);
  for (const [, name, value] of lists) assert.equal(value, '', `${name} is blank: the box's secrets file names its holders`);
});

test('NAME-LISTS the made-up lists fill only lists the config declares; a list they leave out stays blank, and a line ending is kept', () => {
  for (const name of Object.keys(NAME_LISTS)) assert.equal(listInConfig(ACCOUNT_CONFIG, name), '', `${name}: declared`);
  const filled = configWithNameLists(ACCOUNT_CONFIG);
  for (const [name, value] of Object.entries(NAME_LISTS)) assert.equal(listInConfig(filled, name), value, name);
  assert.equal(configWithNameLists('APOSTLE_HANDLES = ""\n'), 'APOSTLE_HANDLES = ""\n', 'a list the made-up set leaves out');
  assert.equal(configWithNameLists('AEGIS_HANDLES = ""\r\n'), 'AEGIS_HANDLES = "Greyhallow"\r\n', 'a carriage return kept');
  assert.equal(listInConfig('AEGIS_HANDLES = "Greyhallow"\r\n', 'AEGIS_HANDLES'), 'Greyhallow');
  assert.equal(listInConfig('', 'AEGIS_HANDLES'), null, 'a list the config does not declare');
});
