// A deploy skips a part none of whose files moved (infra/realm/deployParts.mjs): the client (the site, the box's page and
// the desktop release) or the server (the box's services). These hold where each changed path falls, that the walk
// runs on this checkout, and how the workflows and the box act on its answer. A skipped part must never be a guess, so
// a path nothing places moves the client, and a commit nothing can read moves both.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { inClientFolders, pageCommitAfter, partModules, partsMoved, partsOfPath } from '../../infra/realm/deployParts.mjs';
import { commitFiles } from '../../infra/realm/runningCode.mjs';
import { jobIf, jobNeeds, runsIf } from '../workflowIf.mjs';

const ROOT = fileURLToPath(new URL('../../', import.meta.url));
const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const DEPLOY = read('.github/workflows/deploy.yml');
const RELEASE = read('.github/workflows/release-desktop.yml');
const PAGE = read('infra/realm/realm-page.sh');
const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';
const passed = { result: 'success' };

/** Part modules made up for a case: what each part reaches beyond its own folders. */
const madeUpModules = ({ client = [], server = [], serverUnknown = [] } = {}) => ({
  client: new Set(client),
  server: new Set(server),
  serverUnknown,
});

/** The parts one path moves, in a word. @param {string} path @param {ReturnType<typeof madeUpModules>} modules */
function partsWord(path, modules) {
  const { client, server } = partsOfPath(path, modules);
  if (client && server) return 'both';
  return client ? 'client' : server ? 'server' : 'neither';
}

