// @ts-check
// What the website shows of players, all of it public by a choice: the halls of champions, which the game itself
// names in its titles, and a character's page, which exists only where its owner turned it on. Each read is kept in
// the isolate a while, so a page many people open costs the database one read a window.
import { displayName } from './accounts.js';

/** The seasons each hall answers, and how long an isolate keeps the halls and one character, seconds. */
export const HALL_SEASONS = 12;
export const HALLS_KEPT_S = 600;
export const CHAR_KEPT_S = 300;
/** The characters an isolate keeps at once. */
export const CHARS_KEPT_MAX = 500;
/** A character's id as the realm mints it. */
export const CHAR_ID_RE = /^r[0-9a-f]{20}$/;

let halls = /** @type {{ at: number, body: any }|null} */ (null);
/** @type {Map<string, { at: number, body: any }>} */
const chars = new Map();

/** Tests stand fresh isolates. */
export function _resetSiteHallsForTests() {
  halls = null;
  chars.clear();
}

const champions = (/** @type {any} */ db, /** @type {string} */ table, /** @type {string} */ who) =>
  db.prepare(`SELECT c.season, p.handle, p.guest_name FROM ${table} c LEFT JOIN players p ON p.id = c.${who} ORDER BY c.season DESC LIMIT ?`).bind(HALL_SEASONS);
const named = (/** @type {any} */ answer) => (answer?.results ?? []).map((/** @type {any} */ row) => ({ season: row.season, name: row.handle || row.guest_name ? displayName(row) : null }));

/**
 * The halls: each season's champion of the Arena, of Iliac Hand and of the King's Gambit, and the Elite Gates'
 * champions by bracket. @param {{ db: any, nowS: number }} ctx
 */
export async function siteHalls({ db, nowS }) {
  if (halls && nowS - halls.at < HALLS_KEPT_S) return halls.body;
  const [arena, hand, gambit, gates] = await db.batch([
    champions(db, 'arena_champions', 'player'),
    champions(db, 'iliac_champions', 'player'),
    champions(db, 'gambit_champions', 'player'),
    db.prepare('SELECT c.season, c.bracket, p.handle, p.guest_name FROM eg_champions c LEFT JOIN players p ON p.id = c.account ORDER BY c.season DESC, c.bracket LIMIT ?').bind(HALL_SEASONS * 4),
  ]);
  const body = {
    arena: named(arena),
    hand: named(hand),
    gambit: named(gambit),
    gates: (gates?.results ?? []).map((/** @type {any} */ row) => ({ season: row.season, bracket: row.bracket, name: row.handle || row.guest_name ? displayName(row) : null })),
  };
  halls = { at: nowS, body };
  return body;
}

const text = (/** @type {unknown} */ value, /** @type {number} */ most) => (typeof value === 'string' && value ? value.slice(0, most) : null);

/**
 * A character's public page, or null where its owner has not turned it on (or it is no character). What it says:
 * the name, level, race and class the character's own record says, and its guild's name and tag.
 * @param {{ db: any, nowS: number }} ctx @param {unknown} id
 */
export async function publicCharacter({ db, nowS }, id) {
  if (typeof id !== 'string' || !CHAR_ID_RE.test(id)) return null;
  const kept = chars.get(id);
  if (kept && nowS - kept.at < CHAR_KEPT_S) return kept.body;
  const row = await db
    .prepare(
      `SELECT c.id, c.name, c.summary, c.dead_at, c.created_at, g.name AS guild, g.tag FROM site_public_chars s
       JOIN realm_characters c ON c.id = s.char_id AND c.player = s.player_id
       LEFT JOIN guild_members m ON m.player = c.player AND m.char_id = c.id LEFT JOIN guilds g ON g.id = m.guild_id WHERE s.char_id = ?`,
    )
    .bind(id)
    .first();
  let summary = /** @type {any} */ ({});
  try {
    summary = JSON.parse(row?.summary ?? '{}') ?? {};
  } catch {
    summary = {};
  }
  const body = row
    ? {
        id: row.id,
        name: String(row.name),
        level: Number.isSafeInteger(summary.level) ? summary.level : null,
        race: text(summary.race, 24),
        className: text(summary.className, 40),
        guild: row.guild ? { name: String(row.guild), tag: text(row.tag, 8) } : null,
        fallen: row.dead_at != null,
        since: row.created_at,
      }
    : null;
  if (chars.size >= CHARS_KEPT_MAX) chars.clear();
  chars.set(id, { at: nowS, body });
  return body;
}

