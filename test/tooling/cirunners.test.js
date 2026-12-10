// Where each CI job runs, and who reaches the secrets. Every job runs on GitHub's own runners, a fresh machine each
// time, so nothing one job leaves behind meets another. The secrets live in the production environment, which GitHub
// hands to jobs on main alone, and a workflow that holds a secret starts a run by hand for the owner alone. The CI box
// keeps no runner. The rules on main's workflows are read from their text.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

const WORKFLOW_DIRECTORY = new URL('../../.github/workflows/', import.meta.url);
const GITHUB_RUNNER = 'ubuntu-latest';
// The intro's probes need Chromium, which Playwright 1.56 has no build of for the Ubuntu 26.04 that `ubuntu-latest`
// hands out.
const INTRO_RUNNER = 'ubuntu-24.04';
const INTRO_JOB = 'intro-quality.yml cinematic';
/** The desktop release builds on three systems, one leg each. */
const RELEASE_BUILD_JOB = 'release-desktop.yml build';
const RELEASE_BUILD_RUNNER = '${{ matrix.os }}';
const CI_BOX_SETUP = new URL('../../infra/ci/ci-box.sh', import.meta.url);
/** The environment that holds the secrets; GitHub hands it to jobs on main alone. */
const SECRETS_ENVIRONMENT = 'production';
/** The environment that holds the release signing key alone, also main's alone: no other job can read the key. */
const SIGNING_ENVIRONMENT = 'release-signing';
/** The one job that signs a release, by workflow and job name. */
const SIGNING_JOB = 'release-desktop.yml sign';

const workflows = readdirSync(WORKFLOW_DIRECTORY)
  .filter((file) => file.endsWith('.yml'))
  .map((file) => ({ file, text: readFileSync(new URL(file, WORKFLOW_DIRECTORY), 'utf8') }));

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

/** The secrets a job reads, by name, comments aside. */
const secretsOf = (job) => withoutComments(job.body).match(/secrets\.\w+/g) ?? [];

test('every job runs on GitHub\'s own runners: Ubuntu, the intro on Ubuntu 24.04, the desktop release on its three systems; no workflow names a self-hosted runner or a runner variable', () => {
  let jobCount = 0;
  for (const { file, text } of workflows) {
    assert.doesNotMatch(withoutComments(text), /self-hosted|vars\.(CI|DEPLOY)_RUNNER/, `${file} names a runner of its own`);
    for (const job of jobsOf(text)) {
      if (job.runsOn === null) continue;
      jobCount++;
      const where = `${file} ${job.name}`;
      if (where === RELEASE_BUILD_JOB) {
        assert.equal(job.runsOn, RELEASE_BUILD_RUNNER, 'a leg on each system');
        assert.match(job.body, /\n {8}os: \[ubuntu-latest, windows-latest, macos-latest\]\n/);
        continue;
      }
      assert.equal(job.runsOn, where === INTRO_JOB ? INTRO_RUNNER : GITHUB_RUNNER, `${where} runs on ${job.runsOn}`);
    }
  }
  assert.ok(jobCount >= 30, `${jobCount} jobs read`);
  const intro = workflows.find((workflow) => workflow.file === 'intro-quality.yml')?.text ?? '';
  assert.match(intro, /^ {6}- run: npx playwright install --with-deps chromium$/m, 'Chromium with its system libraries');
});

test('every job that holds a secret takes it from the production environment, which serves main alone, and a workflow run only by hand starts for the owner alone', () => {
  let secretJobs = 0;
  const signingJobs = [];
  for (const { file, text } of workflows) {
    assert.doesNotMatch(withoutComments(headerOf(text)), /secrets\./, `${file} hands every job a secret`);
    const isRunOnlyByHand = [...triggersOf(text).keys()].every((event) => event === 'workflow_dispatch');
    for (const job of jobsOf(text)) {
      const where = `${file} ${job.name}`;
      const secretsUsed = secretsOf(job);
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

test('a workflow that holds a secret and can be run by hand starts a run by hand for the owner alone: each job checks the owner, or waits on a job that does', () => {
  let handWorkflows = 0;
  for (const { file, text } of workflows) {
    const jobs = jobsOf(text);
    if (!triggersOf(text).has('workflow_dispatch') || !jobs.some((job) => secretsOf(job).length > 0)) continue;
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

test('the CI box keeps no runner: ci-box.sh registers none, and stops and removes each runner service and user it finds', () => {
  const setup = withoutComments(readFileSync(CI_BOX_SETUP, 'utf8'));
  assert.doesNotMatch(setup, /config\.sh|RUNNER_TOKEN|svc\.sh install|actions-runner-linux/, 'nothing registers or installs a runner');
  assert.match(setup, /^for service_file in \/etc\/systemd\/system\/actions\.runner\.\*\.service; do$/m);
  assert.match(setup, /^ {2}systemctl disable --now "\$service_name"/m, 'each runner service stopped');
  assert.match(setup, /^for runner_home in \/srv\/runners\/\*\/; do$/m);
  assert.match(setup, /^ {4}userdel "\$runner_user"$/m, 'and its user removed');
  assert.match(setup, /^rm -rf \/srv\/runners \/opt\/actions-runner$/m, 'with every runner file');
});
