// A merge to main is verified once, by deploy.yml. account-deploy.yml and relay-deploy.yml reuse that verify through
// reuse-verify.yml when it passed on the same commit, and verify the commit themselves in every other case; the relay
// also runs its 500-seed sweep beside the wait. release-desktop.yml releases a merge only after deploy.yml passed on
// it, and builds and tags that same commit. The waiting step runs here under a stub gh, as the runner runs it; the
// relay's gates run through test/workflowIf.mjs; the rest of the wiring is read from the workflows' text.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, mkdtempSync, writeFileSync, rmSync, chmodSync, existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { jobIf, jobNeeds, runsIf } from '../workflowIf.mjs';

const readRepositoryFile = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const DEPLOY = readRepositoryFile('.github/workflows/deploy.yml');
const ACCOUNT_DEPLOY = readRepositoryFile('.github/workflows/account-deploy.yml');
const RELAY_DEPLOY = readRepositoryFile('.github/workflows/relay-deploy.yml');
const REUSE_VERIFY = readRepositoryFile('.github/workflows/reuse-verify.yml');
const RELEASE = readRepositoryFile('.github/workflows/release-desktop.yml');
const WAIT_STEP = "Reuse deploy.yml's verify of this commit";
const COMMIT = 'c'.repeat(40);

/** A step's text, from its `- name:` line to the next step. */
function stepText(workflow, name) {
  const start = workflow.indexOf(`- name: ${name}\n`);
  assert.ok(start >= 0, `no step named "${name}"`);
  const next = workflow.slice(start + 1).search(/\n {6}- /);
  return next < 0 ? workflow.slice(start) : workflow.slice(start, start + 1 + next);
}

/** A step's `run: |` block with its indentation taken off, as the runner hands it to bash. */
function runBlock(workflow, name) {
  const step = stepText(workflow, name);
  const lines = [];
  for (const line of step.slice(step.indexOf('run: |\n') + 'run: |\n'.length).split('\n')) {
    if (line.trim() && !line.startsWith('          ')) break;
    lines.push(line.slice(10));
  }
  return lines.join('\n');
}

/**
 * Runs the waiting step under a stub gh. `answers` are what the stub prints: the deploy run's id, how many matching
 * `verified` jobs passed, and the run's status; `failing` makes every call fail, as an API outage would.
 */
function runWaitStep({ event = 'push', answers = {}, failing = false, waitSeconds = 5, findSeconds = 0 }) {
  const stubDirectory = mkdtempSync(join(tmpdir(), 'oneverify-bin-'));
  writeFileSync(join(stubDirectory, 'gh'), [
    '#!/bin/bash',
    'here=$(dirname "$0")',
    'echo "$*" >> "$here/log"',
    '[ -f "$here/failing" ] && { echo "gh: Server Error (HTTP 502)" >&2; exit 1; }',
    'case "$*" in',
    '  *"/actions/workflows/deploy.yml/runs?"*) cat "$here/run" 2>/dev/null ;;',
    '  *"/jobs?"*) cat "$here/passed" 2>/dev/null || echo 0 ;;',
    '  *"/actions/runs/"*) cat "$here/status" 2>/dev/null || echo in_progress ;;',
    'esac',
    '',
  ].join('\n'));
  chmodSync(join(stubDirectory, 'gh'), 0o755);
  for (const [file, text] of Object.entries(answers)) writeFileSync(join(stubDirectory, file), `${text}\n`);
  if (failing) writeFileSync(join(stubDirectory, 'failing'), '');
  const workDirectory = mkdtempSync(join(tmpdir(), 'oneverify-run-'));
  const outputFile = join(workDirectory, 'out');
  writeFileSync(outputFile, '');
  const result = spawnSync('bash', ['-c', runBlock(REUSE_VERIFY, WAIT_STEP)], {
    cwd: workDirectory,
    encoding: 'utf8',
    env: {
      PATH: `${stubDirectory}:${process.env.PATH}`, GITHUB_OUTPUT: outputFile, GITHUB_EVENT_NAME: event,
      GITHUB_SHA: COMMIT, GITHUB_REPOSITORY: 'owner/repository', GH_TOKEN: 'token',
      WAIT_SECONDS: String(waitSeconds), FIND_SECONDS: String(findSeconds), POLL_SECONDS: '0',
    },
  });
  const outputs = Object.fromEntries(readFileSync(outputFile, 'utf8').trim().split('\n').filter(Boolean).map((line) => line.split('=')));
  const calls = existsSync(join(stubDirectory, 'log')) ? readFileSync(join(stubDirectory, 'log'), 'utf8').trim().split('\n') : [];
  rmSync(stubDirectory, { recursive: true, force: true });
  rmSync(workDirectory, { recursive: true, force: true });
  return { status: result.status, stdout: result.stdout, stderr: result.stderr, outputs, calls };
}

