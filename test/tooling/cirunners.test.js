// Where each CI job runs. The CI box has two kinds of runner. The check runners, named by the repository variable
// CI_RUNNER, run pull requests' code. The deploy runners, named by DEPLOY_RUNNER, hold the secrets and build what ships.
// A runner keeps its files between jobs, so a job that holds a secret must never run where a pull request's code ran,
// and a deploy runner must never take a pull request's code. Every rule here is read from the workflows' text.
import { test } from 'node:test';
import assert from 'node:assert/strict';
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

const workflows = readdirSync(WORKFLOW_DIRECTORY)
  .filter((file) => file.endsWith('.yml'))
  .map((file) => ({ file, text: readFileSync(new URL(file, WORKFLOW_DIRECTORY), 'utf8') }));
const workflowNamed = (file) => workflows.find((workflow) => workflow.file === file);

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
 * Whether a workflow only ever runs code that is on main, under a release tag, or started by hand. A reusable
 * workflow is as trusted as every workflow that calls it.
 */
function runsOnlyTrustedCode({ file, text }, callersSeen = new Set()) {
  const triggers = triggersOf(text);
  assert.ok(triggers.size > 0, `${file}: no triggers read`);
  for (const [event, block] of triggers) {
    if (['workflow_dispatch', 'workflow_run', 'schedule'].includes(event)) continue;
    if (event === 'push') {
      const mainOnly = /^ {4}branches: \[main\]$|^ {4}branches:\n {6}- main\n(?! {6}-)/m.test(block);
      const tagsOnly = /^ {4}tags:/m.test(block) && !/^ {4}branches/m.test(block);
      if (mainOnly || tagsOnly) continue;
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

test('a deploy runner never takes a pull request\'s code: each workflow with a job there runs only main, a release tag, or a run by hand', () => {
  let deployWorkflows = 0;
  for (const { file, text } of workflows) {
    const onDeployRunners = jobsOf(text).some((job) => [DEPLOY_RUNNER, RELEASE_BUILD_RUNNER].includes(job.runsOn));
    if (!onDeployRunners) continue;
    deployWorkflows++;
    assert.ok(runsOnlyTrustedCode({ file, text }), `${file} can run code that is not on main`);
  }
  assert.ok(deployWorkflows >= 10, 'the deploys, the release and the tools run by hand');
});

test('the trust rule itself: main, a release tag and a run by hand are trusted; a pull request, a push from any branch, and a pull_request_target that checks out the pull request are not', () => {
  const workflowWith = (triggers, steps = '') => ({ file: 'made-up.yml', text: `on:\n${triggers}\njobs:\n  only:\n${steps}` });
  const trusted = (triggers, steps) => runsOnlyTrustedCode(workflowWith(triggers, steps));
  assert.equal(trusted('  push:\n    branches: [main]\n  workflow_dispatch:'), true);
  assert.equal(trusted('  push:\n    branches:\n      - main\n'), true);
  assert.equal(trusted("  push:\n    tags:\n      - 'app-v*'\n"), true);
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