/** A folder of its own for a case, with forward slashes, removed after `use`. @param {(folder: string) => any} use */
function inScratchFolder(use) {
  const folder = mkdtempSync(join(tmpdir(), 'deploy-parts-')).replace(/\\/g, '/');
  try {
    return use(folder);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

/** A step's `run: |` script, unindented. @param {string} text @param {string} stepName */
function runBlock(text, stepName) {
  const at = text.indexOf(`- name: ${stepName}\n`);
  assert.ok(at >= 0, `a step named ${stepName}`);
  const run = text.indexOf('run: |\n', at);
  const lines = [];
  for (const line of text.slice(run + 'run: |\n'.length).split('\n')) {
    if (line.trim() && !line.startsWith(' '.repeat(10))) break;
    lines.push(line.slice(10));
  }
  return lines.join('\n');
}

/** Runs a bash script in `folder` with the environment given; what it printed and what it noted in $CALLS. */
function runBash(script, environment, folder) {
  writeFileSync(`${folder}/script.sh`, script);
  writeFileSync(`${folder}/calls`, '');
  const result = spawnSync('bash', [`${folder}/script.sh`], { cwd: folder, encoding: 'utf8', env: { ...process.env, CALLS: `${folder}/calls`, ...environment } });
  // kept whole: a call that passed an empty word ends in a space
  const calls = readFileSync(`${folder}/calls`, 'utf8').split('\n').filter(Boolean);
  return { status: result.status, out: `${result.stdout}${result.stderr}`, calls };
}

// ── WHERE A PATH FALLS ──────────────────────────────────────────────

test('a changed path moves the client unless it lies where the client is never built from, and the server when a service or the box reads it (mutants: a folder the page is built from left out; a shared module counted for one part)', () => {
  const modules = madeUpModules({ client: ['tools/lib/isMain.mjs', 'server/src/index.js'], server: ['src/net/wire.js', 'server/src/index.js'] });
  const expected = {
    'bible/06-Systems/Shop.md': 'neither',
    'test/tooling/boxdeploy.test.js': 'neither',
    '.github/workflows/check.yml': 'neither',
    'README.md': 'neither',
    'eslint.config.js': 'neither',
    'tools/mutate.mjs': 'neither',
    'src/ui/enhanced/enhancedMenu.js': 'client',
    'locales/en/Port_Strings.csv': 'client',
    'app/main.cjs': 'client',
    'public/studio/artists.json': 'client',
    'index.html': 'client',
    'a-new-folder/notes.txt': 'client',
    'tools/lib/isMain.mjs': 'client',
    '.github/workflows/release-desktop.yml': 'client',
    'server-account/src/shop.js': 'server',
    'server-account/migrations/0233_discord_link_player.sql': 'server',
    'infra/realm/realm-stack.sh': 'server',
    'game-server/src/gameServer.js': 'server',
    'server/wrangler.live.toml': 'server',
    'tools/stripeMethods.mjs': 'server',
    'src/net/wire.js': 'both',
    'server/src/index.js': 'both',
    'server/package-lock.json': 'both',
    'package-lock.json': 'both',
    'vendor/roads-hazelnut/roads.json': 'both',
    '.github/workflows/deploy.yml': 'both',
  };
  for (const [path, part] of Object.entries(expected)) assert.equal(partsWord(path, modules), part, path);
  assert.equal(partsWord('bible/Home.md', madeUpModules({ serverUnknown: ['infra/relay/relayEntry.js'] })), 'server', 'a service whose imports cannot be followed moves with any file');
  assert.equal(inClientFolders('CLAUDE.md'), false);
  assert.equal(inClientFolders('docs/CLAUDE.md'), true, 'only the root\'s own documents are left out');
});

test('the paths a change moves each part with, and none for a part none of them reach', () => {
  const modules = madeUpModules({ server: ['src/net/wire.js'] });
  assert.deepEqual(partsMoved(['bible/Home.md', 'src/ui/menu.js', 'infra/realm/realm.sh'], modules), { client: ['src/ui/menu.js'], server: ['infra/realm/realm.sh'] });
  assert.deepEqual(partsMoved(['src/net/wire.js'], modules), { client: ['src/net/wire.js'], server: ['src/net/wire.js'] });
  assert.deepEqual(partsMoved(['test/net/wire.test.js', 'bible/Home.md'], modules), { client: [], server: [] });
  assert.deepEqual(partsMoved([], modules), { client: [], server: [] });
});

test('on this checkout the client reaches the relay it carries and the build\'s tools, the server reaches the modules its services share with the game, and every service\'s imports can be followed', () => {
  const modules = partModules({ files: commitFiles('HEAD', ROOT), read: (file) => (existsSync(join(ROOT, file)) ? readFileSync(join(ROOT, file), 'utf8') : null) });
  assert.deepEqual(modules.serverUnknown, []);
  assert.ok(modules.client.has('server/src/index.js'), 'the private relay (scripts/privateRelay.mjs)');
  assert.ok([...modules.client].some((path) => path.startsWith('server/src/') && path !== 'server/src/index.js'), 'and the modules it imports');
  assert.ok(modules.client.has('tools/lib/isMain.mjs'), 'a module the build\'s scripts import');
  assert.ok(modules.server.has('src/net/wire.js'), 'the relay\'s law');
  assert.ok(modules.server.has('src/net/pageBuild.js'), 'the game server\'s door for a page\'s build');
  assert.ok(!modules.client.has('server-account/src/service.js'), 'the page never carries the account service');
  assert.ok(!modules.client.has('game-server/src/gameServer.js'), 'nor the game server');
});

test('the command says client= and server= for the files changed since a commit, both for a commit it cannot read, and names the page\'s commit after a deploy', () => {
  const command = (...args) => spawnSync(process.execPath, ['infra/realm/deployParts.mjs', ...args], { cwd: ROOT, encoding: 'utf8' });
  const head = spawnSync('git', ['-C', ROOT, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).stdout.trim();
  assert.equal(command(head).stdout, 'client=false\nserver=false\n', 'nothing changed');
  for (const unread of ['', 'f'.repeat(40), 'main; echo moved']) {
    const answer = command(unread);
    assert.equal(answer.status, 0, answer.stderr);
    assert.equal(answer.stdout, 'client=true\nserver=true\n', `'${unread}' moves both`);
    assert.match(answer.stderr, /is no commit this clone holds: every part moves/);
  }
  assert.equal(command('--page-after', head).stdout.trim(), head);
  assert.equal(command('--page-after', '').stdout.trim(), head, 'no page served yet: this commit\'s is built');
  assert.equal(pageCommitAfter({ from: 'b'.repeat(40), client: [] }, head), 'b'.repeat(40), 'no file the page is built from changed: the served page stays');
  assert.equal(pageCommitAfter({ from: 'b'.repeat(40), client: ['src/main.js'] }, head), head);
  assert.equal(pageCommitAfter({ from: null, client: ['*'] }, head), head);
});

// ── DEPLOY.YML ──────────────────────────────────────────────────────

test('deploy.yml: the parts job compares the pinned commit with the last run that passed, and the site is built only for the client while the box runs for either part (mutants: the site built for the server alone; the box skipped for the client)', () => {
  const partsJob = DEPLOY.slice(DEPLOY.indexOf('\n  parts:\n'), DEPLOY.indexOf('\n  verify:\n'));
  assert.ok(partsJob.includes('    permissions:\n      contents: read\n      actions: read\n'), 'it may read the runs, and nothing more');
  assert.ok(partsJob.includes('      client: ${{ steps.parts.outputs.client }}\n      server: ${{ steps.parts.outputs.server }}\n'));
  assert.match(partsJob, /ref: \$\{\{ needs\.main\.outputs\.sha \}\}\n {10}fetch-depth: 0 /, 'the pinned commit, with the history to compare it with');
  assert.ok(partsJob.includes('uses: actions/cache/restore@v4'), 'restored only: never a cache the verify would take');
  assert.deepEqual(jobNeeds(DEPLOY, 'site'), ['main', 'parts']);
  assert.deepEqual(jobNeeds(DEPLOY, 'box'), ['main', 'verify', 'relay', 'sweep', 'parts']);
  const partsSaid = (client, server) => ({ result: 'success', outputs: { client, server } });
  const siteRuns = (client, server) => runsIf(jobIf(DEPLOY, 'site'), { needs: { main: passed, parts: partsSaid(client, server) } });
  assert.equal(siteRuns('true', 'false'), true);
  assert.equal(siteRuns('true', 'true'), true);
  assert.equal(siteRuns('false', 'true'), false, 'the server alone builds no site');
  assert.equal(siteRuns('false', 'false'), false);
  const boxRuns = (client, server, verify = passed) =>
    runsIf(jobIf(DEPLOY, 'box'), { needs: { main: passed, verify, relay: passed, sweep: { result: 'skipped' }, parts: partsSaid(client, server) } });
  assert.equal(boxRuns('false', 'true'), true, 'the services');
  assert.equal(boxRuns('true', 'false'), true, 'the box serves the page too');
  assert.equal(boxRuns('false', 'false'), false, 'nothing to deploy');
  assert.equal(boxRuns('true', 'true', { result: 'failure' }), false, 'never past a verify that failed');
  const publishes = (site, box) => runsIf(jobIf(DEPLOY, 'deploy'), { needs: { verify: passed, site, box } });
  assert.equal(publishes(passed, passed), true);
  assert.equal(publishes({ result: 'skipped' }, passed), false, 'no site built, none published');
});

test('deploy.yml: the parts step deploys both by hand, passes the last run that passed to the classifier, and both when that run cannot be read', { skip: bashMissing }, () => {
  const script = runBlock(DEPLOY, 'The parts this commit moves');
  const standIns = [
    'gh() { echo "gh $*" >> "$CALLS"; [ "${GH_FAILS:-}" != 1 ] || return 1; echo "$GH_SAYS"; }',
    'node() { echo "node $*" >> "$CALLS"; printf \'client=true\\nserver=false\\n\'; }',
  ].join('\n') + '\n';
  inScratchFolder((folder) => {
    const run = (environment) => {
      writeFileSync(`${folder}/output`, '');
      const result = runBash(standIns + script, { GITHUB_OUTPUT: `${folder}/output`, GITHUB_REPOSITORY: 'owner/game', BY_HAND: 'false', GH_SAYS: '', ...environment }, folder);
      return { ...result, output: readFileSync(`${folder}/output`, 'utf8') };
    };
    const byHand = run({ BY_HAND: 'true' });
    assert.equal(byHand.status, 0, byHand.out);
    assert.equal(byHand.output, 'client=true\nserver=true\n');
    assert.deepEqual(byHand.calls, [], 'nothing asked');
    const pushed = run({ GH_SAYS: 'c'.repeat(40) });
    assert.equal(pushed.status, 0, pushed.out);
    assert.deepEqual(pushed.calls, [
      'gh api repos/owner/game/actions/workflows/deploy.yml/runs?branch=main&status=success&per_page=1 --jq .workflow_runs[0].head_sha // ""',
      `node infra/realm/deployParts.mjs ${'c'.repeat(40)}`,
    ]);
    assert.equal(pushed.output, 'client=true\nserver=false\n', 'the classifier\'s answer');
    const unread = run({ GH_FAILS: '1' });
    assert.equal(unread.status, 0, unread.out);
    assert.match(unread.out, /::warning::the last run that passed could not be read: both parts deploy/);
    assert.equal(unread.calls[1], 'node infra/realm/deployParts.mjs ', 'no commit: the classifier moves both');
  });
});

// ── RELEASE-DESKTOP.YML ─────────────────────────────────────────────

test('release-desktop.yml: a main release builds its legs only when the client moved since the newest release on main\'s line; a tag or a dispatch always builds (mutants: a release for the server alone; a tag held back)', () => {
  assert.ok(RELEASE.includes('\n      client: ${{ steps.client.outputs.moved }}\n'), 'the version job says it');
  const builds = (client, gate) => runsIf(jobIf(RELEASE, 'build'), { needs: { version: { result: 'success', outputs: { client } }, gate } });
  assert.equal(builds('true', { result: 'skipped' }), true, 'a main release whose client moved');
  assert.equal(builds('false', { result: 'skipped' }), false, 'nothing new for players');
  assert.equal(builds('true', passed), true, 'a tag or a dispatch, gated here');
});

test('release-desktop.yml: the client step compares with the newest release tag main\'s line holds, never one off it, and says moved for a tag or a dispatch without asking', { skip: bashMissing }, () => {
  const script = runBlock(RELEASE, 'Whether the client moved since the newest release');
  const standIn = 'node() { echo "node $*" >> "$CALLS"; printf \'client=false\\nserver=true\\n\'; }\n';
  inScratchFolder((folder) => {
    const git = (...args) => spawnSync('git', ['-C', folder, '-c', 'user.name=t', '-c', 'user.email=t@t', ...args], { encoding: 'utf8' }).stdout.trim();
    const commitTagged = (name, tag) => {
      writeFileSync(`${folder}/file`, `${name}\n`);
      git('add', 'file');
      git('commit', '-q', '-m', name);
      if (tag) git('tag', tag);
      return git('rev-parse', 'HEAD');
    };
    const run = (event) => {
      writeFileSync(`${folder}/output`, '');
      const result = runBash(standIn + script, { GITHUB_OUTPUT: `${folder}/output`, GITHUB_EVENT_NAME: event }, folder);
      return { ...result, output: readFileSync(`${folder}/output`, 'utf8') };
    };
    mkdirSync(folder, { recursive: true });
    git('init', '-q', '-b', 'main');
    git('config', 'core.autocrlf', 'false');
    commitTagged('first', null);
    const none = run('workflow_run');
    assert.equal(none.status, 0, none.out);
    assert.deepEqual(none.calls, ['node infra/realm/deployParts.mjs '], 'no release yet: every part moves');
    commitTagged('released', 'app-v0.1.5');
    const newest = commitTagged('released again', 'app-v0.1.10');
    git('checkout', '-q', '-b', 'hotfix');
    commitTagged('a hotfix off the line', 'app-v0.1.99');
    git('checkout', '-q', 'main');
    commitTagged('a merge since', null);
    const merged = run('workflow_run');
    assert.equal(merged.status, 0, merged.out);
    assert.deepEqual(merged.calls, [`node infra/realm/deployParts.mjs ${newest}`], 'the newest by number on the line: 10 after 5, the hotfix off it left out');
    assert.equal(merged.output, 'moved=false\n', 'the classifier\'s word for the client');
    const tagged = run('push');
    assert.deepEqual(tagged.calls, []);
    assert.equal(tagged.output, 'moved=true\n');
  });
});

// ── THE BOX'S PAGE ──────────────────────────────────────────────────

test('the page: --build keeps the served page when realm.sh says it is the page after the deploy, and builds otherwise (mutants: a page kept that a change moved; a page kept whose folder is gone)', { skip: bashMissing }, () => {
  const start = PAGE.indexOf('if [ "$NEW" = --build ]; then\n  page_after=');
  assert.ok(start > 0, 'the keep step');
  const keep = PAGE.slice(start, PAGE.indexOf('\n  fi\nfi\n', start) + '\n  fi\nfi\n'.length);
  assert.ok(start < PAGE.indexOf('  echo "== the page, built"'), 'before the build');
  assert.ok(PAGE.includes('  echo "== the page, built"\n  PAGE_COMMIT=$(sudo -u dfo -H git -C "$APP" rev-parse HEAD)\n'), 'a build names the checkout\'s commit');
  inScratchFolder((folder) => {
    const served = 'b'.repeat(40);
    const decide = ({ recorded = served, after = served, fails = false, pageThere = true }) => {
      rmSync(`${folder}/www`, { recursive: true, force: true });
      if (pageThere) mkdirSync(`${folder}/www`);
      rmSync(`${folder}/record`, { force: true });
      if (recorded) writeFileSync(`${folder}/record`, `${recorded}\n`);
      const standIns = `set -euo pipefail\nWWW=${folder}/www REALM_PAGE_RECORD=${folder}/record NEW=--build\nrealm_page_after() { [ "$FAILS" != 1 ] || return 1; echo "$AFTER"; }\n`;
      return runBash(`${standIns}${keep}echo "NEW=$NEW"\n`, { AFTER: after, FAILS: fails ? '1' : '0' }, folder).out.trim().split('\n').pop();
    };
    assert.equal(decide({}), `NEW=${folder}/www`, 'the served page is the page after the deploy: kept');
    assert.equal(decide({ after: 'h'.repeat(40) }), 'NEW=--build', 'a file the page is built from changed');
    assert.equal(decide({ recorded: '' }), 'NEW=--build', 'no record of what the page is built from');
    assert.equal(decide({ pageThere: false }), 'NEW=--build', 'no page served');
    assert.equal(decide({ fails: true }), 'NEW=--build', 'no answer');
  });
});

test('the page: what the served page is built from is recorded after a build, forgotten after a build handed in, and kept otherwise', { skip: bashMissing }, () => {
  const start = PAGE.indexOf('# What the served page is built from:');
  assert.ok(start > PAGE.indexOf('  mv "$NEW" "$WWW"\n'), 'once the page is served');
  const block = PAGE.slice(PAGE.indexOf('\n', start) + 1, PAGE.indexOf('\nfi\n', start) + '\nfi\n'.length);
  inScratchFolder((folder) => {
    const recordAfter = (asked, pageCommit) => {
      writeFileSync(`${folder}/record`, 'old\n');
      runBash(`set -euo pipefail\nWWW=/var/www/dfo-live REALM_PAGE_RECORD=${folder}/record ASKED='${asked}' PAGE_COMMIT='${pageCommit}'\n${block}`, {}, folder);
      return existsSync(`${folder}/record`) ? readFileSync(`${folder}/record`, 'utf8').trim() : null;
    };
    assert.equal(recordAfter('--build', 'c'.repeat(40)), 'c'.repeat(40), 'a build');
    assert.equal(recordAfter('--build', ''), 'old', 'a page kept');
    assert.equal(recordAfter('', ''), 'old', 'the served page pointed at the realm again');
    assert.equal(recordAfter('/var/www/dfo-live', ''), 'old', 'the served folder itself');
    assert.equal(recordAfter('/home/dfo/a-build', ''), null, 'a build handed in: nothing known');
  });
});

test('realm.sh: the page after a deploy is asked of the classifier with the served page\'s commit, or with none when no page is served', { skip: bashMissing }, () => {
  const sourced = read('infra/realm/realm.sh');
  assert.ok(sourced.includes('REALM_PAGE_RECORD=$REALM_DIR/running/page\n'), 'beside the services\' records');
  const helper = /\nrealm_page_after\(\) \{[\s\S]*?\n\}\n/.exec(sourced)?.[0];
  assert.ok(helper, 'the helper');
  inScratchFolder((folder) => {
    const asked = ({ recorded, pageThere }) => {
      rmSync(`${folder}/www`, { recursive: true, force: true });
      if (pageThere) mkdirSync(`${folder}/www`);
      rmSync(`${folder}/record`, { force: true });
      if (recorded) writeFileSync(`${folder}/record`, `${recorded}\n`);
      const standIns = [
        'set -euo pipefail',
        `APP=${folder} REALM_PAGE_RECORD=${folder}/record REALM_WWW=${folder}/www`,
        'sudo() { while [ "${1:-}" = -u ] || [ "${1:-}" = dfo ] || [ "${1:-}" = -H ]; do shift; done; "$@"; }',
        'node() { echo "node $*" >> "$CALLS"; }',
        'export -f node',
      ].join('\n');
      return runBash(`${standIns}\n${helper}realm_page_after\n`, {}, folder).calls;
    };
    assert.deepEqual(asked({ recorded: 'b'.repeat(40), pageThere: true }), [`node infra/realm/deployParts.mjs --page-after ${'b'.repeat(40)}`]);
    assert.deepEqual(asked({ recorded: 'b'.repeat(40), pageThere: false }), ['node infra/realm/deployParts.mjs --page-after '], 'no page served');
    assert.deepEqual(asked({ recorded: '', pageThere: true }), ['node infra/realm/deployParts.mjs --page-after '], 'nothing recorded');
  });
});
