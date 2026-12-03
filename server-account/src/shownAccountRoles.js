// @ts-check
// The account service's name lists and its Discord and Patreon settings, in the words the staff page's Settings tab
// shows beside each read-only row. The page cannot change them, so each says what it controls and what an empty one
// leaves.
import { choiceOf, textOf, secretOf } from './settingShapes.js';

/** @typedef {import('./settingShapes.js').ShownSetting} ShownSetting */

/** What every name list takes: an account's own name, which a character's name never matches. */
const ACCOUNT_NAMES = "account names separated by commas. Capitals do not matter, and a character's name never matches.";

/**
 * A name list that gives only what a player wears: a title, and with some a glyph or an aura. It gives the same where
 * Discord is the only way in, since nothing it gives lets a player do more (titles.js tierList).
 * @param {string} name @param {string} gives what a name on it holds @param {string} unset what an empty one leaves
 * @returns {ShownSetting}
 */
const wornNameList = (name, gives, unset) => ({
  name,
  servers: ['accounts'],
  ...textOf(ACCOUNT_NAMES),
  words: `${gives} Where Discord is the only way in, it gives the same.`,
  unset,
});

/**
 * A name list that gives a power. Where Discord is the only way in it gives nothing (titles.js powerList): a new
 * account there takes its name from Discord, so a power comes from a Discord role instead.
 * @param {string} name @param {string} gives what a name on it holds @param {string} unset what an empty one leaves
 * @returns {ShownSetting}
 */
const powerNameList = (name, gives, unset) => ({
  name,
  servers: ['accounts'],
  ...textOf(ACCOUNT_NAMES),
  words: `${gives} Where Discord is the only way in, it gives nothing.`,
  unset,
});

/**
 * A list made for one player's own title: the title, its glyph and, for most, an aura (titles.js TIER_AURA).
 * @param {string} name @param {string} title the title's name as players read it @param {string} [aura] the aura's name
 */
const ownTitleList = (name, title, aura) =>
  wornNameList(
    name,
    aura ? `The ${title} title, its glyph and its aura, ${aura}.` : `The ${title} title and its glyph.`,
    'Nobody holds it by name.',
  );

/**
 * A Patreon tier's list. It names holders beside the linked patrons whose tier PATREON_TIERS maps to the same title.
 * @param {string} name @param {string} title the title's name as players read it
 */
const patreonTierList = (name, title) =>
  wornNameList(
    name,
    `The ${title} title and glyph, by name. A linked patron whose tier PATREON_TIERS maps to ${title} holds it unlisted.`,
    'Nobody holds it by name. Patrons still hold it by their pledge.',
  );

