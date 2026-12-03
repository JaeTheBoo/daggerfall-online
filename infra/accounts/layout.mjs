// The workerd configs that run the account service across processes on one box. A store process owns the database,
// the save bucket and the Durable Objects; each worker process runs the Worker and reaches the store over 127.0.0.1.
// SQLite has one writer, as D1 on Cloudflare has one primary, so the store is never more than one process.
//
// The store runs miniflare's own D1 and R2 objects over miniflare's own files, so `wrangler dev --persist-to` and
// `wrangler d1 migrations apply --local --persist-to` read and write the same database this does.
// Everything here is pure: a plan (what wrangler.toml binds) and paths in, a config object out (run.mjs serializes it).

/** miniflare's names for its local D1 and R2 objects; the database's file name is derived from them. */
export const D1_OBJECT = Object.freeze({ className: 'D1DatabaseObject', uniqueKey: 'miniflare-D1DatabaseObject' });
export const R2_OBJECT = Object.freeze({ className: 'R2BucketObject', uniqueKey: 'miniflare-R2BucketObject' });
/** The compatibility miniflare runs its D1 and R2 objects at. */
const STORE_COMPAT = Object.freeze({ date: '2023-07-24', flags: ['nodejs_compat', 'experimental'] });

/** The bindings the entry wrapper (entry.js) reads, never the service. */
export const ROLE_VAR = 'DFO_ROLE';
export const CTL_KEY_VAR = 'DFO_CTL_KEY';
export const OBJECTS_VAR = 'DFO_OBJECTS';
export const OBJECT_NAMES_VAR = 'DFO_OBJECT_BINDINGS';
/** The props the control socket hands the Worker, so a control route is never on the public socket. */
export const CTL_PROPS = Object.freeze({ ctl: true });

/** Default addresses. Each worker process i (from 1) serves at PORT_BASE + i and its control at CTL_BASE + i. */
export const PORT_BASE = 8800;
export const CTL_BASE = 8900;
/** The store's first port: each database, bucket and the objects take the next one. */
export const STORE_PORT = 8770;
export const RELAY_URL = 'http://127.0.0.1:8788';
/** A worker reaches the store over a Cap'n Proto connection that workerd opens with this CONNECT host, as one workerd
 *  process talks to another, not over HTTP/1.1. A read lost on the way is asked again (storeHop.js). */
export const STORE_CAPNP_HOST = 'dfo-accounts-store';
const STORE_HTTP = Object.freeze({ capnpConnectHost: STORE_CAPNP_HOST });
/** Caddy ends TLS and asks a worker over plain http, naming the browser's scheme in this header. Read on the public
 *  socket, it makes the addresses the service builds from its own (a Patreon return, a logo's) https at the realm's
 *  name. Patreon refuses a return address it does not hold exactly. */
export const FORWARDED_PROTO_HEADER = 'X-Forwarded-Proto';
const PUBLIC_HTTP = Object.freeze({ forwardedProtoHeader: FORWARDED_PROTO_HEADER });

/**
 * What one Worker's wrangler config binds, in the shape the configs below read.
 * @typedef {{
 *   name: string, compatibilityDate: string, compatibilityFlags: string[],
 *   vars: Record<string, unknown>, secrets: string[],
 *   d1: Record<string, string>, r2: Record<string, string>,
 *   objects: Record<string, { className: string, sql: boolean }>,
 *   services: Record<string, string>, analytics: string[], crons: string[],
 * }} Plan
 */

/**
 * The plan from wrangler's own reading of a config: `options` is `unstable_getMiniflareWorkerOptions(path).workerOptions`
 * and `config` is `unstable_readConfig({ config: path })`. `secrets` are the names in the env file.
 * @param {any} options @param {any} config @param {string[]} secrets
 * @returns {Plan}
 */
