// @ts-check
// The staff page's Settings tab: every setting the servers take while they run, read in one answer with what each
// controls, and changed one at a time. The relay's settings are its hub's (net/relayCfg.js), read and set with a signed
// order of their own kind (net/identityToken.js mintRelayCfgOrder, server/src/relaySettings.js); the realm's budget and
// progression lines are this service's own rows (budget.js, progress.js); the status tiles' limits are staffStatus.js's.
// A last group names the settings that need a restart or a redeploy, read only. Every read and every change is an
// Admin's alone, asked here as well as at the game door, because the panel's own sessions reach these routes too.
import { pushLaw } from './sanctions.js';
import { signingKey } from './signing.js';
import { mintRelayCfgOrder, relayCfgOrderValueOk } from '../../src/net/identityToken.js';
import { RELAY_CFG_KEYS } from '../../src/net/relayCfg.js';
import { GRANT_MODES } from '../../src/net/grantLaw.js';
import { EVENT_KILL_MODES } from '../../src/net/eventKillLaw.js';
import { BOSS_BLOWS_MODES } from '../../src/net/bossBlowLaw.js';
import { STOCK_LAW_WORDS } from '../../src/net/realm/stockBook.js';
import { BODY_LINE_MAX } from '../../src/net/bossBody.js';
import { budgetConfig, setBudgetConfig, BUDGET_DEFAULT } from './budget.js';
import { progressConfig, setProgressConfig, PROGRESS_LINE } from './progress.js';
import { staffStatus, limitsOf, STATUS_METRICS } from './staffStatus.js';

export const CONFIG_ROUTES = Object.freeze(['/v1/staff/config', '/v1/staff/config/set']);
/** The settings doors' own refusals: a setting no group names, a value its law will not read, a relay that did not answer. */
export const CONFIG_STATUS = Object.freeze({ 'config-key': 400, 'config-value': 400, 'config-relay': 503 });
/** A read of the settings is written in the audit log once in this, a member. */
const CONFIG_READ_ROW_S = 10 * 60;

const SWITCH = ['on', 'off'];
const discordRole = (family) => ({ kind: 'text', words: `The Discord role the ${family} herald pings.`, values: 'A Discord role id: 15 to 21 digits.' });
const discordThread = (family) => ({
  kind: 'text',
  words: `The Discord thread the ${family} herald posts its cards to. Unset, the gate's thread, else the channel.`,
  values: 'A Discord thread id: 15 to 21 digits.',
});

/**
 * What each of the relay's settings controls, the input its value takes (`switch`, `choice` with its `choices`,
 * `text`, `json`), and its valid values in words: the hover text. The relay's own law refuses anything else.
 */
export const RELAY_SETTING_DOCS = Object.freeze({
  bossBody: {
    kind: 'json',
    words: "The line a big boss fight's body count runs by: how deep a blow digs and how fast it heals. Unset, it counts nothing.",
    values: `JSON {enforce, body: {depth, perS}, hull: {depth, perS}}, each number 0 to ${BODY_LINE_MAX}.`,
  },
  gateRole: discordRole("Dagon's Breach"),
  serpentRole: discordRole('Sea Serpent'),
  sdRole: discordRole('Abyss Dungeon'),
  ktRole: { ...discordRole('Sky-Ketch'), words: "The Discord role the Sky-Ketch herald pings. Unset, the gate's role." },
  gateThread: discordThread("Dagon's Breach"),
  serpentThread: discordThread('Sea Serpent'),
  sdThread: discordThread('Abyss Dungeon'),
  egThread: discordThread('Elite Breach'),
  ktThread: discordThread('Sky-Ketch'),
  egDrain: { kind: 'switch', choices: SWITCH, words: "Shuts the Spire's road while a deploy drains it: no new Elite Breach opens.", values: 'on or off' },
  groundGate: { kind: 'switch', choices: SWITCH, words: 'A ground room refuses a game build made for an older ground.', values: 'on or off' },
  grantMode: { kind: 'choice', choices: [...GRANT_MODES], words: 'The spawn grants law: measure counts, enforce refuses, off does nothing.', values: GRANT_MODES.join(', ') },
  grantRoll: { kind: 'switch', choices: SWITCH, words: "An encounter's spawn grant rolls its monster species from its seed.", values: 'on or off' },
  grantStrip: { kind: 'switch', choices: SWITCH, words: 'The relay drops a monster record that no spawn grant stands for.', values: 'on or off' },
  grantDoor: { kind: 'switch', choices: SWITCH, words: 'A monsters room refuses a game build that does not stand on spawn grants.', values: 'on or off' },
  cellSeed: { kind: 'choice', choices: ['off', '1', '2', '3', '4'], words: 'The level the cell directory seeds its tree at. Off keeps the tree fixed at its first level.', values: 'off, or 1 to 4' },
  leaseDoor: { kind: 'switch', choices: SWITCH, words: 'Lease rooms refuse a game that hands on no lease from the hub.', values: 'on or off' },
  lootDoor: { kind: 'switch', choices: SWITCH, words: 'Loot rooms refuse a game build that reads less loot than the relay.', values: 'on or off' },
  sdCollapse: {
    kind: 'switch',
    choices: SWITCH,
    words: "The first party to break an Abyss Dungeon's Hour collapses it for everyone. Off: each party's win closes its own Hour.",
    values: 'on or off',
  },
  ownMode: {
    kind: 'text',
    words: "Each value group's mode in the characters' homes. The account service keeps its own; change both.",
    values: 'page, measure, or pairs such as gold:measure,skills:server (groups: gold, items, skills, level, spells, standing)',
  },
  claims: { kind: 'choice', choices: ['off', 'log', 'on'], words: 'How the homes answer gains: log pays and counts, on holds them.', values: 'off, log or on' },
  moves: { kind: 'choice', choices: ['off', 'log', 'on'], words: 'The step watch: log counts steps past their speed, on also puts the body back.', values: 'off, log or on' },
  eventKills: {
    kind: 'choice',
    choices: [...EVENT_KILL_MODES],
    words: "Who credits a world event's kills: the page, log to compare, or the game server. The account service keeps its own; change both.",
    values: EVENT_KILL_MODES.join(', '),
  },
  arenaPvp: { kind: 'choice', choices: ['open', 'queue', 'closed'], words: "The arena's player bouts: queue shuts matchmaking, closed shuts private sessions too.", values: 'open, queue or closed' },
  stockLaw: { kind: 'text', words: "What the homes hold of coin and trade past the stock's proof.", values: `none, all, or any of ${STOCK_LAW_WORDS.join(', ')} joined by commas` },
  bossBlows: {
    kind: 'choice',
    choices: [...BOSS_BLOWS_MODES],
    words: 'Who rolls blows on a big boss: the page, log to compare, or the game server.',
    values: BOSS_BLOWS_MODES.join(', '),
  },
});

