#!/usr/bin/env node
// SERVER-POST (2026-10-08, Mac: "Let's develop an ingame server mailbox that goes next to the hourglass in the pause
// menu. It should show notifications whenever players have a message. First use is to utilize it for players being
// granted items."): THE POST, SENT BY THE OPERATOR. No route a player can reach writes a piece of the server's post
// (server-account/src/post.js only reads, claims and throws away), so a piece is written here, by hand, through
// .github/workflows/server-post.yml:
//   1. a dry run reads the accounts the names find, and whether each already holds this send - and nothing is written;
//   2. the run with apply on writes one piece to each, INSERT OR IGNORE over the one-a-send index (0093's
//      ux_server_post_batch), so a send run twice sends once.
//
//   node tools/sendServerPost.mjs --names <handles>                                        the names, one a line
//   node tools/sendServerPost.mjs --look <handles> <batch>                                 the dry run's statement
//   node tools/sendServerPost.mjs --words <subject> <message>                              the words as they will be sent
//   node tools/sendServerPost.mjs --sql <handles> <batch> <item> <subject> <message>       the send's statement
//   node tools/sendServerPost.mjs --migration hours-first|tamriel|thanks|maintenance|outage|ddos a frozen send's migration
//
// `handles` is comma-separated, as the config's lists are; `item` is one of POST_ITEMS - an item is MINTED here by the
// game's own code (the Hourlock as its drop mints it, src/systems/gilded.js), never typed into a workflow; `message`
// takes `\n` for a line break. Every word reaches the statement through sqlText, quotes doubled.
//
// HOURS-FIRST (2026-10-08, Mac: "for all the accounts here I want to grant them ... each the gilded gun"): the post's
// first use - HOURS_FIRST, the thirteen of the first clear, each sent the Hourlock. That send is migration 0094
// (`--migration hours-first` prints it), so it lands with the deploy that ships the mailbox. AUDIT SERVER-POST: ITS NAMES
// AND ITS RECORD ARE FROZEN HERE, never read off the config's list or the game's mint: an applied migration never runs
// again, so a fourteenth name added to HOURS_FIRST_HANDLES (the title's list) is sent the gun by the workflow - this
// send's name, `hours-first-hourlock`, once an account - never by an edit of 0094.

import { readFileSync } from 'node:fs';
import { isMain } from './lib/isMain.mjs';
import { HANDLE_RE } from '../src/net/handleShape.js';
import { POST_BATCH_RE, POST_SENDER, POST_SUBJECT_MAX, POST_BODY_MAX } from '../src/net/postLaw.js';
import { mintHourlock } from '../src/systems/gilded.js';
import { GIFTS, giftOf } from '../src/net/giftLaw.js'; // THANKS-POST: what the update's gift gives
import { sigilStone } from '../src/systems/gate/gateSpoils.js'; // the Deadlands Ember, as a breach mints it

/** THE ITEMS A PIECE MAY HOLD, by name - each minted by the game's own code. `none` a message alone. `embers`
 *  is a stack of Deadlands Embers, `count` of them (postCount) - bound, so the post is the only way staff can give them. */
export const POST_ITEMS = Object.freeze({
  none: () => null,
  hourlock: () => mintHourlock(), // the Hourlock, as the Brass Remnant's spoils mint it (GUNS-UNFOUND: a gilded bow since 2026-10-23)
  embers: (count = 1) => Object.assign(sigilStone(), { stackCount: count }),
});
/** The most embers one piece may hold. */
export const POST_COUNT_MAX = 500;
/** The items a count applies to (a stack); every other item is one piece and takes count 1 alone. */
const COUNTED = new Set(['embers']);
/** How many accounts one send may name. */
export const POST_RECIPIENTS_MAX = 200;

