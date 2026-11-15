// The website's public feeds on the account service: the news and the servers' status.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import {
  siteNews,
  siteStatus,
  statusDays,
  siteStatusMinute,
  sweepSiteStatus,
  relayHealth,
  SITE_NEWS_MAX,
  SITE_NEWS_KEPT_S,
  SITE_STATUS_KEPT_S,
  SITE_READS_MAX,
  STATUS_BUCKET_S,
  STATUS_DAYS,
  STATUS_KEEP_S,
  STATUS_DB_SLOW_MS,
  _resetSiteFeedsForTests,
} from '../../server-account/src/siteFeeds.js';
import { SITE_OPEN_ROUTES, SITE_PATHS, SITE_NEWS_PATH, SITE_STATUS_PATH } from '../../server-account/src/siteRoutes.js';
import { ROUTES } from '../../server-account/src/service.js';
import { MINUTE_JOBS, HOUR_JOBS, SITE_JOBS, jobsFor, runCron, CRON_SITE } from '../../server-account/src/cron.js';
import { SITE_SWEEP_EVERY_S, _resetSiteClockForTests } from '../../server-account/src/site.js';

const get = (stood, path, ip = '203.0.113.7') => stood.fetch(`https://accounts.invalid${path}`, { headers: { 'cf-connecting-ip': ip } });
const post = (raw, id, at, title = `Update ${id}`, notes = '# Patch Notes\n\n- A line.') =>
  raw.prepare('INSERT INTO site_news (id, at, update_no, title, notes) VALUES (?, ?, ?, ?, ?)').run(id, at, null, title, notes);
const row = (raw, bucket, dbMs = 5, relay = 1, online = 0) =>
  raw.prepare('INSERT INTO site_status (bucket, db_ms, relay, online) VALUES (?, ?, ?, ?)').run(bucket, dbMs, relay, online);

test('SITE-FEEDS the paths are the service\'s routes and take no session', () => {
  for (const path of [SITE_NEWS_PATH, SITE_STATUS_PATH]) assert.ok(SITE_OPEN_ROUTES.has(path), path);
  for (const path of SITE_PATHS) assert.ok(ROUTES.has(path), path);
  assert.equal(SITE_NEWS_PATH, '/v1/site/news');
  assert.equal(SITE_STATUS_PATH, '/v1/site/status');
});

test('SITE-FEEDS off, both answer 503 and the clock writes nothing', async () => {
  const stood = await standService();
  for (const path of [SITE_NEWS_PATH, SITE_STATUS_PATH]) {
    const res = await get(stood, path);
    assert.equal(res.status, 503);
    assert.deepEqual(await res.json(), { error: 'site-closed' });
  }
  assert.equal(await siteStatusMinute({ db: stood.env.DB, nowS: 1_800_000_000 }, stood.env), 0);
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM site_status').get().n, 0);
});

test('SITE-FEEDS a read is GET alone, and one address is bounded', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  const posted = await stood.call(SITE_NEWS_PATH, {});
  assert.deepEqual([posted.status, posted.body], [405, { error: 'method' }]);
  for (let i = 0; i < SITE_READS_MAX; i++) assert.equal((await get(stood, SITE_NEWS_PATH, '198.51.100.9')).status, 200);
  assert.equal((await get(stood, SITE_NEWS_PATH, '198.51.100.9')).status, 429);
  assert.equal((await get(stood, SITE_NEWS_PATH, '198.51.100.10')).status, 200, 'another address is not held');
});

test('SITE-FEEDS the news: newest first, bounded, kept a window, and a browser may keep it as long', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  const raw = stood.env.DB._raw;
  assert.deepEqual(await siteNews(stood.env.DB), { posts: [] });
  for (let i = 0; i < SITE_NEWS_MAX + 3; i++) post(raw, `app-v0.1.${100 + i}`, 1_800_000_000 + i);
  const first = await get(stood, SITE_NEWS_PATH);
  assert.equal(first.status, 200);
  assert.equal(first.headers.get('cache-control'), `public, max-age=${SITE_NEWS_KEPT_S}`);
  assert.equal(first.headers.get('access-control-allow-origin'), '*');
  const { posts } = await first.json();
  assert.equal(posts.length, SITE_NEWS_MAX);
  assert.deepEqual(posts[0], { id: `app-v0.1.${100 + SITE_NEWS_MAX + 2}`, at: 1_800_000_000 + SITE_NEWS_MAX + 2, update: null, title: `Update app-v0.1.${100 + SITE_NEWS_MAX + 2}`, notes: '# Patch Notes\n\n- A line.' });
  assert.ok(posts.every((item, i) => i === 0 || posts[i - 1].at > item.at), 'newest first');
  post(raw, 'app-v0.1.999', 1_900_000_000);
  assert.equal((await (await get(stood, SITE_NEWS_PATH)).json()).posts[0].id, posts[0].id, 'kept inside its window');
  _resetSiteFeedsForTests();
  assert.equal((await (await get(stood, SITE_NEWS_PATH)).json()).posts[0].id, 'app-v0.1.999', 'a fresh isolate reads again');
});