/** The account service's name lists, Discord and Patreon settings, in order. @type {readonly ShownSetting[]} */
export const ACCOUNT_ROLES_SHOWN = Object.freeze([
  powerNameList(
    'OWNER_HANDLES',
    "The staff page's owners. An owner who is also staff sees the team, invites a member to add a sign-in key, and cuts one off.",
    'Nobody is an owner, so nobody invites or cuts off staff.',
  ),
  {
    name: 'OWNER_KEYS',
    servers: ['accounts'],
    ...textOf('account:key pairs separated by commas. Each key is public, not a secret.'),
    words: "The public half of each owner's staff extension key, so an owner can sign in before anyone invites them. It works only while that account is an owner. Where Discord is the only way in, it opens nothing.",
    unset: "No key comes from here. Staff extensions sign in only with keys an owner's invite added.",
  },
  powerNameList(
    'DEVELOPER_HANDLES',
    "Admins: the Developer title, glyph and Seraph Wings, nearly every cosmetic, the staff commands, moderation and the staff page's Admin role. They also build in the POI editor.",
    'Nobody is an Admin by name.',
  ),
  powerNameList(
    'BUILDER_HANDLES',
    'Builders in the POI editor: they import models, place POIs, and save and submit drafts. Listed developers and approvers build already.',
    'Only listed developers and approvers build.',
  ),
  powerNameList(
    'APPROVER_HANDLES',
    'Approvers in the POI editor: they decide which submitted change goes live, and nothing reaches players before they do. An approver also builds.',
    'Nobody approves, so no submitted change goes live.',
  ),
  powerNameList(
    'REPORT_READER_HANDLES',
    'Who reads the private reports players send of exploits, bugs and security holes. Nobody else sees them, not even a moderator or developer.',
    'Reports wait unread until a name is added.',
  ),
  powerNameList(
    'MODERATOR_HANDLES',
    'Moderators: the Moderator title and blue shield. They mute, ban and act on reported cases, in the game and on the staff page.',
    'Nobody is a moderator by name. Developers still moderate.',
  ),
  powerNameList(
    'CLAUDE_ORDER_HANDLES',
    "Staff who accept or dismiss Claude's suggestions. They may also add a key that sends signed orders from outside the staff page.",
    "Nobody decides Claude's suggestions, and no signed order runs.",
  ),
  powerNameList(
    'DUNGEON_MASTER_HANDLES',
    'The Dungeon Master title and glyph, the orange /dm chat line, and the staff commands to teleport, fly, heal and take no damage.',
    'Nobody is a Dungeon Master by name.',
  ),
  powerNameList(
    'SHADOW_FANG_HANDLES',
    'The Shadow Fang title, glyph and aura, the Holo Shadow Cloak. Holders also moderate, and use the staff commands, including pulling a player to them.',
    'Nobody holds Shadow Fang by name.',
  ),
  wornNameList(
    'FOUNDER_HANDLES',
    'The Founder title, for a player who first played by 24 September 2026 where no record shows it. Founders by date hold it unlisted.',
    'Nobody holds it by name. Founders by date still do.',
  ),
  wornNameList(
    'HOURS_FIRST_HANDLES',
    "The Hour's First title and its aura, The First Hour, for the first group to break an Abyss Dungeon.",
    'Nobody holds it by name.',
  ),
  wornNameList(
    'EG_FIRST_HANDLES',
    'The First of the Spire title and its aura, Firstlight, for the first company to take Redoubt 10 of the Elite Breach.',
    'Nobody holds it by name.',
  ),
  wornNameList(
    'FIRST_WYRM_RIDER_HANDLES',
    'The First Wyrm Rider title. While the list names anyone, only the names on it hold the title.',
    "The account with the earliest brass dragon tame holds it. A developer's tame never counts.",
  ),
  patreonTierList('DISCIPLE_HANDLES', 'Disciple'),
  patreonTierList('APOSTLE_HANDLES', 'Apostle'),
  patreonTierList('HIEROPHANT_HANDLES', 'Hierophant'),
  ownTitleList('PENITENT_HANDLES', 'Penitent'),
  patreonTierList('HERALD_HANDLES', 'Herald'),
  ownTitleList('AEGIS_HANDLES', 'Aegis of Oblivion', 'the Oblivion Ward'),
  ownTitleList('PRIMARCH_HANDLES', 'Primarch', 'the Golden Radiance'),
  ownTitleList('CRYSTAL_FIST_HANDLES', 'Crystal Fist', 'the Crystal Resonance'),
  ownTitleList('WIKIMAID_HANDLES', 'WikiMaid', 'the Lilac Warren'),
  ownTitleList('NIRNROOT_SAGE_HANDLES', 'Nirnroot Sage', "Sage's Smoke"),
  ownTitleList('COLDHARBOUR_HANDLES', 'Blood of Coldharbour', 'the Vampiric Haze'),
  ownTitleList('WORLD_TURTLE_HANDLES', 'World Turtle', 'the Worldshell'),
  {
    name: 'DISCORD_ADMIN_ROLES',
    servers: ['accounts'],
    ...textOf('Discord role ids separated by commas.'),
    words: 'Where Discord is the only way in, a player holding one of these roles is an Admin, in the game and on the staff page. A role taken away in Discord ends it within 15 minutes.',
    unset: 'No Discord role makes an Admin.',
  },
  {
    name: 'DISCORD_BOT_TOKEN',
    servers: ['accounts'],
    ...secretOf(),
    words: "The Discord bot's token, which posts and updates the moderators' cards in DISCORD_MOD_CHANNEL. Discord issues it, and the repository's secrets keep a copy for the deploy.",
    unset: 'The bot posts no cards. Cases still gather, and a guild logo waits for review until the bot can post.',
  },
  {
    name: 'DISCORD_CLIENT_ID',
    servers: ['accounts'],
    ...textOf('a Discord application id.'),
    words: 'The Discord application players sign in through. It is read only while DISCORD_LOGIN is on or only.',
    unset: 'Discord sign-in signs nobody in. Where Discord is the only way in, nobody gets in at all.',
  },
  {
    name: 'DISCORD_CLIENT_SECRET',
    servers: ['accounts'],
    ...secretOf(),
    words: "The Discord application's secret, sent to Discord at each sign-in and each renewal of a player's role. Discord holds it, and the repository's secrets keep a copy for the box.",
    unset: 'No secret is sent. Sign-in then works only if the Discord application needs none.',
  },
  {
    name: 'DISCORD_INVITE_URL',
    servers: ['accounts'],
    ...textOf('an https address. Anything else counts as none.'),
    words: "The Discord server's invite. The site's, the legal pages' and the launcher's Discord links all lead to it. A frozen player's Staff tab shows it too.",
    unset: 'Those links answer that there is no invite, and the Staff tab shows none.',
  },
  {
    name: 'DISCORD_LOGIN_ANY_MEMBER',
    servers: ['accounts'],
    ...choiceOf([
      ['on', "Where Discord is the only way in, any member of the server gets in, and no role is needed. A member still in the server's screening is refused."],
      ['off', 'The roles in DISCORD_LOGIN_ROLES decide who gets in.'],
    ]),
    words: 'Where Discord is the only way in: whether any member of the Discord server gets in, or only a holder of its roles.',
    unset: 'The same as off.',
  },
  {
    name: 'DISCORD_LOGIN_FRESH_S',
    servers: ['accounts'],
    ...textOf('a whole number of seconds from 1, such as 86400. Anything else counts as a day.', [
      ['86400', 'Discord is asked again once a day.'],
      ['3600', 'Discord is asked again each hour.'],
    ]),
    words: "How long Discord's word on a player's role stands before the service asks Discord again. An Admin or moderator is asked at least every 15 minutes. Beside the password, a word not renewed takes back only the role's powers.",
    unset: 'A day.',
  },
  {
    name: 'DISCORD_LOGIN_GUILD',
    servers: ['accounts'],
    ...textOf('a Discord server id.'),
    words: "The Discord server whose roles give staff powers and The Prototype. Where Discord is the only way in, its roles also decide who gets in.",
    unset: 'Where Discord is the only way in, nobody gets in. Under DISCORD_LOGIN on, Discord signs players in, and no role gives a power.',
  },
  {
    name: 'DISCORD_LOGIN_PAGE',
    servers: ['accounts'],
    ...textOf('an https address.'),
    words: "The game's own return page. After Discord, the player's browser comes back to it with a one-time pass, and the page collects the sign-in.",
    unset: "A Discord sign-in cannot start from a web page. The desktop app's own sign-in still works.",
  },
  {
    name: 'DISCORD_LOGIN_REDIRECT',
    servers: ['accounts'],
    ...textOf('an https address.'),
    words: "Where Discord sends a player back to: this service's own Discord door. The Discord application must list the same address among its redirects.",
    unset: 'Discord sign-in signs nobody in. Where Discord is the only way in, nobody gets in at all.',
  },
  {
    name: 'DISCORD_LOGIN_ROLES',
    servers: ['accounts'],
    ...textOf('Discord role ids separated by commas.'),
    words: 'Where Discord is the only way in, a player must hold one of these roles in the server to get in. A role taken away ends their way in when Discord is next asked.',
    unset: 'Where Discord is the only way in, nobody gets in, unless DISCORD_LOGIN_ANY_MEMBER is on. Under DISCORD_LOGIN on, it is not read.',
  },
  {
    name: 'DISCORD_MODERATORS',
    servers: ['accounts'],
    ...textOf('Discord user id:account name pairs, separated by commas.'),
    words: "Who may press the moderators' card buttons and use /mod in Discord. Each press acts as the paired account, and only while it may moderate in the game.",
    unset: "No press or /mod is taken. Discord answers that only the game's moderators can act.",
  },
  {
    name: 'DISCORD_MOD_CHANNEL',
    servers: ['accounts'],
    ...textOf('a Discord channel id.'),
    words: 'The private Discord channel the bot posts each moderation case and each guild logo review to, as a card with buttons.',
    unset: 'The bot posts no cards. Cases still gather, and a guild logo waits for review until the bot can post.',
  },
  {
    name: 'DISCORD_PUBLIC_KEY',
    servers: ['accounts'],
    ...textOf("the Discord application's public key: 64 hexadecimal characters. It is not a secret."),
    words: 'The key every button press and /mod from Discord is checked against before the service reads it.',
    unset: 'Every button press and /mod from Discord is refused.',
  },
  {
    name: 'DISCORD_STAFF_ROLES',
    servers: ['accounts'],
    ...textOf('position:role id pairs separated by commas. The positions are manager, developer, moderator and events.', [
      ['manager:<role id>', 'Metrics, Events, Reports, Settlements and the whole Characters tab.'],
      ['developer:<role id>', 'The same as manager.'],
      ['moderator:<role id>', 'Metrics, reading the Characters tab, and mute, ban, freeze, rename and sign out.'],
      ['events:<role id>', 'Metrics, Events, reading the Characters tab, and sign out.'],
    ]),
    words: "Where Discord is the only way in, the Discord role holding each staff page position. A member holding one signs in on the staff site and sees only that position's parts. No position gives a power in the game.",
    unset: 'Nobody holds a position. Only Admins sign in on the staff site through Discord.',
  },
  {
    name: 'DISCORD_TESTER_ROLES',
    servers: ['accounts'],
    ...textOf('Discord role ids separated by commas.'),
    words: 'Where Discord is the only way in, a player holding one of these roles holds the title The Prototype. A role taken away in Discord ends it within a day.',
    unset: 'No Discord role gives The Prototype.',
  },
  {
    name: 'STAFF_DISCORD_PAGE',
    servers: ['accounts'],
    ...textOf('an https address, not the same as DISCORD_LOGIN_PAGE.'),
    words: "The staff site's own page. Its Discord sign-in comes back here and opens the staff site alone. It acts only where Discord is the only way in.",
    unset: "The staff site's Discord sign-in is off.",
  },
  {
    name: 'PATREON_CAMPAIGN_ID',
    servers: ['accounts'],
    ...textOf('a Patreon campaign id, digits only.'),
    words: "The Patreon campaign whose members a link reads. Set, a link reads only that campaign's membership and pays only its lifetime total as Aurum.",
    unset: 'A link reads the first membership Patreon names. It pays that total as Aurum only if Patreon granted just the one permission the link asks for. Otherwise the webhook pays it at the next charge.',
  },
  {
    name: 'PATREON_CLIENT_ID',
    servers: ['accounts'],
    ...textOf('a Patreon API client id. It is not a secret.'),
    words: 'The Patreon API client a player links their Patreon through, from the account card. Linking also needs PATREON_CLIENT_SECRET.',
    unset: 'The account card offers no Patreon link. Patrons linked before keep their titles.',
  },
  {
    name: 'PATREON_CLIENT_SECRET',
    servers: ['accounts'],
    ...secretOf(),
    words: "The Patreon API client's secret. It trades a link's code with Patreon and protects each link under way, so a change ends those links. Patreon holds it, and the repository's secrets keep a copy for the deploy.",
    unset: 'Linking is off: the account card offers no Patreon link. Patrons linked before keep their titles.',
  },
  {
    name: 'PATREON_TIERS',
    servers: ['accounts'],
    ...textOf('tier id:title pairs separated by commas. The titles are disciple, apostle, herald and hierophant.'),
    words: "Which Patreon tier gives which title and glyph to a linked patron. A tier's id is the number in its Join link. A tier not listed gives nothing. A title lasts while the pledge is paid.",
    unset: 'No pledge gives a title. The name lists still do.',
  },
  {
    name: 'PATREON_WEBHOOK_SECRET',
    servers: ['accounts'],
    ...secretOf(),
    words: "The secret Patreon signs each member event with, such as a new, changed or ended pledge. Patreon's webhook holds it, and the repository's secrets keep a copy for the deploy.",
    unset: "Every event is refused. A linked patron's changed or ended pledge goes unseen, and no Aurum follows a charge.",
  },
]);
