// @ts-check
// What the website shows of players, all of it public by a choice: the halls of champions, which the game itself
// names in its titles, and a character's page, which exists only where its owner turned it on. Each read is kept in
// the isolate a while, so a page many people open costs the database one read a window.
import { displayName, wornNameRefusal } from './accounts.js';
import { keptSlot, keptRead } from './siteKept.js';

/** The seasons each hall answers, and how long an isolate keeps the halls and one character, seconds. */
export const HALL_SEASONS = 12;
export const HALLS_KEPT_S = 600;
export const CHAR_KEPT_S = 60;
/** The characters an isolate keeps at once. */
export const CHARS_KEPT_MAX = 500;
/** A character's id as the realm mints it. */
export const CHAR_ID_RE = /^r[0-9a-f]{20}$/;

// A page is public and on the service's own name. A character's record holds words its player's own game sent, and
// nobody has read them: a page says a race or a class only where it is one of the game's own, and a name only
// where the law for names read out to everyone lets it be worn.
/** The eight races as a page reads them, by the form a character's record holds. */
export const PUBLIC_RACES = Object.freeze({ Breton: 'Breton', Redguard: 'Redguard', Nord: 'Nord', DarkElf: 'Dark Elf', HighElf: 'High Elf', WoodElf: 'Wood Elf', Khajiit: 'Khajiit', Argonian: 'Argonian' });
/** The stock classes. A class a player made carries a name they typed, and a page shows none for it. */
export const PUBLIC_CLASSES = Object.freeze(['Mage', 'Spellsword', 'Battlemage', 'Sorcerer', 'Healer', 'Nightblade', 'Bard', 'Burglar', 'Rogue', 'Acrobat', 'Thief', 'Assassin', 'Monk', 'Archer', 'Ranger', 'Barbarian', 'Warrior', 'Knight']);
/** A record's race as a page says it, or null. @param {unknown} race */
export const publicRace = (race) => {
  const key = typeof race === 'string' ? race.replace(/\s+/g, '') : '';
  return Object.hasOwn(PUBLIC_RACES, key) ? PUBLIC_RACES[/** @type {keyof typeof PUBLIC_RACES} */ (key)] : null;
};
/** A record's class as a page says it, or null. @param {unknown} name */
export const publicClass = (name) => (typeof name === 'string' && PUBLIC_CLASSES.includes(name) ? name : null);

let halls = keptSlot();
/** @type {Map<string, import('./siteKept.js').KeptSlot<any>>} */
const chars = new Map();

/** Tests stand fresh isolates. */
export function _resetSiteHallsForTests() {
  halls = keptSlot();
  chars.clear();
}

const champions = (/** @type {any} */ db, /** @type {string} */ table, /** @type {string} */ who) =>
  db.prepare(`SELECT c.season, p.handle, p.guest_name FROM ${table} c LEFT JOIN players p ON p.id = c.${who} ORDER BY c.season DESC LIMIT ?`).bind(HALL_SEASONS);
const named = (/** @type {any} */ answer) => (answer?.results ?? []).map((/** @type {any} */ row) => ({ season: row.season, name: row.handle || row.guest_name ? displayName(row) : null }));

/**
 * The halls: each season's champion of the Arena, of Iliac Hand and of the King's Gambit, and the Elite Gates'
 * champions by bracket. `later`, where the Worker hands one in, lets the read end after the request that began it.
 * @param {{ db: any, nowS: number, later?: (work: Promise<any>) => void }} ctx
 */
export function siteHalls({ db, nowS, later }) {
  const read = async () => {
    const [arena, hand, gambit, gates] = await db.batch([
      champions(db, 'arena_champions', 'player'),
      champions(db, 'iliac_champions', 'player'),
      champions(db, 'gambit_champions', 'player'),
      db.prepare('SELECT c.season, c.bracket, p.handle, p.guest_name FROM eg_champions c LEFT JOIN players p ON p.id = c.account ORDER BY c.season DESC, c.bracket LIMIT ?').bind(HALL_SEASONS * 4),
    ]);
    return {
      arena: named(arena),
      hand: named(hand),
      gambit: named(gambit),
      gates: (gates?.results ?? []).map((/** @type {any} */ row) => ({ season: row.season, bracket: row.bracket, name: row.handle || row.guest_name ? displayName(row) : null })),
    };
  };
  return keptRead(halls, nowS, HALLS_KEPT_S, read, later);
}

const text = (/** @type {unknown} */ value, /** @type {number} */ most) => (typeof value === 'string' && value ? value.slice(0, most) : null);

