// @ts-check
// A quest's items minted on a judge's thread (src/net/realm/questBook.js): the gold and the pieces a quest's script
// names, made by the game's own Item on dice a character's home seeds, with the level the home holds and the
// questor's guild as the home let it stand. The page mints on the same seed, so what it shows is what the home pays.
// The scripts are the pack's, read off the disk once a thread as the page reads them (scenes/quest/questData.js).
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadQuestTables, addIntoQuestTables } from '../../src/systems/quest/tables.js';
import { RR_PLACES_TABLE, RR_FACTIONS_TABLE } from '../../src/systems/roleplayRealism/rrQuestLine.js';
import { applyQuestPatches, QUEST_PATCHES } from '../../src/systems/quest/questPatches.js';
import { applyForageFix } from '../../src/systems/foraging/foragingLaw.js';
import { questlineLines } from '../../src/systems/questlines/qlPatches.js';
import { Quest } from '../../src/systems/quest/quest.js';
import { Item, setQuestItemDice } from '../../src/systems/quest/item.js';
import { Foe } from '../../src/systems/quest/foe.js';
import { questSteps } from '../../src/systems/quest/questSteps.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import {
  QUEST_ROLL_KIND, QUEST_SEED_RE, QUEST_ITEMS_MAX, QUEST_RANK_MOST, QUEST_POWER_MOST, QUEST_PRICE_MOST, questKeyOf,
  questDiceName, QUEST_NAME_RE, QUEST_FOES_MAX,
} from '../../src/net/realm/questBook.js';
import { asOnlinePage } from './lootRolls.js';
import { questorOf } from './questorFaction.js';
import { guildFactionBook } from '../../src/systems/guildActs.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (/** @type {string} */ p) => readFileSync(p, 'utf8').replace(/^﻿/, '');
/** Where each quest's file is: DFU's pack, then each mod's folder. A mod's quest of a DFU name is the mod's. */
const QUEST_DIRS = Object.freeze([
  ['dfu', 'vendor/dfu-quests/Quests'],
  ['roleplay-realism', 'vendor/roleplay-realism/Quests'],
  ['warm-ashes-ships', 'vendor/warm-ashes-ships/Quests'],
  ['foraging', 'vendor/foraging/Quests'],
  ['questlines', 'src/systems/questlines/quests'],
  ['starts', 'src/systems/starts/quests'],
]);
const SHAPE = Object.freeze({ ok: false, why: 'shape' });
const FAILED = Object.freeze({ ok: false, why: 'error' });
const NO_SCRIPT = Object.freeze({ ok: false, why: 'script' });

/** @type {Map<string, { name: string, dir: string, path: string }> | null} every quest file, by its name in capitals */
let files = null;
/** @type {Map<string, string[] | null>} each script's lines as the game reads them, read once */
const sources = new Map();
/** The pack's files found and its tables loaded, once a thread. @param {string} [root] */
function pack(root = ROOT) {
  if (files) return files;
  files = new Map();
  for (const [dir, rel] of QUEST_DIRS) {
    const abs = join(root, rel);
    if (!existsSync(abs)) continue;
    for (const f of readdirSync(abs)) {
      if (!/\.txt$/i.test(f) || /^QuestList-/i.test(f)) continue;
      const name = f.replace(/\.txt$/i, '');
      files.set(name.toUpperCase(), { name, dir, path: join(abs, f) });
    }
  }
  const tables = join(root, 'vendor/dfu-quests/Tables');
  if (existsSync(tables)) {
    /** @type {Record<string, string>} */
    const text = {};
    for (const f of readdirSync(tables)) if (f.endsWith('.txt')) text[f.replace('.txt', '')] = read(join(tables, f));
    loadQuestTables(text);
    addIntoQuestTables({ places: [...RR_PLACES_TABLE], factions: [...RR_FACTIONS_TABLE] });
  }
  return files;
}

/** A script's lines as an online page reads them: the port's patches, Foraging's fix, the questlines' branch.
 *  Null for a script the pack does not hold. @param {string} name @param {string} [root] */
export function questLines(name, root = ROOT) {
  const key = String(name).toUpperCase();
  if (sources.has(key)) return sources.get(key) ?? null;
  const f = pack(root).get(key);
  let lines = null;
  if (f) {
    let text = read(f.path);
    try {
      if (f.dir === 'dfu' && QUEST_PATCHES[f.name]) text = applyQuestPatches(f.name, text);
      else if (f.dir === 'foraging') text = applyForageFix(f.name, text);
    } catch {
      // a patch that no longer finds its text: the script loads as shipped, as on the page
    }
    lines = questlineLines(f.name, text.split(/\r?\n/), true);
  }
  sources.set(key, lines);
  return lines;
}

const within = (/** @type {unknown} */ v, /** @type {number} */ most) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0 && /** @type {number} */ (v) <= most;
/** Whether `m` asks a mint: the script, the seed and the roll's number, the level, the questor's faction, the guild
 *  the home let stand, the region's prices. @param {any} m */
const askOk = (m) =>
  typeof m.s === 'string' &&
  QUEST_NAME_RE.test(m.s) &&
  QUEST_SEED_RE.test(m.sd) &&
  within(m.n, 1_000_000_000) &&
  within(m.lv, 1000) &&
  within(m.f, 1_000_000) &&
  within(m.rp, QUEST_PRICE_MOST) &&
  (m.gd === undefined || m.gd === 1) &&
  (m.g === undefined || (!!m.g && within(m.g.gg, 1_000_000) && within(m.g.rk, QUEST_RANK_MOST) && within(m.g.pw, QUEST_POWER_MOST)));

