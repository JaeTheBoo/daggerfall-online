// THE QUEST PACK LOADER (Q4-v) - the vendored DFU quest pack
// (vendor/dfu-quests: 265 quest sources + the tables, MIT,
// provenance-pinned README) into the browser. The globs are eager, so
// every text ships inside this module's own chunk: the world reads the
// whole pack at boot, and one file costs one round trip where a file a
// quest costs hundreds. The machine's data seams stay synchronous.
//
// BROWSER-ONLY: import.meta.glob is a Vite compile-time macro - node
// tests never import this module (they feed the bridge fs-backed
// seams). The tables ALSO land in the quest system's module registry
// (loadQuestTables) - the parser's static tables and the pack's list
// tables load from one place.

import { loadQuestTables } from '../../systems/quest/tables.js';
import { applyForageFix } from '../../systems/foraging/foragingLaw.js'; // FORAGE-FIX: Foraging's quest and list patches, applied as they are read
import { applyQuestPatches, QUEST_PATCHES } from '../../systems/quest/questPatches.js'; // SHAM-TRAIL: the port's patches over DFU's own quests, applied as they are read
import { questlineLines } from '../../systems/questlines/qlPatches.js'; // QL4: a flagship quest's branch, patched in while the questlines' switch is on (bible/06-Systems/Questlines-Arc.md 2.3)

const tableFiles = import.meta.glob('../../../vendor/dfu-quests/Tables/*.txt', {
  query: '?raw',
  import: 'default',
  eager: true,
});
const questFiles = import.meta.glob('../../../vendor/dfu-quests/Quests/*.txt', {
  query: '?raw',
  import: 'default',
  eager: true,
});
// RR3: a vendored mod's Quests/ folder - its QuestList-<name>.txt lands
// with the tables (the registered list's seam) and its quest sources
// with the pack's (GetQuest checks the mod's folder the same way).
// WA1: Warm Ashes - Ships' too - its list and its four loose quests
// (the manifest's LooseQuestsList: DFU's GetQuest finds a loaded mod's
// quest by name, AnyModContainsQuest; the source seam here is that).
const modQuestFiles = {
  ...import.meta.glob('../../../vendor/roleplay-realism/Quests/*.txt', {
    query: '?raw',
    import: 'default',
    eager: true,
  }),
  ...import.meta.glob('../../../vendor/warm-ashes-ships/Quests/*.txt', {
    query: '?raw',
    import: 'default',
    eager: true,
  }),
  // FORAGE1: Foraging's list and its 22 quests, verbatim - FORAGE-FIX's patches applied as they are read (below)
  ...import.meta.glob('../../../vendor/foraging/Quests/*.txt', { query: '?raw', import: 'default', eager: true }),
  // QL12-QL16: the questlines' own quests (systems/questlines/qlLines.js), the port's scripts on DFU's machine
  ...import.meta.glob('../../systems/questlines/quests/*.txt', { query: '?raw', import: 'default', eager: true }),
  // START1: the starts' own quests (systems/starts/starts.js), the port's scripts on DFU's machine
  ...import.meta.glob('../../systems/starts/quests/*.txt', { query: '?raw', import: 'default', eager: true }),
};

const stripBom = (s) => s.replace(/^﻿/, '');
const baseName = (path) =>
  path
    .split('/')
    .pop()
    .replace(/\.txt$/, '');

let _pack = null;

/** SHAM-TRAIL (systems/quest/questPatches.js): a DFU quest the port patches, patched each time it is read - its entry in
 *  the player's language of that moment. A patch that no longer finds its text warns (once) and DFU's text loads as
 *  shipped (null: the caller reads the unpatched lines), so one patch can never take the quest down with it. */
const _patchWarned = new Set();
function patchedLines(name, text) {
  try {
    return applyQuestPatches(name, text).split(/\r?\n/);
  } catch (e) {
    if (!_patchWarned.has(name)) {
      _patchWarned.add(name);
      console.warn(`[questData] ${e.message} - loaded as shipped`);
    }
    return null;
  }
}

/** Every table and quest source, read from the texts this module carries, as the bridge's data seams. */
function readQuestPack() {
  const tables = new Map();
  for (const [path, shippedText] of Object.entries(tableFiles)) tables.set(baseName(path), stripBom(shippedText));
  const quests = new Map();
  const patchable = new Map(); // SHAM-TRAIL: a DFU quest the port patches, kept as shipped and patched as it is read
  for (const [path, shippedText] of Object.entries(questFiles)) {
    const name = baseName(path);
    const text = stripBom(shippedText);
    if (QUEST_PATCHES[name]) patchable.set(name, text);
    quests.set(name, text.split(/\r?\n/));
  }
  for (const [path, shippedText] of Object.entries(modQuestFiles)) {
    const name = baseName(path);
    const text = stripBom(shippedText);
    // FORAGE-FIX (bible/06-Systems/Foraging.md 12): Foraging's quest and list patches (Q7-Q9, Q13) over the author's
    // own text - never an edit of it. A patch that no longer finds its line is a changed file: it warns and the
    // author's text loads as shipped, so one mod's patch can never take the whole pack (and the scene) down with it.
    let patched = text;
    if (path.includes('/vendor/foraging/')) {
      try {
        patched = applyForageFix(name, text);
      } catch (e) {
        console.warn(`[questData] ${e.message} - loaded as shipped`);
      }
    }
    if (name.startsWith('QuestList-')) tables.set(name, patched);
    else {
      quests.set(name, patched.split(/\r?\n/));
      patchable.delete(name);
    } // a mod's quest of the name is the mod's, unpatched
  }
  loadQuestTables(Object.fromEntries(tables));
  return {
    /** QuestList-<name>.txt (the QuestListsManager's dep). */
    readListTable: (name) => tables.get(`QuestList-${name}`) ?? null,
    /** Quest source lines by name (the machine + lists dep) - QL4: a flagship quest's branch over them while the
     *  questlines' switch is on (the read the start's stamp follows - systems/questlines/qlPatches.js). AUDIT
     *  QUESTLINES BRANCH-12: `questlines` reads it as a copy's stamp says it was read (machine.js parseQuestShape, a
     *  stamped restart) - absent, the switch now. */
    getQuestSourceLines: (name, questlines) =>
      questlineLines(
        name,
        (patchable.has(name) ? patchedLines(name, patchable.get(name)) : null) ?? quests.get(name) ?? null,
        questlines,
      ),
    questCount: quests.size,
  };
}

/** Load every table + quest source once; answers the bridge's data
 *  seams. Safe to call repeatedly - one shared load. */
export async function loadQuestPack() {
  _pack ??= readQuestPack();
  return _pack;
}