test('SITE-FEEDS a cold or expired feed is read once however many ask at once, and a failed refresh serves what was kept', async (t) => {
  t.mock.method(console, 'warn', () => {});
  const stood = await standService({ SITE_FEEDS: 'on', SITE_ONLINE: 'on' });
  const raw = stood.env.DB._raw;
  post(raw, 'app-v0.1.1', 1_800_000_000);
  row(raw, Math.floor(Date.now() / 1000 / STATUS_BUCKET_S) - 1);
  _resetSiteFeedsForTests();
  const real = stood.env.DB;
  let asked = 0;
  const lag = (stmt) => new Proxy(stmt, {
    get(target, key) {
      if (key === 'bind') return (...args) => lag(target.bind(...args));
      if (key === 'first' || key === 'all' || key === 'run') {
        return async (...args) => {
          asked += 1;
          await new Promise((go) => setTimeout(go, 5));
          return target[key](...args);
        };
      }
      const value = Reflect.get(target, key);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });
  stood.env.DB = new Proxy(real, {
    get(target, key) {
      if (key === 'prepare') return (sql) => lag(target.prepare(sql));
      const value = Reflect.get(target, key);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });
  const many = (path) => Promise.all(Array.from({ length: 40 }, (_unused, i) => get(stood, path, `192.0.2.${i}`)));
  // one read of the news is one statement; one read of the status, four
  for (const [path, one] of [[SITE_NEWS_PATH, 1], [SITE_STATUS_PATH, 4]]) {
    asked = 0;
    const answers = await many(path);
    assert.ok(answers.every((res) => res.status === 200), path);
    assert.equal(asked, one, `${path}: forty at once on a cold isolate cost one read`);
    const bodies = await Promise.all(answers.map((res) => res.text()));
    assert.equal(new Set(bodies).size, 1, 'and every reader is handed the same answer');
    await many(path);
    assert.equal(asked, one, 'kept, it costs nothing');
  }
  // the news' window runs out while the database is failing: the page is served what the isolate kept
  stood.env.DB = { prepare: () => { throw new Error('D1_ERROR: no answer'); } };
  const { siteFeedDoor } = await import('../../server-account/src/siteFeeds.js');
  const later = { db: stood.env.DB, nowS: Math.floor(Date.now() / 1000) + SITE_NEWS_KEPT_S + 1 };
  const stale = await siteFeedDoor(later, stood.env, SITE_NEWS_PATH, { method: 'GET', address: '203.0.113.5' });
  assert.deepEqual(stale.body.posts.map((item) => item.id), ['app-v0.1.1']);
  // and a fresh isolate with nothing kept has nothing to serve: the failure is the answer
  _resetSiteFeedsForTests();
  await assert.rejects(siteFeedDoor(later, stood.env, SITE_NEWS_PATH, { method: 'GET', address: '203.0.113.5' }), /D1_ERROR/);
  stood.env.DB = real;
});

test('SITE-FEEDS the relay\'s health: ok, down, or unknown where the service is not told where it is', async () => {
  assert.deepEqual(await relayHealth({}), { state: 'unknown', version: null });
  assert.deepEqual(await relayHealth({ RELAY_LAW_URL: 'http://plain.invalid/v1/law' }), { state: 'unknown', version: null });
  const env = { RELAY_LAW_URL: 'https://relay.invalid/v1/law' };
  const asked = [];
  const up = async (url) => {
    asked.push(url);
    return { ok: true, json: async () => ({ ok: true, version: 'world311' }) };
  };
  assert.deepEqual(await relayHealth(env, up), { state: 'ok', version: 'world311' });
  assert.deepEqual(asked, ['https://relay.invalid/health']);
  assert.deepEqual(await relayHealth(env, async () => ({ ok: false, json: async () => ({}) })), { state: 'down', version: null });
  assert.deepEqual(await relayHealth(env, async () => { throw new Error('refused'); }), { state: 'down', version: null });
  const bound = { ...env, RELAY: { fetch: async (request) => ({ ok: true, json: async () => ({ ok: true, version: new URL(request.url).pathname }) }) } };
  assert.deepEqual(await relayHealth(bound, async () => { throw new Error('the binding is asked, not the network'); }), { state: 'ok', version: '/health' });
});

test('SITE-FEEDS the status: what answers now, the count only when it is published, and each day\'s rows', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  const raw = stood.env.DB._raw;
  const nowS = 1_800_000_000;
  const quiet = await siteStatus({ db: stood.env.DB, nowS }, stood.env);
  assert.deepEqual(quiet, { at: nowS, version: 'test1', accounts: 'ok', relay: 'unknown', relayVersion: null, online: null, days: [] });
  const who = await stood.registered('Nystul');
  raw.prepare('UPDATE players SET played_at = ? WHERE id = ?').run(nowS - 10, who.id);
  assert.equal((await siteStatus({ db: stood.env.DB, nowS }, { ...stood.env, SITE_ONLINE: 'on' })).online, 1);
  assert.equal((await siteStatus({ db: stood.env.DB, nowS }, stood.env)).online, null, 'not published unless it is switched on');
  const dead = { prepare: () => ({ bind: () => dead.prepare(), first: async () => { throw new Error('D1_ERROR'); }, all: async () => { throw new Error('D1_ERROR'); } }) };
  assert.equal((await siteStatus({ db: dead, nowS }, stood.env)).accounts, 'down');
});

test('SITE-FEEDS a day is its good rows over the rows it could hold; a slow or relay-less row is not good', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  const raw = stood.env.DB._raw;
  const perDay = 86400 / STATUS_BUCKET_S;
  const today = Math.floor(1_800_000_000 / 86400);
  const nowS = today * 86400 + 6 * 3600;
  const dayBucket = (day) => day * perDay;
  for (let i = 0; i < perDay; i++) row(raw, dayBucket(today - 2) + i);
  for (let i = 0; i < perDay; i++) row(raw, dayBucket(today - 1) + i, i < 10 ? STATUS_DB_SLOW_MS : 5, i >= 10 && i < 14 ? 0 : 1);
  for (let i = 0; i < 6 * 12; i++) row(raw, dayBucket(today) + i, 5, 2);
  const days = await statusDays(stood.env.DB, nowS);
  const iso = (day) => new Date(day * 86400 * 1000).toISOString().slice(0, 10);
  assert.deepEqual(days, [
    { day: iso(today - 2), up: perDay, of: perDay },
    { day: iso(today - 1), up: perDay - 14, of: perDay },
    { day: iso(today), up: 72, of: 72 },
  ]);
  assert.ok(STATUS_DAYS >= 30);
  row(raw, dayBucket(today - STATUS_DAYS - 5), 5, 1);
  assert.equal((await statusDays(stood.env.DB, nowS)).length, STATUS_DAYS, 'no more than the window, however old the first row');
  const res = await get(stood, SITE_STATUS_PATH);
  assert.equal(res.headers.get('cache-control'), `public, max-age=${SITE_STATUS_KEPT_S}`);
  const body = await res.json();
  assert.deepEqual(Object.keys(body), ['at', 'version', 'accounts', 'relay', 'relayVersion', 'online', 'days']);
});

