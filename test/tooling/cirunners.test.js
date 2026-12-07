// Where each CI job runs. The CI box has two kinds of runner. The check runners, named by the repository variable
// CI_RUNNER, run pull requests' code. The deploy runners, named by DEPLOY_RUNNER, hold the secrets and build what ships.
// A runner keeps its files between jobs, so a job that holds a secret must never run where a pull request's code ran,
// and a deploy runner must never take a pull request's code. The rules on main's workflows are read from their text;
// a workflow pushed on any other branch is held off by the production environment and the deploy runners' hook.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync, readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const WORKFLOW_DIRECTORY = new URL('../../.github/workflows/', import.meta.url);
// The intro's probes need Chromium, which Playwright 1.56 has no build of for the Ubuntu 26.04 that `ubuntu-latest`
// hands out. So without the box, they fall back to GitHub's Ubuntu 24.04.
const CHECK_RUNNERS = ["${{ vars.CI_RUNNER || 'ubuntu-latest' }}", "${{ vars.CI_RUNNER || 'ubuntu-24.04' }}"];
const DEPLOY_RUNNER = "${{ vars.DEPLOY_RUNNER || 'ubuntu-latest' }}";
// The desktop release builds on three systems; only its Linux leg can run on the box.
const RELEASE_BUILD_RUNNER = "${{ matrix.os == 'ubuntu-latest' && vars.DEPLOY_RUNNER || matrix.os }}";
const CI_BOX_SETUP = new URL('../../infra/ci/ci-box.sh', import.meta.url);
const DEPLOY_JOB_HOOK = fileURLToPath(new URL('../../infra/ci/deploy-job-started.sh', import.meta.url));
/** The environment that holds the secrets; GitHub hands it to jobs on main alone. */
const SECRETS_ENVIRONMENT = 'production';
/** The environment that holds the release signing key alone, also main's alone: no other job can read the key. */
const SIGNING_ENVIRONMENT = 'release-signing';
/** The one job that signs a release, by workflow and job name. */
const SIGNING_JOB = 'release-desktop.yml sign';

const workflows = readdirSync(WORKFLOW_DIRECTORY)
  .filter((file) => file.endsWith('.yml'))
  .map((file) => ({ file, text: readFileSync(new URL(file, WORKFLOW_DIRECTORY), 'utf8') }));
const workflowNamed = (file) => workflows.find((workflow) => workflow.file === file);
const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';

/** Runs the deploy runners' job-started hook for a job on `ref` (no GITHUB_REF at all when null); answers its exit status. */
function deployHookStatusFor(ref) {
  const environment = Object.fromEntries(Object.entries(process.env).filter(([name]) => name !== 'GITHUB_REF'));
  const jobEnvironment = ref === null ? environment : { ...environment, GITHUB_REF: ref };
  return spawnSync('bash', [DEPLOY_JOB_HOOK], { env: jobEnvironment, encoding: 'utf8' }).status;
}

