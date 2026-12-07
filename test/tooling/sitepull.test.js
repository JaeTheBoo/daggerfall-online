// Following a branch, the box serves dfo-website's page only from a release it can prove was reviewed (site-pull.sh):
// each change since the installed commit merged one pull request a second person approved on its final head, and CI
// passed on the newest commit. In every case the tree meets the rules dfo-website's CI holds. The box cannot run here,
// so these run the script on a made-up box: a real git repository stands in for dfo-website, a stand-in curl answers as
// GitHub from a list, and stand-ins take the place of root, the deploy lock, systemd and the disk.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const pull = read('infra/realm/site-pull.sh');
const door = read('infra/realm/deploy-door.sh');
const doorCommand = door.slice(door.indexOf("<<'DEPLOY'\n"), door.indexOf('\nDEPLOY\n'));
const page = read('infra/realm/realm-page.sh');
const retire = read('infra/realm/realm-retire.sh');
const SCRIPT = fileURLToPath(new URL('../../infra/realm/site-pull.sh', import.meta.url));

const gitVersion = /git version (\d+)\.(\d+)/.exec(spawnSync('git', ['--version'], { encoding: 'utf8' }).stdout ?? '');
const skip =
  process.platform !== 'linux' ? 'the script needs a Linux box with GNU coreutils, sed and grep'
  : spawnSync('jq', ['--version']).status !== 0 ? 'no jq here'
  : spawnSync('iconv', ['--version']).status !== 0 ? 'no iconv here'
  : !gitVersion || Number(gitVersion[1]) * 1000 + Number(gitVersion[2]) < 2038 ? 'no git 2.38 or later here'
  : false;
const REAL_GIT = skip ? '' : spawnSync('bash', ['-c', 'command -v git'], { encoding: 'utf8' }).stdout.trim();

/** The value site-pull.sh gives a constant on its own line, as written. */
function constant(name) {
  const found = new RegExp(`^${name}=(.*)$`, 'm').exec(pull);
  assert.ok(found, `site-pull.sh sets ${name}`);
  return found[1];
}

const META_POLICY = "default-src 'none'; style-src 'self'; font-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'";
const TAG = `<meta http-equiv="Content-Security-Policy" content="${META_POLICY}" />`;
const TOKEN = `github_pat_${'A1b2'.repeat(10)}`;
const MERGED_AT = '2026-12-04T12:00:00Z';
const BEFORE_MERGE = '2026-12-04T11:00:00Z';
const pageWith = (head) => `<!doctype html>\n<html lang="en">\n<head>\n  <meta charset="utf-8" />\n  ${head}\n  <title>Daggerfall Online</title>\n</head>\n<body><p>A page.</p></body>\n</html>\n`;
const FIRST = Object.freeze({
  'public/index.html': pageWith(TAG),
  'public/site/styles/page.css': 'body { color: #111; }\n',
  'public/site/img/icon.svg': '<svg xmlns="http://www.w3.org/2000/svg"></svg>\n',
  'README.md': 'Not served.\n',
});
const SECOND = Object.freeze({ ...FIRST, 'public/site/styles/page.css': 'body { color: #222; }\n' });
const many = (count) => Object.fromEntries(Array.from({ length: count }, (_, at) => [`public/site/styles/s${at}.css`, 'p {}\n']));

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
/** The build digest as dfo-website's tools/lib/release.ts makes it: the sha256 of the sums of public/'s files, sorted. */
function digestOf(files) {
  const served = Object.keys(files).filter((path) => path.startsWith('public/')).map((path) => path.slice('public/'.length)).sort();
  return sha256(Buffer.from(served.map((path) => `${sha256(Buffer.from(files[`public/${path}`]))}  ${path}\n`).join(''), 'utf8'));
}

// ── WHAT STANDS IN FOR THE BOX ──────────────────────────────────────

/** curl answers each call from the route list: the first route whose match fits the call's path, after the repository. */
const ROUTE = 'first(.[] | select(.match as $m | $call | test($m))) // empty\n';
const STAND_INS = {
  curl: String.raw`#!/bin/bash
printf '%s\n' "$*" >> "$CALLS.argv"
out= head= url=
while [ $# -gt 0 ]; do
  case "$1" in
    --output) out=$2; shift 2 ;;
    --dump-header) head=$2; shift 2 ;;
    --config) if [ "$2" = - ]; then cat >> "$CALLS.stdin"; fi; shift 2 ;;
    --write-out | --max-time | --proto | --header) shift 2 ;;
    --version) echo 'curl stand-in'; exit 0 ;;
    -*) shift ;;
    *) url=$1; shift ;;
  esac
done
call=$(printf '%s' "$url" | sed 's|^https://api\.github\.com/repos/[^/]*/[^/]*||')
printf 'curl %s\n' "$call" >> "$CALLS"
route=$(jq -c --arg call "$call" -f "$STANDINS/route.jq" "$ROUTES")
if [ -z "$route" ]; then printf 000; exit 7; fi
fail=$(jq -r '.fail // 0' <<< "$route")
if [ "$fail" != 0 ]; then printf 000; exit "$fail"; fi
jq -j '"HTTP/2 \(.status)\r\n", ((.headers // [])[] | "\(.)\r\n"), "\r\n"' <<< "$route" > "$head"
jq -c '.body' <<< "$route" > "$out"
jq -j '.status' <<< "$route"
`,
  systemctl: String.raw`#!/bin/bash
printf 'systemctl %s\n' "$*" >> "$CALLS"
case "$1" in
  show) if [ "$5" = dfo-deploy ]; then echo "$DEPLOY_STATE"; else echo inactive; fi ;;
  start) exec bash "$SITE_SCRIPT" run >> "$CALLS.round" 2>&1 ;;
  enable)
    if [ "$ENABLE_FAILS" = 1 ]; then echo 'Failed to enable unit: Unit file dfo-site-pull.timer does not exist.' >&2; exit 1; fi
    echo 'Created symlink /etc/systemd/system/timers.target.wants/dfo-site-pull.timer.' >&2
    ;;
esac
exit 0
`,
  flock: String.raw`#!/bin/bash
printf 'flock %s\n' "$*" >> "$CALLS"
conflict=1
while [ $# -gt 0 ]; do
  if [ "$1" = -E ]; then conflict=$2; shift; fi
  shift
done
if [ "$LOCK_HELD" = 1 ]; then exit "$conflict"; fi
if [ -n "$FLOCK_ERROR" ]; then exit "$FLOCK_ERROR"; fi
`,
  df: String.raw`#!/bin/bash
if [ "$DF_FAILS" = 1 ]; then echo "df: cannot read the disk" >&2; exit 1; fi
printf 'Avail\n%s\n' "$DF_AVAIL"
`,
  id: String.raw`#!/bin/bash
[ "$1" = -u ] && echo 0
`,
  chown: String.raw`#!/bin/bash
printf 'chown %s\n' "$*" >> "$CALLS"
`,
  useradd: String.raw`#!/bin/bash
printf 'useradd %s\n' "$*" >> "$CALLS"
`,
  install: String.raw`#!/bin/bash
printf 'install %s\n' "$*" >> "$CALLS"
for last; do :; done
mkdir -p "$last"
`,
  sudo: String.raw`#!/bin/bash
printf 'sudo %s\n' "$*" >> "$CALLS"
while [ "$1" = -u ] || [ "$1" = -H ]; do
  if [ "$1" = -u ]; then shift; fi
  shift
done
# This box cannot become dfo-site, so the test says which folders dfo-site can enter, and which commands it lacks.
if [ "$1" = test ] && [ "$2" = -x ]; then case " $SUDO_ENTERS " in *" $3 "*) exit 0 ;; esac; exit 1; fi
case " $SUDO_LACKS " in *" $1 "*) echo "sudo: $1: command not found" >&2; exit 1 ;; esac
exec "$@"
`,
  git: String.raw`#!/bin/bash
printf '%s\n' "$*" >> "$CALLS.argv"
if [ "$1" = --version ] && [ -n "$GIT_VERSION_SAID" ]; then echo "$GIT_VERSION_SAID"; exit 0; fi
case " $* " in
  *" ls-remote "* | *" fetch "*)
    if [ "$GIT_DOWN" = 1 ]; then echo "fatal: unable to access the remote: Could not resolve host" >&2; exit 128; fi
    if [ "$GIT_REFUSED" = 1 ] || { [ "$GIT_REFUSED" = pull ] && [[ $* == *refs/pull/* ]]; }; then
      echo "fatal: Authentication failed for the remote" >&2
      exit 128
    fi
    ;;
esac
# A git that dies partway through a list: its first record goes out, then the error.
if [ -n "$GIT_CUT_SHORT" ] && [[ " $* " == *" $GIT_CUT_SHORT "* ]]; then
  if [[ " $* " == *" -z "* ]]; then "$REAL_GIT" "$@" | head -z -n 1; else "$REAL_GIT" "$@" | head -n 1; fi
  echo "fatal: the list was cut short" >&2
  exit 128
fi
exec "$REAL_GIT" "$@"
`,
};

/** Git with no settings of the machine's own, so the test's repositories and the script's mirror see the same. */
const GIT_ENV = {
  GIT_CONFIG_GLOBAL: '/dev/null',
  GIT_CONFIG_NOSYSTEM: '1',
  GIT_AUTHOR_NAME: 'Site Test',
  GIT_AUTHOR_EMAIL: 'site@example.invalid',
  GIT_COMMITTER_NAME: 'Site Test',
  GIT_COMMITTER_EMAIL: 'site@example.invalid',
};
function git(cwd, args, { input, env = {} } = {}) {
  const result = spawnSync('git', ['-c', 'commit.gpgsign=false', ...args], { cwd, input, encoding: 'utf8', env: { ...process.env, ...GIT_ENV, ...env } });
  assert.equal(result.status, 0, `git ${args.join(' ')}: ${result.stderr}`);
  return result.stdout.trim();
}

const standInEnv = (box) => ({
  ...GIT_ENV,
  PATH: `${box}/bin:${process.env.PATH}`,
  CALLS: `${box}/calls`,
  ROUTES: `${box}/routes.json`,
  STANDINS: `${box}/bin`,
  SITE_SCRIPT: `${box}/site-pull.sh`,
  REAL_GIT,
  DEPLOY_STATE: 'inactive',
  LOCK_HELD: '0',
  FLOCK_ERROR: '',
  GIT_DOWN: '0',
  GIT_REFUSED: '0',
  GIT_CUT_SHORT: '',
  GIT_VERSION_SAID: '',
  SUDO_ENTERS: '',
  SUDO_LACKS: '',
  ENABLE_FAILS: '',
  DF_FAILS: '',
  DF_AVAIL: String(2 ** 40),
});