/** HOURS-FIRST: the first send - its name, to whom, what it holds and its words, as migration 0094 sent them. */
export const HOURS_FIRST = Object.freeze({
  batch: 'hours-first-hourlock',
  handles:
    'aether,ArtemisGodfrey,CycleD0se,Duck,Kobakk,MackyWackyDeeJew,mayaamano,Nirnroot,ofrizz,rosalina,ShikiX3,Temegast,Terra',
  item: 'hourlock',
  subject: "Hour's First",
  body: [
    'You were among the first to break an Abyss Dungeon. The Hour remembers.',
    '',
    "Your title, Hour's First, and its aura, The First Hour, are yours to wear - choose them on your profile.",
    '',
    'The Hourlock is enclosed. Claim it and it goes into the pack of the online character you are playing.',
    '',
    `- ${POST_SENDER}`,
  ].join('\n'),
});

/** HOURS-FIRST: the Hourlock's record as 0094 sent it - `mintHourlock()` that day, frozen (a Gilded piece is a static roll:
 *  test/tooling/serverpost_send.test.js holds the two equal, and a change to the mint would make every unclaimed gift a forgery
 *  the client refuses - systems/gilded.js validGildedMarks). GUNS-UNFOUND: the Hourlock is a bow now, so this gun is its
 *  gun era's mint (`mintGilded(HOURLOCK_GUN_ERA)`), lawful still. */
export const HOURS_FIRST_RECORD =
  '{"group":"Weapons","templateIndex":560,"material":4,"flags":0,"variant":0,"message":0,"stackCount":1,"name":"The Hourlock","value":39740,"maxCondition":4800,"currentCondition":4800,"rarity":"gilded","gilded":"the-hourlock","affixes":[{"id":"damage","value":40},{"id":"stat","param":"agility","value":15},{"id":"skill","param":33,"value":30},{"id":"elemental","param":"shock","value":10}],"isIdentified":true}';

/** TAMRIEL-POST (2026-10-28, the owner: "Send a heartfelt, non-ai like message to players in their inbox and attach 10
 *  portal stones"): the Tamriel update's letter, to every registered account, ten Portal Stones in one stack. Migration
 *  0188 (`--migration tamriel`) sends it with the deploy; its words and record are FROZEN here, as HOURS_FIRST's. */
export const TAMRIEL_POST = Object.freeze({
  batch: 'tamriel-portal-stones',
  sender: 'DFO Team',
  subject: 'Thank you, and something for the road',
  body: [
    'Thank you for playing, and for sticking with us.',
    '',
    'This update opens up the rest of Tamriel, past the Iliac Bay. It took a long time to build, and a lot of it was shaped by your bug reports and ideas.',
    '',
    'There are ten Portal Stones in this letter. Go and see it: the ash on Red Mountain, the reeds of the Shadowfen, the vineyards of Summerset.',
    '',
    "We're really glad you're here. See you out there.",
    '',
    '- DFO Team',
  ].join('\n'),
});
/** TAMRIEL-POST: the stones' record as 0188 sends it - `portalStones(10)` that day (systems/gate/gateSpoils.js), frozen. */
export const TAMRIEL_POST_RECORD =
  '{"group":"UselessItems2","templateIndex":572,"name":"Portal Stone","value":1250,"maxCondition":1000,"currentCondition":1000,"stackCount":10}';

/** THANKS-POST (2026-10-30, the owner: "every current player should be grant 500 free aurem on the update to their inbox
 *  and a free arm armoury aura", with the letter's words to clean up): the Storefront update's letter, to every registered
 *  account, naming its gift - 500 Aurum and the Crystal Spurs, on the account already (net/giftLaw.js). Migration 0202
 *  (`--migration thanks`) sends it; its words are FROZEN here, as TAMRIEL_POST's. */
export const THANKS_POST = Object.freeze({
  batch: 'thanks-aurum-spurs',
  gift: 'thanks',
  sender: 'The DFO Team',
  subject: 'Thank you, from all of us',
  body: [
    'Through the good times and the bad, thank you for staying with us. None of this would be possible without your support.',
    '',
    'As a thank-you, 500 Aurum and the Crystal Spurs are on your account now. The Spurs are an Aura Armory piece for your arms. Wear them from your profile.',
    '',
    "Let's continue our journey, together.",
    '',
    'With love,',
    'The DFO Team',
  ].join('\n'),
});

