// @ts-check
// The settings the servers read only at start, and the law the staff page changes them by on the one-box beta. Each
// names the env files on the box that hold it, the units that read it, what it controls and what each value does.
// The account service checks a value here before it asks the box's settings door (infra/beta/settingsDoor.mjs),
// and the door checks it here again before it writes a file. A box without the door, or a setting locked here,
// shows its value read only.

import { ownModeRefusal } from '../../src/net/realm/ownedFields.js';
import { regionsSharded } from '../../src/net/hubShards.js';

/** Values with what each does, as the page lists them. @param {Array<[string, string]>} pairs */
const optionsOf = (pairs) => pairs.map(([value, words]) => ({ value, words }));

/** The header the account service hands the door its key in, and the account.env name the key is kept under. */
export const SETTINGS_DOOR_HEADER = 'x-dfo-settings-door';
export const SETTINGS_DOOR_KEY_VAR = 'SETTINGS_DOOR_KEY';
/** How long the account service waits for the door's answer. */
export const SETTINGS_DOOR_MS = 5_000;

/** Each server a setting's save restarts: its systemd unit on the box, and its name on the page. */
export const RESTART_UNITS = Object.freeze({ gs: 'dfo-beta-gs.service', relay: 'dfo-beta-relay.target', accounts: 'dfo-beta-accounts.service' });
export const SERVER_NAMES = Object.freeze({ gs: 'game server', relay: 'relay', accounts: 'account service' });
/** What a restart of each server does to the players online. */
const RESTART_COST = Object.freeze({
  relay: 'Every player online is dropped and reconnects.',
  gs: "Every dungeon the game server runs starts again, and its players reconnect.",
  accounts: 'Sign-in and saving stop for up to a minute, and this page reloads.',
});

/**
 * @typedef {{ name: string, where: string, files: string[], units: Array<keyof typeof RESTART_UNITS>, kind: 'choice'|'text',
 *   choices?: string[], check?: (value: string) => boolean, words: string, values: string,
 *   options: Array<{ value: string, words: string }>, unset: string, locked?: string }} RestartSetting
 */

/** An on-or-off setting. @param {string} on @param {string} off */
const onOff = (on, off) => ({ kind: /** @type {'choice'} */ ('choice'), choices: ['on', 'off'], values: 'on or off', options: optionsOf([['on', on], ['off', off]]) });
/** A setting of a few words, each with what it does. @param {Array<[string, string]>} pairs */
const words = (pairs) => ({ kind: /** @type {'choice'} */ ('choice'), choices: pairs.map(([value]) => value), values: pairs.map(([value]) => value).join(', '), options: optionsOf(pairs) });
/** Whether a REGION_SHARDS value is `all` or distinct region numbers the hub splits (hubShards.js regionsSharded). @param {string} value */
const regionListOk = (value) => {
  if (value === 'all') return true;
  const parts = value.split(',');
  return parts.every((part) => /^\d{1,2}$/.test(part)) && new Set(parts).size === parts.length && regionsSharded(value).size === parts.length;
};