/** The script with its paths moved onto the made-up box, and dfo-website's address onto a local repository. */
function siteOnBox(box) {
  // The script reads none of its paths from the environment, so nobody can move one by setting it. The test moves them
  // in its own copy instead.
  let text = pull;
  for (const [from, to] of [
    ['SITE_REMOTE=https://github.com/$SITE_REPOSITORY.git', `SITE_REMOTE=${box}/remote.git`],
    ['SITE_HOME=/var/lib/dfo-site', `SITE_HOME=${box}/lib`],
    ['SITE_CONFIG=/etc/dfo-site', `SITE_CONFIG=${box}/etc`],
    ['SITE_COMMAND=/usr/local/sbin/dfo-site-pull', `SITE_COMMAND=${box}/sbin/dfo-site-pull`],
    ['SITE_UNITS=/etc/systemd/system', `SITE_UNITS=${box}/units`],
    ['SITE_DEPLOY_LOCK=/run/dfo-deploy.lock', `SITE_DEPLOY_LOCK=${box}/lock`],
  ]) {
    assert.equal(text.split(`\n${from}\n`).length, 2, `site-pull.sh sets ${from} once`);
    text = text.replace(`\n${from}\n`, `\n${to}\n`);
  }
  return text;
}

/** A made-up box serving `realm`, with dfo-website as a bare repository on it and a work repository to build commits. */
function madeUpSite(box, realm) {
  for (const folder of ['bin', 'lib', 'etc', 'sbin', 'units', 'www', 'game']) mkdirSync(`${box}/${folder}`, { recursive: true });
  for (const [name, text] of Object.entries(STAND_INS)) {
    writeFileSync(`${box}/bin/${name}`, text);
    chmodSync(`${box}/bin/${name}`, 0o755);
  }
  writeFileSync(`${box}/bin/route.jq`, ROUTE);
  writeFileSync(`${box}/site-pull.sh`, siteOnBox(box));
  writeFileSync(`${box}/lock`, '');
  writeFileSync(`${box}/etc/site.env`, `REALM=${realm}\nREALM_SITE=${box}/www\nREALM_WWW=${box}/game\n`);
  writeFileSync(`${box}/etc/token`, `${TOKEN}\n`);
  writeFileSync(`${box}/game/index.html`, 'The game.\n');
  writeFileSync(`${box}/routes.json`, '[]');
  const remote = `${box}/remote.git`;
  const work = `${box}/work`;
  git(box, ['init', '-q', '--bare', '-b', 'main', remote]);
  // GitHub lets a repository's default branch be deleted; a bare repository refuses unless told otherwise.
  git(remote, ['config', 'receive.denyDeleteCurrent', 'ignore']);
  git(box, ['init', '-q', work]);
  const blobs = new Map();
  const blob = (content) => {
    const key = sha256(Buffer.from(content));
    if (!blobs.has(key)) blobs.set(key, git(work, ['hash-object', '-w', '--stdin'], { input: content }));
    return blobs.get(key);
  };
  let made = 0;
  const site = {
    box,
    work,
    /** The tree of exactly `files`: each path's content, or { mode, content }, or { mode: '160000', oid }. */
    treeOf(files) {
      const index = `${work}/.git/site-index`;
      rmSync(index, { force: true });
      const records = Object.entries(files).map(([path, spec]) => {
        const { mode = '100644', content = '', oid } = typeof spec === 'string' || Buffer.isBuffer(spec) ? { content: spec } : spec;
        return `${mode} ${mode === '160000' ? 'commit' : 'blob'} ${oid ?? blob(content)}\t${path}\0`;
      });
      git(work, ['update-index', '-z', '--index-info'], { input: records.join(''), env: { GIT_INDEX_FILE: index } });
      return git(work, ['write-tree'], { env: { GIT_INDEX_FILE: index } });
    },
    commitTree(tree, parents = [], message = `change ${++made}`) {
      return git(work, ['commit-tree', tree, ...parents.flatMap((parent) => ['-p', parent]), '-m', message]);
    },
    commit(files, parents = [], message = undefined) {
      return site.commitTree(site.treeOf(files), parents, message);
    },
    push(commit, branch = 'main') {
      git(work, ['push', '-q', '--force', remote, `${commit}:refs/heads/${branch}`]);
    },
    pushRef(commit, ref) {
      git(work, ['push', '-q', '--force', remote, `${commit}:${ref}`]);
    },
    deleteBranch(branch) {
      git(work, ['push', '-q', remote, `:refs/heads/${branch}`]);
    },
    answers(routes) {
      writeFileSync(`${box}/routes.json`, JSON.stringify(routes));
    },
    state(line) {
      writeFileSync(`${box}/etc/pull`, `${line}\n`);
    },
    pulled() {
      return readFileSync(`${box}/etc/pull`, 'utf8');
    },
    run(args, env = {}, input = '') {
      for (const file of ['calls', 'calls.argv', 'calls.stdin', 'calls.round']) writeFileSync(`${box}/${file}`, '');
      const result = spawnSync('bash', [`${box}/site-pull.sh`, ...args], { input, encoding: 'utf8', env: { ...process.env, ...standInEnv(box), ...env } });
      const text = (file) => readFileSync(`${box}/${file}`, 'utf8');
      return {
        status: result.status,
        stdout: result.stdout,
        out: `${result.stdout}${result.stderr}${text('calls.round')}`,
        calls: text('calls').split('\n').filter(Boolean),
        argv: text('calls.argv'),
        stdin: text('calls.stdin'),
      };
    },
    record(name) {
      return existsSync(`${box}/lib/${name}`) ? readFileSync(`${box}/lib/${name}`, 'utf8').trim() : '';
    },
    release() {
      const file = `${box}/www/served/site/RELEASE`;
      return existsSync(file) ? readFileSync(file, 'utf8').split('\n').filter(Boolean) : null;
    },
    served(path) {
      const file = `${box}/www/served/${path}`;
      return existsSync(file) ? readFileSync(file, 'utf8') : null;
    },
    mirror(ref) {
      return git(`${box}/lib/mirror`, ['rev-parse', ref]);
    },
    /** dfo-website's first release on main, installed by hand as the owner does on a new box. */
    install(files) {
      const first = site.commit(files);
      site.push(first);
      const done = site.run(['at', first]);
      assert.equal(done.status, 0, done.out);
      return first;
    },
    /** What a refusal must leave as it was. */
    kept() {
      return { release: site.release(), installed: site.record('installed') };
    },
  };
  return site;
}

function onSite(use, realm = 'beta') {
  const box = mkdtempSync(join(tmpdir(), 'site-pull-'));
  try {
    return use(madeUpSite(box, realm));
  } finally {
    rmSync(box, { recursive: true, force: true });
  }
}

/** A refused round: it fails, names the commit and why, and leaves the served release and its record. */
function assertRefused(site, result, commit, said, kept, why = said) {
  assert.equal(result.status, 1, `${why}: ${result.out}`);
  const line = result.out.split('\n').find((text) => text.startsWith(`refused ${commit}: `)) ?? '';
  assert.ok(line.includes(said), `${why}: ${result.out}`);
  assert.deepEqual(site.release(), kept.release, `${why}: the served release stands`);
  assert.equal(site.record('installed'), kept.installed, `${why}: and its record`);
}

// ── GITHUB'S ANSWERS ────────────────────────────────────────────────

const answer = (match, body, more = {}) => ({ match, status: 200, headers: [], body, ...more });
const pr = (number, merge, head, more = {}) => ({ number, merge_commit_sha: merge, merged_at: MERGED_AT, base: { ref: 'main' }, head: { sha: head }, user: { login: 'designer', type: 'User' }, ...more });
const review = (login, state, commitId, submittedAt = BEFORE_MERGE, type = 'User') => ({ user: { login, type }, state, commit_id: commitId, submitted_at: submittedAt });
const commitBy = (author, committer = author) => ({ author: author === null ? null : { login: author }, committer: committer === null ? null : { login: committer } });
/** The pull request GitHub names for a merge commit, its reviews and its commits. */
function pullAnswers(merge, number, head, { pull = pr(number, merge, head), reviews = [review('reviewer', 'APPROVED', head)], commits = [commitBy('designer')], reviewHeaders = [] } = {}) {
  return [
    answer(`^/commits/${merge}/pulls\\?`, [pull]),
    answer(`^/pulls/${number}/reviews\\?`, reviews, { headers: reviewHeaders }),
    answer(`^/pulls/${number}/commits\\?`, commits),
  ];
}
const CI_JOBS = ['verify (22.18.0)', 'verify (24)'];
/** The CI run GitHub names for a pushed commit, and its jobs: each of CI_JOBS with one conclusion, or { name: conclusion }. */
function ciAnswers(sha, { id = 41, path = '.github/workflows/ci.yml', branch = 'main', status = 'completed', conclusion = 'success', jobs = 'success' } = {}) {
  const ran = typeof jobs === 'string' ? Object.fromEntries(CI_JOBS.map((name) => [name, jobs])) : jobs;
  return [
    answer(`^/actions/runs\\?head_sha=${sha}&`, { total_count: 1, workflow_runs: [{ id, path, head_branch: branch, head_sha: sha, event: 'push', status, conclusion }] }),
    answer(`^/actions/runs/${id}/jobs\\?`, { total_count: Object.keys(ran).length, jobs: Object.entries(ran).map(([name, done]) => ({ name, status: 'completed', conclusion: done })) }),
  ];
}

/** A site with FIRST installed and an approved merge of SECOND on main, its answers given and the pull on. */
function withApprovedMerge(site) {
  const first = site.install(FIRST);
  const head = site.commit(SECOND, [first]);
  const merge = site.commit(SECOND, [first, head]);
  site.push(merge);
  site.answers([...ciAnswers(merge), ...pullAnswers(merge, 5, head)]);
  site.state('on');
  return { first, head, merge };
}

// ── WHAT THE BOX HOLDS ──────────────────────────────────────────────

test("the header policy is the page's policy with frame-ancestors added, which a meta tag cannot carry", { skip }, () => {
  const said = spawnSync('bash', ['-c', '. "$1"; printf "%s\\n%s" "$SITE_META_POLICY" "$SITE_POLICY"', 'bash', SCRIPT], { encoding: 'utf8' });
  assert.equal(said.status, 0, said.stderr);
  assert.deepEqual(said.stdout.split('\n'), [META_POLICY, `${META_POLICY}; frame-ancestors 'none'`], 'the values the script sets');
});

test("a round waits on the deploy door's own lock and unit", () => {
  assert.equal(constant('SITE_DEPLOY_LOCK'), /\nexec 9> (\S+)\n/.exec(doorCommand)?.[1]);
  assert.equal(constant('SITE_DEPLOY_UNIT'), /\nUNIT=(\S+)\n/.exec(doorCommand)?.[1]);
});