/** The downtime apology's letter, to every registered account standing, naming its gift (500 Aurum, on the account
 *  already). Its words are frozen: a migration holds this text and never runs again. */
export const MAINTENANCE_POST = Object.freeze({
  batch: 'maintenance-apology',
  gift: 'maintenance',
  sender: 'The DFO Team',
  subject: 'Sorry for the downtime',
  body: [
    "We're sorry for the maintenance and for the time it kept you out of the game. We know how frustrating it is to sit down to play and not be able to get in.",
    '',
    'As an apology, 500 Aurum is on your account now. Spend it in the shop whenever you like.',
    '',
    'Thank you for your patience, and for sticking with us.',
    '',
    'With love,',
    'The DFO Team',
  ].join('\n'),
});
/** One account's extra 1000 Aurum on top of the apology's 500, with its own letter. Frozen, as the apology is. */
export const MAINTENANCE_PLUS_POST = Object.freeze({
  batch: 'maintenance-apology-plus',
  gift: 'maintenanceplus',
  handles: 'MarioTheShiba',
  sender: 'The DFO Team',
  subject: 'A little extra, with thanks',
  body: [
    'On top of the 500 Aurum from our maintenance apology, an extra 1,000 Aurum is on your account now - 1,500 in all.',
    '',
    'Thank you for everything you do for the game.',
    '',
    'With love,',
    'The DFO Team',
  ].join('\n'),
});

/** The server issues apology's letter, to every registered account standing, naming its gift (200 Aurum, on the
 *  account already). Frozen, as the maintenance apology is. */
export const OUTAGE_POST = Object.freeze({
  batch: 'server-issues-apology',
  gift: 'outage',
  sender: 'The DFO Team',
  subject: 'Sorry for the server issues',
  body: [
    "We're sorry for the recent server issues. We know they got in the way of your time in the game.",
    '',
    'As an apology, 200 Aurum is on your account now.',
    '',
    'Thank you for your patience while we work on it.',
    '',
    'With love,',
    'The DFO Team',
  ].join('\n'),
});

/** The attack apology's letter, to every registered account standing, naming its gift (500 Aurum, on the account
 *  already). Frozen, as the other apologies are. */
export const DDOS_POST = Object.freeze({
  batch: 'ddos-apology',
  gift: 'ddos',
  sender: 'The DFO Team',
  subject: 'Sorry for the attack on our servers',
  body: [
    'Our servers were hit by a DDoS attack. We know it kept many of you from playing, and we are sorry.',
    '',
    'As an apology, 500 Aurum is on your account now.',
    '',
    'Thank you for sticking with us through it.',
    '',
    'With love,',
    'The DFO Team',
  ].join('\n'),
});

/** A word as an SQL string, its quotes doubled - nothing in it can end the string. */
export const sqlText = (/** @type {string} */ s) => `'${String(s).replaceAll("'", "''")}'`;

/** The names a send is to, as `handle_lc` holds them - each a handle's shape, none twice, at least one; or throw. */
export function postHandles(raw) {
  const names = String(raw ?? '')
    .split(',')
    .map((h) => h.trim())
    .filter(Boolean);
  if (!names.length || names.length > POST_RECIPIENTS_MAX)
    throw new Error(`not a list of names: 1 to ${POST_RECIPIENTS_MAX} handles, comma-separated`);
  for (const h of names) if (!HANDLE_RE.test(h)) throw new Error(`not a handle: ${JSON.stringify(h)}`);
  return [...new Set(names.map((h) => h.toLowerCase()))];
}

/** A send's name, or throw. */
export function postBatch(raw) {
  const b = String(raw ?? '').trim();
  if (!POST_BATCH_RE.test(b))
    throw new Error(`not a send's name: ${JSON.stringify(raw)} - lower-case words and hyphens, 3 to 48`);
  return b;
}