export function planOf(options, config, secrets = []) {
  const map = (o, f) => Object.fromEntries(Object.entries(o ?? {}).map(([k, v]) => [k, f(v)]));
  const sql = new Set((config.migrations ?? []).flatMap((m) => m.new_sqlite_classes ?? []));
  return {
    name: config.name,
    compatibilityDate: options.compatibilityDate,
    compatibilityFlags: [...(options.compatibilityFlags ?? [])],
    vars: { ...(options.bindings ?? {}) },
    secrets: [...secrets],
    d1: map(options.d1Databases, (d) => d.id),
    r2: map(options.r2Buckets, (b) => b.id),
    objects: map(options.durableObjects, (d) => ({ className: d.className, sql: d.useSQLite === true || sql.has(d.className) })),
    services: map(options.serviceBindings, (s) => (typeof s === 'string' ? s : s.name)),
    analytics: Object.keys(options.analyticsEngineDatasets ?? {}),
    crons: [...(config.triggers?.crons ?? [])],
  };
}

/** The store's ports, in a fixed order: databases, then buckets, then the objects. @param {Plan} plan */
export function storePorts(plan, base = STORE_PORT) {
  let next = base;
  return {
    d1: Object.fromEntries(Object.keys(plan.d1).map((b) => [b, next++])),
    r2: Object.fromEntries(Object.keys(plan.r2).map((b) => [b, next++])),
    objects: next,
  };
}

/** `host:port` of an http:// address, for an external service. @param {string} url */
export function hostPort(url) {
  const u = new URL(url);
  if (u.protocol !== 'http:') throw new Error(`${url}: only http:// is reached on the box`);
  return `${u.hostname}:${u.port || 80}`;
}

/** The Worker's own text and JSON vars, leaving out any name a secret also sets (a secret wins, as in wrangler). */
function varBindings(/** @type {Plan} */ plan) {
  const secret = new Set(plan.secrets);
  return Object.entries(plan.vars)
    .filter(([k]) => !secret.has(k))
    .map(([name, v]) => (typeof v === 'string' ? { name, text: v } : { name, json: JSON.stringify(v) }));
}

/** The modules every service that runs the account Worker loads: the wrapper first, then wrangler's bundle. */
function workerModules(/** @type {{ entry: string, bundle: string }} */ src) {
  return [
    { name: 'entry.js', esModule: src.entry },
    { name: 'index.js', esModule: src.bundle },
  ];
}

/** miniflare's shared modules, which its D1 and R2 objects import. */
function storeExtensions(/** @type {{ shared: string, zod: string }} */ src) {
  return [
    {
      modules: [
        { name: 'miniflare:shared', esModule: src.shared },
        { name: 'miniflare:zod', esModule: src.zod },
      ],
    },
  ];
}

/**
 * The store's services: per database and bucket miniflare's object over its disk directory, and an entry
 * (storeHop.js) naming the one object it fronts; and the Worker's own Durable Objects, fronted by the wrapper in
 * its `objects` role.
 * @param {Plan} plan @param {string} state the `--persist-to` directory
 * @param {{ entry: string, bundle: string, d1: string, r2: string, storeHop: string }} src module sources
 */