/** The realm's lines this service keeps, each JSON its own law reads. */
const REALM_DOCS = Object.freeze({
  budget: {
    kind: 'json',
    words: 'The wealth budget: the gold an hour of play may add at each level band, and whether going past it holds trade.',
    values: 'JSON {enforce, bands: [{upTo, rate, cap}]}: 1 to 12 bands, whole numbers, each upTo higher than the last.',
  },
  progress: {
    kind: 'json',
    words: "The progression claims' buckets (renown, raids, bounties and more), and whether going past them is refused.",
    values: 'JSON {enforce, streams: {name: {rate, cap}}} with every stream named, whole numbers.',
  },
});

/** The settings read at start alone: changing one needs a restart or a redeploy, so the page shows them read only. */
export const FIXED_SETTINGS = Object.freeze([
  { name: 'STAFF_GAME_DOOR', where: 'account', words: "Whether the staff page's game door opens (the beta's alone)." },
  { name: 'DISCORD_LOGIN', where: 'account', words: 'How players sign in: only through Discord, or Discord beside the other ways.' },
  { name: 'OWN_MODE', where: 'account', words: "The account service's own copy of the homes' value group modes." },
  { name: 'EVENT_KILLS', where: 'account', words: "The account service's own copy of who credits a world event's kills." },
  { name: 'HOME_DOOR', where: 'account', words: 'Whether the vault takes a character home that asks without a lease.' },
  { name: 'LOST_SPOILS', where: 'account', words: "Who sends a boss's lost spoils: the page or the home." },
  { name: 'STAFF_METRICS', where: 'account', words: "Whether the servers count the staff's measure and this service keeps it." },
  { name: 'MOD_AI', where: 'account', words: 'Whether the chat reviewer reads public chat for moderation.' },
  { name: 'CHAR_HOME', where: 'relay', words: 'Whether each realm character lives in its own home on the relay.' },
  { name: 'HANDOVER', where: 'relay', words: 'How a player crosses from one cell room to the next.' },
  { name: 'REGION_SHARDS', where: 'relay', words: "How many shards the hub's region rooms split into." },
  { name: 'GS_FOES', where: 'game server', words: "Whether the game server runs each dungeon's monsters." },
  { name: 'GS_REACH', where: 'game server', words: "How far the game server's rooms reach past the Bay's public dungeons." },
  { name: 'GS_VITALS', where: 'game server', words: "How the game server's dungeons count a player's health: enforce or measure." },
]);

