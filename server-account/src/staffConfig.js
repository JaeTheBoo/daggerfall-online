// @ts-check
// The staff page's Settings tab: every setting the servers take while they run, with what each controls, changed one at
// a time. The relay's are its hub's (net/relayCfg.js), read and set with a signed order of their own kind
// (net/identityToken.js mintRelayCfgOrder, server/src/relaySettings.js). The realm's lines and the Jewelcrafting switches
// are this service's own rows (budget.js, progress.js, jewelParts.js), and the status tiles' limits staffStatus.js's.
// Settings read at start (restartSettings.js) are saved through the box's settings door, which restarts their servers
// once the Admin accepts it. The rest are shown, never saved (shownSettings.js). Only an Admin reads or changes any.
import { pushLaw } from './sanctions.js';
import { signingKey } from './signing.js';
import { mintRelayCfgOrder, relayCfgOrderValueOk } from '../../src/net/identityToken.js';
import { RELAY_CFG_KEYS } from '../../src/net/relayCfg.js';
import { RELAY_SETTING_DOCS, REALM_SETTING_DOCS, JEWEL_PART_DOCS, SPECIAL_GEM_DOCS, LIMIT_OPTIONS } from './staffSettingDocs.js';
import { budgetConfig, setBudgetConfig, BUDGET_DEFAULT } from './budget.js';
import { progressConfig, setProgressConfig, PROGRESS_LINE } from './progress.js';
import { dungeonOdds, setDungeonOdds } from './dungeonDays.js';
import { jewelParts, setJewelPart } from './jewelParts.js';
import { JEWEL_PARTS, SPECIAL_GEM_PARTS, isJewelPart } from '../../src/net/jewelParts.js';
import { staffStatus, limitsOf, STATUS_METRICS } from './staffStatus.js';
import { RESTART_SETTINGS, restartValueRefusal, restartOf, askSettingsDoor, settingsDoorBound } from './restartSettings.js';
import { shownGroupsOf } from './shownSettings.js';

export const CONFIG_ROUTES = Object.freeze(['/v1/staff/config', '/v1/staff/config/set']);
/**
 * The settings doors' own refusals: a setting no group names, a value its law will not read, a relay that did not
 * answer, a restart setting sent without the page's yes, one locked here, a door that did not answer, a door still
 * restarting the servers for the last save, and a restart asked by a signed order.
 */
export const CONFIG_STATUS = Object.freeze({ 'config-key': 400, 'config-value': 400, 'config-relay': 503, 'config-restart': 400, 'config-locked': 409, 'config-door': 503, 'config-busy': 409, 'config-order': 403 });
/** A read of the settings is written in the audit log once in this, a member. */
const CONFIG_READ_ROW_S = 10 * 60;
/** Each realm setting's setter: its own law checks the value, keeps it with who saved it, and answers what stood. */
const REALM_SETTERS = Object.freeze({ budget: setBudgetConfig, progress: setProgressConfig, dungeons: setDungeonOdds });

/** What the special gems' group says over its switches. */
const SPECIAL_GEMS_NOTE =
  'Each switch is one gem. A gem that is off stays set and does nothing. Open games and dungeons follow within ten minutes.';
/** What the Jewelcrafting group says over its switches. */
const JEWEL_PARTS_NOTE = 'A switch works at once. One whose part is not in the game yet changes nothing.';

/**
 * A realm line's or a Jewelcrafting switch's setter, or null for a key neither names.
 * @param {'realm'|'jewel'} system @param {unknown} key
 * @returns {((db: any, value: unknown, nowS: number, by: string|null) => Promise<{ config: any, was: string|null }|null>) | null}
 */
function setterOf(system, key) {
  if (typeof key !== 'string') return null;
  if (system === 'jewel') return isJewelPart(key) ? (db, value, nowS, by) => setJewelPart(db, key, value, nowS, by) : null;
  return Object.hasOwn(REALM_SETTERS, key) ? REALM_SETTERS[/** @type {keyof typeof REALM_SETTERS} */ (key)] : null;
}