function storeServices(plan, state, src) {
  const v3 = `${state.replaceAll('\\', '/').replace(/\/$/, '')}/v3`;
  /** @type {any[]} */
  const services = [];
  const kind = (/** @type {string} */ tag, /** @type {typeof D1_OBJECT} */ object, /** @type {string} */ module, /** @type {Record<string, string>} */ ids) => {
    if (!Object.keys(ids).length) return;
    services.push({ name: `${tag}-disk`, disk: { path: `${v3}/${tag}`, writable: true } });
    services.push({
      name: `${tag}-object`,
      worker: {
        compatibilityDate: STORE_COMPAT.date,
        compatibilityFlags: [...STORE_COMPAT.flags],
        modules: [{ name: `${tag}.worker.js`, esModule: module }],
        durableObjectNamespaces: [{ className: object.className, uniqueKey: object.uniqueKey }],
        durableObjectStorage: { localDisk: `${tag}-disk` },
        bindings: [{ name: 'MINIFLARE_BLOBS', service: { name: `${tag}-disk` } }],
      },
    });
    for (const [binding, id] of Object.entries(ids)) {
      services.push({
        name: `${tag}-entry-${binding}`,
        worker: {
          compatibilityDate: STORE_COMPAT.date,
          modules: [{ name: 'store-hop.js', esModule: src.storeHop }],
          bindings: [
            { name: 'MINIFLARE_NAMESPACE', text: id },
            { name: 'DFO_HOP', text: 'object' },
            { name: 'MINIFLARE_OBJECT', durableObjectNamespace: { className: object.className, serviceName: `${tag}-object` } },
          ],
        },
      });
    }
  };
  kind('d1', D1_OBJECT, src.d1, plan.d1);
  kind('r2', R2_OBJECT, src.r2, plan.r2);
  const names = Object.keys(plan.objects);
  if (names.length) {
    services.push({ name: 'do-disk', disk: { path: `${v3}/do`, writable: true } });
    services.push({
      name: 'objects',
      worker: {
        compatibilityDate: plan.compatibilityDate,
        compatibilityFlags: [...plan.compatibilityFlags],
        modules: workerModules(src),
        durableObjectNamespaces: Object.values(plan.objects).map(({ className, sql }) => ({
          className,
          uniqueKey: `${plan.name}-${className}`,
          ...(sql ? { enableSql: true } : {}),
        })),
        durableObjectStorage: { localDisk: 'do-disk' },
        bindings: [
          ...varBindings(plan),
          ...storageBindings(plan, (tag, b) => ({ name: `${tag}-entry-${b}` })),
          ...Object.entries(plan.objects).map(([name, { className }]) => ({ name, durableObjectNamespace: { className } })),
          { name: ROLE_VAR, text: 'objects' },
          { name: OBJECT_NAMES_VAR, json: JSON.stringify(names) },
        ],
      },
    });
  }
  return services;
}

/** The D1 and R2 bindings, each pointed at the service `at` names. @param {Plan} plan */
function storageBindings(plan, /** @type {(tag: string, binding: string) => { name: string }} */ at) {
  return [
    ...Object.keys(plan.d1).map((name) => ({
      name,
      wrapped: { moduleName: 'cloudflare-internal:d1-api', innerBindings: [{ name: 'fetcher', service: at('d1', name) }] },
    })),
    ...Object.keys(plan.r2).map((name) => ({ name, r2Bucket: at('r2', name) })),
  ];
}

/**
 * The store process's config: the database, the bucket and the objects, each on its own 127.0.0.1 port.
 * @param {Plan} plan @param {{ state: string, storePort?: number, host?: string }} at
 * @param {{ entry: string, bundle: string, d1: string, r2: string, storeHop: string, shared: string, zod: string }} src
 */
export function storeConfig(plan, at, src) {
  const ports = storePorts(plan, at.storePort);
  const host = at.host ?? '127.0.0.1';
  const sockets = [
    ...Object.entries(ports.d1).map(([b, port]) => ({ name: `d1-${b}`, address: `${host}:${port}`, http: STORE_HTTP, service: { name: `d1-entry-${b}` } })),
    ...Object.entries(ports.r2).map(([b, port]) => ({ name: `r2-${b}`, address: `${host}:${port}`, http: STORE_HTTP, service: { name: `r2-entry-${b}` } })),
    ...(Object.keys(plan.objects).length ? [{ name: 'objects', address: `${host}:${ports.objects}`, http: STORE_HTTP, service: { name: 'objects' } }] : []),
  ];
  return { services: storeServices(plan, at.state, src), sockets, extensions: storeExtensions(src) };
}