/** A relay setting as the page reads it, from the hub's look (`state` ok), or with no value when the hub did not answer. */
const relaySettingOf = (/** @type {string} */ k, /** @type {any} */ standing) => {
  const doc = /** @type {any} */ (RELAY_SETTING_DOCS)[k] ?? { kind: 'text', words: '', values: '' };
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
    const [{ took, said }, rows, budget, progress, limits] = await Promise.all([
      askRelay({ rw: 'look' }),
      db.prepare("SELECT key, at, by FROM realm_config WHERE key IN ('budget', 'progress')").all(),
      budgetConfig(db),
      progressConfig(db),
      limitsOf(db),
    ]);
    await audit('config-read', null, null, { onceIn: CONFIG_READ_ROW_S }).run();
    // a relay a version behind refuses the kind it does not know; one that answers nothing is missing
    const relayState = took && said?.settings ? 'ok' : said?.error === 'bad law' ? 'old' : 'missing';
    const rowOf = (/** @type {string} */ key) => (rows?.results ?? []).find((row) => row.key === key) ?? null;
    const realmSetting = (/** @type {'budget'|'progress'} */ key, /** @type {any} */ value) => {
      const row = rowOf(key);
      return { system: 'realm', key, ...REALM_DOCS[key], value, held: !!row, by: row?.by ?? null, at: row?.at ?? null, editable: true };
    };
    return {
      groups: [
        { id: 'relay', title: 'Relay', state: relayState, settings: RELAY_CFG_KEYS.map((k) => relaySettingOf(k, relayState === 'ok' ? said.settings[k] : null)) },
        { id: 'realm', title: 'Realm', state: 'ok', settings: [realmSetting('budget', budget ?? BUDGET_DEFAULT), realmSetting('progress', progress ?? PROGRESS_LINE)] },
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
              values: 'Two numbers, 0 or more, amber no higher than red. Leave both empty for none.',
              value: { amber: limit?.amber ?? null, red: limit?.red ?? null },
              held: !!limit,
              by: limit?.byName ?? null,
              at: limit?.at ?? null,
              editable: true,
            };
          }),
        },
        {
          id: 'fixed',
          title: 'Needs a restart',
          state: 'ok',
          settings: FIXED_SETTINGS.map((setting) => ({
            system: 'fixed',
            key: setting.name,
            kind: 'fixed',
            words: `${setting.words} Read at start: changing it needs a restart or a redeploy.`,
            values: setting.where === 'account' ? '' : `Held in the ${setting.where}'s own config.`,
            value: setting.where === 'account' && typeof env?.[setting.name] === 'string' ? env[setting.name] : null,
            where: setting.where,
            editable: false,
          })),
        },
      ],
    };
  }

  if (path === '/v1/staff/config/set') {
    const system = body?.system;
    const key = body?.key;
    if (system === 'relay') {
      if (!RELAY_CFG_KEYS.includes(key)) return { error: 'config-key' };
      const value = body.value === null || body.value === '-' ? null : typeof body.value === 'string' ? body.value.trim() : undefined;
      if (value === undefined || !relayCfgOrderValueOk(value)) return { error: 'config-value' };
      const { took, said } = await askRelay({ rw: 'set', rk: key, rv: value });
      const refused = said?.why === 'refused' && typeof said?.refusal === 'string' ? said.refusal : null;
      await audit('config-set', null, { system, key, value, now: took ? (said?.v ?? null) : null, ...(refused ? { refused } : {}) }, { outcome: took ? 'ok' : 'failed' }).run();
      if (refused) return { ok: false, refused };
      if (!took) return { error: said?.why === 'rate' ? 'rate' : 'config-relay' };
      return { ok: true, system, key, value: typeof said?.v === 'string' ? said.v : '' };
    }
    if (system === 'realm') {
      if (key !== 'budget' && key !== 'progress') return { error: 'config-key' };
      const set = key === 'budget' ? setBudgetConfig : setProgressConfig;
      const done = await set(db, body.value, nowS, me.handle ?? me.id);
      if (!done) {
        await audit('config-set', null, { system, key, error: 'config-value' }, { outcome: 'failed' }).run();
        return { error: 'config-value' };
      }
      await audit('config-set', null, { system, key, was: done.was, value: done.config }).run();
      return { ok: true, system, key, value: done.config };
    }
    if (system === 'limits') {
      if (typeof key !== 'string' || !Object.hasOwn(STATUS_METRICS, key)) return { error: 'config-key' };
      // the status page's own setter, its checks and its audit row (`limit-set`, with what stood before)
      const answer = await staffStatus(ctx, env, '/v1/staff/limit/set', { metric: key, amber: body.value?.amber ?? null, red: body.value?.red ?? null }, who, audit);
      if ('error' in answer) return { error: answer.error === 'body' ? 'config-value' : answer.error };
      return { ok: true, system, key, value: { amber: answer.amber, red: answer.red } };
    }
    return { error: 'config-key' };
  }
  return { error: 'not-found' };
}
