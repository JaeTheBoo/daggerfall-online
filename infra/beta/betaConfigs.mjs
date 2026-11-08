// The beta's own wrangler configs, made from the live ones: the beta's addresses, and every staff, Discord and Patreon
// list blank, so no live name is staff on the beta. Run from the repository's root. It always writes the account
// service's, which takes only grants signed for the beta; `--relay <identity public key>` writes the relay's too,
// which believes tokens signed by that key.
// The relay leaves the dungeons' foes to the game server only under GS_FOES=1, as the server runs them only then.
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

/**
 * The beta account service's config from the live one's text: the beta's addresses, every staff, Discord and Patreon
 * list blank, the beta's audience for the game server's grants (src/net/gsGrantLaw.js), so a batch signed for the
 * beta opens nowhere else, and the homes' door (HOME_DOOR, src/net/realm/vaultWire.js HOME_DOOR_MODES).
 * @param {string} toml @param {{ door?: string }} [opts]
 */
export function betaAccountToml(toml, { door = 'measure' } = {}) {
  if (!HOME_DOOR_MODES.includes(door)) throw new Error(`HOME_DOOR is ${HOME_DOOR_MODES.join(' or ')}, not ${door}`);
  let a = toBeta(toml);
  a = blank(a, /^([A-Z_0-9]*(?:HANDLES|OWNER_KEYS)) = ".*"$/gm);
  a = blank(a, /^(DISCORD_(?:MOD_CHANNEL|PUBLIC_KEY|MODERATORS|INVITE_URL)) = ".*"$/gm);
  a = blank(a, /^(PATREON_(?:CLIENT_ID|TIERS|CAMPAIGN_ID)) = ".*"$/gm);
  return a.replace(/^\[vars\]$/m, `[vars]\nGS_GRANT_AUDIENCE = "beta"\nHOME_DOOR = "${door}"`);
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

if (isMain(import.meta.url)) {
  const door = process.env.HOME_DOOR || 'measure';
  const a = betaAccountToml(readFileSync('server-account/wrangler.toml', 'utf8'), { door });
  writeFileSync('server-account/wrangler.beta.toml', a);
  console.log(`-- the homes' door: ${door}`);
  const staff = a.match(/^(?:OWNER_HANDLES|OWNER_KEYS|MODERATOR_HANDLES|DEVELOPER_HANDLES|APPROVER_HANDLES|REPORT_READER_HANDLES|CLAUDE_ORDER_HANDLES|DISCORD_MODERATORS) = (?!""$).*$/gm);
  let left = live(a);

  const at = process.argv.indexOf('--relay');
  if (at > 0) {
    const pub = process.argv[at + 1];
    if (!pub) throw new Error('--relay takes the identity public key');
    const r = betaRelayToml(readFileSync('server/wrangler.toml', 'utf8'), pub, { gsFoes: process.env.GS_FOES === '1' });
    writeFileSync('server/wrangler.beta.toml', r);
    left += live(r);
  }
  console.log(`-- live addresses left in beta configs: ${left}`);
  console.log(`-- staff handles left: ${staff?.length ?? 0}`);
}