/** Why a restart setting stays read only: no settings door, one that did not answer, or one still restarting. */
const NO_DOOR = "This box has no settings door, so a redeploy changes this setting.";
const DOOR_SILENT = "The box's settings door did not answer, so this cannot change now.";
const DOOR_RESTARTING = 'The servers are restarting for the last save.';

/**
 * A restart setting as the page reads it: the value its first file on the box holds, else, for the account service's
 * own, the value it runs with, else the deploy's value under the file. Saving restarts the servers `restart` names.
 * @param {import('./restartSettings.js').RestartSetting} setting @param {any} env @param {boolean} bound @param {any} door
 */
const restartSettingOf = (setting, env, bound, door) => {
  const fromFile = typeof door?.values?.[setting.name] === 'string' ? door.values[setting.name] : null;
  const ownValue = setting.units.includes('accounts') && typeof env?.[setting.name] === 'string' ? env[setting.name] : null;
  const fromDeploy = typeof door?.deploy?.[setting.name] === 'string' ? door.deploy[setting.name] : null;
  const running = ownValue ?? fromDeploy ?? '';
  const locked = setting.locked ?? (!bound ? NO_DOOR : door?.ok !== true ? DOOR_SILENT : door.restarting === true ? DOOR_RESTARTING : null);
  return {
    system: 'restart',
    key: setting.name,
    kind: setting.kind,
    ...(setting.choices ? { choices: setting.choices } : {}),
    words: setting.words,
    values: setting.values,
    options: setting.options,
    unset: setting.unset,
    value: fromFile ?? running,
    held: fromFile !== null,
    where: setting.where,
    restart: restartOf(setting),
    editable: !locked,
    locked,
  };
};

/**
 * A save refused before anything was asked, written down failed with why, and its answer.
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 * @param {string} system @param {unknown} key @param {string} error @param {object} [more]
 */
async function refusedSave(audit, system, key, error, more = {}) {
  await audit('config-set', null, { system, key: String(key ?? '').slice(0, 64), error, ...more }, { outcome: 'failed' }).run();
  return 'refused' in more ? { ok: false, refused: more.refused } : { error };
}

/**
 * Saves a setting read at start through the box's settings door, which restarts the servers that read it. The page
 * sends `restart: true` only once its Admin accepted the warning, and a signed order never restarts a server. The
 * save's row is written before the door is asked, with the value before it; one the door refused or never answered
 * gets a second row, `config-set-unsaid`. `value` null hands the setting back to the deploy's word.
 * @param {any} env @param {unknown} key @param {any} body @param {{ player: any, via?: string }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
async function setRestartSetting(env, key, body, who, audit) {
  const setting = RESTART_SETTINGS.find((each) => each.name === key);
  if (!setting) return refusedSave(audit, 'restart', key, 'config-key');
  if (who.via) return refusedSave(audit, 'restart', key, 'config-order');
  if (setting.locked) return refusedSave(audit, 'restart', key, 'config-locked');
  if (body?.restart !== true) return refusedSave(audit, 'restart', key, 'config-restart');
  const value = body.value === null ? null : body.value;
  const refusal = restartValueRefusal(setting.name, value);
  if (refusal) return refusedSave(audit, 'restart', key, 'config-value', { refused: refusal });
  if (!settingsDoorBound(env)) return refusedSave(audit, 'restart', key, 'config-door');
  const before = await askSettingsDoor(env, '/look', {});
  const was = typeof before?.values?.[setting.name] === 'string' ? before.values[setting.name] : null;
  await audit('config-set', null, { system: 'restart', key: setting.name, was, value, restart: setting.units }).run();
  const said = await askSettingsDoor(env, '/set', { name: setting.name, value, by: who.player.handle ?? who.player.id });
  if (said?.ok === true) return { ok: true, system: 'restart', key: setting.name, value, restarting: setting.units };
  const refused = said?.ok === false && typeof said.refused === 'string' ? said.refused : null;
  const error = refused ? 'config-value' : said?.error === 'config-busy' ? 'config-busy' : 'config-door';
  await audit('config-set-unsaid', null, { system: 'restart', key: setting.name, error, ...(refused ? { refused } : {}) }, { outcome: 'failed' }).run();
  return refused ? { ok: false, refused } : { error };
}

/** A relay setting as the page reads it, from the hub's look (`state` ok), or with no value when the hub did not answer. */
const relaySettingOf = (/** @type {string} */ k, /** @type {any} */ standing) => {
  const doc = /** @type {any} */ (RELAY_SETTING_DOCS)[k] ?? { kind: 'text', words: '', values: '', options: [], unset: '' };
  const held = typeof standing?.held === 'string' ? standing.held : null;
  const fromVar = typeof standing?.fromVar === 'string' ? standing.fromVar : null;
  return { system: 'relay', key: k, ...doc, value: held ?? fromVar ?? '', held: held !== null, fromVar, editable: !!standing };
};

