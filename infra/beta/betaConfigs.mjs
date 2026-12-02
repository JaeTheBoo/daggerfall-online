// The beta's own wrangler configs, made from the live ones: the beta's addresses, and every staff, Discord and Patreon
// list blank but the title lists, so no live name is staff on the beta. Run from the repository's root. It always
// writes the account service's, which takes only grants signed for the beta; `--relay <identity public key>` writes
// the relay's too, which believes tokens signed by that key. `--tide` writes no config: it prints the realm's Season
// and seats settings for the game server's file.
// The relay leaves the dungeons' foes to the game server only under GS_FOES=1, as the server runs them only then. The
// game server counts a seat's skill uses only in the rooms it serves, so a run whose relay and game server disagree on
// that stops before it deploys (servedRoomsWrong).
import { readFileSync, writeFileSync } from 'node:fs';
import { isMain } from '../../tools/lib/isMain.mjs';
import { HOME_DOOR_MODES } from '../../src/net/realm/vaultWire.js';

const blank = (s, re) => s.replace(re, (_, name) => `${name} = ""`);
const toBeta = (s) =>
  s
    .replaceAll('https://daggerfall-accounts.mackcothran.workers.dev', 'https://beta-accounts.daggerfalljs.dev')
    .replaceAll('https://daggerfall-online.mackcothran.workers.dev', 'https://beta-relay.daggerfalljs.dev');
