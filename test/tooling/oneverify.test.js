// A merge to main is verified once, by deploy.yml, on the one commit its `main` job pins; live's box and the site are
// deployed from that run alone. release-desktop.yml releases a merge only after deploy.yml passed on it, and builds and
// tags that same commit. The wiring is read from the workflows' text.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const readRepositoryFile = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const DEPLOY = readRepositoryFile('.github/workflows/deploy.yml');
const RELEASE = readRepositoryFile('.github/workflows/release-desktop.yml');

test('ONE-VERIFY deploy.yml verifies the commit its main job pinned, once, and deploys nothing before it passed: the box needs it, and the site needs the box (mutants: the verify of another commit; the box before the verify)', () => {
  assert.match(DEPLOY, /\n {2}verify:\n {4}needs: main\n {4}uses: \.\/\.github\/workflows\/verify\.yml\n {4}with:\n {6}ref: \$\{\{ needs\.main\.outputs\.sha \}\}\n/);
  assert.equal((DEPLOY.match(/uses: \.\/\.github\/workflows\/verify\.yml/g) ?? []).length, 1, 'one verify a merge');
  assert.match(DEPLOY, /\n {2}box:\n {4}needs: \[main, verify, relay, sweep, parts\]\n {4}if: \$\{\{ !cancelled\(\) && needs\.verify\.result == 'success'/);
  assert.match(DEPLOY, /\n {2}deploy:\n {4}needs: \[verify, site, box\]\n/);
  assert.doesNotMatch(DEPLOY, /\n {2}verified:\n/, 'no workflow reuses this verify any more');
});

test('ONE-VERIFY A MAIN RELEASE COMES AFTER THE DEPLOY AND BUILDS ITS COMMIT: started by deploy.yml\'s run on main, only a pushed merge whose deploy passed; no gate of its own; every job checks out and tags the version job\'s commit, never main\'s newest; a dispatch keeps the gate, and a pushed tag starts nothing (mutants: a failed deploy released; the newest commit built; the gate dropped for a dispatch)', () => {
  const triggers = RELEASE.slice(RELEASE.indexOf('\non:'), RELEASE.indexOf('\npermissions:'));
  assert.doesNotMatch(triggers, /\n {2}push:/, 'a pushed tag starts nothing: anyone with write access can push one');
  assert.match(triggers, /\n {2}workflow_run:\n {4}workflows: \[deploy\]\n {4}types: \[completed\]\n {4}branches:\n {6}- main\n/, 'main, through its deploy');
  assert.doesNotMatch(triggers.slice(0, triggers.indexOf('workflow_run:')), /branches:/, 'a main push alone starts no release');
  assert.match(RELEASE, /\n {2}version:\n {4}if: \(github\.event_name != 'workflow_dispatch' \|\| github\.triggering_actor == github\.repository_owner\) && \(github\.event_name != 'workflow_run' \|\| \(github\.event\.workflow_run\.conclusion == 'success' && github\.event\.workflow_run\.event == 'push'\)\)\n/);
  assert.match(RELEASE, /\n {6}commit: \$\{\{ steps\.reltag\.outputs\.commit \}\}\n/);
  assert.match(RELEASE, /echo "commit=\$\(git rev-parse HEAD\)" >> "\$GITHUB_OUTPUT"/);
  assert.match(RELEASE, /if \[ -z "\$TAG" \] && \[ "\$GITHUB_EVENT_NAME" = workflow_run \]; then/, 'a main release derives its number');
  assert.match(RELEASE, /\n {2}gate:\n {4}if: \(github\.event_name != 'workflow_dispatch' \|\| github\.triggering_actor == github\.repository_owner\) && \(github\.event_name != 'workflow_run'\)\n/);
  assert.match(RELEASE, /\n {2}build:\n {4}needs: \[version, gate\]\n {4}if: \$\{\{ !cancelled\(\) && needs\.version\.result == 'success' && needs\.version\.outputs\.client == 'true' && \(needs\.gate\.result == 'success' \|\| needs\.gate\.result == 'skipped'\) \}\}\n/);
  const checkoutRefs = [...RELEASE.matchAll(/- uses: actions\/checkout@v4\n {8}with:\n {10}ref: ([^\n]+)\n/g)].map((match) => match[1]);
  const checkouts = (RELEASE.match(/uses: actions\/checkout@v4/g) ?? []).length;
  assert.equal(checkoutRefs.length, checkouts, 'every checkout names its commit');
  assert.deepEqual(checkoutRefs, [
    '${{ github.event.workflow_run.head_sha || github.sha }}',
    '${{ needs.version.outputs.commit }}',
    '${{ needs.version.outputs.commit }}',
    '${{ needs.version.outputs.commit }}',
  ], 'the version job resolves the commit; the legs build it, the signing job signs it, and the publish tags it');
  assert.doesNotMatch(RELEASE, /\$GITHUB_SHA/, 'GITHUB_SHA names main\'s newest commit for a main release');
  assert.match(RELEASE, /\n {6}RELEASE_COMMIT: \$\{\{ needs\.version\.outputs\.commit \}\}\n/);
});
