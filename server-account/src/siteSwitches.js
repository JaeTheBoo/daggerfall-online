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
