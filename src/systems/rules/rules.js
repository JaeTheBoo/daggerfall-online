// @ts-check
// The classic rules a boot reads, off the rules table (rulesTable.js): each answer a fresh copy, so no reader's edits
// reach the table, and no file is read.
import { RULES_TABLE } from './rulesTable.js';

/** SPELLS.STD's records, as `readSpellsStd` gives them. */
export const classicSpellRecords = () => structuredClone(RULES_TABLE.spells);

/** MAGIC.DEF's magic item templates, as `readMagicDef` gives them. */
export const classicMagicItems = () => structuredClone(RULES_TABLE.magicItems);

/** CLASSES.DAT's bytes: the class questions' weights and results. */
export const classicClassWeights = () => Uint8Array.from(RULES_TABLE.classes);
