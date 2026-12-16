// GitHub skips a job whose `if:` names no status function when any job up its chain was skipped, even when the job it
// needs ran past that skip. A main release skips its gate, and a relay deploy's sweep skips `swept`: the jobs after them
// were skipped with no error. Every workflow is read here for that shape, and the jobs it hid are run on their cases.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { jobIf, runsIf } from '../workflowIf.mjs';

const WORKFLOW_DIRECTORY = new URL('../../.github/workflows/', import.meta.url);
const STATUS_FUNCTION = /\b(?:success|failure|cancelled|always)\(\)/;
const workflows = readdirSync(WORKFLOW_DIRECTORY)
  .filter((file) => file.endsWith('.yml'))
  .map((file) => ({ file, text: readFileSync(new URL(file, WORKFLOW_DIRECTORY), 'utf8') }));
const RELEASE = workflows.find((workflow) => workflow.file === 'release-desktop.yml').text;

/** Each job of a workflow, by name: the jobs it needs and its `if:` (null when it has none). */
function jobsOf(text) {
  const jobs = {};
  let current = null;
  for (const line of text.slice(text.search(/^jobs:\s*$/m)).split('\n').slice(1)) {
    const jobStart = line.match(/^ {2}([A-Za-z0-9_-]+):\s*$/);
    if (jobStart) {
      current = jobs[jobStart[1]] = { needs: [], condition: null };
      continue;
    }
    if (!current) continue;
    const needs = line.match(/^ {4}needs: (.+)$/);
    if (needs) current.needs = needs[1].replace(/[[\]\s]/g, '').split(',').filter(Boolean);
    const condition = line.match(/^ {4}if: (.+)$/);
    if (condition) current.condition = condition[1];
  }
  return jobs;
}

test('no job is skipped by a skipped job further up its chain: a job whose need runs past a skipped need of its own names a status in its own if', () => {
  const skippedSilently = [];
  for (const { file, text } of workflows) {
    const jobs = jobsOf(text);
    for (const [name, job] of Object.entries(jobs)) {
      if (job.condition && STATUS_FUNCTION.test(job.condition)) continue;
      for (const need of job.needs) {
        const needed = jobs[need];
        if (!needed?.condition || !STATUS_FUNCTION.test(needed.condition)) continue;
        const skippable = needed.needs.filter((ancestor) => jobs[ancestor]?.condition);
        if (skippable.length) skippedSilently.push(`${file} ${name}, past ${need}'s skipped ${skippable.join('/')}`);
      }
    }
  }
  assert.deepEqual(skippedSilently, []);
});

test('a main release publishes: its gate is skipped, every leg passed, and the run goes on (mutants: a failed leg published)', () => {
  const ok = { result: 'success' }, skipped = { result: 'skipped' }, failed = { result: 'failure' };
  const version = (tag) => ({ result: 'success', outputs: { tag } });
  const publishes = (tag, build, gate, cancelled = false, sign = ok) =>
    runsIf(jobIf(RELEASE, 'publish'), { needs: { version: version(tag), build, sign }, ancestors: { gate }, cancelled });
  assert.equal(publishes('app-v0.1.9', ok, skipped), true, 'a main release, after deploy.yml verified its commit');
  assert.equal(publishes('app-v0.1.9', ok, ok), true, 'a tag or a dispatch, gated here');
  assert.equal(publishes('', ok, ok), false, 'a build with no tag: files only');
  assert.equal(publishes('app-v0.1.9', failed, skipped), false, 'a failed leg: no partial release');
  assert.equal(publishes('app-v0.1.9', ok, skipped, true), false, 'a cancelled run');
  assert.equal(publishes('app-v0.1.9', ok, skipped, false, failed), false, 'files no copy could verify: no release');
  // the signing job sits on the same chain, so it names its statuses as well
  const signs = (tag, build, gate) => runsIf(jobIf(RELEASE, 'sign'), { needs: { version: version(tag), build }, ancestors: { gate } });
  assert.equal(signs('app-v0.1.9', ok, skipped), true, 'a main release is signed, its gate skipped');
  assert.equal(signs('', ok, ok), false, 'a build with no tag signs nothing');
  assert.equal(signs('app-v0.1.9', failed, skipped), false, 'a failed leg: nothing to sign');
});

test('the helper holds GitHub\'s rule: with no status function, a job skipped up the chain skips the job, past a need that ran', () => {
  const need = { a: { result: 'success', outputs: { tag: 'app-v0.1.9' } } };
  assert.equal(runsIf("needs.a.outputs.tag != ''", { needs: need, ancestors: { b: { result: 'skipped' } } }), false);
  assert.equal(runsIf("needs.a.outputs.tag != ''", { needs: need, ancestors: { b: { result: 'success' } } }), true);
  assert.equal(runsIf("${{ !cancelled() && needs.a.outputs.tag != '' }}", { needs: need, ancestors: { b: { result: 'skipped' } } }), true);
});
