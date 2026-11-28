// The course sweep's seeds are fixed, so a commit that passed 500 seeds a band passes them again. eg-sweep.yml marks
// such a commit in the Actions cache, and the nightly skips a commit it finds marked. Only the nightly looks: a pull
// request, a deploy and a dispatch always sweep. The jobs' gates run through test/workflowIf.mjs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { jobIf, jobNeeds, runsIf } from '../workflowIf.mjs';

const SWEEP = readFileSync(new URL('../../.github/workflows/eg-sweep.yml', import.meta.url), 'utf8');
const ok = { result: 'success' }, skipped = { result: 'skipped' }, failed = { result: 'failure' };

test('SWEEP-MARK ONLY THE NIGHTLY LOOKS FOR A MARK, AND ONLY A MARK SKIPS THE SWEEP: the lookup runs on the schedule alone; the sweep runs unless the lookup found this commit marked, so a failed or skipped lookup sweeps (mutants: a deploy looking; the mark ignored)', () => {
  const swept = jobIf(SWEEP, 'swept');
  assert.equal(runsIf(swept, { event: 'schedule' }), true, 'the nightly');
  for (const event of ['push', 'pull_request', 'workflow_dispatch', 'workflow_run']) {
    assert.equal(runsIf(swept, { event }), false, `${event} sweeps without looking`);
  }

  assert.deepEqual(jobNeeds(SWEEP, 'sweep'), ['swept']);
  const sweeps = (sweptJob) => runsIf(jobIf(SWEEP, 'sweep'), { needs: { swept: sweptJob } });
  assert.equal(sweeps(skipped), true, 'not the nightly: no lookup, a sweep');
  assert.equal(sweeps({ result: 'success', outputs: { already: 'true' } }), false, 'marked: skipped');
  assert.equal(sweeps({ result: 'success', outputs: { already: 'false' } }), true, 'not marked: swept');
  assert.equal(sweeps({ result: 'success', outputs: {} }), true, 'no answer: swept');
  assert.equal(sweeps(failed), true, 'the lookup failed: swept');
  assert.equal(runsIf(jobIf(SWEEP, 'sweep'), { needs: { swept: skipped }, cancelled: true }), false, 'a cancelled run');
});

test('SWEEP-MARK A COMMIT IS MARKED ONLY WHEN EVERY BAND PASSED 500 SEEDS OR MORE: a pull request\'s 25 leave no mark; the nightly\'s and a relay deploy\'s 500 do; a red or skipped sweep leaves none (mutants: a pull request\'s 25 marked; a red sweep marked)', () => {
  assert.deepEqual(jobNeeds(SWEEP, 'mark'), ['sweep']);
  // `swept` runs only on the nightly; a pull request's and a relay deploy's sweeps skip it
  const marks = (sweepJob, inputs, swept = skipped) =>
    runsIf(jobIf(SWEEP, 'mark'), { needs: { sweep: sweepJob }, ancestors: { swept }, inputs });
  assert.equal(marks(ok, { seeds: 25 }), false, 'a pull request\'s sweep');
  assert.equal(marks(ok, { seeds: 500 }), true, 'a relay deploy\'s sweep, past the `swept` it skipped');
  assert.equal(marks(ok, {}, ok), true, 'the nightly carries no inputs: 500');
  assert.equal(marks(ok, { seeds: 1000 }), true, 'more seeds than the nightly');
  assert.equal(marks(failed, { seeds: 500 }), false, 'a red sweep');
  assert.equal(marks(skipped, {}, ok), false, 'a skipped sweep marks nothing new');
  assert.equal(runsIf(jobIf(SWEEP, 'mark'), { needs: { sweep: ok }, ancestors: { swept: skipped }, inputs: { seeds: 500 }, cancelled: true }),
    false, 'a cancelled run');
});

test('SWEEP-MARK THE MARK IS LOOKED FOR WHERE IT IS KEPT: the lookup and the save name the same key, the swept commit\'s, and the same path; the lookup downloads nothing; neither can fail the run (mutants: none - the keys are held equal here)', () => {
  const lookup = /\n {6}- name: Look for this commit's mark\n {8}id: mark\n {8}continue-on-error: true[^\n]*\n {8}uses: actions\/cache\/restore@v4\n {8}with:\n {10}path: (\S+)\n {10}key: ([^\n]+)\n {10}lookup-only: true\n/.exec(SWEEP);
  const save = /\n {6}- name: Keep it\n {8}continue-on-error: true[^\n]*\n {8}uses: actions\/cache\/save@v4\n {8}with:\n {10}path: (\S+)\n {10}key: ([^\n]+)\n/.exec(SWEEP);
  assert.ok(lookup && save, 'the lookup and the save');
  assert.equal(lookup[1], save[1], 'one path: the cache\'s version is made from it');
  assert.equal(lookup[2], save[2], 'one key');
  assert.equal(lookup[2], 'eg-swept-${{ inputs.ref || github.sha }}', 'the commit the sweep checked out');
  assert.match(SWEEP, /\n {6}already: \$\{\{ steps\.mark\.outputs\.cache-hit \}\}\n/, 'an exact match only');
});