test('SITE-FEEDS the clock writes one row a five minutes, once, and the sweep takes the old ones', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  const raw = stood.env.DB._raw;
  const nowS = 1_800_000_000;
  const ctx = { db: stood.env.DB, nowS };
  assert.equal(await siteStatusMinute(ctx, stood.env), 1);
  assert.equal(await siteStatusMinute({ ...ctx, nowS: nowS + 60 }, stood.env), 0, 'the same five minutes');
  _resetSiteFeedsForTests();
  assert.equal(await siteStatusMinute({ ...ctx, nowS: nowS + 120 }, stood.env), 0, 'another isolate finds the row written');
  assert.equal(await siteStatusMinute({ ...ctx, nowS: nowS + STATUS_BUCKET_S }, stood.env), 1);
  assert.deepEqual(raw.prepare('SELECT bucket, relay, online FROM site_status ORDER BY bucket').all().map((item) => ({ ...item })), [
    { bucket: Math.floor(nowS / STATUS_BUCKET_S), relay: 2, online: 0 },
    { bucket: Math.floor(nowS / STATUS_BUCKET_S) + 1, relay: 2, online: 0 },
  ]);
  row(raw, Math.floor((nowS - STATUS_KEEP_S) / STATUS_BUCKET_S) - 1);
  row(raw, Math.floor((nowS - STATUS_KEEP_S) / STATUS_BUCKET_S) - 2);
  assert.equal(await sweepSiteStatus(stood.env.DB, nowS, 1, stood.env), 1, 'a page at a time');
  assert.equal(await sweepSiteStatus(stood.env.DB, nowS, 1000, stood.env), 1);
  assert.equal(await sweepSiteStatus(stood.env.DB, nowS, 1000, {}), 0, 'off, nothing is swept');
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM site_status').get().n, 2);
});

