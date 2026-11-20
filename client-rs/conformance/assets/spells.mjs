// SPELLS.STD and MAGIC.DEF through src/formats/spellsStd.js and magicDef.js: every record, field for field.
import { readSpellsStd, readSpellRecord, spellsByIndexMap, SPELL_RECORD_SIZE } from '../../../src/formats/spellsStd.js';
import { readMagicDef } from '../../../src/formats/magicDef.js';
import { readArena2 } from './_util.mjs';

export default function (arena2) {
  const std = readArena2(arena2, 'SPELLS.STD');
  // readSpellRecord alone: no Free Action patch, the gate only.
  const raw = [];
  for (let o = 0; o + SPELL_RECORD_SIZE <= std.length; o += SPELL_RECORD_SIZE) raw.push(readSpellRecord(std, o));
  const spells = readSpellsStd(std);
  const byIndex = [...spellsByIndexMap(spells).entries()].map(([k, v]) => [k, v.name]);
  const blank = new Uint8Array(SPELL_RECORD_SIZE).fill(0xff); // every effect type -1: the gate refuses it
  return {
    spells,
    raw,
    byIndex,
    short: readSpellRecord(std.subarray(0, SPELL_RECORD_SIZE - 1)),
    gated: readSpellRecord(blank),
    magic: readMagicDef(readArena2(arena2, 'MAGIC.DEF')),
  };
}
