// The quest parts' shared kit: the vendored tables loaded once, every vendored quest's lines, and a headless parse
// through the real machine (the Rust tests parse the same lines with dfo-quest). Run alone it writes nothing.
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { QuestMachine } from '../../../src/systems/quest/machine.js';
import { loadQuestTables } from '../../../src/systems/quest/tables.js';
import { resetUid } from '../../../src/systems/quest/quest.js';
import { mulberry32 } from './cases.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const read = (p) => readFileSync(join(root, p), 'utf8').replace(/^﻿/, '');

let loaded = false;
function tables() {
  if (loaded) return;
  const sources = {};
  for (const f of readdirSync(join(root, 'vendor/dfu-quests/Tables')))
    if (f.endsWith('.txt')) sources[f.replace('.txt', '')] = read(join('vendor/dfu-quests/Tables', f));
  loadQuestTables(sources);
  loaded = true;
}

/** Every vendored quest name, sorted. */
export const questNames = () =>
  readdirSync(join(root, 'vendor/dfu-quests/Quests'))
    .filter((f) => f.endsWith('.txt'))
    .map((f) => f.slice(0, -4))
    .sort();

/** A vendored quest's lines, as the Rust test reads them (BOM dropped, split on \r?\n). */
export const questLines = (name) => read(`vendor/dfu-quests/Quests/${name}.txt`).split(/\r?\n/);

/** A vendored list table's text. */
export const listTable = (name) => read(`vendor/dfu-quests/Tables/QuestList-${name}.txt`);

export const quiet = (fn) => {
  const { warn, log, error } = console;
  console.warn = () => {};
  console.log = () => {};
  console.error = () => {};
  try {
    return fn();
  } finally {
    console.warn = warn;
    console.log = log;
    console.error = error;
  }
};

/** A quest parsed headless (no world), its dice a seeded stream; null where the parse fails. */
export function parseQuest(name, deps = {}) {
  tables();
  resetUid();
  const lines = questLines(name);
  const machine = new QuestMachine({ getQuestSourceLines: (n) => (n === name ? lines : null), ...deps });
  const rolls = mulberry32(7);
  const quest = quiet(() => machine.parseQuestForLists(lines, 0, { rolls, headless: true }));
  return quest ? { quest, machine } : null;
}