/** The text with its comment lines taken out, so a secret a comment names is not read as one a job holds. */
const withoutComments = (text) => text.split('\n').filter((line) => !/^\s*#/.test(line)).join('\n');

/** Each job of a workflow: its name, its text, and its runs-on value (null for a job that calls another workflow). */
function jobsOf(text) {
  const lines = text.split('\n');
  const jobs = [];
  for (const line of lines.slice(lines.findIndex((candidate) => /^jobs:\s*$/.test(candidate)) + 1)) {
    const jobStart = line.match(/^ {2}([A-Za-z0-9_-]+):\s*$/);
    if (jobStart) jobs.push({ name: jobStart[1], lines: [] });
    else if (jobs.length) jobs.at(-1).lines.push(line);
  }
  return jobs.map(({ name, lines: jobLines }) => {
    const body = jobLines.join('\n');
    const runsOn = body.match(/^ {4}runs-on: (.+)$/m);
    return { name, body, runsOn: runsOn ? runsOn[1].trim() : null };
  });
}

/** The workflow's text above its jobs: its triggers, permissions and any env every job shares. */
const headerOf = (text) => text.slice(0, text.search(/^jobs:\s*$/m));

/** The workflow's triggers, each event with the text of its own block. */
function triggersOf(text) {
  const header = headerOf(text);
  const onBlock = header.slice(header.search(/^on:\s*$/m)).split('\n').slice(1);
  const triggers = new Map();
  let event = null;
  for (const line of onBlock) {
    if (/^\S/.test(line)) break;
    const eventStart = line.match(/^ {2}([a-z_]+):/);
    if (eventStart) triggers.set((event = eventStart[1]), '');
    else if (event) triggers.set(event, `${triggers.get(event)}${line}\n`);
  }
  return triggers;
}

/**
 * Whether a workflow only ever runs code that is on main, or started by hand. A pushed tag is not trusted: anyone with
 * write access can push one at any commit. A reusable workflow is as trusted as every workflow that calls it.
 */
function runsOnlyTrustedCode({ file, text }, callersSeen = new Set()) {
  const triggers = triggersOf(text);
  assert.ok(triggers.size > 0, `${file}: no triggers read`);
  for (const [event, block] of triggers) {
    if (['workflow_dispatch', 'workflow_run', 'schedule'].includes(event)) continue;
    if (event === 'push') {
      const isMainOnly = /^ {4}branches: \[main\]$|^ {4}branches:\n {6}- main\n(?! {6}-)/m.test(block);
      const namesTags = /^ {4}tags/m.test(block);
      if (isMainOnly && !namesTags) continue;
      return false;
    }
    if (event === 'pull_request_target') {
      // It runs main's workflow; only a checkout of the pull request's own commit would bring its code in.
      if (/github\.event\.pull_request\.head/.test(withoutComments(text))) return false;
      continue;
    }
    if (event === 'workflow_call') {
      if (callersSeen.has(file)) continue;
      callersSeen.add(file);
      const callers = workflows.filter((workflow) => workflow.text.includes(`uses: ./.github/workflows/${file}\n`));
      if (callers.length === 0 || !callers.every((caller) => runsOnlyTrustedCode(caller, callersSeen))) return false;
      continue;
    }
    return false;
  }
  return true;
}

test('every job runs on the check runners or the deploy runners, except the desktop release\'s Windows and macOS legs', () => {
  for (const { file, text } of workflows) {
    for (const job of jobsOf(text)) {
      if (job.runsOn === null) continue;
      const where = `${file} ${job.name}`;
      if (where === 'release-desktop.yml build') {
        assert.equal(job.runsOn, RELEASE_BUILD_RUNNER, 'its Linux leg on the deploy runners, the others on GitHub');
        assert.match(job.body, /\n {8}os: \[ubuntu-latest, windows-latest, macos-latest\]\n/);
        continue;
      }
      assert.ok([...CHECK_RUNNERS, DEPLOY_RUNNER].includes(job.runsOn), `${where} runs on ${job.runsOn}`);
    }
  }
});

test('a job that holds a secret never runs on the check runners, where pull requests\' code has run', () => {
  let checkJobs = 0;
  for (const { file, text } of workflows) {
    const checkJobsHere = jobsOf(text).filter((job) => CHECK_RUNNERS.includes(job.runsOn));
    if (checkJobsHere.length === 0) continue;
    assert.doesNotMatch(withoutComments(headerOf(text)), /secrets\./, `${file} hands every job a secret`);
    for (const job of checkJobsHere) {
      checkJobs++;
      assert.doesNotMatch(withoutComments(job.body), /secrets\./, `${file} ${job.name} holds a secret`);
    }
  }
  assert.ok(checkJobs >= 5, 'the check runners take the suite, the sweep, the times and the patch notes');
});

test('a deploy runner never takes a pull request\'s code: each workflow with a job there runs only main or a run by hand', () => {
  let deployWorkflows = 0;
  for (const { file, text } of workflows) {
    const onDeployRunners = jobsOf(text).some((job) => [DEPLOY_RUNNER, RELEASE_BUILD_RUNNER].includes(job.runsOn));
    if (!onDeployRunners) continue;
    deployWorkflows++;
    assert.ok(runsOnlyTrustedCode({ file, text }), `${file} can run code that is not on main`);
  }
  assert.ok(deployWorkflows >= 10, 'the deploys, the release and the tools run by hand');
});

test('every job that holds a secret takes it from the production environment, which serves main alone, and a workflow run only by hand starts for the owner alone', () => {
  let secretJobs = 0;
  const signingJobs = [];
  for (const { file, text } of workflows) {
    assert.doesNotMatch(withoutComments(headerOf(text)), /secrets\./, `${file} hands every job a secret`);
    const isRunOnlyByHand = [...triggersOf(text).keys()].every((event) => event === 'workflow_dispatch');
    for (const job of jobsOf(text)) {
      const where = `${file} ${job.name}`;
      const secretsUsed = withoutComments(job.body).match(/secrets\.\w+/g) ?? [];
      if (new RegExp(`^ {4}environment: ${SIGNING_ENVIRONMENT}$`, 'm').test(job.body) || secretsUsed.includes('secrets.RELEASE_SIGNING_KEY')) {
        signingJobs.push(where);
      }
      if (secretsUsed.length === 0) continue;
      secretJobs++;
      const environment = where === SIGNING_JOB ? SIGNING_ENVIRONMENT : SECRETS_ENVIRONMENT;
      assert.match(job.body, new RegExp(`^ {4}environment: ${environment}$`, 'm'), `${where} reads its secrets from ${environment}`);
      if (where === SIGNING_JOB) assert.deepEqual([...new Set(secretsUsed)], ['secrets.RELEASE_SIGNING_KEY'], `${where} holds the key and nothing else`);
      if (isRunOnlyByHand) {
        assert.match(job.body, /^ {4}if: github\.triggering_actor == github\.repository_owner$/m, `${where} starts for the owner alone`);
      }
    }
  }
  assert.ok(secretJobs >= 12, `${secretJobs} jobs hold a secret: the deploys, the release, its notes and the tools run by hand`);
  assert.deepEqual(signingJobs, [SIGNING_JOB], 'the release signing key is the signing job\'s alone');
});

/** What a job's `if` checks so that a run by hand starts for the owner alone, in a workflow that also starts on its own. */
const OWNER_RUN_CHECK = "github.event_name != 'workflow_dispatch' || github.triggering_actor == github.repository_owner";

/** The jobs a job waits on, by name. */
function needsOf(job) {
  const needs = job.body.match(/^ {4}needs: (.+)$/m);
  return needs ? needs[1].replace(/[[\]\s]/g, '').split(',').filter(Boolean) : [];
}

/** A job's `if`, without its ${{ }}; '' for a job with none. */
function conditionOf(job) {
  const condition = job.body.match(/^ {4}if: (.+)$/m)?.[1].trim() ?? '';
  return condition.replace(/^\$\{\{\s*(.*?)\s*\}\}$/, '$1');
}

/** The condition cut at each `operator` that stands outside every parenthesis. */
function partsOutsideParentheses(condition, operator) {
  const parts = [];
  let depth = 0;
  let start = 0;
  for (let index = 0; index < condition.length; index++) {
    if (condition[index] === '(') depth++;
    else if (condition[index] === ')') depth--;
    else if (depth === 0 && condition.startsWith(operator, index)) {
      parts.push(condition.slice(start, index).trim());
      start = index + operator.length;
    }
  }
  return [...parts, condition.slice(start).trim()];
}

/** The terms a condition joins with && alone; none when an || outside every parenthesis lets it pass another way. */
function termsAllRequired(condition) {
  return partsOutsideParentheses(condition, '||').length > 1 ? [] : partsOutsideParentheses(condition, '&&');
}

/** Whether a job's `if` refuses a run by hand that anyone but the owner started. */
function checksOwner(condition) {
  if (condition === OWNER_RUN_CHECK) return true;
  return termsAllRequired(condition).some((term) => term === 'github.triggering_actor == github.repository_owner' || term === `(${OWNER_RUN_CHECK})`);
}

/**
 * The jobs a run by hand from anyone but the owner never reaches: each that checks the owner, and each that needs one of
 * them to succeed. A job whose `if` has no status function runs only when every job it waits on succeeded; one with
 * always(), cancelled() or failure() must require a checked job's success itself.
 */
function jobsForTheOwnerAlone(jobs) {
  const held = new Set();
  for (let grew = true; grew; ) {
    grew = false;
    for (const job of jobs.filter((candidate) => !held.has(candidate.name))) {
      const condition = conditionOf(job);
      const heldNeeds = needsOf(job).filter((name) => held.has(name));
      const waitsForEveryNeed = !/\b(always|cancelled|failure)\(\)/.test(condition);
      const terms = termsAllRequired(condition);
      if (checksOwner(condition) || (waitsForEveryNeed && heldNeeds.length > 0) || heldNeeds.some((name) => terms.includes(`needs.${name}.result == 'success'`))) {
        held.add(job.name);
        grew = true;
      }
    }
  }
  return held;
}

test('a workflow with a job on a deploy runner that can be run by hand starts a run by hand for the owner alone: each job checks the owner, or waits on a job that does', () => {
  let handWorkflows = 0;
  for (const { file, text } of workflows) {
    const jobs = jobsOf(text);
    if (!triggersOf(text).has('workflow_dispatch') || !jobs.some((job) => [DEPLOY_RUNNER, RELEASE_BUILD_RUNNER].includes(job.runsOn))) continue;
    handWorkflows++;
    const held = jobsForTheOwnerAlone(jobs);
    for (const job of jobs) assert.ok(held.has(job.name), `${file} ${job.name} starts for anyone who runs the workflow by hand`);
  }
  assert.ok(handWorkflows >= 11, `${handWorkflows}: the deploy, the release, its notes and the tools run by hand`);
});

test('the owner rule itself: the check as a whole condition or one of its && terms; a job that needs a checked job to succeed; never a check an || can pass around', () => {
  const job = (name, ...lines) => ({ name, body: lines.map((line) => `    ${line}`).join('\n') });
  const held = (...jobs) => [...jobsForTheOwnerAlone(jobs)];
  const first = job('first', `if: ${OWNER_RUN_CHECK}`);
  assert.deepEqual(held(first), ['first']);
  assert.deepEqual(held(job('only', 'if: github.triggering_actor == github.repository_owner')), ['only'], 'a workflow run only by hand');
  assert.deepEqual(held(job('only', `if: (${OWNER_RUN_CHECK}) && (github.event_name != 'workflow_run')`)), ['only']);
  assert.deepEqual(held(job('only', `if: \${{ (${OWNER_RUN_CHECK}) && !cancelled() }}`)), ['only']);
  assert.deepEqual(held(job('only', `if: (${OWNER_RUN_CHECK}) || (github.event_name == 'push')`)), [], 'an || around it');
  assert.deepEqual(held(job('only', `if: (${OWNER_RUN_CHECK}) && (github.event_name == 'push') || (true)`)), [], 'an || after it');
  assert.deepEqual(held(job('only', `if: !(${OWNER_RUN_CHECK})`)), [], 'turned round');
  assert.deepEqual(held(job('only', 'runs-on: x')), [], 'no check at all');
  assert.deepEqual(held(first, job('next', 'needs: first')), ['first', 'next'], 'waits for every job it needs');
  assert.deepEqual(held(first, job('next', 'needs: [other, first]', "if: needs.other.outputs.go == 'true'")), ['first', 'next']);
  assert.deepEqual(held(first, job('next', 'needs: first', 'if: always()')), ['first'], 'runs whatever its needs did');
  assert.deepEqual(held(first, job('next', 'needs: first', "if: ${{ !cancelled() && needs.first.result == 'success' }}")), ['first', 'next']);
  assert.deepEqual(held(first, job('next', 'needs: [other, first]', "if: ${{ !cancelled() && needs.other.result == 'success' }}")), ['first'], 'requires another job alone');
  assert.deepEqual(held(first, job('next', 'needs: first', "if: ${{ !cancelled() && (needs.first.result == 'success' || true) }}")), ['first'], 'an || around the need');
  assert.deepEqual(held(job('last', 'needs: next'), job('next', 'needs: first'), first), ['first', 'next', 'last'], 'in any order');
});

test('the deploy runners, and only they, run a job-started hook that refuses every job not from main, from a file no runner user may change', () => {
  const setup = readFileSync(CI_BOX_SETUP, 'utf8');
  assert.match(setup, /^deploy_job_hook=\/opt\/actions-runner\/deploy-job-started\.sh$/m);
  assert.match(setup, /^install -o root -g root -m 755 "\$\(dirname "\$0"\)\/deploy-job-started\.sh" "\$deploy_job_hook"$/m, 'root\'s file');
  assert.match(setup, /^ {4}\[ -z "\$job_started_hook" \] \|\| echo "Environment=ACTIONS_RUNNER_HOOK_JOB_STARTED=\$job_started_hook"$/m);
  assert.match(setup, /set_up_runner "deploy\$runner_number" "\$DEPLOY_RUNNER_LABEL" "" "\$memory_limit_mb" "\$deploy_job_hook"$/m);
  assert.match(setup, /set_up_runner "runner\$runner_number" "\$RUNNER_LABEL" "[^"\n]*" "\$memory_limit_mb" ""$/m, 'a check runner takes pull requests by design');
});

test('the hook passes a job from main and fails every other: a branch, a tag, a pull request, a job with no ref', { skip: bashMissing }, () => {
  assert.equal(deployHookStatusFor('refs/heads/main'), 0);
  for (const ref of ['refs/heads/feature/anything', 'refs/heads/main-copy', 'refs/tags/app-v0.1.9', 'refs/pull/7/merge', '', null]) {
    assert.equal(deployHookStatusFor(ref), 1, `refused: ${ref}`);
  }
});

test('the trust rule itself: main and a run by hand are trusted; a pushed tag, a pull request, a push from any branch, and a pull_request_target that checks out the pull request are not', () => {
  const workflowWith = (triggers, steps = '') => ({ file: 'made-up.yml', text: `on:\n${triggers}\njobs:\n  only:\n${steps}` });
  const trusted = (triggers, steps) => runsOnlyTrustedCode(workflowWith(triggers, steps));
  assert.equal(trusted('  push:\n    branches: [main]\n  workflow_dispatch:'), true);
  assert.equal(trusted('  push:\n    branches:\n      - main\n'), true);
  assert.equal(trusted("  push:\n    tags:\n      - 'app-v*'\n"), false, 'a tag anyone with write access can push');
  assert.equal(trusted("  push:\n    branches: [main]\n    tags:\n      - 'app-v*'\n"), false, 'main and a tag');
  assert.equal(trusted('  pull_request:\n    types: [opened]'), false, 'a pull request');
  assert.equal(trusted('  push:\n    branches: [feature/anything]'), false, 'another branch');
  assert.equal(trusted('  push:\n    branches:\n      - main\n      - feature/anything\n'), false, 'main and another branch');
  assert.equal(trusted('  push:\n'), false, 'every branch');
  assert.equal(trusted('  pull_request_target:\n    types: [edited]'), true, 'main\'s own workflow');
  const checkoutOfThePullRequest = '    steps:\n      - uses: actions/checkout@v4\n        with:\n          ref: ${{ github.event.pull_request.head.sha }}\n';
  assert.equal(trusted('  pull_request_target:\n    types: [edited]', checkoutOfThePullRequest), false, 'the pull request\'s own commit');
  assert.equal(trusted('  merge_group:'), false, 'an event the rule does not know');
  assert.equal(runsOnlyTrustedCode(workflowNamed('ste-notes.yml')), false, 'a pull request\'s own check');
});

test('the CI box carries what GitHub\'s runners carry and a job on the box calls without installing it: gh, and node for a job with no setup-node', () => {
  const setup = readFileSync(CI_BOX_SETUP, 'utf8');
  const jobsNeeding = { gh: [], node: [] };
  for (const { file, text } of workflows) {
    for (const job of jobsOf(text)) {
      if (![...CHECK_RUNNERS, DEPLOY_RUNNER, RELEASE_BUILD_RUNNER].includes(job.runsOn)) continue;
      const body = withoutComments(job.body);
      if (/(^|[\s(;|&=$"])gh (api|release|run|pr|workflow)\b/m.test(body)) jobsNeeding.gh.push(`${file} ${job.name}`);
      if (!/uses: actions\/setup-node@/.test(body) && /(^|[\s(;|&=$"])(node|npm|npx) /m.test(body)) {
        jobsNeeding.node.push(`${file} ${job.name}`);
      }
    }
  }
  assert.ok(jobsNeeding.gh.includes('release-desktop.yml publish'), 'the release publishes with gh');
  assert.ok(jobsNeeding.node.includes('release-desktop.yml version'), 'and reads its version with node');
  assert.match(setup, /^GH_VERSION=\d+\.\d+\.\d+$/m);
  assert.match(setup, /^ {2}dpkg -i "\$download_directory\/gh\.deb" >\/dev\/null$/m, `gh, for ${jobsNeeding.gh.join(', ')}`);
  assert.match(setup, /^NODE_VERSION=\d+\.\d+\.\d+$/m);
  assert.match(setup, /^for tool in node npm npx; do ln -sfn "\$node_directory\/bin\/\$tool" "\/usr\/local\/bin\/\$tool"; done$/m,
    `node, for ${jobsNeeding.node.join(', ')}`);
});

test('the CI box sets up both kinds of runner under the labels the workflows name, each seeing only its own processes, with more deploy runners than jobs that wait', () => {
  const setup = readFileSync(CI_BOX_SETUP, 'utf8');
  assert.match(setup, /^RUNNER_LABEL=\$\{RUNNER_LABEL:-dfo-ci\}$/m);
  assert.match(setup, /^DEPLOY_RUNNER_LABEL=\$\{DEPLOY_RUNNER_LABEL:-dfo-deploy\}$/m);
  assert.match(setup, /set_up_runner "runner\$runner_number" "\$RUNNER_LABEL" /);
  assert.match(setup, /set_up_runner "deploy\$runner_number" "\$DEPLOY_RUNNER_LABEL" "" /);
  assert.match(setup, /^ {4}echo "ProtectProc=invisible"$/m, 'a deploy\'s token on a command line stays its own');
  // The account service's wait on deploy.yml's verify, the relay's, and the site's deploy waiting on the account
  // service can all hold a deploy runner at once; the jobs they wait for still need one free.
  const deployRunnerCount = Number(setup.match(/^DEPLOY_RUNNER_COUNT=\$\{DEPLOY_RUNNER_COUNT:-(\d+)\}$/m)?.[1]);
  assert.ok(deployRunnerCount >= 4, `${deployRunnerCount} deploy runners`);
});

test('the CI box carries what the intro\'s probes need, as no runner may use sudo: ffmpeg, and every package Playwright installs for Chromium on Ubuntu 24.04', () => {
  const setup = readFileSync(CI_BOX_SETUP, 'utf8');
  const boxPackages = setup.match(/^CHROMIUM_PACKAGES=\(([^)]*)\)$/m)?.[1].split(/\s+/).filter(Boolean) ?? [];
  // Playwright's package does not export its list, so the test reads the file by its path.
  const playwrightList = fileURLToPath(
    new URL('../../node_modules/playwright-core/lib/server/registry/nativeDeps.js', import.meta.url),
  );
  const { tools, chromium } = createRequire(import.meta.url)(playwrightList).deps['ubuntu24.04-x64'];
  assert.deepEqual(boxPackages.toSorted(), [...new Set([...tools, ...chromium])].toSorted(),
    'ci-box.sh lists the packages the Playwright the repository locks installs for Chromium');
  assert.match(setup, /^apt-get -y -qq install --no-install-recommends ffmpeg "\$\{CHROMIUM_PACKAGES\[@\]\}"/m);
  const introWorkflow = workflowNamed('intro-quality.yml')?.text ?? '';
  assert.match(introWorkflow, /^ {4}runs-on: \$\{\{ vars\.CI_RUNNER \|\| 'ubuntu-24\.04' \}\}$/m, 'on a check runner');
  assert.match(introWorkflow,
    /run: npx playwright install \$\{\{ runner\.environment == 'github-hosted' && '--with-deps' \|\| '' \}\} chromium\n/,
    'sudo only on GitHub\'s own runners');
});
