// @ts-check
// The halls and a character's page, drawn from the service's answers. Every name is a player's own word, and is set
// as text, never as markup.
import { pageParam } from '../systems/pageQuery.js';
import { t } from '../systems/textManager.js';

const line = (/** @type {any} */ doc, /** @type {string} */ tag, /** @type {string} */ text, cls = '') => {
  const node = doc.createElement(tag);
  if (cls) node.className = cls;
  node.textContent = text;
  return node;
};

/** The halls, in the order the page shows them: the answer's key, and the hall's name. */
export const HALLS = Object.freeze([
  ['arena', () => t('site.halls.arena', 'The Arena')],
  ['hand', () => t('site.halls.hand', 'Iliac Hand')],
  ['gambit', () => t('site.halls.gambit', "The King's Gambit")],
  // the game's own name for it, read from the game's own string
  ['gates', () => t('coll.src.spire', 'The Elite Breach')],
]);

/**
 * Draw the halls: one window each, a row a season. A hall with no champion yet says so. Answers the rows drawn.
 * @param {any} doc @param {any} into @param {any} halls the service's answer
 */
export function drawHalls(doc, into, halls) {
  let rows = 0;
  into.replaceChildren(
    ...HALLS.map(([key, name]) => {
      const win = doc.createElement('section');
      win.className = 'win';
      win.append(line(doc, 'h2', /** @type {() => string} */ (name)(), 'win-head'));
      const list = (halls?.[/** @type {string} */ (key)] ?? []).filter((/** @type {any} */ each) => each && Number.isSafeInteger(each.season));
      if (!list.length) {
        win.append(line(doc, 'p', t('site.halls.none', 'No champion yet.'), 'lede note'));
        return win;
      }
      const body = doc.createElement('ul');
      body.className = 'live';
      for (const each of list) {
        const row = doc.createElement('li');
        row.className = 'panel';
        row.append(line(doc, 'span', each.name ?? t('site.halls.nameless', 'A player who has left'), 'name'));
        const season = t('site.halls.season', 'Season {n}', { n: each.season });
        row.append(line(doc, 'span', each.bracket ? `${season}, ${each.bracket}` : season, 'place'));
        body.append(row);
        rows += 1;
      }
      win.append(body);
      return win;
    }),
  );
  return rows;
}

/** What a character is, in one line: its level, race and class, each where its record says it. @param {any} who */
export function pageCharacterLine(who) {
  const parts = [];
  if (Number.isSafeInteger(who?.level)) parts.push(t('site.desk.level', 'Level {level}', { level: who.level }));
  for (const part of [who?.race, who?.className]) if (typeof part === 'string' && part) parts.push(part);
  return parts.join(', ');
}

/** A character's guild, as its tag and name. @param {any} guild */
export const guildLine = (guild) => (guild?.name ? `${guild.tag ? `[${guild.tag}] ` : ''}${guild.name}` : '');

/** A character's id as the address carries it (`?id=r...`), or an empty string. @param {string} search */
export function pageCharacterId(search) {
  const id = pageParam('id', String(search ?? '')) ?? '';
  return /^r[0-9a-f]{20}$/.test(id) ? id : '';
}
