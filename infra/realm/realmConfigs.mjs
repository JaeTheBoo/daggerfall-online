// A realm's own wrangler configs (REALM, beta or live: realms.mjs), made from Cloudflare's with the realm's addresses.
// Live keeps every other setting Cloudflare's config holds. The beta blanks every staff list but the title lists, and
// the Discord bot's and Patreon's settings, so no live name is staff there and it never speaks in live's server. Run
// from the repository's root. It always writes the account service's, which takes only grants signed for its realm;
// `--relay <identity public key>` writes the relay's too, which believes tokens signed by that key. `--tide` writes no
// config: it prints the realm's Season and seats settings for the game server's file.
// The relay leaves the dungeons' foes to the game server only under GS_FOES=1, as the server runs them only then. The
// game server counts a seat's skill uses only in the rooms it serves, so a run whose relay and game server disagree on
// that stops before it deploys (servedRoomsWrong).
import { readFileSync, writeFileSync } from 'node:fs';
import { isMain } from '../../tools/lib/isMain.mjs';
import { HOME_DOOR_MODES } from '../../src/net/realm/vaultWire.js';
import { DEFAULT_REALM, REALM_HOSTS, realmOf } from './realms.mjs';

/** Every setting the pattern matches, its value emptied. @param {string} toml @param {RegExp} pattern */
const blank = (toml, pattern) => toml.replace(pattern, (_, name) => `${name} = ""`);
/**
 * A config's addresses, which name live's account service and relay, put to the realm's own.
 * @param {string} toml the config's text
 * @param {keyof typeof REALM_HOSTS} realm the realm whose hosts it takes
 * @returns {string} the text with each of live's two hosts replaced by the realm's
 */
const toRealm = (toml, realm) =>
  toml
    .replaceAll(`https://${REALM_HOSTS.live.accounts}`, `https://${REALM_HOSTS[realm].accounts}`)
    .replaceAll(`https://${REALM_HOSTS.live.relay}`, `https://${REALM_HOSTS[realm].relay}`);