/** Every setting read at start alone, in the order the page lists them. @type {readonly RestartSetting[]} */
export const RESTART_SETTINGS = Object.freeze([
  {
    name: 'STAFF_GAME_DOOR',
    where: 'account service',
    files: ['account.env'],
    units: ['accounts'],
    ...onOff('An Aedra signed in to the game opens a staff session on this page.', 'The door is shut, and this page cannot open a staff session.'),
    words: "Whether this page's game door opens.",
    unset: 'The same as off.',
    locked: 'Turning this off shuts the door this page opens through, so only a redeploy changes it.',
  },
  {
    name: 'DISCORD_LOGIN',
    where: 'account service',
    files: ['account.env'],
    units: ['accounts'],
    ...words([
      ['only', "Discord is the one way in, for a player with one of the beta's roles. Guest and password sign-in are refused."],
      ['on', 'Discord sign-in sits beside guest and password sign-in. No role is checked.'],
    ]),
    words: 'How players sign in.',
    unset: 'Discord sign-in is off, and guest and password sign-in are open.',
    locked: 'Under on, an Aedra who signs in again stops being an Aedra, so only a redeploy changes this.',
  },
  {
    name: 'OWN_MODE',
    where: 'account service',
    files: ['account.env'],
    units: ['accounts'],
    kind: 'text',
    check: (value) => ownModeRefusal(value) === null,
    words: "The account service's copy of how the homes save each value group. It must agree with the relay's ownMode: change both.",
    values: 'page or measure for every group, or group:mode pairs such as gold:measure,skills:server.',
    options: optionsOf([
      ['page', "The page's values are saved."],
      ['measure', "The page's values are saved, and each difference from the server's copy is logged."],
      ['server', "The server's own values are saved. Skills only."],
    ]),
    unset: 'Every group is page.',
  },
  {
    name: 'EVENT_KILLS',
    where: 'account service',
    files: ['account.env'],
    units: ['accounts'],
    ...words([
      ['page', "The page's word is credited."],
      ['log', "The page's word is credited, and where the game server's kills differ is logged."],
      ['server', "A Maul is paid only on the relay's proof. With the relay's eventKills not server, every Maul claim is refused."],
    ]),
    words: "The account service's copy of who credits a world event's kills. It must agree with the relay's eventKills: change both.",
    unset: 'The same as page.',
  },
  {
    name: 'HOME_DOOR',
    where: 'account service',
    files: ['account.env'],
    units: ['accounts'],
    ...words([
      ['refuse', 'Such a save is refused.'],
      ['measure', 'Such a save is logged and let through.'],
    ]),
    words: "What the vault does with a save that goes around a character's home: a tab joining a character, a second tab's save, or a device copy that changes values.",
    unset: 'The same as refuse.',
  },
  {
    name: 'LOST_SPOILS',
    where: 'account service',
    files: ['account.env'],
    units: ['accounts'],
    ...words([
      ['page', "The player's page sends them."],
      ['home', "The character's home sends the proved pieces, and the page's own send is refused. With the relay's claims off, nobody sends them."],
    ]),
    words: "Who sends a boss's lost spoils to the players who earned them.",
    unset: 'The same as page.',
  },
  {
    name: 'STAFF_METRICS',
    where: 'account service, relay and game server',
    files: ['account.env', 'relay.env', 'gs.env'],
    units: ['gs', 'relay', 'accounts'],
    ...onOff('The relay and the game server count the measure, and the account service keeps it.', 'Nothing is counted, and the Metrics tab is empty.'),
    words: "Whether the servers count the staff's measure for the Metrics tab.",
    unset: 'The same as off.',
  },
  {
    name: 'MOD_AI',
    where: 'account service',
    files: ['account.env'],
    units: ['accounts'],
    ...words([
      ['off', 'It reads nothing.'],
      ['shadow', 'Its verdicts show beside each case, and nothing is acted on.'],
      ['on', 'It also mutes for half an hour on its most severe, most confident verdicts.'],
    ]),
    words: "The chat reviewer, which reads public chat for moderation. Without an API key in the box's file it reads nothing.",
    unset: 'The same as off.',
  },
  {
    name: 'CHAR_HOME',
    where: 'relay',
    files: ['relay.env'],
    units: ['relay'],
    ...onOff(
      "Each character's home opens on the relay. It needs the vault key and the game server's judge.",
      "Homes are off. LOST_SPOILS home and OWN_MODE's server groups stop working.",
    ),
    words: 'Whether each realm character lives in its own home on the relay, which saves it to the vault.',
    unset: 'The same as off.',
  },
  {
    name: 'HANDOVER',
    where: 'relay and account service',
    files: ['relay.env', 'account.env'],
    units: ['relay', 'accounts'],
    ...words([
      ['off', 'Nothing is checked.'],
      ['log', 'Such a move is counted, not refused.'],
      ['on', 'Such a move is refused.'],
    ]),
    words: 'Whether value a home took in unproved may be handed on: in a trade, a listing, a deposit, a payment or a pile.',
    unset: 'The same as off.',
  },
  {
    name: 'REGION_SHARDS',
    where: 'relay',
    files: ['relay.env'],
    units: ['relay'],
    kind: 'text',
    check: regionListOk,
    words: "Which Bay regions' chat channels the hub splits into four shards, so a crowd at one gate is spread out.",
    values: 'all, or Bay region numbers joined by commas, such as 0,23.',
    options: optionsOf([
      ['all', 'Every Bay region is split.'],
      ['0,23', 'Only the regions named are split.'],
    ]),
    unset: "The deploy's config: no region is split.",
  },
  {
    name: 'GS_FOES',
    where: 'game server',
    files: ['gs.env'],
    units: ['gs'],
    ...words([
      ['1', "The game server runs each dungeon's monsters."],
      ['0', "The players' pages run them."],
    ]),
    words: "Whether the game server runs each dungeon's monsters.",
    unset: "The deploy's word: 1 unless it named another.",
    locked: "The relay's config follows this at a deploy, so only a redeploy changes it.",
  },
  {
    name: 'GS_REACH',
    where: 'relay and game server',
    files: ['relay.env', 'gs.env'],
    units: ['gs', 'relay'],
    ...words([
      ['bay', "The Bay's public dungeons only."],
      ['dungeons', 'Private instances and whole public rooms too.'],
      ['indoors', 'Buildings too.'],
      ['all', "The open world's cells too."],
    ]),
    words: "How far the game server's rooms reach past the Bay's public dungeons. The relay and the game server read the one word.",
    unset: 'The same as bay.',
  },
  {
    name: 'GS_VITALS',
    where: 'game server',
    files: ['gs.env'],
    units: ['gs'],
    ...words([
      ['measure', 'Health is counted and logged. Nothing is cut.'],
      ['enforce', 'A rise it cannot account for is cut, and a death is called at 0.'],
      ['all', 'As enforce, and magicka and fatigue are cut too.'],
    ]),
    words: "How the game server's dungeons count a player's health. It acts only where the game server runs the monsters.",
    unset: "The deploy's word: enforce unless it named another.",
  },
]);

