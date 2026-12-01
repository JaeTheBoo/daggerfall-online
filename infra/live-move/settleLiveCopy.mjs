// Settles the characters still in play while the copy was made. A copied character whose current save the bucket's
// copy lacks, where live's row has moved on, is read again from live, and its saves are fetched at once. A row whose
// save live itself has lost stays as live has it.
//
//   D1_READ_TOKEN=... node settleLiveCopy.mjs <live.sqlite> <copied bucket folder>
import { DatabaseSync } from 'node:sqlite';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { isMain } from '../../tools/lib/isMain.mjs';
import { decodeCell, logLine, openLiveDatabase, preferIpv4, quoteIdentifier, typedColumn } from './liveDatabase.mjs';

const MOST_ROUNDS = 6;
const IDS_PER_READ = 50;
const SAVE_COLUMNS = ['obj', 'prev', 'clean_obj'];

/**
 * Reads again from live each copied character whose current save is not in the bucket's copy, until every such row
 * names a save the copy holds or is one live has lost too.
 * @param {object} options
 * @param {(sql: string, parameters?: unknown[]) => Promise<unknown[][]>} options.rawRows reads live
 * @param {string} options.databasePath the copy of live's database
 * @param {string} options.savesDirectory the bucket's copy
 * @param {(keys: string[]) => void} options.fetchSaves copies those keys from live's bucket into the copy
 * @param {(...parts: unknown[]) => void} [options.log]
 * @returns {Promise<{ shortCount: number, lostCount: number }>} rows still short of their save, and how many of those
 *   live lacks too
 */
export async function settleLiveCopy({ rawRows, databasePath, savesDirectory, fetchSaves, log = logLine }) {
  const copy = new DatabaseSync(databasePath, { enableForeignKeyConstraints: false });
  const isStored = (key) => !key || existsSync(join(savesDirectory, ...key.split('/')));
  const columnNames = copy
    .prepare('PRAGMA table_info(realm_characters)')
    .all()
    .map((column) => column.name);
  const position = (columnName) => columnNames.indexOf(columnName);
  const putRow = copy.prepare(
    `INSERT OR REPLACE INTO realm_characters (${columnNames.map(quoteIdentifier).join(', ')})
     VALUES (${columnNames.map(() => '?').join(', ')})`,
  );
  putRow.setReadBigInts(true);
  const rowsWithASave = copy.prepare('SELECT id, obj FROM realm_characters WHERE obj IS NOT NULL');
  const lostOnLive = new Set();

  for (let round = 1; round <= MOST_ROUNDS; round += 1) {
    const shortRows = rowsWithASave.all().filter((row) => !isStored(row.obj) && !lostOnLive.has(String(row.id)));
    if (shortRows.length === 0) break;
    const liveRows = [];
    for (let start = 0; start < shortRows.length; start += IDS_PER_READ) {
      const ids = shortRows.slice(start, start + IDS_PER_READ).map((row) => row.id);
      const placeholders = ids.map(() => '?').join(', ');
      liveRows.push(
        ...(await rawRows(
          `SELECT ${columnNames.map(typedColumn).join(', ')} FROM realm_characters WHERE id IN (${placeholders})`,
          ids,
        )),
      );
    }
    const liveRowById = new Map(liveRows.map((row) => [String(decodeCell(row[position('id')])), row]));
    const keysToFetch = new Set();
    let movedOnCount = 0;
    for (const copiedRow of shortRows) {
      const liveRow = liveRowById.get(String(copiedRow.id));
      if (!liveRow) continue;
      if (decodeCell(liveRow[position('obj')]) === copiedRow.obj) {
        lostOnLive.add(String(copiedRow.id));
        continue;
      }
      movedOnCount += 1;
      putRow.run(...liveRow.map(decodeCell));
      for (const columnName of SAVE_COLUMNS) {
        const key = decodeCell(liveRow[position(columnName)]);
        if (key && !isStored(key)) keysToFetch.add(key);
      }
    }
    log(
      `round ${round}: ${shortRows.length} rows short of their save, ${movedOnCount} moved on and read again,`,
      `${lostOnLive.size} lost on live too`,
    );
    // a save live drops while this runs is found again by the next round, which reads its row once more
    if (keysToFetch.size > 0) fetchSaves([...keysToFetch]);
    if (movedOnCount === 0) break;
  }
  const shortCount = rowsWithASave.all().filter((row) => !isStored(row.obj)).length;
  copy.close();
  log(`rows whose current save the copy lacks: ${shortCount} (${lostOnLive.size} of them lost on live too)`);
  return { shortCount, lostCount: lostOnLive.size };
}

if (isMain(import.meta.url)) {
  const [databasePath, savesDirectory] = process.argv.slice(2);
  const token = process.env.D1_READ_TOKEN;
  if (!token || !databasePath || !savesDirectory) {
    throw new Error('needs D1_READ_TOKEN: settleLiveCopy.mjs <live.sqlite> <bucket folder>');
  }
  preferIpv4();
  const rcloneWrapper = fileURLToPath(new URL('./live-rclone.sh', import.meta.url));
  const fetchSaves = (keys) => {
    const listDirectory = mkdtempSync(join(tmpdir(), 'live-settle-'));
    const listPath = join(listDirectory, 'keys.txt');
    writeFileSync(listPath, `${keys.join('\n')}\n`);
    try {
      const copyArguments = ['--files-from', listPath, '--transfers', '16', '--log-level', 'ERROR'];
      execFileSync(rcloneWrapper, ['copy', 'live:daggerfall-saves', savesDirectory, ...copyArguments], {
        stdio: 'ignore',
      });
    } catch {
      // a key live dropped meanwhile fails the copy; the next round reads its row again
    } finally {
      rmSync(listDirectory, { recursive: true, force: true });
    }
  };
  await settleLiveCopy({ rawRows: await openLiveDatabase(token), databasePath, savesDirectory, fetchSaves });
}