/** A piece's words within the post's bounds - `\n` a line break - or throw. */
export function postWords({ subject, body }) {
  const s = String(subject ?? '').trim();
  const b = String(body ?? '')
    .replaceAll('\\n', '\n')
    .trim();
  if (!s || s.length > POST_SUBJECT_MAX) throw new Error(`not a subject: 1 to ${POST_SUBJECT_MAX} characters`);
  if (!b || b.length > POST_BODY_MAX) throw new Error(`not a message: 1 to ${POST_BODY_MAX} characters`);
  if (/[\u0000-\u0008\u000b-\u001f\u007f]/.test(s + b)) throw new Error('a control character is not words');
  return { subject: s, body: b };
}

/** A piece's count - a whole number 1 to POST_COUNT_MAX, 1 when left empty - or throw. */
export function postCount(raw) {
  const t = String(raw ?? '').trim();
  const n = t === '' ? 1 : Number(t);
  if (!/^\d*$/.test(t) || !Number.isSafeInteger(n) || n < 1 || n > POST_COUNT_MAX)
    throw new Error(`not a count: ${JSON.stringify(raw)} - a whole number 1 to ${POST_COUNT_MAX}`);
  return n;
}

/** The item a name mints (its record as JSON), or null for `none`; or throw. `count` of a stack's item. */
export function postItem(raw, count = 1) {
  const k = String(raw ?? '').trim();
  if (!Object.hasOwn(POST_ITEMS, k))
    throw new Error(`not an item: ${JSON.stringify(raw)} - one of ${Object.keys(POST_ITEMS).join(', ')}`);
  const n = postCount(count);
  if (n !== 1 && !COUNTED.has(k)) throw new Error(`${k} is one piece: a count is for ${[...COUNTED].join(', ')} alone`);
  const rec = POST_ITEMS[k](n);
  return rec ? JSON.stringify(rec) : null;
}

/**
 * THE EMBERS' BALANCE, given back - the account's spend (`insignia_spent`, what the Broker and the forge
 * already took out of the embers its breaches, serpents and Redoubts earned: accounts.js EMBERS_EARNED_SQL) lowered by
 * `count`, never below 0, so the balance covers the embers the post puts in the pack. Never more than the account had
 * earned. Only for an account this send has not reached yet, and written BEFORE the send's INSERT in the same run, so a
 * second run of the same send lowers nothing again.
 */
export function topUpSql(handles, batch, count) {
  const names = postHandles(handles),
    b = postBatch(batch),
    n = postCount(count);
  return `UPDATE players SET insignia_spent = MAX(0, insignia_spent - ${n})
WHERE handle IS NOT NULL AND handle_lc IN (${inList(names)})
AND NOT EXISTS (SELECT 1 FROM server_post s WHERE s.to_id = players.id AND s.batch = ${sqlText(b)});`;
}

const inList = (names) => names.map(sqlText).join(', ');

/** THE DRY RUN: each registered account the names find, and whether it already holds this send. */
export function lookSql(handles, batch) {
  const names = postHandles(handles),
    b = postBatch(batch);
  return `SELECT p.handle, p.handle_lc, (SELECT COUNT(*) FROM server_post s WHERE s.to_id = p.id AND s.batch = ${sqlText(b)}) AS sent FROM players p WHERE p.handle IS NOT NULL AND p.handle_lc IN (${inList(names)}) ORDER BY p.handle_lc;`;
}

/**
 * THE SEND: one piece to each registered account the names find - once a send an account (INSERT OR IGNORE over 0093's
 * index), its id the database's own random, its moment the database's own clock. RETURNING names the pieces it wrote
 * (a migration's copy leaves it off).
 * @param {{ handles: string, batch: string, item: string, subject: string, body: string }} o
 */