test('ONE-VERIFY A DEPLOY REUSES ONLY A PASSED VERIFY OF ITS OWN COMMIT: deploy.yml\'s run for this push, its `verified` job for this commit passed - reused; the run ended without it, never came, or the API is down - verified here; a run by hand - verified here, nothing asked (mutants: any verified job; an ended run reused; a hand run reusing)', () => {
  const reused = runWaitStep({ answers: { run: 42, passed: 1, status: 'in_progress' } });
  assert.equal(reused.status, 0, reused.stderr);
  assert.deepEqual(reused.outputs, { verified: 'true' }, 'the same push\'s deploy verified this commit');
  assert.ok(reused.calls[0].includes(`actions/workflows/deploy.yml/runs?head_sha=${COMMIT}&event=push`), 'deploy.yml\'s run for this commit\'s push');
  assert.ok(reused.calls[1].includes('actions/runs/42/jobs?filter=latest'), 'the latest attempt of each of its jobs');

  const ended = runWaitStep({ answers: { run: 42, passed: 0, status: 'completed' } });
  assert.equal(ended.status, 0, ended.stderr);
  assert.deepEqual(ended.outputs, { verified: 'false' }, 'cancelled by a newer push, or red: verified here');

  const neverCame = runWaitStep({});
  assert.deepEqual(neverCame.outputs, { verified: 'false' }, 'no deploy run for this commit');

  const apiDown = runWaitStep({ failing: true });
  assert.equal(apiDown.status, 0, apiDown.stderr);
  assert.deepEqual(apiDown.outputs, { verified: 'false' }, 'an outage is never taken for a pass');

  const tooLong = runWaitStep({ answers: { run: 42, passed: 0, status: 'in_progress' }, waitSeconds: 1 });
  assert.deepEqual(tooLong.outputs, { verified: 'false' }, 'a verify that outlasts the wait');

  const byHand = runWaitStep({ event: 'workflow_dispatch', answers: { run: 42, passed: 1 } });
  assert.deepEqual(byHand.outputs, { verified: 'false' }, 'a dispatch verifies its own commit');
  assert.deepEqual(byHand.calls, [], 'and asks nothing');

  // the stub answers the count itself, so the filter that makes it is held here: this commit's job, and a pass
  const step = stepText(REUSE_VERIFY, WAIT_STEP);
  assert.ok(step.includes('select(.name == \\"verified $GITHUB_SHA\\" and .conclusion == \\"success\\")'), 'only a passed `verified` job named for this commit');
});

