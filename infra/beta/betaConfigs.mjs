// The beta's own wrangler configs, made from the live ones: the beta's addresses, and every staff, Discord and Patreon
// list blank, so no live name is staff on the beta. Run from the repository's root. It always writes the account
// service's; `--relay <identity public key>` writes the relay's too, which believes tokens signed by that key.
import { readFileSync, writeFileSync } from 'node:fs';

const blank = (s, re) => s.replace(re, (_, name) => `${name} = ""`);
const toBeta = (s) =>
  s
    .replaceAll('https://daggerfall-accounts.mackcothran.workers.dev', 'https://beta-accounts.daggerfalljs.dev')
    .replaceAll('https://daggerfall-online.mackcothran.workers.dev', 'https://beta-relay.daggerfalljs.dev');
const live = (s) => s.split('\n').filter((l) => !/^\s*#/.test(l) && l.includes('workers.dev')).length;
/** The boss fights' body count with enforce on, at the first line (net/bossBody.js BODY_DEFAULT). */
const BETA_BOSS_BODY = '{"enforce":true,"body":{"depth":1,"perS":0.05},"hull":{"depth":0.15,"perS":0.012}}';

let a = toBeta(readFileSync('server-account/wrangler.toml', 'utf8'));
a = blank(a, /^([A-Z_0-9]*(?:HANDLES|OWNER_KEYS)) = ".*"$/gm);
a = blank(a, /^(DISCORD_(?:MOD_CHANNEL|PUBLIC_KEY|MODERATORS|INVITE_URL)) = ".*"$/gm);
a = blank(a, /^(PATREON_(?:CLIENT_ID|TIERS|CAMPAIGN_ID)) = ".*"$/gm);
writeFileSync('server-account/wrangler.beta.toml', a);
const staff = a.match(/^(?:OWNER_HANDLES|OWNER_KEYS|MODERATOR_HANDLES|DEVELOPER_HANDLES|APPROVER_HANDLES|REPORT_READER_HANDLES|CLAUDE_ORDER_HANDLES|DISCORD_MODERATORS) = (?!""$).*$/gm);
let left = live(a);

const at = process.argv.indexOf('--relay');
if (at > 0) {
  const pub = process.argv[at + 1];
  if (!pub) throw new Error('--relay takes the identity public key');
  let r = toBeta(readFileSync('server/wrangler.toml', 'utf8'));
  r = blank(r, /^([A-Z_]*_DISCORD_(?:ROLE|THREAD)) = ".*"$/gm);
  r = r.replace(/^IDENTITY_PUBLIC_KEY = ".*"$/m, `IDENTITY_PUBLIC_KEY = "${pub}"`);
  // The beta counts bodies: a boss's blow the relay lands is a fall there (the live line stays the hub's to set).
  r = r.replace(/^BOSS_BODY = ".*"$/m, `BOSS_BODY = ${JSON.stringify(BETA_BOSS_BODY)}`);
  writeFileSync('server/wrangler.beta.toml', r);
  left += live(r);
}
console.log(`-- live addresses left in beta configs: ${left}`);
console.log(`-- staff handles left: ${staff?.length ?? 0}`);