test('SITE-FEEDS the site has a firing of its own: no minute or hour job is the site\'s, and its firing runs on the service\'s clock', async () => {
  assert.equal(MINUTE_JOBS.filter(([name]) => name === 'site').length, 0, 'the minute\'s jobs keep their shares');
  assert.equal(HOUR_JOBS.filter(([name]) => name === 'site').length, 0);
  assert.deepEqual(SITE_JOBS.map(([name]) => name), ['site']);
  assert.equal(jobsFor(CRON_SITE), SITE_JOBS);
  assert.equal(CRON_SITE, '*/2 * * * *');
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteClockForTests();
  const first = await runCron(stood.env, { cron: CRON_SITE, nowS: 1_800_000_000 });
  assert.deepEqual(first.map((job) => [job.name, job.ok, job.changed, job.statements]), [['site', true, 1, 4]], 'a status row, and the first sweep');
  const second = await runCron(stood.env, { cron: CRON_SITE, nowS: 1_800_000_120 });
  assert.deepEqual(second.map((job) => [job.name, job.ok, job.changed, job.statements]), [['site', true, 0, 0]], 'the same five minutes, and no sweep inside the hour');
  const later = await runCron(stood.env, { cron: CRON_SITE, nowS: 1_800_000_000 + SITE_SWEEP_EVERY_S });
  assert.equal(later[0].statements, 4, 'a new row and the hour\'s sweep');
});

test('SITE-FEEDS the workflow that writes a post refreshes the release that was written again, not the latest', () => {
  const read = (name) => readFileSync(new URL(`../../.github/workflows/${name}.yml`, import.meta.url), 'utf8');
  const flow = read('site-news');
  // release-notes says which release it wrote, in its own log; the post is of that one
  const said = /echo "(the notes of )\$TAG(, written again):"/.exec(read('release-notes'));
  assert.ok(said, 'release-notes.yml still says its tag');
  const find = /- name: Find the release that was written again\n([\s\S]*?)\n\n/.exec(flow)?.[1] ?? '';
  assert.match(find, /if: github\.event_name == 'workflow_run' && github\.event\.workflow_run\.name == 'release-notes'/);
  assert.match(find, /gh run view "\$RUN_ID" --repo "\$GITHUB_REPOSITORY" --log/);
  assert.ok(find.includes(`'${said[1]}app-v[0-9]+\\.[0-9]+\\.[0-9]+${said[2]}'`), 'it looks for the line release-notes.yml prints');
  assert.match(find, /RUN_ID: \$\{\{ github\.event\.workflow_run\.id \}\}/, 'the run is named in the environment, never pasted into the script');
  assert.match(find, /echo "RENOTED=\$written" >> "\$GITHUB_ENV"/);
  assert.match(flow, /^ {2}actions: read\b/m, 'the log is read with leave to read it');
  const readStep = /- name: Read the release\n([\s\S]*?)\n\n/.exec(flow)?.[1] ?? '';
  assert.match(readStep, /tag="\$\{RENOTED:-\$TAG\}"/, 'the tag written again before the tag typed, before the latest');
  assert.match(readStep, /gh release view "\$tag" --repo/);
  // a run that wrote nothing posts nothing: every later step stands on that
  assert.match(find, /echo "NOTHING_TO_POST=1" >> "\$GITHUB_ENV"/);
  for (const name of ['Read the release', 'Write the statement', 'Resolve the database id into the runner\'s copy of the config', 'Store the post'])
    assert.match(flow, new RegExp(`- name: ${name}\\n {8}if: env\\.NOTHING_TO_POST != '1'`), name);
  // the line as the log holds it, found by the script's own pattern
  const pattern = new RegExp(/grep -oE '([^']+)' "\$RUNNER_TEMP\/renotes\.log"/.exec(find)[1]);
  assert.equal(pattern.exec('renotes\tWrite the notes again\t2026-01-01T00:00:00Z the notes of app-v0.1.412, written again:')?.[0], 'the notes of app-v0.1.412, written again');
  assert.equal(pattern.test('echo "the notes of $TAG, written again:"'), false, 'the script\'s own text in the log is not a tag');
});

test('SITE-FEEDS off, the site\'s firing asks the database nothing', async () => {
  const stood = await standService();
  _resetSiteClockForTests();
  const ran = await runCron(stood.env, { cron: CRON_SITE, nowS: 1_800_000_000 });
  assert.deepEqual(ran.map((job) => [job.name, job.ok, job.changed, job.statements]), [['site', true, 0, 0]]);
});
