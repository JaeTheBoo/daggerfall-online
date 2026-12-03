// The account Worker as the box runs it. This wraps wrangler's bundle of server-account/src/index.js and adds only
// what Cloudflare gives a Worker and production workerd does not:
//   - a control socket (ctx.props.ctl) where the supervisor fires each cron, since workerd runs no schedule;
//   - a metrics sink in the isolate, so each request's point (metrics.js `measured`) can be read back per process;
//   - in a worker process, each Durable Object binding reached at the store process, where the one object lives.
// On Cloudflare none of this exists: the deploy bundles server-account/src/index.js alone.
import worker from './index.js';

export * from './index.js';

/** The header the supervisor proves itself with on the control socket. */
const KEY_HEADER = 'x-dfo-ctl';
/** The headers that name an object's binding and name at the store. */
const BINDING_HEADER = 'x-dfo-binding';
const OBJECT_HEADER = 'x-dfo-object';
/** Wall-time buckets for the sink, ms: each bucket is twice the one before. */
const BUCKETS = 24;

/** The service's env with this box's replacements, made once an isolate. */
const envs = new WeakMap();
/** This isolate's metrics points, by route. */
const sink = metricsSink();

/** A Durable Object namespace whose objects live in the store process. A stub answers `fetch` only. */
function remoteNamespace(/** @type {any} */ store, /** @type {string} */ binding) {
  const stub = (/** @type {string} */ name) => ({
    fetch(/** @type {any} */ input, /** @type {any} */ init) {
      const req = new Request(input, init);
      const headers = new Headers(req.headers);
      headers.set(BINDING_HEADER, binding);
      headers.set(OBJECT_HEADER, name);
      return store.fetch(new Request(req, { headers }));
    },
  });
  const id = (/** @type {string} */ name) => ({ name, toString: () => name, equals: (/** @type {any} */ o) => o?.name === name });
  return {
    idFromName: (/** @type {unknown} */ name) => id(String(name)),
    get: (/** @type {{ name: string }} */ oid) => stub(oid.name),
    getByName: (/** @type {unknown} */ name) => stub(String(name)),
  };
}

/** The env the service sees: METRICS kept here, and each object binding pointed at the store where one is bound. */
function serviceEnv(/** @type {any} */ env) {
  let out = envs.get(env);
  if (out) return out;
  out = { ...env, METRICS: sink };
  if (env.DFO_OBJECTS) for (const name of env.DFO_OBJECT_BINDINGS ?? []) out[name] = remoteNamespace(env.DFO_OBJECTS, name);
  envs.set(env, out);
  return out;
}

/** Points kept as sums and a wall-time histogram per route and status: enough for a rate, a mean and percentiles. */
function metricsSink() {
  /** @type {Map<string, any>} */
  let rows = new Map();
  let since = Date.now();
  return {
    writeDataPoint(/** @type {any} */ p) {
      const route = String(p?.blobs?.[0] ?? p?.indexes?.[0] ?? 'other');
      const status = String(p?.blobs?.[2] ?? '');
      const d = p?.doubles ?? [];
      const key = `${route} ${status}`;
      let row = rows.get(key);
      if (!row) {
        row = { route, status, n: 0, wallMs: 0, wallMax: 0, d1Ms: 0, statements: 0, rowsRead: 0, rowsWritten: 0, hist: new Array(BUCKETS).fill(0) };
        rows.set(key, row);
      }
      const wall = Number(d[0]) || 0;
      row.n += 1;
      row.wallMs += wall;
      row.wallMax = Math.max(row.wallMax, wall);
      row.statements += Number(d[2]) || 0;
      row.rowsWritten += Number(d[3]) || 0;
      row.d1Ms += Number(d[4]) || 0;
      row.rowsRead += Number(d[5]) || 0;
      row.hist[Math.min(BUCKETS - 1, wall < 1 ? 0 : Math.floor(Math.log2(wall)) + 1)] += 1;
    },
    /** The rows since the last reset, and optionally start again. */
    take(/** @type {boolean} */ reset) {
      const out = { since, until: Date.now(), rows: [...rows.values()] };
      if (reset) {
        rows = new Map();
        since = Date.now();
      }
      return out;
    },
  };
}

/** The control socket's routes: a cron fired, the sink read, a ping. Each needs the supervisor's key. */
async function control(/** @type {Request} */ request, /** @type {any} */ env, /** @type {any} */ ctx) {
  const key = env.DFO_CTL_KEY;
  if (typeof key !== 'string' || key.length < 16 || request.headers.get(KEY_HEADER) !== key) return Response.json({ error: 'key' }, { status: 403 });
  const url = new URL(request.url);
  if (url.pathname === '/ping') return Response.json({ ok: true, role: env.DFO_ROLE });
  if (url.pathname === '/metrics') return Response.json(sink.take(url.searchParams.get('reset') === '1'));
  if (url.pathname === '/cron' && request.method === 'POST') {
    const body = /** @type {any} */ (await request.json().catch(() => null));
    if (typeof body?.cron !== 'string') return Response.json({ error: 'cron' }, { status: 400 });
    const started = Date.now();
    const controller = { cron: body.cron, scheduledTime: Number(body.scheduledTime) || started, noRetry() {} };
    try {
      const jobs = await worker.scheduled(controller, serviceEnv(env), ctx);
      return Response.json({ ok: true, ms: Date.now() - started, jobs: Array.isArray(jobs) ? jobs : undefined });
    } catch (e) {
      return Response.json({ ok: false, ms: Date.now() - started, error: String(/** @type {any} */ (e)?.stack ?? e) }, { status: 500 });
    }
  }
  return Response.json({ error: 'route' }, { status: 404 });
}

/** The store's front to its Durable Objects: the binding and name the stub sent, the request passed on without them. */
function toObject(/** @type {Request} */ request, /** @type {any} */ env) {
  const binding = request.headers.get(BINDING_HEADER) ?? '';
  const name = request.headers.get(OBJECT_HEADER);
  if (!(env.DFO_OBJECT_BINDINGS ?? []).includes(binding) || name === null) return Response.json({ error: 'object' }, { status: 404 });
  const headers = new Headers(request.headers);
  headers.delete(BINDING_HEADER);
  headers.delete(OBJECT_HEADER);
  const ns = env[binding];
  return ns.get(ns.idFromName(name)).fetch(new Request(request, { headers }));
}

export default {
  fetch(/** @type {Request} */ request, /** @type {any} */ env, /** @type {any} */ ctx) {
    if (env.DFO_ROLE === 'objects') return toObject(request, env);
    if (ctx?.props?.ctl === true) return control(request, env, ctx);
    return worker.fetch(request, serviceEnv(env), ctx);
  },
};
