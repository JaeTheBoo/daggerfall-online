// @ts-check
// The settings staff change while the servers run: a JSON text for each in realm_config under its own key, with who saved
// it and when. Each setting's own law checks a value before it comes here.

/** The statement that reads a setting's text. @param {any} db @param {string} key */
export const realmConfigRead = (db, key) => db.prepare('SELECT value FROM realm_config WHERE key = ?').bind(key);

/**
 * Saves a setting, and answers the text it replaced, or null when none stood.
 * @param {any} db @param {string} key @param {unknown} value @param {number} nowS @param {string|null} by a handle
 * @returns {Promise<string|null>}
 */
export async function saveRealmConfig(db, key, value, nowS, by) {
  const was = await realmConfigRead(db, key).first();
  await db
    .prepare(
      'INSERT INTO realm_config (key, value, at, by) VALUES (?, ?, ?, ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value, at = excluded.at, by = excluded.by',
    )
    .bind(key, JSON.stringify(value), nowS, by)
    .run();
  return was?.value ?? null;
}