/** The lines of a config, comments aside, that still name a Cloudflare address. @param {string} toml */
const cloudflareAddressCount = (toml) => toml.split('\n').filter((line) => !/^\s*#/.test(line) && line.includes('workers.dev')).length;
/** The beta's boss fights' body count, enforce on at the first line (net/bossBody.js BODY_DEFAULT). */
const BETA_BOSS_BODY = '{"enforce":true,"body":{"depth":1,"perS":0.05},"hull":{"depth":0.15,"perS":0.012}}';
/** A realm's game server, as a page joins it. @param {keyof typeof REALM_HOSTS} realm */
export const gameServerUrlOf = (realm) => `wss://${REALM_HOSTS[realmOf(realm)].gameServer}`;
/** The beta's game server, as a page joins it. */
export const BETA_GS = gameServerUrlOf('beta');
/** The realm settings the judge's Tide reads (game-server/src/judgePlaces.js), which the account service's config holds. */
export const TIDE_VARS = Object.freeze(['SEASON_ZERO_WEEK', 'SEATS_OPEN']);

/**
 * Those settings out of the account service's config, as `NAME=value` lines for the game server's file. A name the
 * config does not set is left out, so the judge reads it as the service does. @param {string} toml
 */
export function tideEnv(toml) {
  return TIDE_VARS.flatMap((name) => {
    const match = new RegExp(`^${name} = "([^"\\n]*)"\\r?$`, 'm').exec(toml);
    return match ? [`${name}=${match[1]}`] : [];
  });
}

/**
 * Every realm's sign-in through Discord (server-account/src/discordLogin.js): the Discord application, the server, and
 * the roles that hold powers. Live and the beta share them. None of these is a secret. The application keeps a secret,
 * which the account service reads as DISCORD_CLIENT_SECRET from its secrets file, and must list each realm's redirect
 * (discordAddressesOf) among its redirects. While no application is named here, a realm signs in as it did.
 */
export const REALM_DISCORD = Object.freeze({
  clientId: '1575983851778342912',
  guild: '1345035007164678226',
  // The roles whose holders are the game's admins (titles.js discordAdmin): Project Lead and Lead Developer. Aedra
  // still gets in, as a player with no admin powers.
  admins: Object.freeze(['1565712600707375134', '1567392274487189655']),
  // The staff page's positions and the role that holds each (server-account/src/staffAccess.js): each opens only the
  // parts of the staff page src/net/staffGrants.js names for it. In the game, Moderator moderates and Event Team is
  // Dungeon Master (server-account/src/titles.js holdsDiscordPosition).
  staff: Object.freeze({
    manager: '1571995731068190811',
    moderator: '1351551224893276281',
    events: '1568469240808349856',
    developer: '1566699142665732226',
  }),
  // The QA Tester role: its holders hold the title The Prototype (server-account/src/titles.js discordTester), and no
  // power in the game.
  testers: Object.freeze(['1567308118713565245']),
  // The roles that get into the beta where Discord is the only way in; live lets in any member of the server.
  // Project Lead, Lead Developer, Aedra, Moderator, QA tester, Manager, Event Team and Developer, then the Patreon
  // tiers: Immortal, Hierophant, Herald, Disciple, Supporter
  betaEntryRoles: Object.freeze([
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
/**
 * A realm's Discord addresses: `redirect`, where Discord sends a player back (the account service's own door, which
 * the application must list among its redirects); `page`, the game's return page, where the service sends the browser
 * on to collect the sign-in; `staffPage`, the staff site, on its own host so no script of the game's pages runs beside
 * it, where its sign-in comes back (server-account/src/staffDiscordDoor.js).
 * @param {keyof typeof REALM_HOSTS} realm
 */
export function discordAddressesOf(realm) {
  const hosts = REALM_HOSTS[realmOf(realm)];
  return { redirect: `https://${hosts.accounts}/v1/auth/discord/callback`, page: `https://${hosts.page}/discord/`, staffPage: `https://${hosts.staff}/` };
}
export const BETA_DISCORD_REDIRECT = discordAddressesOf('beta').redirect;
export const BETA_DISCORD_PAGE = discordAddressesOf('beta').page;
export const BETA_STAFF_PAGE = discordAddressesOf('beta').staffPage;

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
  const ok = names.length <= BETA_DEVELOPERS_MAX && new Set(names).size === names.length && names.every((handle) => /^[a-z][a-z0-9_.-]{2,23}$/.test(handle));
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
 * A realm's account service config from Cloudflare's text: the realm's addresses, the realm's audience for the game
 * server's grants (src/net/gsGrantLaw.js), so a batch signed for one realm opens in no other, and the homes' door
 * (HOME_DOOR, src/net/realm/vaultWire.js). The name lists are blank in the repository and filled from the box's secrets
 * file, which the service reads over this config (secret-door.sh). They grant no power where Discord is the only way in
 * (titles.js powerList) but keep their names from a new account. The beta blanks every staff list but the
 * title lists (BETA_TITLE_LISTS) and the Discord bot's and Patreon's settings. With a Discord application named,
 * Discord signs players in (realmDiscordVars). `developers` are the beta's own (betaDevelopersOf). `ownMode` is the
 * relay's own `OWN_MODE`, so the service reads the skills' mode the homes read (renownServed.js). `eventKills` is the
 * relay's own `EVENT_KILLS`: at `server` the service pays a Maul only on the relay's proof.
 * @param {string} toml @param {{ door?: string, developers?: string[], signIn?: string, ownMode?: string, eventKills?: string, realm?: keyof typeof REALM_HOSTS }} [opts]
 */
export function realmAccountToml(toml, { door = 'refuse', developers = [], realm = DEFAULT_REALM, signIn = signInOf(realm), ownMode = 'page', eventKills = 'page' } = {}) {
  realmOf(realm);
  if (!HOME_DOOR_MODES.includes(door)) throw new Error(`HOME_DOOR is ${HOME_DOOR_MODES.join(' or ')}, not ${door}`);
  if (!SIGN_IN_MODES.includes(signIn)) throw new Error(`DISCORD_LOGIN is ${SIGN_IN_MODES.join(' or ')}, not ${signIn}`);
  if (!OWN_MODE_TEXT.test(ownMode)) throw new Error(`OWN_MODE is words of a-z, 0-9 and : , _ . -, not ${ownMode}`);
  if (!EVENT_KILLS_MODES.includes(eventKills)) throw new Error(`EVENT_KILLS is ${EVENT_KILLS_MODES.join(', ')}, not ${eventKills}`);
  if (realm === 'live' && developers.length) throw new Error('BETA_DEVELOPERS names the beta\'s developers: live keeps Cloudflare\'s DEVELOPER_HANDLES');
  let config = toRealm(toml, realm);
  // The server's invite stays in both (DISCORD_INVITE_URL): it grants nothing, and the page's /discord link asks for it.
  if (realm === 'beta') {
    config = config.replace(/^([A-Z_0-9]*(?:HANDLES|OWNER_KEYS)) = ".*"$/gm, (line, name) => (BETA_TITLE_LISTS.includes(name) ? line : `${name} = ""`));
    config = blank(config, /^(DISCORD_(?:MOD_CHANNEL|PUBLIC_KEY|MODERATORS)) = ".*"$/gm);
    config = blank(config, /^(PATREON_(?:CLIENT_ID|TIERS|CAMPAIGN_ID)) = ".*"$/gm);
  }
  if (developers.length) {
    if (!/^DEVELOPER_HANDLES = ""$/m.test(config)) throw new Error('the account config has no DEVELOPER_HANDLES line to name the realm\'s developers on');
    config = config.replace(/^DEVELOPER_HANDLES = ""$/m, `DEVELOPER_HANDLES = "${developers.join(',')}"`);
  }
  const head = ['[vars]', `GS_GRANT_AUDIENCE = "${realm}"`, `HOME_DOOR = "${door}"`, `OWN_MODE = "${ownMode}"`, `EVENT_KILLS = "${eventKills}"`];
  if (realm === 'live') head.push(`GATE_PUBLIC_KEY_BEFORE = "${LIVE_GATE_KEY_BEFORE}"`);
  return config.replace(/^\[vars\]$/m, [...head, ...realmDiscordVars(REALM_DISCORD, signIn, realm)].join('\n'));
}
/**
 * Cloudflare's relay's public half (live's /v1/relaykey). It signed every receipt players held when live left
 * Cloudflare. The box's relay signs with a key of its own, and Cloudflare's private half cannot be read back. So
 * live's service checks a refused signature with this too (signing.js gateKeysSubtle). Take it out a month after the
 * switch, when the longest-lived receipt has aged out.
 */
export const LIVE_GATE_KEY_BEFORE = 'BzyxWlavzFlEzRAUoZeklwk3IBc0scMVEYcFDHAT5ck';

/** An own mode's text: the words the service reads as the homes do, and nothing that could end the config's line. */
const OWN_MODE_TEXT = /^[a-z0-9:,_.-]{1,96}$/;
/** The world events' kill modes, as the relay reads them (src/net/eventKillLaw.js eventKillsModeOf). */
const EVENT_KILLS_MODES = ['page', 'log', 'server'];

/** How a realm's players sign in: `only`, Discord is the one way in; `on`, Discord sits beside the password and a
 *  guest, for any Discord account. Live is `on`. The beta is `only`, and `on` for the hours of a load test, whose bots
 *  are guests: a stack run that does not name it is `only` again. */
export const SIGN_IN_MODES = Object.freeze(['only', 'on']);

/** A realm's own way in, where a stack run names none: `on` for live, `only` for the beta. @param {string} realm */
export const signInOf = (realm) => (realm === 'live' ? 'on' : 'only');

/**
 * The config lines that make Discord a realm's way in, the only one unless `mode` is `on`, or none while no
 * application is named. Where it is the only way in, the beta lets in the holders of its roles (`betaEntryRoles`) and
 * live any member of the server (DISCORD_LOGIN_ANY_MEMBER). Beside the password any Discord account gets in. The
 * admins' and the testers' roles are the same in both. `staff` names each staff page position's role
 * (DISCORD_STAFF_ROLES, `position:role` pairs).
 * @param {{ clientId: string, guild: string, betaEntryRoles: readonly string[], admins?: readonly string[], staff?: Readonly<Record<string, string>>, testers?: readonly string[] }} [discord] @param {string} [mode]
 * @param {keyof typeof REALM_HOSTS} [realm]
 */
export function realmDiscordVars(discord = REALM_DISCORD, mode = 'only', realm = DEFAULT_REALM) {
  if (!discord.clientId) return [];
  const addresses = discordAddressesOf(realm);
  const entry = realm === 'live' ? ['DISCORD_LOGIN_ROLES = ""', 'DISCORD_LOGIN_ANY_MEMBER = "on"'] : [`DISCORD_LOGIN_ROLES = "${discord.betaEntryRoles.join(',')}"`];
  const staffPairs = Object.entries(discord.staff ?? {}).map(([position, role]) => `${position}:${role}`);
  return [`DISCORD_LOGIN = "${mode}"`, `DISCORD_CLIENT_ID = "${discord.clientId}"`, `DISCORD_LOGIN_GUILD = "${discord.guild}"`, ...entry, `DISCORD_LOGIN_REDIRECT = "${addresses.redirect}"`, `DISCORD_LOGIN_PAGE = "${addresses.page}"`,
    `STAFF_DISCORD_PAGE = "${addresses.staffPage}"`,
    ...(discord.admins?.length ? [`DISCORD_ADMIN_ROLES = "${discord.admins.join(',')}"`] : []),
    ...(staffPairs.length ? [`DISCORD_STAFF_ROLES = "${staffPairs.join(',')}"`] : []),
    ...(discord.testers?.length ? [`DISCORD_TESTER_ROLES = "${discord.testers.join(',')}"`] : [])];
}

/**
 * Live's run-time relay settings (src/net/relayCfg.js) as vars, for a box whose hub starts without them. Live's hub
 * holds the lease door on and no other setting, so every other one keeps its default, as on Cloudflare: the spawn
 * grants measured, and the three build doors, `grantRoll` and `grantStrip` off. A setting the hub holds wins over its var.
 */
export const LIVE_RELAY_SETTINGS = Object.freeze({
  LEASE_DOOR: 'on',
});

/** `config` with each of `settings` set: a line it holds takes the value, and one it lacks goes in under `[vars]`. */
function withSettings(/** @type {string} */ config, /** @type {Readonly<Record<string, string>>} */ settings) {
  let result = config;
  for (const [settingName, value] of Object.entries(settings)) {
    const line = `${settingName} = ${JSON.stringify(value)}`;
    const held = new RegExp(`^${settingName} = ".*"$`, 'm');
    result = held.test(result) ? result.replace(held, line) : result.replace(/^\[vars\]$/m, `[vars]\n${line}`);
  }
  return result;
}

/**
 * A realm's relay config from Cloudflare's text. `identityPublicKey` is the key whose tokens it believes; `gsFoes`
 * says the realm's game server runs the dungeons' foes, so the relay hosts no layout foe on a client
 * (server/src/gsDungeons.js). Live keeps Cloudflare's settings, and adds LIVE_RELAY_SETTINGS. The beta blanks the
 * Discord roles and threads its events would ping, and counts bodies: a boss's blow the relay lands is a fall there.
 * Live keeps Cloudflare's BOSS_BODY line, and a developer sets the count at run time (`/relay bossBody`), as on Cloudflare.
 * @param {string} toml @param {string} identityPublicKey @param {{ gsFoes?: boolean, realm?: keyof typeof REALM_HOSTS }} [opts]
 */
export function realmRelayToml(toml, identityPublicKey, { gsFoes = true, realm = DEFAULT_REALM } = {}) {
  let config = toRealm(toml, realmOf(realm));
  if (realm === 'beta') {
    config = blank(config, /^([A-Z_]*_DISCORD_(?:ROLE|THREAD)) = ".*"$/gm);
    config = config.replace(/^BOSS_BODY = ".*"$/m, `BOSS_BODY = ${JSON.stringify(BETA_BOSS_BODY)}`);
  }
  if (realm === 'live') config = withSettings(config, LIVE_RELAY_SETTINGS);
  config = config.replace(/^IDENTITY_PUBLIC_KEY = ".*"$/m, `IDENTITY_PUBLIC_KEY = "${identityPublicKey}"`);
  if (gsFoes) config = config.replace(/^\[vars\]$/m, `[vars]\nGAME_SERVER_FOES = "${gameServerUrlOf(realm)}"`);
  return config;
}

/**
 * What is wrong with the served rooms in the relay's config `relayToml`, read beside Cloudflare's: the game server's
 * counts of a seat's uses (game-server/src/seatEvents.js) stand on the relay sending it the dungeons, so
 * GAME_SERVER_FOES names the realm's game server exactly when it runs the foes (`gsFoes`), and Cloudflare's relay
 * names none. Empty when nothing is.
 * @param {string} relayToml @param {string} cloudflareToml @param {{ gsFoes: boolean, realm?: keyof typeof REALM_HOSTS }} opts
 */
export function servedRoomsWrong(relayToml, cloudflareToml, { gsFoes, realm = DEFAULT_REALM }) {
  const wrong = [];
  const named = /^GAME_SERVER_FOES = "([^"]*)"/m.exec(relayToml)?.[1] ?? null;
  if (gsFoes && named !== gameServerUrlOf(realm)) wrong.push(`GS_FOES=1, but the relay sends the dungeons to ${named ?? 'no game server'}`);
  if (!gsFoes && named) wrong.push(`GS_FOES is not 1, but the relay sends the dungeons to ${named}`);
  if (/^GAME_SERVER_FOES\s*=/m.test(cloudflareToml)) wrong.push("Cloudflare's relay sends the dungeons to a game server");
  return wrong;
}

if (isMain(import.meta.url) && process.argv.includes('--tide')) {
  const lines = tideEnv(readFileSync('server-account/wrangler.toml', 'utf8'));
  process.stdout.write(lines.map((line) => `${line}\n`).join(''));
} else if (isMain(import.meta.url)) {
  const realm = realmOf(process.env.REALM);
  const door = process.env.HOME_DOOR || 'refuse';
  const developers = betaDevelopersOf(process.env.BETA_DEVELOPERS);
  const signIn = process.env.DISCORD_LOGIN || signInOf(realm);
  const ownMode = process.env.OWN_MODE || 'page';
  const eventKills = process.env.EVENT_KILLS || 'page';
  const accountConfig = realmAccountToml(readFileSync('server-account/wrangler.toml', 'utf8'), { door, developers, signIn, ownMode, eventKills, realm });
  writeFileSync(`server-account/wrangler.${realm}.toml`, accountConfig);
  console.log(`-- the ${realm} realm; the homes' door: ${door}; own mode: ${ownMode}; event kills: ${eventKills}`);
  const loadTest = realm === 'beta' && signIn === 'on';
  const way = signIn === 'only' ? 'Discord only' : `Discord beside the password, AND ANY GUEST${loadTest ? " (a load test's setting: run the stack again without it)" : ''}`;
  const who = signIn === 'on' ? 'any Discord account gets in' : realm === 'live' ? 'any member of the server gets in' : `${REALM_DISCORD.betaEntryRoles.length} roles get in`;
  console.log(`-- sign-in: ${REALM_DISCORD.clientId ? `${way}, ${who}` : 'as before, no Discord application named'}`);
  console.log(`-- the Discord bot and Patreon: ${realm === 'live' ? "on, as Cloudflare's config names them" : 'off'}`);
  if (realm === 'live') console.log("-- staff lists: the secrets file's (HANDLE_LISTS); they grant no power where Discord signs players in");
  const staff = accountConfig.match(/^(?:OWNER_HANDLES|OWNER_KEYS|MODERATOR_HANDLES|DEVELOPER_HANDLES|APPROVER_HANDLES|REPORT_READER_HANDLES|CLAUDE_ORDER_HANDLES) = (?!""$).*$/gm);
  let cloudflareAddressesLeft = cloudflareAddressCount(accountConfig);

  const relayFlagAt = process.argv.indexOf('--relay');
  if (relayFlagAt > 0) {
    const identityPublicKey = process.argv[relayFlagAt + 1];
    if (!identityPublicKey) throw new Error('--relay takes the identity public key');
    const gsFoes = process.env.GS_FOES === '1';
    const cloudflareToml = readFileSync('server/wrangler.toml', 'utf8');
    const relayConfig = realmRelayToml(cloudflareToml, identityPublicKey, { gsFoes, realm });
    const wrong = servedRoomsWrong(relayConfig, cloudflareToml, { gsFoes, realm });
    if (wrong.length) throw new Error(`the served rooms: ${wrong.join('; ')}`);
    writeFileSync(`server/wrangler.${realm}.toml`, relayConfig);
    console.log(`-- the dungeons' foes: ${gsFoes ? 'the game server runs them and counts its seats' : 'the clients run them'}`);
    cloudflareAddressesLeft += cloudflareAddressCount(relayConfig);
  }
  console.log(`-- Cloudflare addresses left in the ${realm} configs: ${cloudflareAddressesLeft}`);
  // the beta's own developers are one of those lines; any other is a name Cloudflare's config left in
  if (realm === 'beta') console.log(`-- staff handles left: ${(staff?.length ?? 0) - (developers.length ? 1 : 0)}; the beta's own developers: ${developers.length}`);
}