export function sendSql(
  { handles, batch, item, subject, body, record = null, count = 1, topUp = false },
  { returning = true } = {},
) {
  const names = postHandles(handles),
    b = postBatch(batch),
    words = postWords({ subject, body });
  const rec = record ?? postItem(item, count); // a frozen record (HOURS_FIRST_RECORD), or the item's name minted now
  // the balance given back with the embers, when asked - embers alone
  if (topUp && String(item).trim() !== 'embers') throw new Error('a balance top-up is for embers alone');
  return `${topUp ? `${topUpSql(handles, batch, count)}\n` : ''}INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)
SELECT lower(hex(randomblob(12))), p.id, ${sqlText(b)}, ${sqlText(POST_SENDER)}, ${sqlText(words.subject)}, ${sqlText(words.body)}, ${rec ? sqlText(rec) : 'NULL'}, CAST(strftime('%s', 'now') AS INTEGER)
FROM players p WHERE p.handle IS NOT NULL AND p.handle_lc IN (${inList(names)})${returning ? '\nRETURNING id, to_id' : ''};`;
}

/** HOURS-FIRST: the title's list, off the config (the first send's names are its own, frozen above - this is for the pin
 *  that every one of them holds the title). */
export function hoursFirstHandles(
  toml = readFileSync(new URL('../server-account/wrangler.toml', import.meta.url), 'utf8'),
) {
  const m = /^HOURS_FIRST_HANDLES = "([^"]*)"$/m.exec(toml);
  if (!m) throw new Error('server-account/wrangler.toml holds no HOURS_FIRST_HANDLES');
  return m[1];
}
/** HOURS-FIRST: the first send's statement, as migration 0094 holds it - its own names and record, frozen. */
export const hoursFirstSql = () => sendSql({ ...HOURS_FIRST, record: HOURS_FIRST_RECORD }, { returning: false });

/** TAMRIEL-POST: a send to EVERY registered account standing when it runs - a migration's alone (the workflow names its
 *  accounts, POST_RECIPIENTS_MAX at most); once a send an account, as sendSql's. */
export function everyoneSql({ batch, sender = POST_SENDER, subject, body, record = null, gift = null }) {
  const b = postBatch(batch),
    words = postWords({ subject, body });
  return `INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at${gift ? ', gift' : ''})
SELECT lower(hex(randomblob(12))), p.id, ${sqlText(b)}, ${sqlText(sender)}, ${sqlText(words.subject)}, ${sqlText(words.body)}, ${record ? sqlText(record) : 'NULL'}, CAST(strftime('%s', 'now') AS INTEGER)${gift ? `, ${sqlText(gift)}` : ''}
FROM players p WHERE p.handle IS NOT NULL;`;
}
/** TAMRIEL-POST: the update's letter, as migration 0188 holds it. */
export const tamrielPostSql = () => everyoneSql({ ...TAMRIEL_POST, record: TAMRIEL_POST_RECORD });
/** THANKS-POST: THE GIFT, as migration 0202 gives it to every registered account standing - its key on the account, its
 *  Aurum a ledger line (`gift`, once an account by the line's key), and the letter naming it. Each once, run again. */
export function thanksPostSql() {
  const g = THANKS_POST.gift,
    now = "CAST(strftime('%s', 'now') AS INTEGER)";
  return `UPDATE players SET gifts = trim(gifts || ' ' || ${sqlText(g)})
WHERE handle IS NOT NULL AND instr(' ' || gifts || ' ', ${sqlText(` ${g} `)}) = 0;
INSERT OR IGNORE INTO aurum_ledger (account, kind, ref, amount, day, at)
SELECT p.id, 'gift', ${sqlText(g)}, ${GIFTS[g].aurum}, ${now} / 86400, ${now}
FROM players p WHERE p.handle IS NOT NULL;
${everyoneSql(THANKS_POST)}`;
}

/** A gift and its letter: its key on each account, its Aurum a ledger line, and the letter naming it. To every
 *  registered account standing, or to the accounts `handles` names. Each write is keyed, so a second run adds nothing. */