/**
 * THE SETTINGS DOORS. Answers the route's body, or `{ error }` (staff.js STAFF_STATUS its status).
 * `/v1/staff/config {}` -> `{ groups: [{ id, title, state, settings: [...] }] }`.
 * `/v1/staff/config/set { system, key, value }` -> `{ ok, system, key, value }`, or `{ ok: false, refused }`.
 * @param {any} ctx @param {any} env @param {string} path @param {any} body @param {{ player: any, role: string, keyId?: string }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffConfig(ctx, env, path, body, who, audit) {
  const { db, nowS, subtle } = ctx;
  const me = who.player;
  if (who.role !== 'admin') {
    await audit('refused', null, { path, need: 'admin' }, { outcome: 'denied' }).run();
    return { error: 'staff-admin' };
  }

  /** The hub's answer to a relay settings order, and how its door answered. @param {{ rw: string, rk?: string, rv?: string|null }} order */
  const askRelay = async (order) => {
    const key = await signingKey(env, subtle);
    const sealed = key ? await mintRelayCfgOrder({ s: me.id, ...order }, key, { subtle, nowS }) : null;
    /** @type {any} */
    let said = null;
    const took = await pushLaw(env, (url, init) => globalThis.fetch(url, init), sealed, (answer) => { said = answer; }, (answer) => { said = answer; });
    return { took, said };
  };

  if (path === '/v1/staff/config') {
    const bound = settingsDoorBound(env);
    const [{ took, said }, rows, budget, progress, odds, jewel, limits, door] = await Promise.all([
      askRelay({ rw: 'look' }),
      db.prepare("SELECT key, at, by FROM realm_config WHERE key IN ('budget', 'progress', 'dungeons')").all(),
      budgetConfig(db),
      progressConfig(db),
      dungeonOdds(db),
      jewelParts(db),
      limitsOf(db),
      bound ? askSettingsDoor(env, '/look', {}) : null,
    ]);
    await audit('config-read', null, null, { onceIn: CONFIG_READ_ROW_S }).run();
    // a relay a version behind refuses the kind it does not know; one that answers nothing is missing
    const relayState = took && said?.settings ? 'ok' : said?.error === 'bad law' ? 'old' : 'missing';
    const rowOf = (/** @type {string} */ key) => (rows?.results ?? []).find((row) => row.key === key) ?? null;
    const realmSetting = (/** @type {keyof typeof REALM_SETTING_DOCS} */ key, /** @type {any} */ value) => {
      const row = rowOf(key);
      return { system: 'realm', key, ...REALM_SETTING_DOCS[key], value, held: !!row, by: row?.by ?? null, at: row?.at ?? null, editable: true };
    };
    return {
      groups: [
        { id: 'relay', title: 'Relay', state: relayState, settings: RELAY_CFG_KEYS.map((k) => relaySettingOf(k, relayState === 'ok' ? said.settings[k] : null)) },
        { id: 'realm', title: 'Realm', state: 'ok', settings: [realmSetting('budget', budget ?? BUDGET_DEFAULT), realmSetting('progress', progress ?? PROGRESS_LINE), realmSetting('dungeons', odds)] },
        {
          id: 'jewel',
          title: 'Jewelcrafting',
          state: 'ok',
          note: JEWEL_PARTS_NOTE,
          settings: Object.keys(JEWEL_PARTS).map((part) => ({ system: 'jewel', key: part, ...JEWEL_PART_DOCS[part], ...jewel[part], editable: true })),
        },
        {
          id: 'gems',
          title: 'Special gems',
          state: 'ok',
          note: SPECIAL_GEMS_NOTE,
          settings: Object.keys(SPECIAL_GEM_PARTS).map((part) => ({
            system: 'jewel',
            key: part,
            ...SPECIAL_GEM_DOCS[part],
            ...jewel[part],
            editable: true,
          })),
        },
        {
          id: 'limits',
          title: 'Status limits',
          state: 'ok',
          settings: Object.entries(STATUS_METRICS).map(([metric, words]) => {
            const limit = limits[metric];
            return {
              system: 'limits',
              key: metric,
              kind: 'limit',
              words: `Where the status tile for ${words} turns amber, then red.`,
              values: 'Two numbers, 0 or more, amber no higher than red.',
              options: LIMIT_OPTIONS,
              unset: '',
              value: { amber: limit?.amber ?? null, red: limit?.red ?? null },
              held: !!limit,
              by: limit?.byName ?? null,
              at: limit?.at ?? null,
              editable: true,
            };
          }),
        },
        { id: 'restart', title: 'Needs a restart', state: door?.restarting === true ? 'restarting' : 'ok', settings: RESTART_SETTINGS.map((setting) => restartSettingOf(setting, env, bound, door)) },
        ...shownGroupsOf(env, door),
      ],
    };
  }

  if (path === '/v1/staff/config/set') {
    const system = body?.system;
    const key = body?.key;
    if (system === 'relay') {
      if (!RELAY_CFG_KEYS.includes(key)) return refusedSave(audit, system, key, 'config-key');
      const value = body.value === null || body.value === '-' ? null : typeof body.value === 'string' ? body.value.trim() : undefined;
      if (value === undefined || !relayCfgOrderValueOk(value)) return refusedSave(audit, system, key, 'config-value');
      // the save's row is written before the relay is asked; one the relay refused or never took gets a second row
      await audit('config-set', null, { system, key, value }).run();
      const { took, said } = await askRelay({ rw: 'set', rk: key, rv: value });
      if (took) return { ok: true, system, key, value: typeof said?.v === 'string' ? said.v : '' };
      const refused = said?.why === 'refused' && typeof said?.refusal === 'string' ? said.refusal : null;
      const error = refused ? 'config-value' : said?.why === 'rate' ? 'rate' : 'config-relay';
      await audit('config-set-unsaid', null, { system, key, error, ...(refused ? { refused } : {}) }, { outcome: 'failed' }).run();
      return refused ? { ok: false, refused } : { error };
    }
    if (system === 'realm' || system === 'jewel') {
      const set = setterOf(system, key);
      if (!set) return refusedSave(audit, system, key, 'config-key');
      const done = await set(db, body.value, nowS, me.handle ?? me.id);
      if (!done) {
        await audit('config-set', null, { system, key, error: 'config-value' }, { outcome: 'failed' }).run();
        return { error: 'config-value' };
      }
      await audit('config-set', null, { system, key, was: done.was, value: done.config }).run();
      return { ok: true, system, key, value: done.config };
    }
    if (system === 'limits') {
      if (typeof key !== 'string' || !Object.hasOwn(STATUS_METRICS, key)) return refusedSave(audit, system, key, 'config-key');
      // the status page's own setter, its checks and its audit row (`limit-set`, with what stood before)
      const answer = await staffStatus(ctx, env, '/v1/staff/limit/set', { metric: key, amber: body.value?.amber ?? null, red: body.value?.red ?? null }, who, audit);
      if ('error' in answer) return { error: answer.error === 'body' ? 'config-value' : answer.error };
      return { ok: true, system, key, value: { amber: answer.amber, red: answer.red } };
    }
    if (system === 'restart') return setRestartSetting(env, key, body, who, audit);
    // a shown setting has no setter here or at the box's door: only a redeploy changes it
    if (system === 'shown') return refusedSave(audit, system, key, 'config-locked');
    return refusedSave(audit, String(system ?? '').slice(0, 16), key, 'config-key');
  }
  return { error: 'not-found' };
}