test("the version check passes git 2.38 or later, the first with merge-tree --write-tree, and no older git", { skip }, () => {
  for (const [version, ok] of [['git version 2.37.1', false], ['git version 2.38.0', true], ['git version 2.43.5', true], ['git version 3.0.0', true], ['git version 1.99.9', false]]) {
    const result = spawnSync('bash', ['-c', '. "$1"; site_git_new_enough "$2"', 'bash', SCRIPT, version]);
    assert.equal(result.status === 0, ok, version);
  }
});

test('retiring a realm turns its website pull off, after the checks and the backup and before the record goes', { skip }, () => {
  const lines = retire.split('\n');
  const off = lines.indexOf("if [ -f /etc/dfo-site/pull ]; then printf 'off\\n' > /etc/dfo-site/pull; fi");
  assert.ok(off > lines.findIndex((line) => line.startsWith('echo "== a backup')) && off < lines.indexOf('rm -f "$REALM_RECORD"'), 'in its place');
  assert.deepEqual([constant('SITE_CONFIG'), constant('SITE_STATE')], ['/etc/dfo-site', '$SITE_CONFIG/pull'], 'the state the pull reads');
  const dir = mkdtempSync(join(tmpdir(), 'site-retire-'));
  try {
    const line = lines[off].replaceAll('/etc/dfo-site/pull', `${dir}/pull`);
    writeFileSync(`${dir}/pull`, 'on\n');
    assert.equal(spawnSync('bash', ['-c', line]).status, 0);
    assert.equal(readFileSync(`${dir}/pull`, 'utf8'), 'off\n');
    rmSync(`${dir}/pull`);
    assert.equal(spawnSync('bash', ['-c', line]).status, 0);
    assert.equal(existsSync(`${dir}/pull`), false, 'a box without the pull gains no state');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("each game deploy writes the pull's command and units again where install ran, and a refresh that fails never fails the deploy", { skip }, () => {
  const start = page.indexOf('if [ -f "$SITE_ENV" ]; then\n');
  assert.ok(start > page.indexOf('caddy_reload_if_changed "$CADDY_BEFORE"'), 'after the Caddy step');
  const block = page.slice(start, page.indexOf('\nfi\n', start) + 4);
  assert.equal(constant('SITE_ENV'), '$SITE_CONFIG/site.env', 'the file install writes');
  const dir = mkdtempSync(join(tmpdir(), 'site-refresh-'));
  try {
    mkdirSync(`${dir}/app/infra/realm`, { recursive: true });
    writeFileSync(`${dir}/app/infra/realm/site-pull.sh`, 'printf "%s\\n" "$*" >> "$LOG"\nexit "$FAIL"\n');
    const run = (fail) => spawnSync('bash', ['-c', `set -euo pipefail\nAPP="$1"; SITE_ENV="$2"\n${block}echo went on`, 'bash', `${dir}/app`, `${dir}/site.env`], { encoding: 'utf8', env: { ...process.env, LOG: `${dir}/log`, FAIL: fail } });
    assert.equal(run('0').stdout, 'went on\n');
    assert.equal(existsSync(`${dir}/log`), false, 'no install, no refresh');
    writeFileSync(`${dir}/site.env`, 'REALM=beta\n');
    assert.equal(run('0').stdout, 'went on\n');
    assert.equal(readFileSync(`${dir}/log`, 'utf8'), 'refresh\n');
    const failed = run('1');
    assert.equal(failed.status, 0, 'the deploy goes on');
    assert.equal(failed.stdout, '== the website pull was not refreshed: run site-pull.sh refresh by hand\nwent on\n');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("install and each deploy write the realm's names, its folder, the command and its units: a round runs as dfo-site, out of sight of the realm's secrets, every five minutes", { skip }, () => {
  onSite((site) => {
    const { box } = site;
    rmSync(`${box}/www`, { recursive: true });
    writeFileSync(`${box}/calls`, '');
    const script = `set -euo pipefail\n. "${box}/site-pull.sh"\nREALM=live REALM_SITE="${box}/www" REALM_WWW="${box}/game"\nsite_refresh\n`;
    const result = spawnSync('bash', ['-c', script], { encoding: 'utf8', env: { ...process.env, ...standInEnv(box) } });
    assert.equal(result.status, 0, result.stderr);
    assert.ok(statSync(`${box}/www`).isDirectory(), "a new realm's folder is made before its first round");
    assert.equal(readFileSync(`${box}/etc/site.env`, 'utf8'), `REALM=live\nREALM_SITE=${box}/www\nREALM_WWW=${box}/game\n`);
    assert.equal(readFileSync(`${box}/sbin/dfo-site-pull`, 'utf8'), readFileSync(`${box}/site-pull.sh`, 'utf8'), "the command is this checkout's script");
    const calls = readFileSync(`${box}/calls`, 'utf8').split('\n').filter(Boolean);
    assert.ok(calls.includes(`chown dfo-site:dfo-site ${box}/lib ${box}/www`), 'the round owns its folders');
    assert.ok(calls.includes(`chown root:root ${box}/sbin/dfo-site-pull.new`), 'root owns the command, written beside it and then moved');
    assert.deepEqual(calls.filter((call) => call.startsWith('systemctl ')), ['systemctl daemon-reload', 'systemctl enable --now dfo-site-pull.timer']);
    const unit = readFileSync(`${box}/units/dfo-site-pull.service`, 'utf8').split('\n');
    for (const line of ['Type=oneshot', 'User=dfo-site', 'Group=dfo-site', `ExecStartPre=+/usr/bin/touch ${box}/lock`, `ExecStart=${box}/sbin/dfo-site-pull run`, 'TimeoutStartSec=5min', 'UMask=0022', 'NoNewPrivileges=yes', 'PrivateTmp=yes', 'ProtectHome=yes', 'ProtectSystem=strict', `ReadWritePaths=${box}/lib ${box}/www`]) {
      assert.ok(unit.includes(line), line);
    }
    const hidden = unit.find((line) => line.startsWith('InaccessiblePaths='))?.slice('InaccessiblePaths='.length).split(' ');
    assert.deepEqual(hidden, ['-/srv/dfo', '-/etc/dfo-backup', '-/var/lib/dfodoor', '-/var/lib/dfodeploy', '-/var/lib/dfooperation', '-/var/lib/caddy'], "the checkout and its secrets, the backup's, the doors' accounts and Caddy's keys");
    for (const doorScript of ['deploy-door.sh', 'secret-door.sh', 'operation-door.sh']) {
      const user = /^DOOR_USER=(\S+)$/m.exec(read(`infra/realm/${doorScript}`))?.[1];
      assert.ok(hidden.includes(`-/var/lib/${user}`), `${doorScript}'s account`);
    }
    const timer = readFileSync(`${box}/units/dfo-site-pull.timer`, 'utf8').split('\n');
    for (const line of ['OnCalendar=*:0/5', 'RandomizedDelaySec=30', 'Persistent=true', 'WantedBy=timers.target']) assert.ok(timer.includes(line), line);
    assert.equal(result.stderr.includes('Created symlink'), false, 'what enable says is hidden while it works');
    const failed = spawnSync('bash', ['-c', script], { encoding: 'utf8', env: { ...process.env, ...standInEnv(box), ENABLE_FAILS: '1' } });
    assert.equal(failed.status, 1, failed.stderr);
    assert.ok(failed.stderr.includes('systemctl could not enable dfo-site-pull.timer: Failed to enable unit: Unit file dfo-site-pull.timer does not exist.'), failed.stderr);
  });
});

test("the self-check's stand-in holds the modes the realm's stack sets: /srv/dfo open to all, the secrets to dfo alone", () => {
  const stack = read('infra/realm/realm-stack.sh').split('\n').map((line) => line.trim());
  assert.ok(stack.includes('install -d -m 755 /srv/dfo'), 'the self-check must pass the /srv/dfo every deploy leaves at mode 755');
  assert.ok(stack.includes('chmod 700 "$REALM_DIR/secrets"'), 'and its stand-in takes the secrets as mode 700, as the stack makes them');
});

test("the self-check stops install where the realm names no folder, has no secrets yet, or lets dfo-site enter them, or where dfo-site lacks git 2.38, jq, curl or iconv, and passes a /srv/dfo that deploys keep open (mutants: the self-check on the wrong folder; the secrets left unchecked; missing secrets taken as shut; no realm folder taken as one)", { skip }, () => {
  onSite((site) => {
    const realm = `${site.box}/srv/dfo/beta`;
    const secrets = `${realm}/secrets`;
    mkdirSync(secrets, { recursive: true });
    const check = (env = {}) => spawnSync('bash', ['-c', '. "$1"; site_self_check', 'bash', `${site.box}/site-pull.sh`], { encoding: 'utf8', env: { ...process.env, ...standInEnv(site.box), REALM_DIR: realm, ...env } });
    const fine = check();
    assert.equal(fine.status, 0, fine.stderr);
    const open = check({ SUDO_ENTERS: `${site.box}/srv/dfo ${realm}` });
    assert.equal(open.status, 0, `a /srv/dfo of mode 755, as every deploy leaves it, with its secrets shut: ${open.stderr}`);
    for (const [why, env, said] of [
      ['no realm folder', { REALM_DIR: '' }, 'realm.sh names no folder for the realm'],
      ['no secrets yet', { REALM_DIR: `${site.box}/srv/dfo/live` }, `no ${site.box}/srv/dfo/live/secrets to check: set up the realm's stack first`],
      ['secrets dfo-site can enter', { SUDO_ENTERS: `${site.box}/srv/dfo ${realm} ${secrets}` }, `dfo-site can enter ${secrets}: set it back to mode 700`],
      ['no git', { SUDO_LACKS: 'git' }, 'a round needs git 2.38 or later for merge-tree --write-tree; this box has no git'],
      ['an old git', { GIT_VERSION_SAID: 'git version 2.37.1' }, 'a round needs git 2.38 or later for merge-tree --write-tree; this box has git version 2.37.1'],
      ['no jq', { SUDO_LACKS: 'jq' }, 'a round needs jq'],
      ['no curl', { SUDO_LACKS: 'curl' }, 'a round needs curl'],
      ['no iconv', { SUDO_LACKS: 'iconv' }, 'a round needs iconv'],
    ]) {
      const result = check(env);
      assert.equal(result.status, 1, `${why}: ${result.stderr}`);
      assert.ok(result.stderr.includes(said), `${why}: ${result.stderr}`);
    }
  });
});

// ── THE TOKEN ───────────────────────────────────────────────────────

test('the token is kept for root and dfo-site alone, never stands on a command line, and is proven against the API and through git; a token refused outright leaves the old one in place, and one GitHub gives no clear answer on stays stored (mutants: a refused token replaces the old; an unreachable git taken for a refusal; a token that cannot see the repository kept)', { skip }, () => {
  onSite((site) => {
    const { box } = site;
    site.push(site.commit(FIRST));
    rmSync(`${box}/etc/token`);
    const fresh = `github_pat_${'Z9y8'.repeat(12)}`;
    site.answers([answer('^$', { full_name: constant('SITE_REPOSITORY') }, { headers: ['github-authentication-token-expiration: 2027-11-30 00:00:00 UTC'] })]);
    const stored = site.run(['token'], {}, `${fresh}\n`);
    assert.equal(stored.status, 0, stored.out);
    assert.equal(stored.stdout, 'the token reads dfo-website; it expires 2027-11-30 00:00:00 UTC\n');
    assert.equal(readFileSync(`${box}/etc/token`, 'utf8'), `${fresh}\n`);
    assert.equal(statSync(`${box}/etc/token`).mode & 0o777, 0o440, 'read-only, to its owner and group');
    assert.ok(stored.calls.includes(`chown root:dfo-site ${box}/etc/token.new`), 'root owns it and the group dfo-site reads it');
    assert.ok(stored.stdin.includes(`header = "Authorization: Bearer ${fresh}"`), 'curl reads it on its standard input');
    assert.equal(stored.argv.includes(fresh), false, 'it is no argument of curl or git');
    assert.equal(stored.calls.join('\n').includes(fresh), false, 'nor of anything else');
    assert.ok(stored.calls.some((call) => call.startsWith('sudo -u dfo-site -H timeout 30 git ') && call.includes(' ls-remote ')), 'git reads it as dfo-site');
    assert.equal(readFileSync(`${box}/etc/token-expires`, 'utf8'), '2027-11-30 00:00:00 UTC\n', 'for status to show');
    for (const bad of ['', 'short', `${fresh} more`, `${fresh}"`, `${fresh}\\`]) {
      const refused = site.run(['token'], {}, `${bad}\n`);
      assert.equal(refused.status, 1, JSON.stringify(bad));
      assert.match(refused.out, /that is not a GitHub token: nothing changed/);
    }
    assert.equal(readFileSync(`${box}/etc/token`, 'utf8'), `${fresh}\n`, 'a bad one changes nothing');
    const other = `github_pat_${'Q7w6'.repeat(12)}`;
    const ours = answer('^$', { full_name: constant('SITE_REPOSITORY') });
    for (const [why, routes, env, said] of [
      ['a revoked token', [answer('^$', { message: 'Bad credentials' }, { status: 401 })], {}, 'GitHub refused the new token'],
      ['a token that cannot see the repository', [answer('^$', { message: 'Not Found' }, { status: 404 })], {}, 'GitHub cannot see dfo-website with the new token (404)'],
      ['a token for another repository', [answer('^$', { full_name: 'someone/else' })], {}, `the new token reads another repository than ${constant('SITE_REPOSITORY')}`],
      ['a token git refuses', [ours], { GIT_REFUSED: '1' }, 'git refused the new token, read as dfo-site'],
    ]) {
      site.answers(routes);
      const refused = site.run(['token'], env, `${other}\n`);
      assert.equal(refused.status, 1, `${why}: ${refused.out}`);
      assert.ok(refused.out.includes(`${said}: the old token is kept`), `${why}: ${refused.out}`);
      assert.equal(readFileSync(`${box}/etc/token`, 'utf8'), `${fresh}\n`, `${why}: the good token is still in place`);
      assert.equal(statSync(`${box}/etc/token`).mode & 0o777, 0o440, `${why}: as it was`);
      assert.equal(existsSync(`${box}/etc/token.old`), false, `${why}: and no copy is left beside it`);
    }
    for (const [why, routes, env, token, said] of [
      ['an error answer', [answer('^$', { message: 'Server error' }, { status: 502 })], {}, other, 'GitHub answered 502: the token is stored but not proven'],
      ['a git that cannot reach GitHub once the API took the token', [ours], { GIT_DOWN: '1' }, fresh, 'git did not answer as dfo-site: the token is stored but not proven'],
    ]) {
      // Each case tries a token other than the one stored, or a wrong restore of the old token would go unseen.
      assert.notEqual(readFileSync(`${box}/etc/token`, 'utf8'), `${token}\n`, `${why}: the stored token differs from the one tried`);
      site.answers(routes);
      const unsure = site.run(['token'], env, `${token}\n`);
      assert.equal(unsure.status, 1, `${why}: ${unsure.out}`);
      assert.ok(unsure.out.includes(said), `${why}: ${unsure.out}`);
      assert.equal(readFileSync(`${box}/etc/token`, 'utf8'), `${token}\n`, `${why} settles nothing, so the new token stays stored`);
      assert.equal(existsSync(`${box}/etc/token.old`), false, why);
    }
    rmSync(`${box}/etc/token`);
    site.answers([answer('^$', { message: 'Bad credentials' }, { status: 401 })]);
    const none = site.run(['token'], {}, `${fresh}\n`);
    assert.equal(none.status, 1, none.out);
    assert.match(none.out, /GitHub refused the new token: no token is stored/);
    assert.equal(existsSync(`${box}/etc/token`), false, 'with none before it, a refused token is not kept, so setup asks again');
  });
});

test('git asks a helper for the token, which reads it from its file', { skip }, () => {
  onSite((site) => {
    const helper = spawnSync('bash', ['-c', '. "$1"; printf "%s" "$SITE_CREDENTIAL"', 'bash', `${site.box}/site-pull.sh`], { encoding: 'utf8' }).stdout;
    assert.ok(helper.includes(`$(cat ${site.box}/etc/token)`), helper);
    const filled = spawnSync('git', ['-c', 'credential.helper=', '-c', `credential.helper=${helper}`, 'credential', 'fill'], { input: 'protocol=https\nhost=github.com\n\n', encoding: 'utf8', env: { ...process.env, ...GIT_ENV, GIT_TERMINAL_PROMPT: '0' } });
    assert.equal(filled.status, 0, filled.stderr);
    assert.match(filled.stdout, /^username=x-access-token$/m);
    assert.match(filled.stdout, new RegExp(`^password=${TOKEN}$`, 'm'));
  });
});

test('setup: on a fresh box one command installs the pull, stores the token, serves the first release and follows nothing; run again, it keeps the token (mutants: setup turns the pull on; setup asks for a stored token)', { skip }, () => {
  onSite((site) => {
    const { box } = site;
    const from = '  APP=/srv/dfo/app\n';
    const script = siteOnBox(box);
    assert.equal(script.split(from).length, 2, `site-pull.sh holds ${JSON.stringify(from)} once`);
    writeFileSync(`${box}/site-pull.sh`, script.replace(from, `  APP=${box}/app\n`));
    mkdirSync(`${box}/app/infra/realm`, { recursive: true });
    writeFileSync(`${box}/app/infra/realm/realm.sh`, `REALM=beta\nREALM_DIR=${box}/realm\nREALM_SITE=${box}/www\nREALM_WWW=${box}/game\n`);
    mkdirSync(`${box}/realm/secrets`, { recursive: true });
    for (const file of ['etc/token', 'etc/site.env']) rmSync(`${box}/${file}`);
    rmSync(`${box}/www`, { recursive: true });
    const first = site.commit(FIRST);
    site.push(first);
    site.answers([answer('^$', { full_name: constant('SITE_REPOSITORY') }, { headers: ['github-authentication-token-expiration: 2027-11-30 00:00:00 UTC'] })]);
    const fresh = site.run(['setup', first], {}, `${TOKEN}\n`);
    assert.equal(fresh.status, 0, fresh.out);
    const said = fresh.stdout.split('\n');
    for (const line of [
      'the website pull is installed and off',
      'the token reads dfo-website; it expires 2027-11-30 00:00:00 UTC',
      `the beta site serves ${first}, digest ${digestOf(FIRST)}`,
      `the beta site's pull: at ${first}`,
      'the token expires: 2027-11-30 00:00:00 UTC',
    ]) assert.ok(said.includes(line), `${line}: ${fresh.out}`);
    assert.equal(said.at(-2), 'next: run "sudo dfo-site-pull on" to follow main');
    assert.equal(site.pulled(), `at ${first}\n`, 'the pull follows nothing');
    assert.deepEqual(site.release(), [first, digestOf(FIRST)]);
    assert.equal(readFileSync(`${box}/etc/token`, 'utf8'), `${TOKEN}\n`);
    assert.ok(existsSync(`${box}/sbin/dfo-site-pull`) && existsSync(`${box}/units/dfo-site-pull.timer`), 'the command and its units are in place');
    const again = site.run(['setup', first]);
    assert.equal(again.status, 0, again.out);
    assert.ok(again.stdout.includes('a token is stored and kept: dfo-site-pull token replaces it\n'), again.out);
    assert.equal(again.stdout.includes('the token reads'), false, 'the stored token is not asked for again');
    assert.ok(again.stdout.includes(`the beta site serves ${first} already\n`), again.out);
    assert.equal(site.pulled(), `at ${first}\n`);
  });
});

// ── WHAT IS SERVED ──────────────────────────────────────────────────

test('an approved merge with CI passed on main is served: RELEASE names the commit and the build digest, each file is its blob, and the records move', { skip }, () => {
  onSite((site) => {
    const { first, merge } = withApprovedMerge(site);
    assert.equal(site.record('installed'), `${first} ${digestOf(FIRST)}`, 'the first release, installed by hand');
    const served = site.run(['run']);
    assert.equal(served.status, 0, served.out);
    assert.ok(served.stdout.includes(`the beta site serves ${merge}, digest ${digestOf(SECOND)}\n`), served.out);
    assert.deepEqual(site.release(), [merge, digestOf(SECOND)]);
    for (const path of ['index.html', 'site/styles/page.css', 'site/img/icon.svg']) assert.equal(site.served(path), SECOND[`public/${path}`], path);
    assert.equal(site.served('README.md'), null, 'only public/ is served');
    assert.deepEqual(readdirSync(`${site.box}/www`), ['served'], 'nothing is left beside it');
    assert.equal(site.record('installed'), `${merge} ${digestOf(SECOND)}`);
    assert.equal(site.record('previous'), `${first} ${digestOf(FIRST)}`);
    assert.equal(site.record('proven'), `${merge} main 5 reviewer`);
    assert.deepEqual([site.mirror('refs/dfo/installed'), site.mirror('refs/dfo/previous')], [merge, first], 'both kept through a rewrite of main');
    const again = site.run(['run']);
    assert.equal(again.status, 0, again.out);
    assert.ok(again.stdout.includes(`the beta site serves ${merge} already`), again.out);
    assert.equal(again.calls.some((call) => call.startsWith('curl ')), false, 'once served, GitHub is asked nothing');
  });
});

test('an approved squash, then an approved merge into a main that moved since its branch began, are each proven and served together', { skip }, () => {
  onSite((site) => {
    const first = site.install(FIRST);
    const squashed = { ...FIRST, 'public/site/styles/page.css': 'body { color: #333; }\n' };
    const headA = site.commit(squashed, [first]);
    const squash = site.commit(squashed, [first], 'squashed');
    site.pushRef(headA, 'refs/pull/7/head');
    const icon = '<svg xmlns="http://www.w3.org/2000/svg"><rect width="1" height="1"/></svg>\n';
    const headB = site.commit({ ...FIRST, 'public/site/img/icon.svg': icon }, [first]);
    const both = { ...squashed, 'public/site/img/icon.svg': icon };
    const mergeTree = git(site.work, ['merge-tree', '--write-tree', squash, headB]);
    assert.equal(mergeTree, site.treeOf(both), 'a real three-way merge');
    const merge = site.commitTree(mergeTree, [squash, headB]);
    site.push(merge);
    site.answers([...ciAnswers(merge), ...pullAnswers(squash, 7, headA), ...pullAnswers(merge, 8, headB)]);
    site.state('on');
    const refused = site.run(['run'], { GIT_REFUSED: 'pull' });
    assert.equal(refused.status, 1, refused.out);
    assert.ok(refused.stdout.includes('the token was refused: expired or revoked?'), `a refused token stops the round at a pull request's head as at a branch: ${refused.out}`);
    assert.deepEqual(site.release(), [first, digestOf(FIRST)]);
    const served = site.run(['run']);
    assert.equal(served.status, 0, served.out);
    assert.deepEqual(site.release(), [merge, digestOf(both)]);
    assert.equal(site.record('proven'), `${squash} main 7 reviewer\n${merge} main 8 reviewer`, 'every first-parent commit, oldest first');
    assert.ok(served.argv.includes('+refs/pull/7/head:refs/pull/7/head'), "the squash's content is checked against the head GitHub keeps");
  });
});

// ── THE REVIEW GATE ─────────────────────────────────────────────────

test("a commit from no pull request, one into another branch, one merged as another commit, a pull request GitHub describes in part, a merge GitHub names for two pull requests, a merge of another commit than its head, a merge of three parents, a merge with changes of its own, and a squash of another head are refused, and the site stays (mutants: a pull request into another branch taken; a pull request merged as another commit taken; two pull requests taken; any merge time taken; another commit merged; three parents taken; a merge with more in it; a squash of another head taken)", { skip }, () => {
  onSite((site) => {
    const first = site.install(FIRST);
    const kept = site.kept();
    const head = site.commit(SECOND, [first]);
    site.state('on');
    const tryOn = (commit, answers, said, why) => {
      site.push(commit);
      site.answers([...ciAnswers(commit), ...answers]);
      assertRefused(site, site.run(['run']), commit, said, kept, why);
    };
    const direct = site.commit(SECOND, [first]);
    tryOn(direct, [answer(`^/commits/${direct}/pulls\\?`, [])], 'it came from no merged pull request into main', 'a direct push');
    const merge = site.commit(SECOND, [first, head]);
    for (const [why, more, said] of [
      ['another base', { base: { ref: 'feature' } }, 'it came from no merged pull request into main'],
      ['a pull request merged as another commit', { merge_commit_sha: first }, 'it came from no merged pull request into main'],
      ['a closed pull request', { merged_at: null }, 'it came from no merged pull request into main'],
      ['no merge time', { merged_at: undefined }, 'it came from no merged pull request into main'],
      ['no number', { number: undefined }, 'GitHub names no pull request number'],
      ['a short head', { head: { sha: head.slice(0, 12) } }, "PR #5's head is not a full commit id"],
      ['a merge time in another form', { merged_at: 'yesterday' }, 'PR #5 has no merge time'],
      ['no author', { user: null }, 'PR #5 names no author'],
    ]) {
      tryOn(merge, pullAnswers(merge, 5, head, { pull: pr(5, merge, head, more) }), said, why);
    }
    const twoPulls = answer(`^/commits/${merge}/pulls\\?`, [pr(5, merge, head), pr(6, merge, head)]);
    tryOn(merge, [twoPulls, ...pullAnswers(merge, 5, head)], 'GitHub names it the merge of more than one pull request', 'two pull requests');
    const amended = site.commit(SECOND, [first], 'the same change, amended');
    tryOn(merge, pullAnswers(merge, 5, amended), `it merges ${head}, not PR #5's head ${amended}`, 'another parent, the same tree');
    const octopus = site.commit(SECOND, [first, head, site.commit(FIRST, [first], 'a third parent')]);
    tryOn(octopus, pullAnswers(octopus, 5, head), 'it has 3 parents', 'a merge of three parents');
    const extra = site.commit({ ...SECOND, 'public/site/styles/extra.css': 'p { margin: 0; }\n' }, [first, head]);
    tryOn(extra, pullAnswers(extra, 5, head), "its tree is not the clean merge of its first parent and PR #5's head", 'a merge with more in it');
    const squash = site.commit(SECOND, [first], 'squashed');
    site.pushRef(head, 'refs/pull/9/head');
    tryOn(squash, pullAnswers(squash, 9, amended), `refs/pull/9/head is ${head}, not the head GitHub names`, 'a squash of another head');
  });
});

test('the approval: the latest review of a person other than the author and the committers approved the final head before the merge, and nobody asks for changes (mutants: an approval of an older head; the author approves; an app approves; a committer approves; a request for changes ignored; an approval after the merge taken; a second page of answers taken)', { skip }, () => {
  onSite((site) => {
    const first = site.install(FIRST);
    const kept = site.kept();
    const older = site.commit({ ...FIRST, 'public/site/styles/page.css': 'body { color: #1a1; }\n' }, [first]);
    const head = site.commit(SECOND, [older]);
    const merge = site.commit(SECOND, [first, head]);
    site.push(merge);
    site.state('on');
    const withReviews = (reviews, commits = undefined, reviewHeaders = []) => {
      site.answers([...ciAnswers(merge), ...pullAnswers(merge, 5, head, { reviews, commits, reviewHeaders })]);
      return site.run(['run']);
    };
    const unlinked = [commitBy(null)];
    for (const [why, reviews, commits, said] of [
      ['no review', [], undefined, 'no approval by anyone but its author'],
      ["the author's own approval", [review('designer', 'APPROVED', head)], unlinked, 'no approval by anyone but its author'],
      ["the author's, in other letters", [review('Designer', 'APPROVED', head)], unlinked, 'no approval by anyone but its author'],
      ['an approval its reviewer dismissed', [review('reviewer', 'APPROVED', head), review('reviewer', 'DISMISSED', head)], undefined, 'no approval by anyone but its author'],
      ['an approval of an older head', [review('reviewer', 'APPROVED', older)], undefined, 'approval is not on the final head'],
      ['a later request for changes', [review('reviewer', 'APPROVED', head), review('critic', 'CHANGES_REQUESTED', head)], undefined, 'a reviewer asked for changes'],
      ['an approver who committed', [review('helper', 'APPROVED', head)], [commitBy('designer'), commitBy('designer', 'helper')], 'approved only by someone who committed to it'],
      ['an approval after the merge', [review('reviewer', 'APPROVED', head, '2026-12-04T13:00:00Z')], undefined, 'approved after it merged'],
      ['an app that approves', [review('helper-app', 'APPROVED', head, BEFORE_MERGE, 'Bot')], undefined, 'approved only by an account that is not a person'],
    ]) {
      assertRefused(site, withReviews(reviews, commits), merge, `PR #5: ${said}`, kept, why);
    }
    const paged = withReviews([review('reviewer', 'APPROVED', head)], undefined, ['link: <https://api.github.invalid/next>; rel="next"']);
    assertRefused(site, paged, merge, "GitHub's answer to pulls/5/reviews?per_page=100 has a second page", kept, 'half a list');
    const commented = withReviews([review('reviewer', 'APPROVED', head), review('reviewer', 'COMMENTED', head)]);
    assert.equal(commented.status, 0, commented.out);
    assert.deepEqual(site.release(), [merge, digestOf(SECOND)], 'a comment after an approval leaves the approval standing');
    assert.equal(site.record('proven'), `${merge} main 5 reviewer`);
  });
});

test("CI: a run of ci.yml on the branch whose two verify jobs passed; while it runs the box waits; a failure, a green run without a job, another workflow's check, or no run for half an hour is refused (mutants: any workflow counted; a running ci refused; a failed job counted as passed; one job enough; a missing job called a failure; no ci run waited on forever)", { skip }, () => {
  assert.equal(constant('SITE_CI_JOBS'), `(${CI_JOBS.map((name) => `'${name}'`).join(' ')})`, 'the jobs the stand-in names are the ones the box asks for');
  onSite((site) => {
    const first = site.install(FIRST);
    const kept = site.kept();
    const head = site.commit(SECOND, [first]);
    const merge = site.commit(SECOND, [first, head]);
    site.push(merge);
    site.state('on');
    const withCi = (ci) => {
      site.answers([...ci, ...pullAnswers(merge, 5, head)]);
      return site.run(['run']);
    };
    const running = withCi(ciAnswers(merge, { status: 'in_progress', conclusion: null }));
    assert.equal(running.status, 0, running.out);
    assert.ok(running.stdout.includes('not yet: CI running (1 in a row)'), running.out);
    assert.deepEqual(site.release(), kept.release, 'nothing served while it runs');
    assert.equal(withCi(ciAnswers(merge, { status: 'queued', conclusion: null })).status, 0);
    assert.equal(site.record('misses'), '2', 'each round waiting counts');
    assertRefused(site, withCi(ciAnswers(merge, { conclusion: 'failure' })), merge, 'CI failed', kept, 'a failed run');
    assertRefused(site, withCi(ciAnswers(merge, { jobs: 'failure' })), merge, 'CI failed', kept, 'a failed job');
    const oneFailed = ciAnswers(merge, { jobs: { 'verify (22.18.0)': 'success', 'verify (24)': 'failure' } });
    assertRefused(site, withCi(oneFailed), merge, 'CI failed', kept, 'one job failed and one passed');
    const without = ciAnswers(merge, { jobs: { 'verify (24)': 'success' } });
    assertRefused(site, withCi(without), merge, 'ci.yml passed without verify (22.18.0)', kept, 'a green run without a job');
    for (const [why, ci] of [
      ['another workflow posting the same jobs', ciAnswers(merge, { path: '.github/workflows/other.yml' })],
      ['a run on another branch', ciAnswers(merge, { branch: 'feature' })],
      ['no run at all', [answer(`^/actions/runs\\?head_sha=${merge}&`, { total_count: 0, workflow_runs: [] })]],
    ]) {
      writeFileSync(`${site.box}/lib/seen`, '');
      const waiting = withCi(ci);
      assert.equal(waiting.status, 0, `${why}: ${waiting.out}`);
      assert.ok(waiting.stdout.includes('not yet: no CI run'), `${why}: ${waiting.out}`);
      assert.match(site.record('seen'), new RegExp(`^${merge} \\d+$`), `${why}: the box notes when it first saw the commit`);
      writeFileSync(`${site.box}/lib/seen`, `${merge} ${Math.floor(Date.now() / 1000) - 1801}\n`);
      assertRefused(site, withCi(ci), merge, 'CI did not run on it within 30 minutes', kept, why);
    }
    const passed = withCi(ciAnswers(merge));
    assert.equal(passed.status, 0, passed.out);
    assert.deepEqual(site.release(), [merge, digestOf(SECOND)], 'a run that passes later is taken');
  });
});

test('the chain: with nothing installed the box proves nothing, and a main whose first parents no longer reach the installed commit is refused (mutants: the chain not walked)', { skip }, () => {
  onSite((site) => {
    const first = site.commit(FIRST);
    site.push(first);
    site.state('on');
    const none = site.run(['run']);
    assert.equal(none.status, 1, none.out);
    assert.ok(none.stdout.includes(`refused ${first}: nothing is installed to prove it from`), none.out);
    assert.equal(site.release(), null);
    assert.equal(site.run(['at', first]).status, 0);
    const kept = site.kept();
    site.state('on');
    const rewritten = site.commit(SECOND, [site.commit(FIRST, [], 'a new root')]);
    const side = site.commit(SECOND, [site.commit(FIRST, [], 'a side root'), first]);
    for (const [why, commit] of [['a rewrite', rewritten], ['a side branch moved on', side]]) {
      site.push(commit);
      site.answers(ciAnswers(commit));
      assertRefused(site, site.run(['run']), commit, `its first parents do not reach the installed ${first} within 100 commits`, kept, why);
    }
  });
});

test('GitHub errors: a refused token fails the unit at once, an error answer names the call, an answer of the wrong type is refused, and misses, timeouts and a deleted main wait until the twelfth in a row fails it (mutants: a refused token waited on; misses never fail)', { skip }, () => {
  onSite((site) => {
    const { merge, head } = withApprovedMerge(site);
    const good = [...ciAnswers(merge), ...pullAnswers(merge, 5, head)];
    const runsCall = `^/actions/runs\\?head_sha=${merge}&`;
    const withFirst = (route) => {
      site.answers([route, ...good]);
      return site.run(['run']);
    };
    const revoked = withFirst(answer(runsCall, { message: 'Bad credentials' }, { status: 401 }));
    assert.equal(revoked.status, 1, revoked.out);
    assert.ok(revoked.stdout.includes('the token was refused: expired or revoked?'), revoked.out);
    assert.equal(revoked.calls.filter((call) => call.startsWith('curl ')).length, 1, 'at once');
    site.answers(good);
    const gitRefused = site.run(['run'], { GIT_REFUSED: '1' });
    assert.equal(gitRefused.status, 1);
    assert.ok(gitRefused.stdout.includes('the token was refused: expired or revoked?'), gitRefused.out);
    const missing = withFirst(answer('^/pulls/5/reviews\\?', { message: 'Not Found' }, { status: 404 }));
    assert.equal(missing.status, 1);
    assert.ok(missing.stdout.includes('GitHub answered 404 to pulls/5/reviews?per_page=100'), missing.out);
    const notAList = withFirst(answer(`^/commits/${merge}/pulls\\?`, { message: 'Not a list' }));
    assert.equal(notAList.status, 1, notAList.out);
    assert.ok(notAList.stdout.includes(`GitHub's answer to commits/${merge}/pulls?per_page=100 is not the array it should be`), notAList.out);
    const misses = [
      () => withFirst(answer(runsCall, {}, { status: 403, headers: ['x-ratelimit-remaining: 0'] })),
      () => withFirst(answer(runsCall, {}, { status: 502 })),
      () => withFirst(answer(runsCall, {}, { fail: 28 })),
      () => {
        site.answers(good);
        return site.run(['run'], { GIT_DOWN: '1' });
      },
    ];
    for (let round = 1; round <= 11; round++) {
      const result = misses[(round - 1) % misses.length]();
      assert.equal(result.status, 0, `round ${round}: ${result.out}`);
      assert.ok(result.stdout.startsWith('missed: ') && result.stdout.includes(`(${round} in a row)`), `round ${round}: ${result.out}`);
    }
    site.deleteBranch('main');
    const gone = site.run(['run']);
    assert.equal(gone.status, 1, 'the twelfth miss in a row fails the unit');
    assert.ok(gone.stdout.includes('missed: dfo-website has no branch main (12 in a row)'), gone.out);
    site.push(merge);
    site.answers(good);
    const back = site.run(['run']);
    assert.equal(back.status, 0, back.out);
    assert.deepEqual(site.release(), [merge, digestOf(SECOND)]);
    assert.equal(site.record('misses'), '0', 'a round that worked starts the count again');
  });
});

test('at: a commit no followed branch holds is refused, one GitHub cannot be asked about waits, and after a refusal at accepts the commit and on follows main from it (mutants: a commit on no followed branch served)', { skip }, () => {
  onSite((site) => {
    const first = site.install(FIRST);
    const kept = site.kept();
    const feature = site.commit(SECOND, [first], 'on a feature branch');
    site.push(feature, 'feature');
    // The mirror holds the commit, fetched once from main, so only the branch check stands between it and the site.
    site.push(feature);
    site.state('on');
    assert.equal(site.run(['run']).status, 0, 'a round fetches it, then waits on GitHub');
    site.push(first);
    assert.equal(site.run(['run']).status, 0, 'main moves back, and a round follows it');
    assert.equal(git(`${site.box}/lib/mirror`, ['cat-file', '-t', feature]), 'commit', 'the mirror still holds the commit');
    assertRefused(site, site.run(['at', feature]), feature, 'it is on no branch the pull follows', kept, 'a branch the pull does not follow');
    const unseen = site.commit(SECOND, [first], 'not fetched yet');
    site.push(unseen);
    const down = site.run(['at', unseen], { GIT_DOWN: '1' });
    assert.equal(down.status, 0, down.out);
    assert.ok(down.stdout.includes(`missed: GitHub did not answer, and the mirror holds no ${unseen} on a branch (1 in a row)`), down.out);
    const direct = site.commit(SECOND, [first]);
    site.push(direct);
    site.answers([...ciAnswers(direct), answer(`^/commits/${direct}/pulls\\?`, [])]);
    site.state('on');
    assert.equal(site.run(['run']).status, 1);
    const accepted = site.run(['at', direct]);
    assert.equal(accepted.status, 0, accepted.out);
    assert.equal(accepted.stdout, `the beta site serves ${direct}, digest ${digestOf(SECOND)}\n`);
    const following = site.run(['on']);
    assert.equal(following.status, 0, following.out);
    assert.equal(following.stdout, `the beta site follows main\nthe beta site serves ${direct} already\n`);
    const third = { ...SECOND, 'public/site/styles/page.css': 'body { color: #444; }\n' };
    const head = site.commit(third, [direct]);
    const merge = site.commit(third, [direct, head]);
    site.push(merge);
    site.answers([...ciAnswers(merge), ...pullAnswers(merge, 6, head)]);
    const served = site.run(['run']);
    assert.equal(served.status, 0, served.out);
    assert.deepEqual(site.release(), [merge, digestOf(third)]);
  });
});

test('the beta can follow rehearsal, proven against that branch; live refuses it by hand and in a round (mutants: live follows rehearsal; live told to follow rehearsal)', { skip }, () => {
  onSite((site) => {
    const first = site.install(FIRST);
    const head = site.commit(SECOND, [first]);
    const merge = site.commit(SECOND, [first, head]);
    site.push(merge, 'rehearsal');
    site.answers([...ciAnswers(merge, { branch: 'rehearsal' }), ...pullAnswers(merge, 5, head, { pull: pr(5, merge, head, { base: { ref: 'rehearsal' } }) })]);
    const following = site.run(['on', 'rehearsal']);
    assert.equal(following.status, 0, following.out);
    assert.equal(following.stdout, `the beta site follows rehearsal\nthe beta site serves ${merge}, digest ${digestOf(SECOND)}\n`);
    assert.equal(site.pulled(), 'on rehearsal\n');
    assert.equal(site.record('proven'), `${merge} rehearsal 5 reviewer`);
  });
  onSite((site) => {
    const first = site.install(FIRST);
    site.state('on');
    const byHand = site.run(['on', 'rehearsal']);
    assert.equal(byHand.status, 1);
    assert.match(byHand.out, /live follows main only: nothing changed/);
    assert.equal(site.pulled(), 'on\n', 'the state stands');
    site.state('on rehearsal');
    const round = site.run(['run']);
    assert.equal(round.status, 1, round.out);
    assert.ok(round.stdout.includes(`live follows main only, but ${site.box}/etc/pull says on rehearsal`), round.out);
    assert.deepEqual(site.release(), [first, digestOf(FIRST)]);
  }, 'live');
});

test('a round stops on a state line it does not know, or on at without a full commit id, and the site stays', { skip }, () => {
  onSite((site) => {
    site.install(FIRST);
    const kept = site.kept();
    for (const [line, said] of [
      ['maybe', 'holds no state the pull knows'],
      ['on main', 'holds no state the pull knows'],
      ['at 1234abcd', 'names no full commit id'],
    ]) {
      site.state(line);
      const result = site.run(['run']);
      assert.equal(result.status, 1, `${line}: ${result.out}`);
      assert.ok(result.stdout.includes(`${site.box}/etc/pull ${said}`), `${line}: ${result.out}`);
      assert.deepEqual(site.kept(), kept, line);
    }
  });
});

// ── THE TREE AND THE PAGE ───────────────────────────────────────────

test("the tree: plain files in the page's layout, safe names on every folder and file, the site's own types, no names that differ only by case, and the caps; each refusal leaves the site (mutants: any path characters taken; any mode taken; any path taken; names that differ by case taken; a file over the cap taken; too many files taken; too many bytes taken)", { skip }, () => {
  onSite((site) => {
    const first = site.install(FIRST);
    const kept = site.kept();
    const big = (bytes) => Buffer.alloc(bytes, 0x61);
    const withoutPage = Object.fromEntries(Object.entries(FIRST).filter(([path]) => path !== 'public/index.html'));
    const heavy = Object.fromEntries(Array.from({ length: 16 }, (_, at) => [`public/site/img/w${at}.webp`, big(262144)]));
    for (const [why, files, said] of [
      ['a line break in a name', { ...FIRST, 'public/site/img/a.svg\npublic/robots.txt': '<svg/>\n' }, 'public/site/img/a.svg?public/robots.txt: a path holds letters, digits'],
      ['a space', { ...FIRST, 'public/site/img/a b.svg': '<svg/>\n' }, 'public/site/img/a?b.svg: a path holds letters, digits'],
      ['a link', { ...FIRST, 'public/site/img/link.svg': { mode: '120000', content: 'icon.svg' } }, 'public/site/img/link.svg is not a plain file: 120000 blob'],
      ['an executable', { ...FIRST, 'public/site/img/run.svg': { mode: '100755', content: '<svg/>\n' } }, 'public/site/img/run.svg is not a plain file: 100755 blob'],
      ['a submodule', { ...FIRST, 'public/site/img/sub': { mode: '160000', oid: first } }, 'public/site/img/sub is not a plain file: 160000 commit'],
      ['a file beside the page', { ...FIRST, 'public/robots.txt': 'User-agent: *\n' }, 'public/robots.txt is outside the layout'],
      ['a file straight under site/', { ...FIRST, 'public/site/x.css': 'p {}\n' }, 'public/site/x.css is outside the layout: public/index.html, or a file in a folder under public/site'],
      ['a second page', { ...FIRST, 'public/site/pages/about.html': '<p>About.</p>\n' }, 'public/site/pages/about.html is not a file type the site serves'],
      ['a script', { ...FIRST, 'public/site/js/app.js': 'void 0;\n' }, 'public/site/js/app.js is not a file type the site serves'],
      ['an extension in capitals', { ...FIRST, 'public/site/styles/x.CSS': 'p {}\n' }, 'public/site/styles/x.CSS is not a file type the site serves'],
      ['no extension', { ...FIRST, 'public/site/fonts/LICENSE': 'Text.\n' }, 'public/site/fonts/LICENSE is not a file type the site serves'],
      ['a folder that starts with a dot', { ...FIRST, 'public/site/.well-known/a.txt': 'x\n' }, 'public/site/.well-known: a name starts with neither'],
      ['a name that starts with a dash', { ...FIRST, 'public/site/img/-a.svg': '<svg/>\n' }, 'public/site/img/-a.svg: a name starts with neither'],
      ['a name of 65 characters', { ...FIRST, [`public/site/img/${'a'.repeat(61)}.svg`]: '<svg/>\n' }, `public/site/img/${'a'.repeat(61)}.svg: a name starts with neither`],
      ['a folder named RELEASE', { ...FIRST, 'public/site/Release/notes.txt': 'x\n' }, 'public/site/Release: RELEASE is kept for the release file'],
      ['folders that differ only by case', { ...FIRST, 'public/site/IMG/b.svg': '<svg/>\n' }, 'two names differ only by case: public/site/img'],
      ['files that differ only by case', { ...FIRST, 'public/site/img/Icon.svg': '<svg/>\n' }, 'two names differ only by case: public/site/img/icon.svg'],
      ['a file over 256 KiB', { ...FIRST, 'public/site/img/big.webp': big(262145) }, 'public/site/img/big.webp is 262145 bytes, over 262144'],
      ['65 files', { 'public/index.html': FIRST['public/index.html'], ...many(64) }, 'public holds 65 files, over 64'],
      ['over 4 MiB in all', { ...FIRST, ...heavy }, 'bytes, over 4194304'],
      ['no page', withoutPage, 'it has no public/index.html'],
      ['public as a file', { public: 'x\n', 'README.md': 'x\n' }, 'public is not a folder'],
    ]) {
      const commit = site.commit(files);
      site.push(commit);
      const result = site.run(['at', commit]);
      assertRefused(site, result, commit, said, kept, why);
      assert.equal(result.out.includes('\npublic/robots.txt'), false, `${why}: a name's line break never reaches the log`);
    }
  });
});

test("a tree that lists public/index.html twice is refused by git's own checks at the fetch of a branch or a pull request's head, and again by the round if it reached the mirror another way (mutants: fetch unchecked; a malformed pull request head waited on; a path listed twice taken)", { skip }, () => {
  onSite((site) => {
    const first = site.install(FIRST);
    const kept = site.kept();
    const siteTree = git(site.work, ['rev-parse', `${first}:public/site`]);
    const page = git(site.work, ['rev-parse', `${first}:public/index.html`]);
    const unchecked = git(site.work, ['hash-object', '-w', '--stdin'], { input: pageWith(`${TAG}\n  <p>A page nobody checked.</p>`) });
    const publicTree = git(site.work, ['mktree'], { input: `100644 blob ${page}\tindex.html\n100644 blob ${unchecked}\tindex.html\n040000 tree ${siteTree}\tsite\n` });
    const twice = site.commitTree(git(site.work, ['mktree'], { input: `040000 tree ${publicTree}\tpublic\n` }), [first]);
    site.push(twice);
    assertRefused(site, site.run(['at', twice]), twice, "git's checks refuse what dfo-website's main holds", kept, 'at the fetch');
    const squash = site.commit(SECOND, [first], 'squashed');
    site.push(squash);
    site.pushRef(twice, 'refs/pull/9/head');
    site.answers([...ciAnswers(squash), ...pullAnswers(squash, 9, twice)]);
    site.state('on');
    assertRefused(site, site.run(['run']), squash, "git's checks refuse what PR #9's head holds", kept, "at a pull request's head");
    git(site.work, ['push', '-q', '--force', `${site.box}/lib/mirror`, `${twice}:refs/heads/main`]);
    assertRefused(site, site.run(['at', twice]), twice, 'public/index.html stands twice in the tree, or as a file and a folder', kept, 'in the mirror already');
  });
});

test('a tree or a walk that git cuts short stops the round, and nothing is served from the part it listed (mutants: a partial listing served; a partial walk read)', { skip }, () => {
  onSite((site) => {
    const first = site.install(FIRST);
    const kept = site.kept();
    const second = site.commit(SECOND, [first]);
    site.push(second);
    const listed = site.run(['at', second], { GIT_CUT_SHORT: 'ls-tree' });
    assert.equal(listed.status, 1, listed.out);
    assert.ok(listed.stdout.includes(`git could not list the tree of ${second}`), listed.out);
    assert.deepEqual(site.kept(), kept, 'public/index.html, the one file listed, would pass every check alone');
    const head = site.commit(SECOND, [first]);
    const merge = site.commit(SECOND, [first, head]);
    site.push(merge);
    site.state('on');
    // A first round fetches the merge with git whole, so in the second the walk's rev-list is the only git cut short.
    site.answers([...ciAnswers(merge, { status: 'in_progress', conclusion: null }), ...pullAnswers(merge, 5, head)]);
    assert.equal(site.run(['run']).status, 0, 'the mirror fetches the new commit while CI runs');
    site.answers([...ciAnswers(merge), ...pullAnswers(merge, 5, head)]);
    const walked = site.run(['run'], { GIT_CUT_SHORT: 'rev-list' });
    assert.equal(walked.status, 1, walked.out);
    assert.ok(walked.stdout.includes(`git could not walk the first parents of ${merge}`), walked.out);
    assert.deepEqual(site.kept(), kept);
  });
});

test("a tree at every cap is served, a file in a folder below a folder of public/site is served, and the tree's own attributes change no byte the box serves", { skip }, () => {
  onSite((site) => {
    site.install(FIRST);
    const atCaps = {
      'public/index.html': FIRST['public/index.html'],
      [`public/site/img/${'a'.repeat(60)}.svg`]: '<svg/>\n',
      'public/site/img/full.webp': Buffer.alloc(262144, 0x61),
      ...many(61),
    };
    const capped = site.commit(atCaps);
    site.push(capped);
    const served = site.run(['at', capped]);
    assert.equal(served.status, 0, served.out);
    assert.deepEqual(site.release(), [capped, digestOf(atCaps)], '64 files, a 64-character name and a file of 262,144 bytes');
    const nested = { ...SECOND, 'public/site/fonts/latin/sans.woff2': 'wOF2' };
    const deep = site.commit(nested);
    site.push(deep);
    const below = site.run(['at', deep]);
    assert.equal(below.status, 0, `dfo-website's rules need a folder between public/site/ and a name, and allow more: ${below.out}`);
    assert.deepEqual(site.release(), [deep, digestOf(nested)]);
    assert.equal(site.served('site/fonts/latin/sans.woff2'), 'wOF2');
    const attributed = { ...SECOND, '.gitattributes': '* text eol=crlf\n*.css export-ignore\n' };
    const withAttributes = site.commit(attributed);
    site.push(withAttributes);
    const exact = site.run(['at', withAttributes]);
    assert.equal(exact.status, 0, exact.out);
    assert.equal(site.served('index.html'), SECOND['public/index.html'], 'no line ending changed');
    assert.equal(site.served('site/styles/page.css'), SECOND['public/site/styles/page.css'], 'no file left out');
    assert.deepEqual(site.release(), [withAttributes, digestOf(attributed)]);
  });
});

test('the page: strict UTF-8 with no byte order mark or control character, its policy tag once and written exactly, and no other content-security-policy or http-equiv (mutants: any encoding taken; a byte order mark taken; a control character taken; a second range control character taken; any policy taken; a second policy taken; another http-equiv taken)', { skip }, () => {
  onSite((site) => {
    site.install(FIRST);
    const kept = site.kept();
    const hidden = Buffer.from('<!doctype html><html><head><meta http-equiv="refresh" content="0; url=https://example.invalid/"></head></html>\n', 'utf16le');
    for (const [why, bytes] of [
      ['UTF-16 that hides a refresh behind the tag', Buffer.concat([Buffer.from([0xff, 0xfe]), hidden, Buffer.from(`\n${TAG}\n`)])],
      ['Latin-1', Buffer.concat([Buffer.from(pageWith(TAG)), Buffer.from([0x63, 0x61, 0x66, 0xe9, 0x0a])])],
      ['a byte order mark', Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), Buffer.from(pageWith(TAG))])],
      ['a control character', Buffer.from(pageWith(`${TAG}\u0001`))],
      ['a control character of the second range', Buffer.from(pageWith(`${TAG}\u0085`))],
    ]) {
      const commit = site.commit({ ...FIRST, 'public/index.html': bytes });
      site.push(commit);
      assertRefused(site, site.run(['at', commit]), commit, 'public/index.html must be UTF-8 with no byte order mark', kept, why);
    }
    for (const [why, head] of [
      ['no tag', ''],
      ['the tag twice', `${TAG}\n  ${TAG}`],
      ['another policy', '<meta http-equiv="Content-Security-Policy" content="default-src *" />'],
      ['a refresh beside it', `${TAG}\n  <meta http-equiv="refresh" content="0; url=https://example.invalid/" />`],
      ['the name in a comment', `${TAG}\n  <!-- content-security-policy -->`],
      ['http-equiv in capitals', `${TAG}\n  <meta HTTP-EQUIV="x-ua-compatible" content="ie=edge" />`],
      ['the tag spaced otherwise', TAG.replace('" content=', '"  content=')],
    ]) {
      const commit = site.commit({ ...FIRST, 'public/index.html': pageWith(head) });
      site.push(commit);
      assertRefused(site, site.run(['at', commit]), commit, 'public/index.html must hold its policy tag once', kept, why);
    }
    const closed = site.commit({ ...FIRST, 'public/index.html': pageWith(`${TAG.replace(' />', '>')}\n  <p>Caf\u00e9 \ufeff</p>`) });
    site.push(closed);
    assert.equal(site.run(['at', closed]).status, 0, 'the tag may close with > as well as />, and UTF-8 text past ASCII is fine');
  });
});

// ── THE BOX ─────────────────────────────────────────────────────────

test("a round swaps only when it takes the deploy door's lock and no game deploy runs, asks GitHub everything first, and stops on a state systemd should not name or a lock file the unit did not make (mutants: the lock ignored; a running deploy ignored)", { skip }, () => {
  onSite((site) => {
    const { first, merge } = withApprovedMerge(site);
    for (const [why, env] of [['the lock held', { LOCK_HELD: '1' }], ['a deploy running', { DEPLOY_STATE: 'active' }], ['a deploy starting', { DEPLOY_STATE: 'activating' }]]) {
      const busy = site.run(['run'], env);
      assert.equal(busy.status, 0, `${why}: ${busy.out}`);
      assert.ok(busy.stdout.includes('a game deploy holds the box: the next round tries again'), `${why}: ${busy.out}`);
      assert.deepEqual(site.release(), [first, digestOf(FIRST)], why);
      const lastAsk = busy.calls.findLastIndex((call) => call.startsWith('curl '));
      assert.ok(lastAsk >= 0 && lastAsk < busy.calls.findIndex((call) => call.startsWith('flock ')), `${why}: every question to GitHub comes before the lock`);
    }
    for (const said of ['', 'maintenance']) {
      const unknown = site.run(['run'], { DEPLOY_STATE: said });
      assert.equal(unknown.status, 1, `${JSON.stringify(said)}: ${unknown.out}`);
      assert.ok(unknown.stdout.includes(`systemd names dfo-deploy's state as '${said}', which the round does not know`), unknown.out);
      assert.deepEqual(site.release(), [first, digestOf(FIRST)]);
    }
    const broken = site.run(['run'], { FLOCK_ERROR: '66' });
    assert.equal(broken.status, 1, `a lock that fails for another reason fails the unit: ${broken.out}`);
    assert.ok(broken.stdout.includes('(exit 66), so the round stops'), broken.out);
    assert.equal(broken.stdout.includes('a game deploy holds the box'), false, 'and is never taken for a deploy');
    assert.deepEqual(site.release(), [first, digestOf(FIRST)]);
    rmSync(`${site.box}/lock`);
    const unlocked = site.run(['run']);
    assert.equal(unlocked.status, 1, unlocked.out);
    assert.ok(unlocked.stdout.includes(`no ${site.box}/lock: the unit makes it before each round`), unlocked.out);
    assert.deepEqual(site.release(), [first, digestOf(FIRST)]);
    writeFileSync(`${site.box}/lock`, '');
    assert.equal(site.run(['run'], { DEPLOY_STATE: 'failed' }).status, 0);
    assert.deepEqual(site.release(), [merge, digestOf(SECOND)], 'a deploy that failed holds nothing');
  });
});

test('a round refuses a release the disk cannot hold or a df that fails, and a round cut off between its moves is installed again by the next (mutants: a failed df left undecided)', { skip }, () => {
  onSite((site) => {
    const { box } = site;
    const first = site.install(FIRST);
    const kept = site.kept();
    const second = site.commit(SECOND);
    site.push(second);
    assertRefused(site, site.run(['at', second], { DF_AVAIL: '1000' }), second, 'disk full', kept);
    const blind = site.run(['at', second], { DF_FAILS: '1' });
    assertRefused(site, blind, second, `bytes needed under ${box}/www, none free`, kept, 'a df that fails');
    assert.ok(blind.out.includes(`refused ${second}: disk full: `), blind.out);
    renameSync(`${box}/www/served`, `${box}/www/old`);
    mkdirSync(`${box}/www/next/site`, { recursive: true });
    writeFileSync(`${box}/www/next/site/half.css`, 'p {');
    site.state(`at ${first}`);
    const again = site.run(['run']);
    assert.equal(again.status, 0, again.out);
    assert.deepEqual(site.release(), [first, digestOf(FIRST)]);
    assert.deepEqual(readdirSync(`${box}/www`), ['served'], 'what the cut-off round left is gone');
  });
});

test("by hand: back serves the previous release from the box's own copy with GitHub down, hold keeps what is served, off gives / back to the game's page, after which status shows nothing served and hold refuses, and a round that writes no decision is said so (mutants: an old decision shown as new; status names a release off took down; hold serves again after off)", { skip }, () => {
  onSite((site) => {
    const { box } = site;
    const { first, merge } = withApprovedMerge(site);
    assert.equal(site.run(['run']).status, 0);
    const back = site.run(['back'], { GIT_DOWN: '1' });
    assert.equal(back.status, 0, back.out);
    assert.equal(back.stdout, `the beta site serves ${first}, digest ${digestOf(FIRST)}\n`);
    assert.equal(site.pulled(), `at ${first}\n`);
    assert.equal(site.record('previous'), `${merge} ${digestOf(SECOND)}`);
    const hold = site.run(['hold']);
    assert.equal(hold.stdout, `the beta site holds ${first}\nthe beta site serves ${first} already\n`);
    const status = site.run(['status']);
    assert.equal(status.status, 0, status.out);
    const shown = status.stdout.split('\n');
    assert.deepEqual(shown.slice(0, 3), [`the beta site's pull: at ${first}`, `serves: ${first}, digest ${digestOf(FIRST)}`, `previous: ${merge}, digest ${digestOf(SECOND)}`]);
    assert.match(shown[3], new RegExp(`^last decision: \\d{4}-\\d\\d-\\d\\dT\\d\\d:\\d\\d:\\d\\dZ the beta site serves ${first} already$`));
    assert.deepEqual(shown.slice(4), ['misses in a row: 0', 'the token expires: unknown', '']);
    renameSync(`${box}/lib/mirror`, `${box}/lib/mirror.kept`);
    writeFileSync(`${box}/lib/mirror`, 'not a repository\n');
    const silent = site.run(['hold']);
    assert.equal(silent.status, 1, silent.out);
    assert.match(silent.out, /the round wrote no decision: journalctl -u dfo-site-pull says why/);
    assert.equal(silent.stdout, `the beta site holds ${first}\n`, "the last round's decision is not shown as this one's");
    rmSync(`${box}/lib/mirror`);
    renameSync(`${box}/lib/mirror.kept`, `${box}/lib/mirror`);
    const off = site.run(['off']);
    assert.equal(off.status, 0, off.out);
    assert.equal(off.stdout, "/ serves the game's page\n");
    assert.deepEqual(readdirSync(`${box}/www`), [], 'the release is gone; the mirror keeps its commit');
    assert.equal(site.run(['status']).stdout.split('\n')[1], 'serves: nothing', 'though its record stays');
    const nothing = site.run(['hold']);
    assert.equal(nothing.status, 1, nothing.out);
    assert.match(nothing.out, /the site serves nothing, so there is nothing to hold: nothing changed/);
    assert.equal(site.pulled(), 'off\n', 'hold never serves again what off took down');
    rmSync(`${box}/game/index.html`);
    site.state('on');
    const empty = site.run(['off']);
    assert.equal(empty.status, 1);
    assert.match(empty.out, /run off --no-page to do it anyway/);
    assert.equal(site.pulled(), 'on\n', 'nothing changed');
    assert.equal(site.run(['off', '--no-page']).status, 0);
    assert.equal(site.run(['at', first]).status, 0);
    assert.deepEqual(readdirSync(`${box}/www`), ['served'], 'the next release is served alone');
    for (const said of [['at', first.slice(0, 12)], ['at', first.toUpperCase()], ['on', 'feature'], ['on', 'main rehearsal']]) {
      const refused = site.run(said);
      assert.equal(refused.status, 1, said.join(' '));
      assert.match(refused.out, /nothing changed/, said.join(' '));
      assert.equal(site.pulled(), `at ${first}\n`, said.join(' '));
    }
    const resumed = site.run(['on']);
    assert.equal(resumed.status, 0, resumed.out);
    assert.equal(resumed.stdout, `the beta site follows main\nthe beta site serves ${merge}, digest ${digestOf(SECOND)}\n`);
  });
});

test("root trusts nothing the round's user wrote: hold and back go only to a full commit id read without following a link, and status prints no control character (mutants: a damaged record held)", { skip }, () => {
  onSite((site) => {
    const { box } = site;
    const first = site.install(FIRST);
    site.state('on');
    writeFileSync(`${box}/lib/installed`, '../../etc/shadow x\n');
    const damaged = site.run(['hold']);
    assert.equal(damaged.status, 1, damaged.out);
    assert.match(damaged.out, /no installed release is recorded as a full commit id: nothing changed/);
    assert.equal(site.pulled(), 'on\n', 'a damaged record changes nothing');
    writeFileSync(`${box}/root-only`, `${first} x\n`);
    rmSync(`${box}/lib/installed`);
    symlinkSync(`${box}/root-only`, `${box}/lib/installed`);
    assert.equal(site.run(['hold']).status, 1, 'a link is not followed, whatever it points at');
    assert.equal(site.pulled(), 'on\n');
    const back = site.run(['back']);
    assert.equal(back.status, 1);
    assert.match(back.out, /no previous release is recorded as a full commit id: nothing changed/);
    writeFileSync(`${box}/lib/decision`, '2026-12-05T00:00:00Z \u001b[2Jcleared\u0007\n');
    const status = site.run(['status']);
    assert.ok(status.stdout.includes('\nlast decision: 2026-12-05T00:00:00Z [2Jcleared\n'), status.stdout);
  });
});