export function giftPostSql({ batch, gift, sender, subject, body, handles = null }) {
  const g = giftOf(gift);
  if (!g) throw new Error(`not a gift: ${JSON.stringify(gift)}`);
  const b = postBatch(batch),
    words = postWords({ subject, body }),
    now = "CAST(strftime('%s', 'now') AS INTEGER)",
    who = `handle IS NOT NULL${handles ? ` AND handle_lc IN (${inList(postHandles(handles))})` : ''}`,
    pwho = who.replaceAll('handle', 'p.handle');
  return `UPDATE players SET gifts = trim(gifts || ' ' || ${sqlText(gift)})
WHERE ${who} AND instr(' ' || gifts || ' ', ${sqlText(` ${gift} `)}) = 0;
INSERT OR IGNORE INTO aurum_ledger (account, kind, ref, amount, day, at)
SELECT p.id, 'gift', ${sqlText(gift)}, ${g.aurum}, ${now} / 86400, ${now}
FROM players p WHERE ${pwho};
INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at, gift)
SELECT lower(hex(randomblob(12))), p.id, ${sqlText(b)}, ${sqlText(sender)}, ${sqlText(words.subject)}, ${sqlText(words.body)}, NULL, ${now}, ${sqlText(gift)}
FROM players p WHERE ${pwho};`;
}
/** The apology's statement: the gift to every registered account, then the one account's extra. */
export const maintenancePostSql = () => `${giftPostSql(MAINTENANCE_POST)}
${giftPostSql(MAINTENANCE_PLUS_POST)}`;
/** The server issues apology's statement: the gift to every registered account. */
export const outagePostSql = () => giftPostSql(OUTAGE_POST);
/** The attack apology's statement: the gift to every registered account. */
export const ddosPostSql = () => giftPostSql(DDOS_POST);

function main(argv) {
  if (argv[0] === '--names' && argv.length === 2)
    return void process.stdout.write(`${postHandles(argv[1]).join('\n')}\n`);
  if (argv[0] === '--look' && argv.length === 3) return void process.stdout.write(`${lookSql(argv[1], argv[2])}\n`);
  if (argv[0] === '--words' && argv.length === 3)
    return void process.stdout.write(`${JSON.stringify(postWords({ subject: argv[1], body: argv[2] }))}\n`); // AUDIT SERVER-POST: the dry run shows what will be sent
  if (argv[0] === '--sql' && argv.length === 6)
    return void process.stdout.write(
      `${sendSql({ handles: argv[1], batch: argv[2], item: argv[3], subject: argv[4], body: argv[5] })}\n`,
    );
  // with a count, and whether the embers' balance is given back too ('true' alone means yes)
  if (argv[0] === '--sql' && argv.length === 8)
    return void process.stdout.write(
      `${sendSql({ handles: argv[1], batch: argv[2], item: argv[3], subject: argv[4], body: argv[5], count: argv[6], topUp: argv[7] === 'true' })}\n`,
    );
  if (argv[0] === '--migration' && argv[1] === 'hours-first' && argv.length === 2)
    return void process.stdout.write(`${hoursFirstSql()}\n`);
  if (argv[0] === '--migration' && argv[1] === 'tamriel' && argv.length === 2)
    return void process.stdout.write(`${tamrielPostSql()}\n`);
  if (argv[0] === '--migration' && argv[1] === 'thanks' && argv.length === 2)
    return void process.stdout.write(`${thanksPostSql()}\n`);
  if (argv[0] === '--migration' && argv[1] === 'maintenance' && argv.length === 2)
    return void process.stdout.write(`${maintenancePostSql()}\n`);
  if (argv[0] === '--migration' && argv[1] === 'outage' && argv.length === 2)
    return void process.stdout.write(`${outagePostSql()}\n`);
  if (argv[0] === '--migration' && argv[1] === 'ddos' && argv.length === 2)
    return void process.stdout.write(`${ddosPostSql()}\n`);
  throw new Error(
    'usage: node tools/sendServerPost.mjs --names <handles> | --look <handles> <batch> | --words <subject> <message> | --sql <handles> <batch> <item> <subject> <message> [<count> <top-up true|false>] | --migration hours-first|tamriel|thanks|maintenance|outage|ddos',
  );
}

if (isMain(import.meta.url)) {
  try {
    main(process.argv.slice(2));
  } catch (e) {
    console.error(e.message);
    process.exit(1);
  }
}