/** A character's page as its row says it, or null where the row is none or its name may not be read out. */
function pageOf(/** @type {any} */ row) {
  if (!row || wornNameRefusal(row.name)) return null;
  let summary = /** @type {any} */ ({});
  try {
    summary = JSON.parse(row.summary ?? '{}') ?? {};
  } catch {
    summary = {};
  }
  return {
    id: row.id,
    name: String(row.name),
    level: Number.isSafeInteger(summary.level) && summary.level >= 1 ? summary.level : null,
    race: publicRace(summary.race),
    className: publicClass(summary.className),
    guild: row.guild ? { name: String(row.guild), tag: text(row.tag, 8) } : null,
    fallen: row.dead_at != null,
    since: row.created_at,
  };
}

/**
 * A character's public page, or null where its owner has not turned it on (or it is no character). What it says:
 * the name, level, race and class the character's own record says, and its guild's name and tag. An account that is
 * banned, or that staff hold frozen, shows no page while the ban or the freeze stands: the read answers as for a
 * page that is off. `later` is the Worker's own wait, as the halls take it.
 * @param {{ db: any, nowS: number, later?: (work: Promise<any>) => void }} ctx @param {unknown} id
 */
export async function publicCharacter({ db, nowS, later }, id) {
  if (typeof id !== 'string' || !CHAR_ID_RE.test(id)) return null;
  let slot = chars.get(id);
  if (!slot) {
    if (chars.size >= CHARS_KEPT_MAX) chars.clear();
    slot = keptSlot();
    chars.set(id, slot);
  }
  // "no page" is an answer too, and is kept as one: asking after a page that is off costs one read a window
  const read = async () => {
    const row = await db
      .prepare(
        `SELECT c.id, c.name, c.summary, c.dead_at, c.created_at, g.name AS guild, g.tag FROM site_public_chars s
         JOIN realm_characters c ON c.id = s.char_id AND c.player = s.player_id
         JOIN players p ON p.id = s.player_id AND (p.banned_until IS NULL OR p.banned_until <= ?2)
           AND (p.frozen_until IS NULL OR p.frozen_until <= ?2)
         LEFT JOIN guild_members m ON m.player = c.player AND m.char_id = c.id LEFT JOIN guilds g ON g.id = m.guild_id WHERE s.char_id = ?1`,
      )
      .bind(id, nowS)
      .first();
    return pageOf(row);
  };
  return keptRead(slot, nowS, CHAR_KEPT_S, read, later);
}

/**
 * The characters of an account, each with whether its page is on. A fallen character is listed only while its page
 * is on, so its owner can turn the page off. @param {{ db: any }} ctx @param {any} player
 */
export async function publicCharsOf({ db }, player) {
  const rows =
    (
      await db
        .prepare(
          `SELECT c.id, c.name, c.dead_at, s.char_id AS open FROM realm_characters c LEFT JOIN site_public_chars s ON s.char_id = c.id
           WHERE c.player = ? AND (c.dead_at IS NULL OR s.char_id IS NOT NULL) ORDER BY c.updated_at DESC LIMIT 20`,
        )
        .bind(player.id)
        .all()
    )?.results ?? [];
  return { characters: rows.map((/** @type {any} */ row) => ({ id: row.id, name: row.name, open: !!row.open, ...(row.dead_at != null ? { fallen: true } : {}) })) };
}

/**
 * Turn a character's page on or off. Only its own account does. A page is turned on only for a character that lives
 * and whose name may be read out to everyone; it is turned off for any character, fallen or not.
 * @param {{ db: any, nowS: number }} ctx @param {any} player @param {{ character?: unknown, open?: unknown }} body
 */
export async function setPublicChar({ db, nowS }, player, body) {
  if (typeof body?.character !== 'string' || !CHAR_ID_RE.test(body.character) || typeof body.open !== 'boolean') return { error: 'body' };
  if (!body.open) {
    await db.prepare('DELETE FROM site_public_chars WHERE char_id = ? AND player_id = ?').bind(body.character, player.id).run();
  } else {
    const named = await db.prepare('SELECT name FROM realm_characters WHERE id = ? AND player = ? AND dead_at IS NULL').bind(body.character, player.id).first();
    if (!named || wornNameRefusal(named.name)) return { error: 'no-page' };
    const put = await db
      .prepare('INSERT OR IGNORE INTO site_public_chars (char_id, player_id, opened_at) SELECT id, player, ?3 FROM realm_characters WHERE id = ?1 AND player = ?2 AND dead_at IS NULL')
      .bind(body.character, player.id, nowS)
      .run();
    const there = put?.meta?.changes || (await db.prepare('SELECT 1 AS one FROM site_public_chars WHERE char_id = ? AND player_id = ?').bind(body.character, player.id).first());
    if (!there) return { error: 'no-page' };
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