/**
 * The items of script `m.s` minted on the seed: `gold` the coin of each gold item and `items` each other piece, by
 * its symbol, and `foes` the kinds of foe it names. An item's line the game cannot read mints nothing, as a quest
 * with it would not start.
 * @param {any} m @param {string} [root]
 */
export function questMinted(m, root = ROOT) {
  const read = questRead(m, root);
  if (!read) return null;
  const minted = /** @type {Partial<typeof read>} */ ({ ...read });
  delete minted.facts;
  return minted;
}

/**
 * A mint as questMinted answers it, with the script's facts its steps are read in: each Foe symbol's kind, each
 * Place's kind and the questor's symbol (questSteps.js). @param {any} m @param {string} [root]
 */
export function questRead(m, root = ROOT) {
  const lines = questLines(m.s, root);
  if (!lines) return null;
  const guild = m.g ? { guildGroup: m.g.gg, rank: m.g.rk, power: m.g.pw, isNonMember: false } : null;
  const playerGender = () => (m.gd === 1 ? 'female' : 'male');
  const quest = new Quest({ hooks: { playerLevel: () => m.lv, getGuild: () => guild, regionPriceAdjustment: () => m.rp, playerGender } });
  quest.questName = m.s;
  quest.factionId = m.f;
  /** @type {Record<string, number>} */
  const gold = {};
  /** @type {Record<string, any>} */
  const items = {};
  // the kinds of foe the script names: its steps, which the home holds its rewards to (questBook.js questStepsDone)
  /** @type {Set<number>} */
  const foes = new Set();
  /** @type {Record<string, number>} each Foe symbol's kind, @type {Record<string, 'd' | 'b'>} each Place's kind */
  const foeKinds = {};
  /** @type {Record<string, 'd' | 'b'>} */
  const places = {};
  /** @type {Record<string, 'r'>} each Person another town holds */
  const far = {};
  let questor = null;
  const was = setQuestItemDice((_q, sym) => ({ rolls: seededRolls(questDiceName(m.sd, m.n, m.s, sym)), key: questKeyOf(m.s, m.n, sym) }));
  try {
    let qbn = false;
    for (const line of lines) {
      if (/^\s*qbn:/i.test(line)) qbn = true;
      // where a step is taken and who a step is told by, as the steps read them (questSteps.js)
      const decl = qbn ? /^\s*(place|person)\s+(_[\w.$-]+_)\s+(.*)$/i.exec(line) : null;
      if (decl && /^place$/i.test(decl[1])) {
        // a numbered dungeon is a dungeon of a kind; a random place may be either, so it is no step
        if (/^(remote|local)\s+dungeon\d*\b/i.test(decl[3])) places[decl[2]] = 'd';
        else if (/^(remote|local)\s+\w+/i.test(decl[3]) && !/\b(town|city|village|random)\b/i.test(decl[3])) places[decl[2]] = 'b';
        continue;
      }
      if (decl && (/\bgroup\s+questor\b/i.test(decl[3]) || decl[2] === '_questgiver_')) questor ??= decl[2];
      // a person another town holds, met in a building of that town
      else if (decl && /^person$/i.test(decl[1]) && /\bremote\b/i.test(decl[3])) far[decl[2]] = 'r';
      if (qbn && /^\s*foe\s/i.test(line) && foes.size < QUEST_FOES_MAX) {
        try {
          const foe = new Foe(quest, line);
          const t = foe.foeType;
          if (Number.isSafeInteger(t) && t >= 0) foes.add(t);
          const sym = foe.symbol?.original;
          if (sym && Number.isSafeInteger(t) && t >= 0) foeKinds[sym] = t;
        } catch {
          // a foe the game cannot name
        }
        continue;
      }
      if (!qbn || !/^item/i.test(line) || Object.keys(gold).length + Object.keys(items).length >= QUEST_ITEMS_MAX) continue;
      try {
        const it = new Item(quest, line);
        const sym = it.symbol?.original;
        const made = it.daggerfallUnityItem;
        if (!sym || !made) continue;
        if (isGoldPieces(made)) gold[sym] = made.stackCount ?? 1;
        else items[sym] = made;
      } catch {
        // an item the game cannot make
      }
    }
  } finally {
    setQuestItemDice(was);
  }
  // each reward's steps: what the server must hold of the quest's play before it pays it
  const steps = questSteps(lines, { foes: foeKinds, places, questor, rewards: [...Object.keys(gold), ...Object.keys(items)] });
  // the questor faction the take keeps: the one the game would hand this script to (questorFaction.js)
  const qf = questorOf(m.s, m.f, guildFactionBook(), root);
  return { gold, items, foes: [...foes], ...(steps ? { steps } : {}), qf, facts: { foes: foeKinds, places, questor, far } };
}

/** The answer to a mint's body, as the judge answers an act: never a save. @param {any} m */
export function questRolledBody(m) {
  if (!askOk(m)) return { status: 400, body: SHAPE, k: QUEST_ROLL_KIND, id: '-' };
  try {
    const minted = asOnlinePage(() => questMinted(m));
    return { status: 200, body: minted ? { ok: true, ...minted } : NO_SCRIPT, k: QUEST_ROLL_KIND, id: '-' };
  } catch (e) {
    return { status: 500, body: FAILED, k: QUEST_ROLL_KIND, id: '-', note: /** @type {any} */ (e)?.name ?? 'Error' };
  }
}