const live = (s) => s.split('\n').filter((l) => !/^\s*#/.test(l) && l.includes('workers.dev')).length;
/** The boss fights' body count with enforce on, at the first line (net/bossBody.js BODY_DEFAULT). */
const BETA_BOSS_BODY = '{"enforce":true,"body":{"depth":1,"perS":0.05},"hull":{"depth":0.15,"perS":0.012}}';
/** The beta's game server, as a page joins it. */
export const BETA_GS = 'wss://beta-gs.daggerfalljs.dev';
/** The realm settings the judge's Tide reads (game-server/src/judgePlaces.js), which the account service's config holds. */
export const TIDE_VARS = Object.freeze(['SEASON_ZERO_WEEK', 'SEATS_OPEN']);

/**
 * Those settings out of the account service's config, as `NAME=value` lines for the game server's file. A name the
 * config does not set is left out, so the judge reads it as the service does. @param {string} toml
 */
export function tideEnv(toml) {
  return TIDE_VARS.flatMap((name) => {
    const m = new RegExp(`^${name} = "([^"\\n]*)"\\r?$`, 'm').exec(toml);
    return m ? [`${name}=${m[1]}`] : [];
  });
}

/**
 * The beta's sign-in through Discord (server-account/src/discordLogin.js): the Discord application, the server, and
 * the roles that get in. None of these is a secret, and a public application has none. While no application is
 * named here, the beta signs in as it did. The application keeps a secret, which the account service reads as
 * DISCORD_CLIENT_SECRET from its secrets file, and must list BETA_DISCORD_REDIRECT among its redirects.
 */
export const BETA_DISCORD = Object.freeze({
  clientId: '1575983851778342912',
  guild: '1345035007164678226',
  // The roles whose holders are the game's admins on the beta (titles.js discordAdmin): Project Lead and Lead
  // Developer. Aedra still gets in, as a player with no admin powers.
  admins: Object.freeze(['1565712600707375134', '1567392274487189655']),
  // The staff page's positions and the role that holds each (server-account/src/staffAccess.js): each opens only the
  // parts of the staff page src/net/staffGrants.js names for it, and no power in the game.
  staff: Object.freeze({
    manager: '1571995731068190811',
    moderator: '1351551224893276281',
    events: '1568469240808349856',
    developer: '1566699142665732226',
  }),
  // Project Lead, Lead Developer, Aedra, Moderator, QA tester, Manager, Event Team and Developer, then the Patreon
  // tiers: Immortal, Hierophant, Herald, Disciple, Supporter
  roles: Object.freeze([
    '1565712600707375134',
    '1567392274487189655',
    '1347304895283200081',
    '1351551224893276281',
    '1567308118713565245',
    '1571995731068190811',
    '1568469240808349856',
    '1566699142665732226',
    '1556112775644717066',
    '1554271758117249104',
    '1555058727873290321',
    '1552674267077025864',
    '1553793296193822740',
  ]),
});
/** Where Discord sends a player back: the beta account service's own door. */
export const BETA_DISCORD_REDIRECT = 'https://beta-accounts.daggerfalljs.dev/v1/auth/discord/callback';
/** Where the account service then sends the browser on: the game's return page, which collects the sign-in. */
export const BETA_DISCORD_PAGE = 'https://beta.daggerfalljs.dev/discord/';
/** The staff site's page, on its own host so no script of the game's pages runs beside it: its Discord sign-in
 *  comes back here (server-account/src/staffDiscordDoor.js). */
export const BETA_STAFF_PAGE = 'https://staff.beta.daggerfalljs.dev/';

/** The most developers the beta names for itself. */
export const BETA_DEVELOPERS_MAX = 4;
/**
 * The beta's own developers, from the stack's BETA_DEVELOPERS: handles as the beta's accounts hold them, in lower
 * case, comma-separated, or `none`. No live name is staff on the beta, so it names its own, on the owner's word.
 * Throws for a word that is no such list, so a mistyped one starts nothing.
 * @param {unknown} word @returns {string[]}
 */
export function betaDevelopersOf(word) {
  const said = String(word ?? '').trim();
  if (!said || said === 'none') return [];
  const names = said.split(',');
  const ok = names.length <= BETA_DEVELOPERS_MAX && new Set(names).size === names.length && names.every((n) => /^[a-z][a-z0-9_.-]{2,23}$/.test(n));
  if (!ok) throw new Error(`BETA_DEVELOPERS is up to ${BETA_DEVELOPERS_MAX} handles in lower case, comma-separated, or none`);
  return names;
}

/**
 * The name lists the beta keeps from live: each gives its players a title, a glyph or an aura, and nothing they may do.
 * The beta holds live's players, so they wear what they wear on live. Every other name list stays blank, the Dungeon
 * Master's and the Shadow Fang's too, since their glyphs carry powers (/dm, a quiet teleport, a pull). A list added
 * later is blank until it is named here.
 */
export const BETA_TITLE_LISTS = Object.freeze([
  'FOUNDER_HANDLES',
  'HOURS_FIRST_HANDLES',
  'EG_FIRST_HANDLES',
  'FIRST_WYRM_RIDER_HANDLES',
  'DISCIPLE_HANDLES',
  'APOSTLE_HANDLES',
  'HERALD_HANDLES',
  'HIEROPHANT_HANDLES',
  'PENITENT_HANDLES',
  'AEGIS_HANDLES',
  'PRIMARCH_HANDLES',
  'CRYSTAL_FIST_HANDLES',
  'WIKIMAID_HANDLES',
  'NIRNROOT_SAGE_HANDLES',
  'COLDHARBOUR_HANDLES',
  'WORLD_TURTLE_HANDLES',
]);

/**
 * The beta account service's config from the live one's text: the beta's addresses, every staff, Discord and Patreon
 * list blank but the title lists (BETA_TITLE_LISTS), the beta's audience for the game server's grants (src/net/gsGrantLaw.js), so a batch signed for the
 * beta opens nowhere else, and the homes' door (HOME_DOOR, src/net/realm/vaultWire.js HOME_DOOR_MODES).
 * With a Discord application named, Discord is the beta's only way in (betaDiscordVars). `developers` are the beta's
 * own (betaDevelopersOf): the one staff list the beta holds, and none of its names is the live service's word.
 * `ownMode` is the relay's own `OWN_MODE`, so the service reads the skills' mode the homes read (renownServed.js).
 * `eventKills` is the relay's own `EVENT_KILLS`: at `server` the service pays a Maul only on the relay's proof.
 * @param {string} toml @param {{ door?: string, developers?: string[], signIn?: string, ownMode?: string, eventKills?: string }} [opts]
 */
export function betaAccountToml(toml, { door = 'refuse', developers = [], signIn = 'only', ownMode = 'page', eventKills = 'page' } = {}) {
  if (!HOME_DOOR_MODES.includes(door)) throw new Error(`HOME_DOOR is ${HOME_DOOR_MODES.join(' or ')}, not ${door}`);
  if (!BETA_SIGN_IN_MODES.includes(signIn)) throw new Error(`DISCORD_LOGIN is ${BETA_SIGN_IN_MODES.join(' or ')}, not ${signIn}`);
  if (!OWN_MODE_TEXT.test(ownMode)) throw new Error(`OWN_MODE is words of a-z, 0-9 and : , _ . -, not ${ownMode}`);
  if (!EVENT_KILLS_MODES.includes(eventKills)) throw new Error(`EVENT_KILLS is ${EVENT_KILLS_MODES.join(', ')}, not ${eventKills}`);
  let a = toBeta(toml);
  a = a.replace(/^([A-Z_0-9]*(?:HANDLES|OWNER_KEYS)) = ".*"$/gm, (line, name) => (BETA_TITLE_LISTS.includes(name) ? line : `${name} = ""`));
  // The server's invite stays (DISCORD_INVITE_URL): it grants nothing, and the page's /discord link asks for it.
  a = blank(a, /^(DISCORD_(?:MOD_CHANNEL|PUBLIC_KEY|MODERATORS)) = ".*"$/gm);
  a = blank(a, /^(PATREON_(?:CLIENT_ID|TIERS|CAMPAIGN_ID)) = ".*"$/gm);
  if (developers.length) {
    if (!/^DEVELOPER_HANDLES = ""$/m.test(a)) throw new Error('the account config has no DEVELOPER_HANDLES line to name the beta\'s developers on');
    a = a.replace(/^DEVELOPER_HANDLES = ""$/m, `DEVELOPER_HANDLES = "${developers.join(',')}"`);
  }
  return a.replace(/^\[vars\]$/m, ['[vars]', 'GS_GRANT_AUDIENCE = "beta"', `HOME_DOOR = "${door}"`, `OWN_MODE = "${ownMode}"`, `EVENT_KILLS = "${eventKills}"`, ...betaDiscordVars(BETA_DISCORD, signIn)].join('\n'));
}
/** An own mode's text, as the deploy's settings allow it (deploy-beta.sh): the service reads it as the homes do. */
const OWN_MODE_TEXT = /^[a-z0-9:,_.-]{1,96}$/;
/** The world events' kill modes, as the relay reads them (src/net/eventKillLaw.js eventKillsModeOf). */
const EVENT_KILLS_MODES = ['page', 'log', 'server'];

/** How the beta's players sign in: `only`, Discord is the one way in; `on`, a guest may sign in beside it. `on`
 *  is for the hours of a load test, whose bots are guests, and a stack run that does not name it is `only` again. */
export const BETA_SIGN_IN_MODES = Object.freeze(['only', 'on']);

/**
 * The config lines that make Discord the beta's way in, the only one unless `mode` is `on`, or none while no
 * application is named. `staff` names each staff page position's role (DISCORD_STAFF_ROLES, `position:role` pairs).
 * @param {{ clientId: string, guild: string, roles: readonly string[], admins?: readonly string[], staff?: Readonly<Record<string, string>> }} [discord] @param {string} [mode]
 */
export function betaDiscordVars(discord = BETA_DISCORD, mode = 'only') {
  if (!discord.clientId) return [];
  const staffPairs = Object.entries(discord.staff ?? {}).map(([position, role]) => `${position}:${role}`);
  return [`DISCORD_LOGIN = "${mode}"`, `DISCORD_CLIENT_ID = "${discord.clientId}"`, `DISCORD_LOGIN_GUILD = "${discord.guild}"`, `DISCORD_LOGIN_ROLES = "${discord.roles.join(',')}"`, `DISCORD_LOGIN_REDIRECT = "${BETA_DISCORD_REDIRECT}"`, `DISCORD_LOGIN_PAGE = "${BETA_DISCORD_PAGE}"`,
    `STAFF_DISCORD_PAGE = "${BETA_STAFF_PAGE}"`,
    ...(discord.admins?.length ? [`DISCORD_ADMIN_ROLES = "${discord.admins.join(',')}"`] : []),
    ...(staffPairs.length ? [`DISCORD_STAFF_ROLES = "${staffPairs.join(',')}"`] : [])];
}

/**
 * The beta relay's config from the live one's text. `pub` is the identity public key it believes; `gsFoes` says the
 * beta's game server runs the dungeons' foes, so the relay hosts no layout foe on a client (server/src/gsDungeons.js).
 * @param {string} toml @param {string} pub @param {{ gsFoes?: boolean }} [opts]
 */
export function betaRelayToml(toml, pub, { gsFoes = true } = {}) {
  let r = toBeta(toml);
  r = blank(r, /^([A-Z_]*_DISCORD_(?:ROLE|THREAD)) = ".*"$/gm);
  r = r.replace(/^IDENTITY_PUBLIC_KEY = ".*"$/m, `IDENTITY_PUBLIC_KEY = "${pub}"`);
  // The beta counts bodies: a boss's blow the relay lands is a fall there (the live line stays the hub's to set).
  r = r.replace(/^BOSS_BODY = ".*"$/m, `BOSS_BODY = ${JSON.stringify(BETA_BOSS_BODY)}`);
  if (gsFoes) r = r.replace(/^\[vars\]$/m, `[vars]\nGAME_SERVER_FOES = "${BETA_GS}"`);
  return r;
}

/**
 * What is wrong with the served rooms in the relay's config `relayToml`, read beside the live one's: the game server's
 * counts of a seat's uses (game-server/src/seatEvents.js) stand on the relay sending it the dungeons, so
 * GAME_SERVER_FOES names the beta's game server exactly when it runs the foes (`gsFoes`), and the live relay names
 * none. Empty when nothing is.
 * @param {string} relayToml @param {string} liveToml @param {{ gsFoes: boolean }} opts
 */
export function servedRoomsWrong(relayToml, liveToml, { gsFoes }) {
  const wrong = [];
  const named = /^GAME_SERVER_FOES = "([^"]*)"/m.exec(relayToml)?.[1] ?? null;
  if (gsFoes && named !== BETA_GS) wrong.push(`GS_FOES=1, but the relay sends the dungeons to ${named ?? 'no game server'}`);
  if (!gsFoes && named) wrong.push(`GS_FOES is not 1, but the relay sends the dungeons to ${named}`);
  if (/^GAME_SERVER_FOES\s*=/m.test(liveToml)) wrong.push('the live relay sends the dungeons to a game server');
  return wrong;
}

