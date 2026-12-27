// @ts-check
// A database built from the account service's migrations up to one of them, for a test of that migration's own work.
import { readFileSync, readdirSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

const MIGRATIONS = new URL('../../server-account/migrations/', import.meta.url);

/** A migration's SQL, by its file name. @param {string} file */
export const migrationSql = (file) => readFileSync(new URL(file, MIGRATIONS), 'utf8');

/**
 * An in-memory database with every migration before `file` run, in order, and foreign keys on.
 * @param {string} file the migration the test runs itself
 * @returns {DatabaseSync}
 */
export function databaseBefore(file) {
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = ON');
  const earlier = readdirSync(MIGRATIONS)
    .filter((name) => name.endsWith('.sql') && name < file)
    .sort();
  for (const name of earlier) db.exec(migrationSql(name));
  return db;
}
