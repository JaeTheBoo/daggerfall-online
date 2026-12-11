// @ts-check
// Synthetic BSA archives for tests that need one with no game data: the header, the records' bytes in order, then the
// trailing directory (src/formats/bsaFile.js reads them back).
import { DIRECTORY_TYPES } from '../src/formats/bsaFile.js';

/** The bytes of one directory entry in a name-record archive: a 14-byte name field and the record's size. */
const NAME_ENTRY_SIZE = 18;
/** The bytes of one directory entry in a number-record archive: the record's id and its size. */
const NUMBER_ENTRY_SIZE = 8;

/**
 * A name-record archive (BLOCKS.BSA's kind) holding `records` in order.
 * @param {{ name: string, bytes: Uint8Array }[]} records
 * @returns {Uint8Array}
 */
export function buildNameBsa(records) {
  const dataSize = records.reduce((total, record) => total + record.bytes.length, 0);
  const out = new Uint8Array(4 + dataSize + NAME_ENTRY_SIZE * records.length);
  const view = new DataView(out.buffer);
  view.setInt16(0, records.length, true);
  view.setUint16(2, DIRECTORY_TYPES.NameRecord, true);
  let position = 4;
  for (const record of records) {
    out.set(record.bytes, position);
    position += record.bytes.length;
  }
  for (const record of records) {
    for (let i = 0; i < record.name.length; i++) out[position + i] = record.name.charCodeAt(i);
    view.setInt32(position + 14, record.bytes.length, true);
    position += NAME_ENTRY_SIZE;
  }
  return out;
}

/**
 * A number-record archive holding `records` in order.
 * @param {{ id: number, bytes: Uint8Array }[]} records
 * @returns {Uint8Array}
 */
export function buildNumberBsa(records) {
  const dataSize = records.reduce((total, record) => total + record.bytes.length, 0);
  const out = new Uint8Array(4 + dataSize + NUMBER_ENTRY_SIZE * records.length);
  const view = new DataView(out.buffer);
  view.setInt16(0, records.length, true);
  view.setUint16(2, DIRECTORY_TYPES.NumberRecord, true);
  let position = 4;
  for (const record of records) {
    out.set(record.bytes, position);
    position += record.bytes.length;
  }
  for (const record of records) {
    view.setUint32(position, record.id, true);
    view.setInt32(position + 4, record.bytes.length, true);
    position += NUMBER_ENTRY_SIZE;
  }
  return out;
}