/** Every binding a worker process's Worker gets but the vars: the store's, the services', the secrets and the wrapper's. */
function workerBindings(/** @type {Plan} */ plan, /** @type {{ local: boolean }} */ how) {
  return [
    ...varBindings(plan),
    ...plan.secrets.map((name) => ({ name, fromEnvironment: name })),
    ...storageBindings(plan, (tag, b) => ({ name: how.local ? `${tag}-entry-${b}` : tag === 'd1' ? `d1-hop-${b}` : `${tag}-${b}` })),
    ...(how.local
      ? Object.entries(plan.objects).map(([name, { className }]) => ({ name, durableObjectNamespace: { className } }))
      : Object.keys(plan.objects).length
        ? [{ name: OBJECTS_VAR, service: { name: 'objects' } }]
        : []),
    ...Object.entries(plan.services).map(([name, service]) => ({ name, service: { name: `svc-${service}` } })),
    { name: ROLE_VAR, text: 'worker' },
    { name: CTL_KEY_VAR, fromEnvironment: CTL_KEY_VAR },
    { name: OBJECT_NAMES_VAR, json: JSON.stringify(Object.keys(plan.objects)) },
  ];
}

/** The public socket and the control socket, both on 127.0.0.1; run.mjs moves them per process (--socket-addr). */
function workerSockets(/** @type {{ port?: number, ctl?: number, host?: string }} */ at) {
  const host = at.host ?? '127.0.0.1';
  return [
    { name: 'http', address: `${host}:${at.port ?? PORT_BASE + 1}`, http: PUBLIC_HTTP, service: { name: 'accounts' } },
    { name: 'ctl', address: `${host}:${at.ctl ?? CTL_BASE + 1}`, http: {}, service: { name: 'accounts', props: { json: JSON.stringify(CTL_PROPS) } } },
  ];
}

/** The services a Worker reaches past the store: the other Workers it binds, and the internet. */
function outboundServices(/** @type {Plan} */ plan, /** @type {Record<string, string>} */ serviceUrls) {
  return [
    ...[...new Set(Object.values(plan.services))].map((service) => {
      const url = serviceUrls[service];
      if (!url) throw new Error(`no address for the service binding to ${service}`);
      return { name: `svc-${service}`, external: { address: hostPort(url), http: {} } };
    }),
    { name: 'internet', network: { allow: ['public'], tlsOptions: { trustBrowserCas: true } } },
  ];
}

/**
 * A worker process's config: the Worker, its store reached over 127.0.0.1, and its two sockets.
 * @param {Plan} plan
 * @param {{ storePort?: number, storeHost?: string, port?: number, ctl?: number, host?: string, services: Record<string, string> }} at
 * @param {{ entry: string, bundle: string, storeHop: string }} src
 */
export function workerConfig(plan, at, src) {
  const ports = storePorts(plan, at.storePort);
  const storeHost = at.storeHost ?? '127.0.0.1';
  const external = (/** @type {string} */ name, /** @type {number} */ port) => ({ name, external: { address: `${storeHost}:${port}`, http: STORE_HTTP } });
  const services = [
    {
      name: 'accounts',
      worker: {
        compatibilityDate: plan.compatibilityDate,
        compatibilityFlags: [...plan.compatibilityFlags],
        modules: workerModules(src),
        bindings: workerBindings(plan, { local: false }),
        globalOutbound: { name: 'internet' },
      },
    },
    ...Object.entries(ports.d1).map(([b, port]) => external(`d1-${b}`, port)),
    ...Object.keys(ports.d1).map((b) => ({
      name: `d1-hop-${b}`,
      worker: {
        compatibilityDate: STORE_COMPAT.date,
        modules: [{ name: 'store-hop.js', esModule: src.storeHop }],
        bindings: [
          { name: 'DFO_HOP', text: 'store' },
          { name: 'STORE', service: { name: `d1-${b}` } },
        ],
      },
    })),
    ...Object.entries(ports.r2).map(([b, port]) => external(`r2-${b}`, port)),
    ...(Object.keys(plan.objects).length ? [external('objects', ports.objects)] : []),
    ...outboundServices(plan, at.services),
  ];
  return { services, sockets: workerSockets(at) };
}

