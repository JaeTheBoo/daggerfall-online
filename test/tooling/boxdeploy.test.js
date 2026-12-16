// Live's box deploys main through one door: deploy.yml's box job sends a commit to the command deploy-door.sh lays on
// the box, which checks the commit out and runs the stack. The beta's box has the same door for any branch, which
// beta-deploy.yml sends by hand. The stack restarts only the services whose code (runningCode.mjs) or start settings
// moved, and holds the relay for a siege or a breach's trial (relay-hold.sh). The box cannot run here, so these read
// the scripts as text and run their parts on a made-up box, with stand-ins for its programs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { SERVICES, commitFiles, patternTest, serviceFingerprint } from '../../infra/realm/runningCode.mjs';
import { moduleImports } from '../../tools/lib/importGraph.mjs';
import { REALM_HOSTS } from '../../infra/realm/realms.mjs';
import { DEFAULT_SERVER } from '../../src/net/online.js';
import { DEFAULT_ACCOUNT_SERVICE } from '../../src/net/accountClient.js';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const deployWorkflow = read('.github/workflows/deploy.yml');
const stack = read('infra/realm/realm-stack.sh');
const door = read('infra/realm/deploy-door.sh');
const doorCommand = door.slice(door.indexOf("<<'DEPLOY'\n") + "<<'DEPLOY'\n".length, door.indexOf('\nDEPLOY\n'));
const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';