test('ONE-VERIFY ONE WAITING STEP, TWO DEPLOYS: reuse-verify.yml is called by the account deploy and the relay deploy, each granting it the actions read it needs, and answers the step\'s own `verified` as `reused`; the account deploy verifies the commit itself exactly when nothing was reused (mutants: the output read from another step; the account deploy never verifying)', () => {
  assert.match(REUSE_VERIFY, /\non:\n {2}workflow_call:\n {4}outputs:\n {6}reused:\n {8}description: [^\n]+\n {8}value: \$\{\{ jobs\.wait\.outputs\.verified \}\}\n/);
  assert.match(REUSE_VERIFY, /\n {2}wait:\n {4}name: [^\n]+\n {4}runs-on: \$\{\{ vars\.DEPLOY_RUNNER \|\| 'ubuntu-latest' \}\}\n {4}permissions:\n {6}actions: read\n {6}contents: read\n {4}outputs:\n {6}verified: \$\{\{ steps\.wait\.outputs\.verified \}\}\n {4}steps:\n {6}- name: Reuse deploy\.yml's verify of this commit\n {8}id: wait\n/);
  for (const [name, workflow] of [['account-deploy.yml', ACCOUNT_DEPLOY], ['relay-deploy.yml', RELAY_DEPLOY]]) {
    assert.match(workflow, /\n {2}verified:\n(?: {4}(?:needs|if): [^\n]+\n)* {4}permissions:\n {6}actions: read\n {6}contents: read\n {4}uses: \.\/\.github\/workflows\/reuse-verify\.yml\n/, `${name} calls it`);
    assert.doesNotMatch(workflow, /Reuse deploy\.yml's verify of this commit/, `${name} keeps no copy of the step`);
  }
  const accountVerify = jobIf(ACCOUNT_DEPLOY, 'verify');
  const reusedAs = (reused) => ({ needs: { verified: { result: 'success', outputs: { reused } } } });
  assert.equal(runsIf(accountVerify, reusedAs('true')), false, 'reused: not verified again');
  assert.equal(runsIf(accountVerify, reusedAs('false')), true, 'nothing to reuse: verified here');
});

test('ONE-VERIFY THE RELAY REUSES THE VERIFY AND SWEEPS 500 BESIDE IT: when it would deploy, it waits for deploy.yml\'s verify and runs the 500-seed sweep at once, and verifies the commit itself only when nothing was reused; it deploys only when the sweep passed and the suite passed one way or the other, and a push that deploys nothing still reaches the deploy job (mutants: the wait on a push that deploys nothing; the own verify never run; the sweep waiting for the wait; a deploy over a failed wait; a deploy over a red sweep)', () => {
  const drift = (deploying) => ({ result: 'success', outputs: { deploying } });
  const ok = { result: 'success' }, skipped = { result: 'skipped' }, failed = { result: 'failure' };

  assert.deepEqual(jobNeeds(RELAY_DEPLOY, 'verified'), ['drift']);
  assert.equal(runsIf(jobIf(RELAY_DEPLOY, 'verified'), { needs: { drift: drift('true') } }), true, 'a deploy waits');
  assert.equal(runsIf(jobIf(RELAY_DEPLOY, 'verified'), { needs: { drift: drift('false') } }), false, 'no deploy, no wait');

  const verify = jobIf(RELAY_DEPLOY, 'verify');
  assert.deepEqual(jobNeeds(RELAY_DEPLOY, 'verify'), ['drift', 'verified']);
  assert.equal(runsIf(verify, { needs: { drift: drift('true'), verified: { result: 'success', outputs: { reused: 'true' } } } }), false, 'reused');
  assert.equal(runsIf(verify, { needs: { drift: drift('true'), verified: { result: 'success', outputs: { reused: 'false' } } } }), true, 'nothing to reuse');
  assert.equal(runsIf(verify, { needs: { drift: drift('false'), verified: skipped } }), false, 'no deploy');
  assert.match(RELAY_DEPLOY, /\n {2}verify:\n {4}needs: \[drift, verified\]\n {4}if: [^\n]+\n {4}uses: \.\/\.github\/workflows\/verify\.yml\n {4}with:\n {6}build: false\n\n/, 'the suite, as deploy.yml verifies it');

  assert.deepEqual(jobNeeds(RELAY_DEPLOY, 'sweep'), ['drift'], 'the sweep starts beside the wait, not after it');
  assert.equal(runsIf(jobIf(RELAY_DEPLOY, 'sweep'), { needs: { drift: drift('true') } }), true);
  assert.equal(runsIf(jobIf(RELAY_DEPLOY, 'sweep'), { needs: { drift: drift('false') } }), false);
  assert.match(RELAY_DEPLOY, /\n {2}sweep:\n {4}needs: drift\n {4}if: [^\n]+\n {4}uses: \.\/\.github\/workflows\/eg-sweep\.yml\n {4}with:\n {6}seeds: 500\n/);

  const deploy = jobIf(RELAY_DEPLOY, 'deploy');
  assert.deepEqual(jobNeeds(RELAY_DEPLOY, 'deploy'), ['drift', 'verified', 'verify', 'sweep']);
  const deploys = (needs, cancelled = false) => runsIf(deploy, { needs, cancelled });
  const reused = { result: 'success', outputs: { reused: 'true' } }, notReused = { result: 'success', outputs: { reused: 'false' } };
  assert.equal(deploys({ drift: drift('false'), verified: skipped, verify: skipped, sweep: skipped }), true, 'nothing to deploy: the job only says so');
  assert.equal(deploys({ drift: drift('true'), verified: reused, verify: skipped, sweep: ok }), true, 'deploy.yml\'s verify reused, the sweep passed');
  assert.equal(deploys({ drift: drift('true'), verified: notReused, verify: ok, sweep: ok }), true, 'verified here, the sweep passed');
  assert.equal(deploys({ drift: drift('true'), verified: reused, verify: skipped, sweep: failed }), false, 'a red sweep');
  assert.equal(deploys({ drift: drift('true'), verified: notReused, verify: failed, sweep: ok }), false, 'a red suite');
  assert.equal(deploys({ drift: drift('true'), verified: failed, verify: skipped, sweep: ok }), false, 'the wait itself failed, so nothing verified the commit');
  assert.equal(deploys({ drift: drift('true'), verified: reused, verify: skipped, sweep: ok }, true), false, 'a cancelled run');
  assert.equal(deploys({ drift: failed, verified: skipped, verify: skipped, sweep: skipped }), false, 'no drift answer');
});

test('ONE-VERIFY deploy.yml names the commit its verify passed on: `verified <commit>`, after verify, on the pinned commit (mutants: the job named without its commit; before the verify passed)', () => {
  assert.match(DEPLOY, /\n {2}verified:\n {4}name: verified \$\{\{ needs\.main\.outputs\.sha \}\}\n {4}needs: \[main, verify\]\n {4}runs-on: \$\{\{ vars\.DEPLOY_RUNNER \|\| 'ubuntu-latest' \}\}\n/);
});

test('ONE-VERIFY A MAIN RELEASE COMES AFTER THE DEPLOY AND BUILDS ITS COMMIT: started by deploy.yml\'s run on main, only a pushed merge whose deploy passed; no gate of its own; every job checks out and tags the version job\'s commit, never main\'s newest; a tag or a dispatch keeps the gate (mutants: a failed deploy released; the newest commit built; the gate dropped for a tag)', () => {
  const triggers = RELEASE.slice(RELEASE.indexOf('\non:'), RELEASE.indexOf('\npermissions:'));
  assert.match(triggers, /\n {2}push:\n {4}tags:\n {6}- 'app-v\*'\n/, 'a pushed tag');
  assert.match(triggers, /\n {2}workflow_run:\n {4}workflows: \[deploy\]\n {4}types: \[completed\]\n {4}branches:\n {6}- main\n/, 'main, through its deploy');
  assert.doesNotMatch(triggers.slice(0, triggers.indexOf('workflow_run:')), /branches:/, 'a main push alone starts no release');
  assert.match(RELEASE, /\n {2}version:\n {4}if: github\.event_name != 'workflow_run' \|\| \(github\.event\.workflow_run\.conclusion == 'success' && github\.event\.workflow_run\.event == 'push'\)\n/);
  assert.match(RELEASE, /\n {6}commit: \$\{\{ steps\.reltag\.outputs\.commit \}\}\n/);
  assert.match(RELEASE, /echo "commit=\$\(git rev-parse HEAD\)" >> "\$GITHUB_OUTPUT"/);
  assert.match(RELEASE, /if \[ -z "\$TAG" \] && \[ "\$GITHUB_EVENT_NAME" = workflow_run \]; then/, 'a main release derives its number');
  assert.match(RELEASE, /\n {2}gate:\n {4}if: github\.event_name != 'workflow_run'\n/);
  assert.match(RELEASE, /\n {2}build:\n {4}needs: \[version, gate\]\n {4}if: \$\{\{ !cancelled\(\) && needs\.version\.result == 'success' && \(needs\.gate\.result == 'success' \|\| needs\.gate\.result == 'skipped'\) \}\}\n/);
  const checkoutRefs = [...RELEASE.matchAll(/- uses: actions\/checkout@v4\n {8}with:\n {10}ref: ([^\n]+)\n/g)].map((match) => match[1]);
  const checkouts = (RELEASE.match(/uses: actions\/checkout@v4/g) ?? []).length;
  assert.equal(checkoutRefs.length, checkouts, 'every checkout names its commit');
  assert.deepEqual(checkoutRefs, [
    '${{ github.event.workflow_run.head_sha || github.sha }}',
    '${{ needs.version.outputs.commit }}',
    '${{ needs.version.outputs.commit }}',
  ], 'the version job resolves the commit, and the legs and the publish build and tag it');
  assert.doesNotMatch(RELEASE, /\$GITHUB_SHA/, 'GITHUB_SHA names main\'s newest commit for a main release');
  assert.match(RELEASE, /\n {6}RELEASE_COMMIT: \$\{\{ needs\.version\.outputs\.commit \}\}\n/);
});
