// @ts-check
// The website's switches, read one way. A switch is on as the exact word "on" and as nothing else. One that is set
// while what it needs is missing or malformed reads as off, and says so once an isolate by its own name, so a
// feature that stays quiet has a line in the log. A line names the setting, never what a setting holds.

/** @type {Set<string>} */
const said = new Set();

/**
 * Say once an isolate why a setting reads as off. `name` is the setting's own name, `why` what is wrong with it.
 * @param {string} name @param {string} why
 */
export function switchWarning(name, why) {
  if (said.has(name)) return;
  said.add(name);
  console.warn(`[site] ${name} reads as off: ${why}`);
}

/**
 * Whether the switch `name` is on. A value that is neither "on" nor "off" is a slip of the hand: it is off, and said.
 * @param {any} env @param {string} name
 */
export function switchOn(env, name) {
  const value = env?.[name];
  if (value === 'on') return true;
  if (typeof value === 'string' && value !== '' && value !== 'off') switchWarning(name, 'it is set to neither "on" nor "off"');
  return false;
}

/** Whether a setting holds any text at all. @param {any} env @param {string} name */
export const settingSet = (env, name) => typeof env?.[name] === 'string' && env[name].length > 0;

/** Tests stand fresh isolates. */
export function _resetSwitchWarningsForTests() {
  said.clear();
}

/** The site's own address, or null where the service is told none it can send a browser back to. @param {any} env */
export function siteUrl(env) {
  const told = String(env?.SITE_URL ?? '').replace(/\/+$/, '');
  return /^https:\/\/[a-z0-9.-]+(\/[\w./-]*)?$/i.test(told) ? told : null;
}

// The two doors that link Discord, here so the game's card, the journal and the doors themselves read them one way.

/** The website's door: the switch, the application's id and secret, and the site's address (discordSite.js). @param {any} env */
export function discordLinkOn(env) {
  if (!switchOn(env, 'DISCORD_LINK')) return false;
  if (/^\d{5,25}$/.test(String(env?.DISCORD_CLIENT_ID ?? '')) && settingSet(env, 'DISCORD_CLIENT_SECRET') && siteUrl(env)) return true;
  switchWarning('DISCORD_LINK', 'it needs DISCORD_CLIENT_ID (the application\'s id), the DISCORD_CLIENT_SECRET secret, and SITE_URL as an https address');
  return false;
}

/** The bot's door, which the launcher opens: this service seals the state, and the bot runs the sign-in (discordOauth.js). @param {any} env */
export const oauthLinkOn = (env) =>
  String(env?.IDENTITY_PRIVATE_KEY ?? '').length > 0 && /^https:\/\/[^\s/]+$/.test(String(env?.BOT_URL ?? ''));