/**
 * Everything in one process, as `wrangler dev` runs it: the store's services and the Worker bound to them directly.
 * @param {Plan} plan
 * @param {{ state: string, port?: number, ctl?: number, host?: string, services: Record<string, string> }} at
 * @param {{ entry: string, bundle: string, d1: string, r2: string, storeHop: string, shared: string, zod: string }} src
 */
export function soloConfig(plan, at, src) {
  const store = storeServices({ ...plan, objects: {} }, at.state, src);
  const names = Object.values(plan.objects);
  const services = [
    ...store,
    ...(names.length ? [{ name: 'do-disk', disk: { path: `${at.state.replaceAll('\\', '/').replace(/\/$/, '')}/v3/do`, writable: true } }] : []),
    {
      name: 'accounts',
      worker: {
        compatibilityDate: plan.compatibilityDate,
        compatibilityFlags: [...plan.compatibilityFlags],
        modules: workerModules(src),
        bindings: workerBindings(plan, { local: true }),
        durableObjectNamespaces: names.map(({ className, sql }) => ({ className, uniqueKey: `${plan.name}-${className}`, ...(sql ? { enableSql: true } : {}) })),
        ...(names.length ? { durableObjectStorage: { localDisk: 'do-disk' } } : {}),
        globalOutbound: { name: 'internet' },
      },
    },
    ...outboundServices(plan, at.services),
  ];
  return { services, sockets: workerSockets(at), extensions: storeExtensions(src) };
}

/**
 * Whether a five-field cron string (minute hour day month weekday, UTC) fires at `date`. It reads what wrangler.toml's
 * triggers can say: `*`, numbers, lists, ranges and steps. Names (MON, JAN) and Quartz forms (L, W, #) are refused.
 * @param {string} cron @param {Date} date
 */
export function cronFires(cron, date) {
  const fields = cron.trim().split(/\s+/);
  if (fields.length !== 5) throw new Error(`cron "${cron}": five fields expected`);
  const now = [date.getUTCMinutes(), date.getUTCHours(), date.getUTCDate(), date.getUTCMonth() + 1, date.getUTCDay()];
  const spans = [[0, 59], [0, 23], [1, 31], [1, 12], [0, 7]];
  const hit = fields.map((f, i) => fieldHas(f, spans[i][0], spans[i][1], i === 4 && now[i] === 0 ? [0, 7] : [now[i]]));
  const [minute, hour, day, month, weekday] = hit;
  if (!minute || !hour || !month) return false;
  // As in cron: with both day fields restricted either may match; with one `*`, only the other counts.
  const dayAny = fields[2] === '*';
  const weekAny = fields[4] === '*';
  if (dayAny || weekAny) return day && weekday;
  return day || weekday;
}

/** Whether one cron field allows any of `values`. */
function fieldHas(/** @type {string} */ field, /** @type {number} */ lo, /** @type {number} */ hi, /** @type {number[]} */ values) {
  return field.split(',').some((part) => {
    const m = /^(\*|\d+(?:-\d+)?)(?:\/(\d+))?$/.exec(part);
    if (!m) throw new Error(`cron field "${field}" is not one this box runs`);
    const step = m[2] ? Number(m[2]) : 1;
    let [from, to] = m[1] === '*' ? [lo, hi] : m[1].split('-').map(Number);
    if (to === undefined) to = m[2] ? hi : from;
    if (from < lo || to > hi || from > to || step < 1) throw new Error(`cron field "${field}" is out of range`);
    return values.some((v) => v >= from && v <= to && (v - from) % step === 0);
  });
}

/**
 * The names and values an env file sets: `KEY=value` lines, `#` comments and blank lines skipped, one pair of quotes
 * taken off a value. @param {string} text
 */
export function parseEnvFile(text) {
  /** @type {Record<string, string>} */
  const out = {};
  for (const line of text.split(/\r?\n/)) {
    const m = /^\s*(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*?)\s*$/.exec(line);
    if (!m || line.trim().startsWith('#')) continue;
    const v = m[2];
    out[m[1]] = /^(['"]).*\1$/.test(v) ? v.slice(1, -1) : v;
  }
  return out;
}