/**
 * Why `value` is no value of setting `name`, or null when it is one. Null hands the setting back to the deploy's word:
 * its lines are taken out of the box's files.
 * @param {unknown} name @param {unknown} value
 */
export function restartValueRefusal(name, value) {
  const setting = RESTART_SETTINGS.find((each) => each.name === name);
  if (!setting) return 'No such setting.';
  if (setting.locked) return setting.locked;
  if (value === null) return null;
  const refused = `${setting.name} is ${setting.kind === 'choice' ? 'one of ' : ''}${setting.values}`;
  if (typeof value !== 'string' || !value || value.length > 96 || /[^A-Za-z0-9:,_.-]/.test(value)) return refused;
  if (setting.choices) return setting.choices.includes(value) ? null : refused;
  return setting.check?.(value) ? null : refused;
}

/** The warning words a restart setting's save shows first: the servers it restarts and what that does. @param {RestartSetting} setting */
export const restartOf = (setting) => ({
  servers: setting.units.map((unit) => SERVER_NAMES[unit]),
  words: [...new Set(setting.units.map((unit) => RESTART_COST[unit]))].join(' '),
});

/**
 * One ask of the box's settings door: its answer's body, or null when there is no door or it did not answer.
 * @param {any} env @param {'/look'|'/set'} path @param {object} body
 */
export async function askSettingsDoor(env, path, body) {
  const key = env?.[SETTINGS_DOOR_KEY_VAR];
  if (typeof env?.SETTINGS_DOOR?.fetch !== 'function' || typeof key !== 'string' || !key) return null;
  try {
    const answer = await env.SETTINGS_DOOR.fetch(
      new Request(`http://settings-door${path}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [SETTINGS_DOOR_HEADER]: key },
        body: JSON.stringify(body),
        signal: AbortSignal.timeout(SETTINGS_DOOR_MS),
      }),
    );
    return await answer.json().catch(() => null);
  } catch (e) {
    console.warn('[settings] the box door', /** @type {any} */ (e)?.message ?? e);
    return null;
  }
}

/** Whether this service can reach a settings door at all. @param {any} env */
export const settingsDoorBound = (env) => typeof env?.SETTINGS_DOOR?.fetch === 'function' && typeof env?.[SETTINGS_DOOR_KEY_VAR] === 'string' && !!env[SETTINGS_DOOR_KEY_VAR];

