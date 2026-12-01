// Lists the save keys the copy of live's database names that the copy of the save bucket lacks, one a line, the form
// rclone's --files-from reads. On stderr: each column that names keys, and the totals.
//
//   node listMissingSaves.mjs <live.sqlite> <copied bucket folder> > missing.txt
import { DatabaseSync } from 'node:sqlite';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from '../../tools/lib/isMain.mjs';
import { SAVE_KEY_PREFIXES, looksLikeSaveKey, quoteIdentifier } from './liveDatabase.mjs';

/** A column declared as a number or a blob holds no key, so it is never searched. */
const NOT_TEXT_TYPE = /INT|REAL|FLOA|DOUB|BLOB/i;

/**
 * Finds every save key any text column of the database names, and the ones the bucket folder has no file for.
 * @param {string} databasePath
 * @param {string} savesDirectory the bucket's copy, one file a key at the key's path
 * @returns {{ missingKeys: string[], keysByColumn: Map<string, number>, namedCount: number }}
 *   `keysByColumn` counts the keys each `table.column` names
 */
export function listMissingSaves(databasePath, savesDirectory) {
  const database = new DatabaseSync(databasePath, { readOnly: true });
  const tableNames = database
    .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '_cf_%'")
    .all()
    .map((row) => row.name);
  const missingKeys = new Set();
  const keysByColumn = new Map();
  let namedCount = 0;
  for (const tableName of tableNames) {
    const columnNames = database
      .prepare(`PRAGMA table_info(${quoteIdentifier(tableName)})`)
      .all()
      .filter((column) => !NOT_TEXT_TYPE.test(String(column.type)))
      .map((column) => column.name);
    if (columnNames.length === 0) continue;
    const anyColumnNamesAKey = columnNames
      .flatMap((name) => SAVE_KEY_PREFIXES.map((prefix) => `${quoteIdentifier(name)} LIKE '${prefix}%'`))
      .join(' OR ');
    const rows = database
      .prepare(`SELECT ${columnNames.map(quoteIdentifier).join(', ')} FROM ${quoteIdentifier(tableName)} WHERE ${anyColumnNamesAKey}`)
      .iterate();
    for (const row of rows) {
      for (const columnName of columnNames) {
        const value = row[columnName];
        if (!looksLikeSaveKey(value)) continue;
        const columnLabel = `${tableName}.${columnName}`;
        keysByColumn.set(columnLabel, (keysByColumn.get(columnLabel) ?? 0) + 1);
        namedCount += 1;
        if (!missingKeys.has(value) && !existsSync(join(savesDirectory, ...value.split('/')))) missingKeys.add(value);
      }
    }
  }
  database.close();
  return { missingKeys: [...missingKeys], keysByColumn, namedCount };
}

if (isMain(import.meta.url)) {
  const [databasePath, savesDirectory] = process.argv.slice(2);
  if (!databasePath || !savesDirectory) throw new Error('usage: listMissingSaves.mjs <live.sqlite> <bucket folder>');
  const { missingKeys, keysByColumn, namedCount } = listMissingSaves(databasePath, savesDirectory);
  for (const key of missingKeys) process.stdout.write(`${key}\n`);
  // live-finish.sh reads these lines to learn which tables name saves
  for (const [columnLabel, count] of keysByColumn) console.error(`${columnLabel}: ${count} keys`);
  console.error(`keys named: ${namedCount}, not in the copy: ${missingKeys.length}`);
}