if (isMain(import.meta.url) && process.argv.includes('--tide')) {
  const lines = tideEnv(readFileSync('server-account/wrangler.toml', 'utf8'));
  process.stdout.write(lines.map((l) => `${l}\n`).join(''));
} else if (isMain(import.meta.url)) {
  const door = process.env.HOME_DOOR || 'refuse';
  const developers = betaDevelopersOf(process.env.BETA_DEVELOPERS);
  const signIn = process.env.DISCORD_LOGIN || 'only';
  const ownMode = process.env.OWN_MODE || 'page';
  const eventKills = process.env.EVENT_KILLS || 'page';
  const a = betaAccountToml(readFileSync('server-account/wrangler.toml', 'utf8'), { door, developers, signIn, ownMode, eventKills });
  writeFileSync('server-account/wrangler.beta.toml', a);
  console.log(`-- the homes' door: ${door}; own mode: ${ownMode}; event kills: ${eventKills}`);
  const way = signIn === 'only' ? 'Discord only' : 'Discord, AND ANY GUEST beside it (a load test\'s setting: run the stack again without it)';
  console.log(`-- sign-in: ${BETA_DISCORD.clientId ? `${way}, ${BETA_DISCORD.roles.length} roles get in` : 'as before, no Discord application named'}`);
  const staff = a.match(/^(?:OWNER_HANDLES|OWNER_KEYS|MODERATOR_HANDLES|DEVELOPER_HANDLES|APPROVER_HANDLES|REPORT_READER_HANDLES|CLAUDE_ORDER_HANDLES|DISCORD_MODERATORS) = (?!""$).*$/gm);
  let left = live(a);

  const at = process.argv.indexOf('--relay');
  if (at > 0) {
    const pub = process.argv[at + 1];
    if (!pub) throw new Error('--relay takes the identity public key');
    const gsFoes = process.env.GS_FOES === '1';
    const liveToml = readFileSync('server/wrangler.toml', 'utf8');
    const r = betaRelayToml(liveToml, pub, { gsFoes });
    const wrong = servedRoomsWrong(r, liveToml, { gsFoes });
    if (wrong.length) throw new Error(`the served rooms: ${wrong.join('; ')}`);
    writeFileSync('server/wrangler.beta.toml', r);
    console.log(`-- the dungeons' foes: ${gsFoes ? 'the game server runs them and counts its seats' : 'the clients run them'}`);
    left += live(r);
  }
  console.log(`-- live addresses left in beta configs: ${left}`);
  // the beta's own developers are one of those lines; any other is a live name left in
  console.log(`-- staff handles left: ${(staff?.length ?? 0) - (developers.length ? 1 : 0)}; the beta's own developers: ${developers.length}`);
}