/** One job of deploy.yml, from its name to the next job's. @param {string} name */
function job(name) {
  const start = deployWorkflow.indexOf(`\n  ${name}:\n`);
  assert.ok(start >= 0, `deploy.yml has a ${name} job`);
  const rest = deployWorkflow.slice(start + 1);
  const next = rest.search(/\n {2}[a-z_-]+:\n/);
  return next < 0 ? rest : rest.slice(0, next);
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

/** A made-up box's folder, with forward slashes, removed after `use`. @param {(box: string) => any} use */
function onMadeUpBox(use) {
  const box = mkdtempSync(join(tmpdir(), 'box-deploy-')).replace(/\\/g, '/');
  try {
    return use(box);
  } finally {
    rmSync(box, { recursive: true, force: true });
  }
}

/** Runs a bash script with the environment given, and what it printed and recorded. */
function runBash(script, env, box) {
  writeFileSync(`${box}/script.sh`, script);
  writeFileSync(`${box}/calls`, '');
  const result = spawnSync('bash', [`${box}/script.sh`], { env: { ...process.env, CALLS: `${box}/calls`, ...env }, encoding: 'utf8', input: env.INPUT ?? '' });
  return { status: result.status, out: `${result.stdout}${result.stderr}`, calls: readFileSync(`${box}/calls`, 'utf8').trim().split('\n').filter(Boolean) };
}

// ── WHAT A SERVICE RUNS ─────────────────────────────────────────────

test('a service\'s fingerprint moves with a module it reaches, its data or a lock file, and with nothing else', () => {
  const service = { entries: ['app/main.js'], data: ['app/data/'], dependencyImports: [] };
  const texts = { 'app/main.js': "import './a.js';\nexport {};\n", 'app/a.js': 'export const a = 1;\n', 'app/b.js': 'export const b = 1;\n' };
  const files = new Map([['app/main.js', '1'], ['app/a.js', '2'], ['app/b.js', '3'], ['app/data/table.json', '4'], ['package-lock.json', '5'], ['other.txt', '6']]);
  const readText = (file) => texts[file] ?? null;
  const fingerprintWith = (path) => serviceFingerprint(service, { files: new Map([...files, [path, 'changed']]), read: readText }).fingerprint;
  const base = serviceFingerprint(service, { files, read: readText }).fingerprint;
  assert.match(base, /^[0-9a-f]{64}$/);
  assert.notEqual(fingerprintWith('app/a.js'), base, 'a module its entry imports');
  assert.notEqual(fingerprintWith('app/data/table.json'), base, 'a file it reads as data');
  assert.notEqual(fingerprintWith('package-lock.json'), base, 'a lock file');
  assert.equal(fingerprintWith('app/b.js'), base, 'a module nothing it runs imports');
  assert.equal(fingerprintWith('other.txt'), base, 'a file no service reads');
});

test('an import() that names its module at run time makes the fingerprint unknown, unless that file loads only a dependency; a file the commit does not hold is left out and named', () => {
  const files = new Map([['app/main.js', '1'], ['app/loader.js', '2']]);
  const texts = { 'app/main.js': "import './loader.js';\nimport './made.js';\n", 'app/loader.js': 'export const load = (name) => import(`./parts/${name}.js`);\n', 'app/made.js': 'export {};\n' };
  const readText = (file) => texts[file] ?? null;
  const strict = serviceFingerprint({ entries: ['app/main.js'], data: [], dependencyImports: [] }, { files, read: readText });
  assert.equal(strict.fingerprint, 'unknown');
  assert.deepEqual(strict.dynamic, ['app/loader.js']);
  assert.deepEqual(strict.missing, ['app/made.js'], 'generated beside the commit: left out, and named');
  const dependencyOnly = serviceFingerprint({ entries: ['app/main.js'], data: [], dependencyImports: ['app/loader.js'] }, { files, read: readText });
  assert.match(dependencyOnly.fingerprint, /^[0-9a-f]{64}$/);
  assert.deepEqual(moduleImports("import './a.js';\nexport * from './b.js';\nconst c = () => import('./c.js');\n"), { relative: ['./a.js', './b.js', './c.js'], dynamicCount: 0 });
  assert.equal(patternTest('vendor/*/WorldDataPack/')('vendor/beautiful-cities/WorldDataPack/x.pack.json.gz'), true);
  assert.equal(patternTest('game-server/src/*.js')('game-server/src/live/characterHost.js'), true, '* crosses folders, as git\'s does');
  assert.equal(patternTest('server/wrangler.toml')('server/wrangler.toml.bak'), false);
});

test('on this checkout each service\'s entries are in the commit and its fingerprint is known: the relay reaches its Worker, the account service its Worker and migrations, the game server every fold', () => {
  const files = commitFiles();
  const paths = [...files.keys()];
  const readCheckout = (file) => (existsSync(file) ? readFileSync(file, 'utf8') : null);
  const held = {};
  for (const [name, service] of Object.entries(SERVICES)) {
    for (const entry of service.entries) assert.ok(paths.some(patternTest(entry)), `${name}: ${entry} is in the commit`);
    const result = serviceFingerprint(service, { files, read: readCheckout });
    assert.match(result.fingerprint, /^[0-9a-f]{64}$/, `${name}: ${result.dynamic.join(', ')} names a module at run time`);
    held[name] = new Set(result.held);
  }
  assert.ok(held.relay.has('server/src/index.js') && held.relay.has('src/net/wire.js'), 'the relay runs its Worker');
  assert.ok(held.accounts.has('server-account/src/index.js'), 'the account service runs its Worker');
  assert.ok([...held.accounts].some((path) => path.startsWith('server-account/migrations/')), 'and applies its migrations as it starts');
  const folds = /const FOLDS = \[([\s\S]*?)\];/.exec(read('game-server/src/character.js'))?.[1] ?? '';
  const foldFiles = [...folds.matchAll(/import\('\.\.\/\.\.\/(src\/systems\/[^']+)'\)/g)].map((found) => found[1]);
  assert.ok(foldFiles.length >= 9, 'the game server names its folds in literal imports');
  for (const fold of foldFiles) assert.ok(held.gs.has(fold), `the game server reaches ${fold}`);
  assert.ok(!held.relay.has('game-server/src/gameServer.js'), 'a service holds only what it runs');
});

test('a copy of the game dials live\'s own names, the ones its box serves (realms.mjs), and so does the staff page', () => {
  assert.equal(DEFAULT_SERVER, `wss://${REALM_HOSTS.live.relay}`);
  assert.equal(DEFAULT_ACCOUNT_SERVICE, `https://${REALM_HOSTS.live.accounts}`);
  assert.ok(read('staff/app/session.js').includes(`export const DEFAULT_ACCOUNT_SERVICE = '${DEFAULT_ACCOUNT_SERVICE}';`));
  assert.ok(read('app/lib/discordInvite.cjs').includes(`const ACCOUNT_SERVICE = '${DEFAULT_ACCOUNT_SERVICE}';`));
});

// ── DEPLOY.YML ──────────────────────────────────────────────────────

test('deploy.yml: the box takes the commit after the verify, and after the 500-seed sweep when the commit moves the relay; the site waits for the box, and the desktop release for the run', () => {
  const relay = job('relay');
  assert.ok(relay.includes('eval "$(node infra/realm/realms.mjs --shell live)"'), 'live\'s names from the one table');
  assert.ok(relay.includes("grep -oP \"^export const RELAY_VERSION = '\\K[^']+\" src/net/wire.js"), 'the version from the file that declares it');
  assert.ok(relay.includes('"https://$RELAY_HOST/health"'), 'against what live\'s relay serves');
  const sweep = job('sweep');
  assert.match(sweep, /if: needs\.relay\.outputs\.moving == 'true'\n/);
  assert.match(sweep, /uses: \.\/\.github\/workflows\/eg-sweep\.yml\n {4}with:\n {6}ref: \$\{\{ needs\.main\.outputs\.sha \}\}\n {6}seeds: 500\n/);
  const box = job('box');
  assert.match(box, /needs: \[main, verify, relay, sweep, parts\]\n/);
  assert.ok(box.includes("needs.verify.result == 'success' && needs.relay.result == 'success' && (needs.sweep.result == 'success' || needs.sweep.result == 'skipped')"), 'a verify that passed, and a sweep that passed or was not needed');
  assert.match(job('deploy'), /needs: \[verify, site, box\]\n/, 'the site is published once the box serves the commit');
  const release = read('.github/workflows/release-desktop.yml');
  assert.match(release, /\n {2}workflow_run:\n {4}workflows: \[deploy\]\n {4}types: \[completed\]\n/, 'the release follows the deploy');
});

test('deploy.yml: the box job logs in as the door\'s account with live\'s host key checked, from its own key, and then reads live\'s versions by content', () => {
  const box = job('box');
  assert.equal(/^DOOR_USER=(\S+)$/m.exec(door)?.[1], 'dfodeploy');
  assert.ok(box.includes('"dfodeploy@$BOX_HOST"'));
  assert.ok(box.includes('DOOR_KEY: ${{ secrets.LIVE_DEPLOY_SSH_KEY }}'), 'a key of its own, not the secrets door\'s');
  assert.ok(box.includes('BOX_HOST: ${{ vars.LIVE_BOX_HOST }}') && box.includes('BOX_HOST_KEY: ${{ vars.LIVE_BOX_HOST_KEY }}'));
  assert.ok(box.includes('-o StrictHostKeyChecking=yes') && box.includes('-o UserKnownHostsFile="$dir/known_hosts"'));
  assert.doesNotMatch(box, /set -x|echo[^\n]*\$\{?DOOR_KEY/);
  const versions = runBlock(box, "Live serves this commit's versions");
  assert.ok(versions.includes('"https://$ACCOUNTS_HOST/v1/health"') && versions.includes('"https://$RELAY_HOST/health"'));
});

test('no workflow that runs on a push to main deploys to Cloudflare', () => {
  const folder = new URL('../../.github/workflows/', import.meta.url);
  for (const name of readdirSync(folder).filter((file) => file.endsWith('.yml'))) {
    const text = readFileSync(new URL(name, folder), 'utf8');
    const head = text.slice(text.indexOf('\non:'), text.indexOf('\njobs:'));
    if (!/\n {2}push:\n {4}branches:\s*(?:\[\s*main\s*\]|\n {6}- main)/.test(head)) continue;
    assert.doesNotMatch(text, /wrangler(?:@\d+)? deploy|CLOUDFLARE_API_TOKEN/, `${name} runs on a push to main`);
  }
});

test('the box job sends the commit, and `force` after it when the run asks; with a name unset it sends nothing', { skip: bashMissing }, () => {
  const script = runBlock(job('box'), "Deploy the commit through live's door");
  const standIn = 'ssh() { cat >> "$CALLS"; }\n';
  onMadeUpBox((box) => {
    const env = { DOOR_KEY: 'key', BOX_HOST: 'live.invalid', BOX_HOST_KEY: 'ssh-ed25519 AAAA', COMMIT: 'a'.repeat(40) };
    assert.deepEqual(runBash(standIn + script, { ...env, FORCE: 'false' }, box).calls, ['a'.repeat(40)]);
    assert.deepEqual(runBash(standIn + script, { ...env, FORCE: '' }, box).calls, ['a'.repeat(40)], 'a push carries no input');
    assert.deepEqual(runBash(standIn + script, { ...env, FORCE: 'true' }, box).calls, [`${'a'.repeat(40)} force`]);
    const unset = runBash(standIn + script, { ...env, BOX_HOST: '', FORCE: '' }, box);
    assert.equal(unset.status, 1);
    assert.deepEqual(unset.calls, []);
    assert.match(unset.out, /BOX_HOST is not set for this repository: nothing deployed/);
  });
});

// ── BETA-DEPLOY.YML ─────────────────────────────────────────────────

const betaWorkflow = read('.github/workflows/beta-deploy.yml');

test('beta-deploy.yml runs only by hand, with the branch a required input that reaches its scripts as environment, one run at a time', () => {
  const header = betaWorkflow.slice(0, betaWorkflow.indexOf('\njobs:\n'));
  const onBlock = header.slice(header.indexOf('\non:\n') + '\non:\n'.length, header.indexOf('\npermissions:'));
  const triggers = [...onBlock.matchAll(/^ {2}([a-z_]+):/gm)].map((found) => found[1]);
  assert.deepEqual(triggers, ['workflow_dispatch'], 'never automatic');
  assert.match(onBlock, /\n {6}branch:\n {8}description: [^\n]+\n {8}required: true\n {8}type: string\n/);
  assert.match(onBlock, /\n {6}force:\n[^]*?type: boolean\n {8}default: false\n/);
  const inputLines = betaWorkflow.split('\n').filter((line) => line.includes('${{ inputs.'));
  assert.deepEqual(inputLines.map((line) => line.trim()), ['run-name: "beta-deploy: ${{ inputs.branch }}"', 'BRANCH: ${{ inputs.branch }}', 'FORCE: ${{ inputs.force }}'],
    'an input pasted into a run line is a command anybody can type');
  assert.match(header, /\nconcurrency:\n {2}group: beta-deploy\n {2}cancel-in-progress: false\n/);
});

test('beta-deploy.yml logs in as the door\'s account with the beta\'s host key checked, from a key of its own, and runs nothing of the branch', () => {
  assert.ok(betaWorkflow.includes('"dfodeploy@$BOX_HOST"'));
  assert.ok(betaWorkflow.includes('DOOR_KEY: ${{ secrets.BETA_DEPLOY_SSH_KEY }}'), 'a key of its own, not live\'s or the secret door\'s');
  assert.ok(betaWorkflow.includes('BOX_HOST: ${{ vars.BETA_BOX_HOST }}') && betaWorkflow.includes('BOX_HOST_KEY: ${{ vars.BETA_BOX_HOST_KEY }}'));
  assert.doesNotMatch(betaWorkflow, /LIVE_/, 'nothing of live\'s');
  assert.ok(betaWorkflow.includes('-o StrictHostKeyChecking=yes') && betaWorkflow.includes('-o UserKnownHostsFile="$dir/known_hosts"'));
  assert.doesNotMatch(betaWorkflow, /set -x|echo[^\n]*\$\{?DOOR_KEY/);
  assert.equal(betaWorkflow.match(/uses: actions\/checkout@/g)?.length, 1);
  assert.doesNotMatch(betaWorkflow, /\n\s+ref:/, 'the one checkout is the workflow\'s own commit, never the branch\'s');
  const versions = runBlock(betaWorkflow, "The beta serves this commit's versions");
  assert.ok(versions.includes('eval "$(node infra/realm/realms.mjs --shell beta)"'), 'the beta\'s names from the one table');
  assert.ok(versions.includes("-H 'Accept: application/vnd.github.raw+json'"), 'the branch\'s files read as text');
});

test('beta-deploy.yml pins the branch\'s head; a name that is no branch\'s, or a branch the repository lacks, asks nothing more', { skip: bashMissing }, () => {
  const head = runBlock(betaWorkflow, "The branch's head");
  const standIn = `gh() { echo "gh $*" >> "$CALLS"; [ "$KNOWN" = 1 ] && echo ${'c'.repeat(40)}; }\n`;
  onMadeUpBox((box) => {
    const outputFile = `${box}/output`;
    const run = (branch, known = '1') => {
      writeFileSync(outputFile, '');
      return runBash(standIn + head, { BRANCH: branch, KNOWN: known, GITHUB_OUTPUT: outputFile, GITHUB_REPOSITORY: 'owner/repo' }, box);
    };
    const found = run('feature/beta-try');
    assert.equal(found.status, 0, found.out);
    assert.deepEqual(found.calls, ['gh api repos/owner/repo/git/ref/heads/feature/beta-try --jq .object.sha']);
    assert.equal(readFileSync(outputFile, 'utf8'), `commit=${'c'.repeat(40)}\n`);
    for (const branch of ['', '-x', '.x', 'a..b', 'a b', 'x;reboot', 'feature/', 'x.lock']) {
      const refused = run(branch);
      assert.equal(refused.status, 1, JSON.stringify(branch));
      assert.deepEqual(refused.calls, [], `${JSON.stringify(branch)} asks nothing`);
      assert.match(refused.out, /the branch input is not a branch's name: nothing deployed/);
    }
    const unknown = run('feature/gone', '0');
    assert.equal(unknown.status, 1);
    assert.match(unknown.out, /no branch named feature\/gone: nothing deployed/);
    assert.equal(readFileSync(outputFile, 'utf8'), '', 'no commit named');
  });
});

test('beta-deploy.yml sends the commit and its branch, and `force` last when the run asks; with a name unset it sends nothing', { skip: bashMissing }, () => {
  const script = runBlock(betaWorkflow, "Deploy the commit through the beta's door");
  const standIn = 'ssh() { cat >> "$CALLS"; }\n';
  onMadeUpBox((box) => {
    const env = { DOOR_KEY: 'key', BOX_HOST: 'beta.invalid', BOX_HOST_KEY: 'ssh-ed25519 AAAA', COMMIT: 'a'.repeat(40), BRANCH: 'feature/beta-try' };
    assert.deepEqual(runBash(standIn + script, { ...env, FORCE: 'false' }, box).calls, [`${'a'.repeat(40)} feature/beta-try`]);
    assert.deepEqual(runBash(standIn + script, { ...env, FORCE: 'true' }, box).calls, [`${'a'.repeat(40)} feature/beta-try force`]);
    const unset = runBash(standIn + script, { ...env, DOOR_KEY: '', FORCE: 'false' }, box);
    assert.equal(unset.status, 1);
    assert.deepEqual(unset.calls, []);
    assert.match(unset.out, /DOOR_KEY is not set for this repository: nothing deployed/);
  });
});

test('beta-deploy.yml passes once the beta serves the branch\'s own versions, never a later one, and says so in the summary; any other answer fails', { skip: bashMissing }, () => {
  const script = runBlock(betaWorkflow, "The beta serves this commit's versions");
  const standIns = [
    'node() { printf "ACCOUNTS_HOST=accounts.invalid\\nRELAY_HOST=relay.invalid\\nPAGE_HOST=page.invalid\\n"; }',
    "gh() { case \"$*\" in *service.js*) printf \"export const ACCOUNT_VERSION = 'acct9';\\n\" ;; *wire.js*) printf \"export const RELAY_VERSION = 'world9';\\n\" ;; esac; }",
    'curl() { case "${@: -1}" in *accounts.invalid*) printf \'{"ok":true,"v":"%s"}\' "$ACCOUNTS_SERVE" ;; *) printf \'{"ok":true,"version":"%s"}\' "$RELAY_SERVE" ;; esac; }',
  ].join('\n') + '\n';
  onMadeUpBox((box) => {
    const summary = `${box}/summary`;
    const run = (accounts, relay) => {
      writeFileSync(summary, '');
      return runBash(standIns + script, { ACCOUNTS_SERVE: accounts, RELAY_SERVE: relay, COMMIT: 'a'.repeat(40), BRANCH: 'feature/beta-try', GITHUB_REPOSITORY: 'owner/repo', GITHUB_SERVER_URL: 'https://github.invalid', GITHUB_STEP_SUMMARY: summary }, box);
    };
    const served = run('acct9', 'world9');
    assert.equal(served.status, 0, served.out);
    assert.match(readFileSync(summary, 'utf8'), /^The beta runs `feature\/beta-try` at \[`a{11}`\]\(https:\/\/github\.invalid\/owner\/repo\/commit\/a{40}\): https:\/\/page\.invalid\n$/);
    for (const [accounts, relay, said] of [['acct10', 'world9', /account service serves 'acct10', not acct9/], ['acct9', 'world10', /relay serves 'world10', not world9/], ['acct9', '', /relay serves 'nothing', not world9/]]) {
      const failed = run(accounts, relay);
      assert.equal(failed.status, 1, `${accounts} ${relay}`);
      assert.match(failed.out, said);
      assert.equal(readFileSync(summary, 'utf8'), '', 'no summary for a deploy that does not serve');
    }
  });
});

// ── THE DOOR ────────────────────────────────────────────────────────

test('the door: its key runs one command with nothing else open, sudo lets the account run that command alone, and root owns the command and the key line', () => {
  assert.equal(/^DEPLOY=(\S+)$/m.exec(door)?.[1], '/usr/local/sbin/dfo-deploy', 'outside the checkout the dfo user owns');
  assert.ok(door.includes(`printf 'restrict,command="sudo -n %s" %s\\n' "$DEPLOY" "$DOOR_KEY"`));
  assert.ok(door.includes(`printf '%s ALL=(root) NOPASSWD: %s\\n' "$DOOR_USER" "$DEPLOY"`));
  assert.ok(door.includes('chown root:root "$DEPLOY.new"') && door.includes('chown root:root "$home/.ssh/authorized_keys"'));
  assert.ok(door.includes('visudo -cf /etc/sudoers.d/dfo-deploy.new'), 'the sudoers line is checked before it moves in');
});

/** The door's command with stand-ins for the box's programs, and its paths moved under `box`. */
function doorOnBox(box, standIns) {
  return doorCommand
    .replace('set -euo pipefail\n', `set -euo pipefail\n${standIns}`)
    .replaceAll('/run/dfo-deploy.lock', `${box}/lock`)
    .replaceAll('/var/lib/dfo-deploy/', `${box}/var/`)
    .replaceAll('/etc/dfo-deploy/', `${box}/etc/`)
    .replaceAll('/srv/dfo/', `${box}/srv/`);
}

/** Writes the branch the made-up box follows, as deploy-door.sh does: a branch's name, or * for any. */
function followBranch(box, branch) {
  mkdirSync(`${box}/etc`, { recursive: true });
  writeFileSync(`${box}/etc/branch`, `${branch}\n`);
}

const DOOR_FRONT_STAND_INS = [
  'flock() { :; }',
  'sleep() { :; }',
  'journalctl() { :; }',
  'systemctl() { return 1; }',
  'systemd-run() { echo "systemd-run $*" >> "$CALLS"; return "${RESULT:-0}"; }',
].join('\n') + '\n';
const UNIT_START = 'systemd-run --wait --quiet --collect --unit dfo-deploy -p StandardOutput=journal -p StandardError=journal -- /usr/local/sbin/dfo-deploy --run';

test('the door takes one line, a full commit id and `force` at most, and starts the deploy as a unit of its own that it follows to its end', { skip: bashMissing }, () => {
  onMadeUpBox((box) => {
    followBranch(box, 'main');
    const script = doorOnBox(box, DOOR_FRONT_STAND_INS);
    const commit = 'b'.repeat(40);
    for (const said of ['', 'main', `${commit.slice(0, 12)}`, `${commit} now`, `${commit};reboot`, `${commit.toUpperCase()}`, `${commit} main`]) {
      const refused = runBash(script, { INPUT: `${said}\n` }, box);
      assert.equal(refused.status, 1, JSON.stringify(said));
      assert.deepEqual(refused.calls, [], `${JSON.stringify(said)} starts nothing`);
    }
    const plain = runBash(script, { INPUT: `${commit}\n` }, box);
    assert.equal(plain.status, 0, plain.out);
    assert.deepEqual(plain.calls, [`${UNIT_START} ${commit} plain main`], 'the branch the box follows');
    assert.match(runBash(script, { INPUT: `${commit} force\n` }, box).calls[0], / --run b{40} force main$/);
    assert.equal(runBash(script, { INPUT: `${commit}\n`, RESULT: '3' }, box).status, 3, 'the deploy\'s result is the door\'s');
  });
});

test('a door that follows any branch takes the commit, its branch and `force` last; a name git would read as an option, a pattern or no branch starts nothing', { skip: bashMissing }, () => {
  onMadeUpBox((box) => {
    followBranch(box, '*');
    const script = doorOnBox(box, DOOR_FRONT_STAND_INS);
    const commit = 'b'.repeat(40);
    const refusedNames = ['-upload-pack=touch', '.hidden', 'a..b', 'feature/x.lock', 'feature//x', 'feature/', 'feature/.x', 'feature/*', 'x;reboot', 'a b', 'x force now'];
    for (const said of [commit, `${commit} `, ...refusedNames.map((name) => `${commit} ${name}`)]) {
      const refused = runBash(script, { INPUT: `${said}\n` }, box);
      assert.equal(refused.status, 1, JSON.stringify(said));
      assert.deepEqual(refused.calls, [], `${JSON.stringify(said)} starts nothing`);
    }
    const plain = runBash(script, { INPUT: `${commit} feature/beta-try\n` }, box);
    assert.equal(plain.status, 0, plain.out);
    assert.deepEqual(plain.calls, [`${UNIT_START} ${commit} plain feature/beta-try`]);
    assert.match(runBash(script, { INPUT: `${commit} feature/beta-try force\n` }, box).calls[0], / --run b{40} force feature\/beta-try$/);
    assert.match(runBash(script, { INPUT: `${commit} force\n` }, box).calls[0], / --run b{40} plain force$/, 'a branch named force');
  });
});

/** A deploy's own part run on a made-up box, with what the box records it runs afterwards. */
function deployOnMadeUpBox(options) {
  return onMadeUpBox((box) => {
    const result = runDeployOnBox(box, options);
    return { ...result, deployed: existsSync(`${box}/var/deployed`) ? readFileSync(`${box}/var/deployed`, 'utf8').trim() : '' };
  });
}

test('the deploy checks the commit out only when its branch holds it, it carries the realm stack, it is not behind what the box runs and the checkout is clean; it runs npm ci where a lock moved, then the stack and the page', { skip: bashMissing }, () => {
  const commit = 'd'.repeat(40);
  const deploy = (options) => deployOnMadeUpBox({ commit, ...options });
  const fresh = deploy({ locksMoved: '.' });
  assert.equal(fresh.status, 0, fresh.out);
  assert.deepEqual(fresh.calls, ['git fetch --quiet origin +refs/heads/main:refs/remotes/origin/main', `git checkout --quiet --detach ${commit}`, 'npm ci --no-audit --no-fund in .', 'stack RELAY_FORCE=', 'page --build']);
  assert.equal(fresh.deployed, commit, 'the box records what it runs once the page is built');
  const forced = deploy({ force: 'force', deployed: commit });
  assert.ok(forced.calls.includes('stack RELAY_FORCE=1'), 'force runs again over the same commit, and restarts the relay at once');
  for (const [why, options, said] of [
    ['not on its branch', { onBranch: false }, /is not on main: nothing deployed/],
    ['no realm stack', { stackMissing: true }, /carries no infra\/realm\/realm-stack\.sh: nothing deployed/],
    ['behind the box', { deployed: 'e'.repeat(40), behind: true }, /which is past d{40}: nothing deployed/],
    ['a dirty checkout', { dirty: ' M infra/realm/realm-stack.sh\n' }, /changes of its own: nothing deployed/],
  ]) {
    const refused = deploy(options);
    assert.equal(refused.status, 1, why);
    assert.match(refused.out, said, why);
    assert.ok(!refused.calls.some((call) => call.startsWith('git checkout') || call.startsWith('stack')), `${why}: nothing checked out or run`);
    assert.equal(refused.deployed, options.deployed ?? '', `${why}: the record stands`);
  }
  const again = deploy({ deployed: commit });
  assert.equal(again.status, 0);
  assert.match(again.out, /runs d{40} already/);
  assert.ok(!again.calls.some((call) => call.startsWith('stack')), 'a commit the box runs is not deployed twice');
});

test('a box that follows any branch fetches the branch the run named and goes back as readily as on; it still refuses a commit that branch does not hold or one with no realm stack', { skip: bashMissing }, () => {
  const commit = 'd'.repeat(40);
  const deploy = (options) => deployOnMadeUpBox({ commit, follows: '*', branch: 'feature/beta-try', ...options });
  const back = deploy({ deployed: 'e'.repeat(40), behind: true });
  assert.equal(back.status, 0, back.out);
  assert.deepEqual(back.calls, ['git fetch --quiet origin +refs/heads/feature/beta-try:refs/remotes/origin/feature/beta-try', `git checkout --quiet --detach ${commit}`, 'stack RELAY_FORCE=', 'page --build']);
  assert.equal(back.deployed, commit);
  assert.match(back.out, /the beta realm runs d{40} of feature\/beta-try/);
  for (const [why, options, said] of [
    ['not on its branch', { onBranch: false }, /is not on feature\/beta-try: nothing deployed/],
    ['no realm stack', { stackMissing: true }, /carries no infra\/realm\/realm-stack\.sh: nothing deployed/],
  ]) {
    const refused = deploy(options);
    assert.equal(refused.status, 1, why);
    assert.match(refused.out, said, why);
    assert.ok(!refused.calls.some((call) => call.startsWith('git checkout') || call.startsWith('stack')), `${why}: nothing checked out or run`);
  }
});

/** The deploy's own part of the door's command, run with `--run`, as the unit the door starts runs it. */
function runDeployOnBox(box, { commit, force = 'plain', follows = 'main', branch = follows, onBranch = true, stackMissing = false, deployed = '', behind = false, dirty = '', locksMoved = '' }) {
  for (const folder of ['srv/app/infra/realm', 'etc', 'var']) mkdirSync(`${box}/${folder}`, { recursive: true });
  writeFileSync(`${box}/srv/realm`, follows === '*' ? 'beta\n' : 'live\n');
  followBranch(box, follows);
  if (deployed) writeFileSync(`${box}/var/deployed`, `${deployed}\n`);
  writeFileSync(`${box}/srv/app/infra/realm/realm-stack.sh`, 'echo "stack RELAY_FORCE=${RELAY_FORCE}" >> "$CALLS"\n');
  writeFileSync(`${box}/srv/app/infra/realm/realm-page.sh`, 'echo "page $*" >> "$CALLS"\n');
  const standIns = [
    'sudo() { while [ "${1:-}" = -u ] || [ "${1:-}" = dfo ] || [ "${1:-}" = -H ]; do shift; done; "$@"; }',
    'npm() { local where=${PWD#*/srv/app}; where=${where#/}; echo "npm $* in ${where:-.}" >> "$CALLS"; }',
    'git() {',
    '  shift 2',
    '  case "$1" in',
    '    fetch | checkout) echo "git $*" >> "$CALLS" ;;',
    '    merge-base) if [ "${4#origin/}" != "$4" ]; then [ "$ON_BRANCH" = 1 ]; else [ "$BEHIND" = 1 ]; fi ;;',
    '    cat-file) [ "$STACK_MISSING" != 1 ] ;;',
    '    status) printf "%s" "$DIRTY" ;;',
    `    rev-parse) echo ${'c'.repeat(40)} ;;`,
    '    diff) case " $LOCKS_MOVED " in *" ${6%/package-lock.json} "*) return 1 ;; *) return 0 ;; esac ;;',
    '  esac',
    '}',
    'export -f sudo npm git',
  ].join('\n') + '\n';
  const script = doorOnBox(box, standIns).replace('if [ "${1:-}" = --run ]; then', `set -- --run ${commit} ${force} ${branch}\nif [ "\${1:-}" = --run ]; then`);
  return runBash(script, { ON_BRANCH: onBranch ? '1' : '0', STACK_MISSING: stackMissing ? '1' : '0', BEHIND: behind ? '1' : '0', DIRTY: dirty, LOCKS_MOVED: locksMoved }, box);
}

// ── THE STACK ───────────────────────────────────────────────────────

test('the stack keeps the counts and modes the box runs with unless the caller names others, and refuses one that is not a number or a known word', { skip: bashMissing }, () => {
  const kept = /\nkept\(\) \{[\s\S]*?\n\}\n/.exec(stack)?.[0];
  assert.ok(kept, 'the stack reads what the box holds with kept()');
  for (const [name, file] of [['RELAY_PROCS', '"$REALM_DIR/relay.conf" 16'], ['ACCOUNT_PROCS', '"$UNITS/$REALM_UNIT-accounts.service" 8'], ['GS_WORKERS', '"$UNITS/$REALM_UNIT-gs.service" 24'], ['GS_FOES', '"$UNITS/$REALM_UNIT-gs.service" 1'], ['GS_VITALS', '"$UNITS/$REALM_UNIT-gs.service" enforce']]) {
    assert.ok(stack.includes(`${name}=\${${name}:-$(kept ${name} ${file})}`), name);
  }
  onMadeUpBox((box) => {
    writeFileSync(`${box}/relay.conf`, 'RELAY_PROCS=10\nRELAY_ACCOUNTS=127.0.0.1:8787\n');
    writeFileSync(`${box}/gs.service`, '[Service]\nEnvironment=GS_WORKERS=12\nEnvironment=GS_FOES=0\n');
    const script = `${kept}printf '%s %s %s %s\\n' "$(kept RELAY_PROCS ${box}/relay.conf 16)" "$(kept GS_WORKERS ${box}/gs.service 24)" "$(kept GS_FOES ${box}/gs.service 1)" "$(kept GS_WORKERS ${box}/none 24)"`;
    assert.equal(runBash(script, {}, box).out.trim(), '10 12 0 24');
  });
  assert.ok(stack.includes('[[ "${!name}" =~ ^[1-9][0-9]{0,4}$ ]] || { echo "$name is a whole number, not ${!name}"; exit 1; }'));
});

/** The vault's key on a made-up box: the relay's restart door asks it. */
const BOX_VAULT_KEY = 'v'.repeat(64);
/** A stand-in for curl that records its arguments and what it read on stdin, and answers `$HEARD`. */
const CURL_STAND_IN = 'curl() { local said; said=$(cat); echo "curl $*" >> "$CALLS"; echo "stdin $said" >> "$CALLS"; printf \'%s\' "$HEARD"; }\nsleep() { echo "sleep $*" >> "$CALLS"; }\n';

/** The stack's choice of what restarts, run on a made-up box. `heard` is what the relay's restart door answers. */
function chooseRestarts(box, { running, recorded, inactive = '', settingsMoved = '', restart = 'changed', relayForce = '', vaultAt = '', tellS = 60, heard = '' }) {
  const start = stack.indexOf('echo "== what restarts"');
  const endLine = 'if restarting relay; then systemctl restart $REALM_UNIT-relay.target; fi';
  const choice = stack.slice(start, stack.indexOf(endLine) + endLine.length);
  for (const folder of ['realm/running', 'realm/secrets', 'app/infra/realm']) mkdirSync(`${box}/${folder}`, { recursive: true });
  for (const [service, fingerprint] of Object.entries(recorded)) writeFileSync(`${box}/realm/running/${service}`, `${fingerprint}\n`);
  writeFileSync(`${box}/realm/secrets/relay.env`, `CHAR_HOME=on\nEG_VOID_BEFORE=1\nVAULT_KEY=${BOX_VAULT_KEY}\n`);
  writeFileSync(`${box}/app/infra/realm/relay-hold.sh`, 'echo hold >> "$CALLS"\n');
  const standIns = `
set -euo pipefail
APP=${box}/app REALM_DIR=${box}/realm REALM_UNIT=dfo-live RELAY_PROCS=2 VAULT_AT='${vaultAt}' RESTART=${restart} RELAY_FORCE='${relayForce}' RESTART_TELL_S=${tellS}
sudo() { while [ "\${1:-}" = -u ] || [ "\${1:-}" = dfo ] || [ "\${1:-}" = -H ]; do shift; done; case "$*" in *runningCode.mjs*) printf '%s\\n' "$RUNNING" ;; *) "$@" ;; esac; }
install() { :; }
systemctl() {
  case "$1" in
    is-active) shift; [ "$1" != --quiet ] || shift; local unit; for unit in "$@"; do case " $INACTIVE " in *" $unit "*) ;; *) return 0 ;; esac; done; return 1 ;;
    *) echo "systemctl $*" >> "$CALLS" ;;
  esac
}
${CURL_STAND_IN}declare -A SETTINGS_BEFORE=([relay]=same [accounts]=same [gs]=same)
settings_print() { case " $SETTINGS_MOVED " in *" $1 "*) echo moved ;; *) echo same ;; esac; }
`;
  const runningLines = Object.entries(runningNow(running)).map(([service, fingerprint]) => `${service} ${fingerprint}`).join('\n');
  const result = runBash(standIns + choice, { RUNNING: runningLines, INACTIVE: inactive, SETTINGS_MOVED: settingsMoved, HEARD: heard }, box);
  return { ...result, relayEnv: readFileSync(`${box}/realm/secrets/relay.env`, 'utf8') };
}
const runningNow = (running) => ({ relay: 'r1', accounts: 'a1', gs: 'g1', ...running });

test('the stack restarts a service only when its code or start settings moved, it is not running or what it runs cannot be told; a relay that serves players waits for the hold first, and force skips it with a stamp', { skip: bashMissing }, () => {
  const same = { relay: 'r1', accounts: 'a1', gs: 'g1' };
  const restarted = (result) => result.calls.filter((call) => / restart /.test(call)).map((call) => call.split(' ').pop());
  onMadeUpBox((box) => {
    const quiet = chooseRestarts(box, { recorded: same });
    assert.equal(quiet.status, 0, quiet.out);
    assert.deepEqual(restarted(quiet), [], 'a merge that touched no service restarts none');
    assert.ok(!quiet.calls.includes('hold'));
    assert.ok(quiet.calls.includes('systemctl start dfo-live-settings'), 'the staff page\'s door is up again before any wait');
    assert.match(quiet.out, /relay keeps running: neither its code nor its settings changed/);
  });
  onMadeUpBox((box) => assert.deepEqual(restarted(chooseRestarts(box, { recorded: same, running: { gs: 'g2' } })), ['dfo-live-gs']));
  onMadeUpBox((box) => assert.deepEqual(restarted(chooseRestarts(box, { recorded: same, running: { gs: 'unknown' } })), ['dfo-live-gs'], 'what it runs cannot be told'));
  onMadeUpBox((box) => assert.deepEqual(restarted(chooseRestarts(box, { recorded: { relay: 'r1', gs: 'g1' } })), ['dfo-live-accounts'], 'no record'));
  onMadeUpBox((box) => assert.deepEqual(restarted(chooseRestarts(box, { recorded: same, settingsMoved: 'accounts' })), ['dfo-live-accounts']));
  onMadeUpBox((box) => assert.deepEqual(restarted(chooseRestarts(box, { recorded: same, inactive: 'dfo-live-relay@1.service' })), ['dfo-live-relay.target'], 'one relay process down'));
  onMadeUpBox((box) => assert.deepEqual(restarted(chooseRestarts(box, { recorded: same, restart: 'all' })), ['dfo-live-accounts', 'dfo-live-gs', 'dfo-live-relay.target']));
  onMadeUpBox((box) => assert.deepEqual(restarted(chooseRestarts(box, { recorded: same, running: { accounts: 'a2' }, vaultAt: '10.66.0.2:8787' })), [], 'an account service across the line is not this box\'s'));
  onMadeUpBox((box) => {
    const moved = chooseRestarts(box, { recorded: same, running: { relay: 'r2' } });
    assert.deepEqual(moved.calls.filter((call) => call === 'hold' || / restart /.test(call)), ['hold', 'systemctl restart dfo-live-relay.target'], 'the hold, then the restart');
    assert.doesNotMatch(moved.relayEnv, /EG_VOID_BEFORE/, 'an unforced restart takes an old stamp off');
  });
  onMadeUpBox((box) => {
    const forced = chooseRestarts(box, { recorded: same, relayForce: '1' });
    assert.deepEqual(restarted(forced), ['dfo-live-relay.target']);
    assert.ok(!forced.calls.includes('hold'), 'force does not wait');
    const stamp = Number(/^EG_VOID_BEFORE=(\d+)$/m.exec(forced.relayEnv)?.[1]);
    assert.ok(Math.abs(stamp - Date.now()) < 60_000, 'the stamp is the moment of the restart, in milliseconds');
  });
  onMadeUpBox((box) => {
    const down = chooseRestarts(box, { recorded: same, running: { relay: 'r2' }, inactive: 'dfo-live-relay@0.service dfo-live-relay@1.service' });
    assert.ok(!down.calls.includes('hold'), 'a relay that serves no one is not held');
  });
});

test('the stack tells players what is being updated before it restarts it, after the hold, and waits when anyone is on; the vault\'s key goes on stdin, never on a command line', { skip: bashMissing }, () => {
  const same = { relay: 'r1', accounts: 'a1', gs: 'g1' };
  const onLine = '{"ok":true,"n":3}';
  /** The door's asks, the waits, the hold and the restarts, in order, each ask as its body. */
  const steps = (result) => result.calls.flatMap((call) => {
    if (call.startsWith('curl ')) return [`ask ${/--data-binary (\S+) http:\/\/127\.0\.0\.1:8400\/v1\/restart$/.exec(call)?.[1]}`];
    if (call.startsWith('sleep ') || call === 'hold') return [call];
    return / restart /.test(call) ? [call.split(' ').pop()] : [];
  });
  onMadeUpBox((box) => {
    const gs = chooseRestarts(box, { recorded: same, running: { gs: 'g2' }, heard: onLine });
    assert.equal(gs.status, 0, gs.out);
    assert.deepEqual(steps(gs), ['ask {"s":60,"w":"server"}', 'sleep 60', 'dfo-live-gs'], 'told, a minute, then the restart');
    assert.deepEqual(gs.calls.filter((call) => call.startsWith('stdin ')), [`stdin x-dfo-vault-key: ${BOX_VAULT_KEY}`]);
    assert.ok(!gs.calls.some((call) => call.startsWith('curl ') && call.includes(BOX_VAULT_KEY)), 'the key is never an argument');
  });
  onMadeUpBox((box) => assert.deepEqual(steps(chooseRestarts(box, { recorded: same, running: { relay: 'r2' }, heard: onLine })), ['hold', 'ask {"s":60,"w":"relay"}', 'sleep 60', 'dfo-live-relay.target'], 'the hold first, so the minute is the restart\'s'));
  onMadeUpBox((box) => assert.deepEqual(steps(chooseRestarts(box, { recorded: same, restart: 'all', heard: onLine, tellS: 30 })), ['hold', 'ask {"s":30,"w":"both"}', 'sleep 30', 'dfo-live-accounts', 'dfo-live-gs', 'dfo-live-relay.target']));
  onMadeUpBox((box) => assert.deepEqual(steps(chooseRestarts(box, { recorded: same, settingsMoved: 'accounts', heard: onLine })), ['ask {"s":60,"w":"server"}', 'sleep 60', 'dfo-live-accounts'], 'the account service is the Server'));
  onMadeUpBox((box) => assert.deepEqual(steps(chooseRestarts(box, { recorded: same, running: { gs: 'g2' }, heard: '{"ok":true,"n":0}' })), ['ask {"s":60,"w":"server"}', 'dfo-live-gs'], 'nobody on: no wait'));
  onMadeUpBox((box) => {
    const silent = chooseRestarts(box, { recorded: same, running: { gs: 'g2' } });
    assert.deepEqual(steps(silent), ['ask {"s":60,"w":"server"}', 'dfo-live-gs'], 'a relay that does not answer holds nothing up');
    assert.match(silent.out, /the relay said: nothing/);
  });
  onMadeUpBox((box) => assert.deepEqual(steps(chooseRestarts(box, { recorded: same, running: { gs: 'g2' }, heard: onLine, tellS: 0 })), ['dfo-live-gs'], 'RESTART_TELL_S=0 tells nobody'));
  onMadeUpBox((box) => assert.deepEqual(steps(chooseRestarts(box, { recorded: same, heard: onLine })), [], 'nothing restarts: nobody is told'));
});

test('the stack tells the players it told ahead that the update is done, once every service answers, and refuses a lead out of the door\'s range', { skip: bashMissing }, () => {
  const helpers = /\ntell_players\(\) \{[\s\S]*?\n\}\n/.exec(stack)?.[0] + /\ntold_count\(\) \{[\s\S]*?\n\}\n/.exec(stack)?.[0];
  const doneStart = stack.indexOf('# Every service answers, so the players told of the restart hear that it is done.');
  const done = stack.slice(doneStart, stack.indexOf('\nfi\n', doneStart) + '\nfi\n'.length);
  assert.ok(doneStart > stack.indexOf('== FAILED: the account service answered'), 'said after every service answers, never on a failed run');
  onMadeUpBox((box) => {
    mkdirSync(`${box}/realm/secrets`, { recursive: true });
    writeFileSync(`${box}/realm/secrets/relay.env`, `VAULT_KEY=${BOX_VAULT_KEY}\n`);
    const doneWith = (told) => runBash(`set -euo pipefail\nREALM_DIR=${box}/realm RESTART_WHAT=relay PLAYERS_TOLD=${told}\n${CURL_STAND_IN}${helpers}${done}`, { HEARD: '{"ok":true,"n":2}' }, box);
    const said = doneWith(3);
    assert.equal(said.status, 0, said.out);
    assert.deepEqual(said.calls.filter((call) => call.startsWith('curl ')).map((call) => /--data-binary (\S+) /.exec(call)?.[1]), ['{"done":true,"w":"relay"}']);
    assert.deepEqual(doneWith(0).calls, [], 'no player was told ahead: nothing to say done');
  });
  const lead = /\ncase "\$RESTART_TELL_S" in .*esac\n/.exec(stack)?.[0];
  assert.ok(lead, 'the stack checks RESTART_TELL_S');
  onMadeUpBox((box) => {
    for (const [value, ok] of [['0', true], ['5', true], ['60', true], ['900', true], ['4', false], ['901', false], ['060', false], ['1m', false], ['', false]]) {
      assert.equal(runBash(`RESTART_TELL_S='${value}'${lead}`, {}, box).status === 0, ok, `RESTART_TELL_S=${value}`);
    }
  });
});

test('a service\'s start settings print the same when the run only moved its lines or a comment changed, and differently when a value did', { skip: bashMissing }, () => {
  const functions = /\nstarted_with\(\) \{[\s\S]*?\n\}\n/.exec(stack)?.[0] + /\nsettings_print\(\) \{[\s\S]*?\n\}\n/.exec(stack)?.[0];
  onMadeUpBox((box) => {
    mkdirSync(`${box}/realm/secrets`, { recursive: true });
    const printWith = (relayEnv, conf = 'RELAY_PROCS=2\n') => {
      writeFileSync(`${box}/realm/secrets/relay.env`, relayEnv);
      writeFileSync(`${box}/realm/relay.conf`, conf);
      return runBash(`set -euo pipefail\nREALM_DIR=${box}/realm APP=${box}/app UNITS=${box}/units REALM_UNIT=dfo-live REALM_CONFIG=wrangler.live.toml\n${functions}settings_print relay`, {}, box).out.trim();
    };
    const base = printWith('CHAR_HOME=on\nOWN_MODE=page\n');
    assert.match(base, /^[0-9a-f]{64}$/);
    assert.equal(printWith('OWN_MODE=page\nCHAR_HOME=on\n'), base, 'a line deleted and appended again');
    assert.equal(printWith('# the homes\nCHAR_HOME=on\n\nOWN_MODE=page\n'), base, 'a comment and a blank line');
    assert.notEqual(printWith('CHAR_HOME=off\nOWN_MODE=page\n'), base, 'a value');
    assert.notEqual(printWith('CHAR_HOME=on\nOWN_MODE=page\n', 'RELAY_PROCS=3\n'), base, 'another file the relay starts with');
  });
});

test('the stack records what a service runs only after every service answered, so a failed start is restarted by the next run', () => {
  const record = stack.indexOf('for service in "${RESTARTING[@]}"; do printf \'%s\\n\' "${RUNNING_NOW[$service]:-unknown}" > "$RUNNING_DIR/$service"; done');
  assert.ok(record > 0);
  for (const failure of ['== FAILED: the game server\'s room workers', '== FAILED: the account service answered']) {
    assert.ok(stack.indexOf(failure) > 0 && stack.indexOf(failure) < record, failure);
  }
});

// ── THE HOLD ────────────────────────────────────────────────────────

/** relay-hold.sh against made-up answers: each URL answers its list in turn, and its last answer after that. Each ask
 *  runs in its own subshell, so the count of asks is kept in a file. */
function holdWith(box, answers, egLaws = 'export const EG_LAWS = Object.freeze({ 1: SPEC_ONE, 2: SPEC_TWO });\n') {
  mkdirSync(`${box}/app/src/net/eliteGates`, { recursive: true });
  writeFileSync(`${box}/app/src/net/eliteGates/egDurable.js`, egLaws);
  const lists = Object.entries(answers).map(([path, said], index) => `answers_${index}=(${said.map((one) => `'${one}'`).join(' ')})\npaths_${index}='${path}'`).join('\n');
  const standIns = `
${lists}
curl() {
  local url="\${@: -1}" index list count
  for index in ${Object.keys(answers).map((_, index) => index).join(' ')}; do
    local path="paths_$index"
    [[ "$url" == *"\${!path}" ]] || continue
    list="answers_$index[@]"; local said=("\${!list}")
    count=$(cat "$CALLS.asked.$index" 2>/dev/null || echo 0); echo $((count + 1)) > "$CALLS.asked.$index"
    [ "$count" -lt "\${#said[@]}" ] || count=$((\${#said[@]} - 1))
    printf '%s' "\${said[$count]}"; [ -n "\${said[$count]}" ]
    return
  done
  return 7
}
sleep() { echo "sleep $1" >> "$CALLS"; }
date() { if [ "$1" = +%s ]; then echo 1000; else command date "$@"; fi; }
`;
  const script = read('infra/realm/relay-hold.sh').replace('set -euo pipefail\n', `set -euo pipefail\n${standIns}`);
  return runBash(script, { APP: `${box}/app` }, box);
}

test('the hold waits out a siege, drains a breach under a law this checkout does not draw until its last word, and holds one in a trial until it stands between trials; a question unanswered is not waited on', { skip: bashMissing }, () => {
  onMadeUpBox((box) => {
    const silent = holdWith(box, {});
    assert.equal(silent.status, 0, silent.out);
    assert.deepEqual(silent.calls, [], 'nothing answers: no wait');
  });
  onMadeUpBox((box) => {
    const siege = holdWith(box, { '/v1/seats/sieges/live': ['{"live":true}', '{"live":false}'], '/v1/eg/live': ['{"live":0}'] });
    assert.deepEqual(siege.calls, ['sleep 300'], 'one wait while the siege is live');
  });
  onMadeUpBox((box) => {
    const trial = holdWith(box, { '/v1/eg/live': ['{"live":1,"laws":[1],"between":false}', '{"live":1,"laws":[1],"between":true}'] });
    assert.deepEqual(trial.calls, ['sleep 15'], 'a breach in a trial, then between trials');
  });
  onMadeUpBox((box) => {
    const drain = holdWith(box, { '/v1/eg/live': ['{"live":1,"laws":[3],"until":5000000,"between":true}', '{"live":1,"laws":[3],"until":5000,"between":true}'] });
    assert.deepEqual(drain.calls, ['sleep 300'], 'law 3 is not drawn: wait until its last word has passed');
  });
  onMadeUpBox((box) => {
    const stuck = holdWith(box, { '/v1/eg/live': ['{"live":1,"laws":[1],"between":false}'] });
    assert.equal(stuck.calls.length, 79, 'at most twenty minutes for a trial: the eightieth ask restarts');
  });
});

test('the hold reads every spec law however EG_LAWS is laid out, and refuses to drain against an empty list', { skip: bashMissing }, () => {
  const answers = { '/v1/eg/live': ['{"live":1,"laws":[2],"until":5000000,"between":true}'] };
  onMadeUpBox((box) => assert.deepEqual(holdWith(box, answers, 'export const EG_LAWS = Object.freeze({\n  1: SPEC_ONE,\n  2: SPEC_TWO,\n});\n').calls, [], 'laid over lines'));
  onMadeUpBox((box) => {
    const empty = holdWith(box, answers, 'export const EG_LAWS = Object.freeze({});\n');
    assert.equal(empty.status, 1);
    assert.match(empty.out, /could not read EG_LAWS/);
  });
  assert.ok(read('src/net/eliteGates/egDurable.js').includes('export const EG_LAWS = Object.freeze({'), 'the hold reads the line the law writes');
});