/** The characters of an account, each with whether its page is on. @param {{ db: any }} ctx @param {any} player */
export async function publicCharsOf({ db }, player) {
  const rows =
    (await db.prepare('SELECT c.id, c.name, s.char_id AS open FROM realm_characters c LEFT JOIN site_public_chars s ON s.char_id = c.id WHERE c.player = ? AND c.dead_at IS NULL ORDER BY c.updated_at DESC LIMIT 20').bind(player.id).all())
      ?.results ?? [];
  return { characters: rows.map((/** @type {any} */ row) => ({ id: row.id, name: row.name, open: !!row.open })) };
}

/**
 * Turn a character's page on or off. Only its own account does, and only for a character that lives.
 * @param {{ db: any, nowS: number }} ctx @param {any} player @param {{ character?: unknown, open?: unknown }} body
 */
export async function setPublicChar({ db, nowS }, player, body) {
  if (typeof body?.character !== 'string' || !CHAR_ID_RE.test(body.character) || typeof body.open !== 'boolean') return { error: 'body' };
  if (!body.open) {
    await db.prepare('DELETE FROM site_public_chars WHERE char_id = ? AND player_id = ?').bind(body.character, player.id).run();
  } else {
    const put = await db
      .prepare('INSERT OR IGNORE INTO site_public_chars (char_id, player_id, opened_at) SELECT id, player, ?3 FROM realm_characters WHERE id = ?1 AND player = ?2 AND dead_at IS NULL')
      .bind(body.character, player.id, nowS)
      .run();
    const there = put?.meta?.changes || (await db.prepare('SELECT 1 AS one FROM site_public_chars WHERE char_id = ? AND player_id = ?').bind(body.character, player.id).first());
    if (!there) return { error: 'no-character' };
  }
  chars.delete(body.character);
  return publicCharsOf({ db }, player);
}

const escape = (/** @type {string} */ value) => String(value).replace(/[&<>"']/g, (mark) => `&#${mark.charCodeAt(0)};`);

/**
 * A character's share card: a small picture of words, drawn as SVG from the page's own facts. No picture of the
 * game is in it: a frame, the name, a line of what the character is, its guild, and the game's name.
 * @param {NonNullable<Awaited<ReturnType<typeof publicCharacter>>>} who
 */
export function shareCardSvg(who) {
  const what = [who.level != null ? `Level ${who.level}` : null, who.race, who.className].filter(Boolean).join(' ');
  const guild = who.guild ? `${who.guild.tag ? `[${who.guild.tag}] ` : ''}${who.guild.name}` : '';
  const line = (/** @type {number} */ y, /** @type {number} */ size, /** @type {string} */ fill, /** @type {string} */ words) =>
    words ? `<text x="600" y="${y}" font-size="${size}" fill="${fill}" text-anchor="middle" font-family="Georgia, 'Times New Roman', serif">${escape(words)}</text>` : '';
  return [
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 630" width="1200" height="630" role="img">',
    `<title>${escape(who.name)}</title>`,
    '<rect width="1200" height="630" fill="#0a0c11"/>',
    '<rect x="24" y="24" width="1152" height="582" fill="none" stroke="#c9a24b" stroke-width="4"/>',
    '<rect x="40" y="40" width="1120" height="550" fill="none" stroke="#5d4d0c" stroke-width="2"/>',
    line(270, 92, '#d8cfae', who.name.slice(0, 28)),
    line(350, 40, '#a89f88', what),
    line(420, 36, '#c9a24b', guild.slice(0, 48)),
    line(540, 30, '#7d7460', 'DFO Online'),
    '</svg>',
  ].join('');
}
