// @ts-check
// The settings the servers read at start that the staff page shows and never changes: what each controls, what each
// value does, and the value it runs with. The account service reads its own values; the box's settings door reads the
// rest on the box (infra/realm/settingsDoor.mjs). A secret's value never leaves either: the page says only whether it
// is set. Nothing saves these: a save names only a restart setting, a relay setting, a realm line or a limit.

import { ACCOUNT_SHOWN } from './shownAccountSettings.js';
import { ACCOUNT_ROLES_SHOWN } from './shownAccountRoles.js';
import { RELAY_SHOWN } from './shownRelaySettings.js';
import { GAME_SERVER_SHOWN } from './shownGameServerSettings.js';
import { SERVER_NAMES } from './restartSettings.js';

/** Every setting the page shows and never changes: the account service's, then the relay's, then the game server's. */
export const SHOWN_SETTINGS = Object.freeze([...ACCOUNT_SHOWN, ...ACCOUNT_ROLES_SHOWN, ...RELAY_SHOWN, ...GAME_SERVER_SHOWN]);

/**
 * Names the servers read from their environment that are no setting: a binding to another service, store or room, a
 * name each relay process is handed by its own start, and the tools' own switches.
 */
export const NOT_SETTINGS = Object.freeze([
  'DB', 'SAVES', 'RELAY', 'METRICS', 'ADMIT', 'ADDRESS_LIMIT', 'SETTINGS_DOOR',
  'ACCOUNTS', 'ROOMS', 'CHARACTERS', 'VAULT_LINES', 'JUDGE', 'RELAY_PROC',
  'NODE_ENV', 'WRANGLER_SEND_METRICS',
]);

/** The page's three groups of shown settings, one a server, each holding the settings that server reads first. */
export const SHOWN_GROUPS = Object.freeze(
  /** @type {Array<'accounts'|'relay'|'gs'>} */ (['accounts', 'relay', 'gs']).map((server) => ({ id: `shown-${server}`, server, title: `Read only: ${SERVER_NAMES[server]}` })),
);

/** What every shown group says above its rows. */
export const SHOWN_NOTE = 'The servers read these at start. This page shows them and cannot change them: a redeploy does.';
/** What a name set on the box that no list describes says. Its value is never sent, since it may be a secret. */
export const UNLISTED_WORDS = 'Set on this box, but not described here yet. Its value stays hidden, since it may be a secret.';

/**
 * One shown setting as the page reads it. The account service's own value comes from its environment; any other
 * from the box's settings door's look, or null where no door answered. A secret holds only whether it is set
 * (`isSet`), never its value.
 * @param {import('./settingShapes.js').ShownSetting} setting @param {any} env @param {any} door the door's look, or null
 */
export function shownSettingOf(setting, env, door) {
  const ownValue = setting.servers[0] === 'accounts' && !setting.supervisor;
  const fromDoor = door?.ok === true ? door.shown?.[setting.name] : undefined;
  /** The value it runs with: '' where nothing sets it, null where this service cannot know. @type {string|null} */
  let value = null;
  if (ownValue) value = typeof env?.[setting.name] === 'string' ? env[setting.name] : '';
  else if (setting.secret && typeof fromDoor?.set === 'boolean') value = fromDoor.set ? 'set' : '';
  else if (fromDoor) value = typeof fromDoor.value === 'string' ? fromDoor.value : '';
  return {
    system: 'shown',
    key: setting.name,
    kind: setting.kind,
    ...(setting.choices ? { choices: setting.choices } : {}),
    words: setting.words,
    values: setting.values,
    options: setting.options,
    unset: setting.unset,
    where: setting.servers.map((server) => SERVER_NAMES[server]).join(', '),
    ...(setting.secret ? { secret: true, value: null, isSet: value === null ? null : value !== '' } : { value }),
    editable: false,
  };
}

/** A name set on the box that no list describes, as the page reads it: its value hidden. @param {{ name: string, server: 'accounts'|'relay'|'gs' }} found */
export const unlistedSettingOf = (found) => ({
  system: 'shown',
  key: found.name,
  kind: 'text',
  words: UNLISTED_WORDS,
  values: '',
  options: [],
  unset: '',
  where: SERVER_NAMES[found.server],
  secret: true,
  value: null,
  isSet: true,
  editable: false,
});

/**
 * The page's shown groups, each in its server's order with the names its box sets that no list describes after them.
 * A group whose values only the door reads is `unread` while no door answered.
 * @param {any} env @param {any} door the door's look, or null
 */
export function shownGroupsOf(env, door) {
  const doorAnswered = door?.ok === true;
  const unlisted = Array.isArray(door?.unlisted) && doorAnswered ? door.unlisted : [];
  return SHOWN_GROUPS.map((group) => ({
    id: group.id,
    title: group.title,
    state: group.server === 'accounts' || doorAnswered ? 'ok' : 'unread',
    note: SHOWN_NOTE,
    settings: [
      ...SHOWN_SETTINGS.filter((setting) => setting.servers[0] === group.server).map((setting) => shownSettingOf(setting, env, door)),
      ...unlisted.filter((found) => found?.server === group.server && typeof found.name === 'string').map(unlistedSettingOf),
    ],
  }));
}
