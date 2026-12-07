# Testing

The suite is Node's own test runner over every `*.test.js` under `test/`, each file in its own process. It runs whole
before every deploy and release, split into shards that run at once; a pull request's check runs the part its change
can move. A test file says what it covers in its own titles and header comment; the suite counts itself. Players never
meet it directly: it is what keeps a change from reaching them broken.

## How the suite runs

- **The runner.** `tools/testShards.mjs` `runTests` runs every list of tests: the whole suite (`npm test`, shard
  `1/1`), a CI shard, or `test:changed`. It starts the longest files first by their recorded times, with
  `--test-concurrency` at the machine's core count. `tools/failSummary.mjs` reports beside the runner's own output and
  names each failing test's file, line and reason at the end of the log, and on GitHub as an annotation and a summary.
- **Shards.** `shardsOf` splits the files by recorded time, the longest first, each onto the lightest shard. Every file
  is in exactly one shard; a file with no recorded time weighs the median. `node tools/testShards.mjs 2/8` runs one
  shard, `--list` prints it, `--plan 8` shows the split. `--affected` narrows any of them to the files a pull request
  can move, and `--outputs 8` prints the plan a CI run reads.
- **Times.** Each CI shard records its files' wall times (`--record`, `tools/fileTimes.mjs`). After a green run
  `.github/workflows/test-times.yml` merges them (`tools/testTimes.mjs --merge`) and saves them in the Actions cache.
  The next run's `times` job finds the newest key, and the plan and every shard restore that one key, so all split alike.
  With none saved the committed `tools/testTimes.json` is used. `npm run test:times` retakes it by hand on a quiet
  machine. Stale times only balance shards worse; they never leave a file out.
- **CI's verify.** `.github/workflows/verify.yml` is the one check, as parallel jobs: lint and types, the suite in
  shards, the Elite Breach course sweep (`.github/workflows/eg-sweep.yml`), and the build. Its `plan` job says how
  many shards run and whether the sweep runs. Every job restores `node_modules` from a cache keyed by
  `package-lock.json`. Each shard keeps the code Node compiles in its run's temporary folder (`NODE_COMPILE_CACHE`),
  so a module one test file compiled is read, not compiled again, by the next. `check.yml` calls it on a pull request; its `check` job runs `always()` and fails unless verify
  passed, because a skipped required check would count as a pass. A pull request that conflicts with its base runs no
  workflow: merge the base in before the push meant to be verified.
- **A pull request's tests.** `check.yml` asks verify for `affected`. The plan reads what the pull request's test merge
  commit changes on its base and runs only the test files that change can move, the same choice as `test:changed`.
  They run in as many shards as their recorded time fills, at most eight, and none when the change moves no test file.
  The course sweep runs only when the change touches a file it imports or its workflows. A change to a file every test
  leans on runs everything. Main's verify, which gates every deploy and release, runs every test file and the sweep.
  So a test the choice misses turns main red, not its pull request (`test/tooling/prcheck.test.js`).
- **One verify a merge.** `deploy.yml` verifies main's head, then deploys the parts it moved to live's box and the
  site, and that is a merge's only verify (`test/tooling/oneverify.test.js`). A commit that moves the relay is swept
  with 500 seeds a band beside it. `release-desktop.yml` releases the commit once that run passed, when it moved the
  client. A release from a tag or a
  dispatch verifies its own commit.
- **The nightly sweep.** `eg-sweep.yml` sweeps main's head at 500 seeds a band every night. The seeds are fixed, so a
  commit that passed them passes again. A sweep of 500 seeds or more that passes marks its commit in the Actions cache,
  and the nightly skips a marked commit (`test/tooling/sweepmark.test.js`). A red sweep leaves no mark, so a red commit
  is swept again the next night. Every night it also runs each test file that samples a sweep, at every seed, marked
  or not (its `tests` job).
- **Where CI runs.** The jobs of `verify.yml`, `eg-sweep.yml` and `test-times.yml`, `check.yml`'s `check` and the
  patch-notes check run where the repository variable `CI_RUNNER` says: the CI box's four check runners (`dfo-ci`), or
  GitHub's own when it is unset. Every job that holds a secret or builds what ships runs where `DEPLOY_RUNNER` says: the
  box's six deploy runners (`dfo-deploy`), which run only main's jobs and never a pull request's code. Its secrets
  come from the `production` environment, and the release key from `release-signing`.
  `bible/09-Testing/CI-Box.md` says how the box is set up and how to move CI
  back to GitHub.
- **Sampled sweeps.** A long sweep over seeds, circles or laws takes its list through `sweepOver`
  (`test/sweepSample.mjs`), which names the whole list and a sample of it. A pull request's check and main's deploy
  take only the sample: `check.yml` and `deploy.yml` ask verify for `sample`, and the shards get `TEST_SWEEP=sample`.
  The nightly sweep, a release's gate and a contributor's machine take the whole list. A law pin never samples,
  because it hashes every hall it lays (`test/tooling/sweepsample.test.js`). So a sweep that fails only outside its
  sample turns the nightly red, not the deploy.
- **`npm run test:changed`** (`tools/testChanged.mjs`) runs the tests a change can move: files that changed, files that
  import a changed file at any depth, files whose text names it, files that read a changed file's folder whole (they
  quote its path, as `'tools/mutants'` or `'src'`), files that ask git for every tracked file (`git ls-files`), and the
  gates. Changes are taken against the merge base with `origin/main`, plus staged, unstaged and untracked files; a
  moved file counts as both its paths. A change to `package.json`, the lockfile, `tsconfig.json`, the selector or the
  shard runner runs everything. `--list` prints the choice.
- **`npm run gates`** runs the bible's gates: `test/bible/manifest.test.js`, `test/tooling/citeanchor.test.js`,
  `test/scenes/citedrift.test.js`, `test/tooling/mutantdrift.test.js`, `test/bible/audit18_bible_docs.test.js`,
  `test/tooling/plaintext.test.js`, `test/tooling/tamrielwide.test.js` and `test/tooling/commenttags.test.js`. They
  read the whole tree against its references (a cite, a mutant record) or a baseline, so any change runs them. A
  test that reads the tree only through a tool it imports belongs here: the selector looks for a folder read in the
  test's own text, not in the tool's.
- **Before a push** (FAST-SUITE): `npm run lint`, `npm run types`, the gates, and `npm run test:changed`. When that is
  most of the suite, run the change's own test files and leave the rest to CI. `npm run check` (lint, types, the suite
  and the build, in series) is for when CI cannot run. `npm run lint` keeps a content-keyed cache.
- **The pre-push hook.** `npm install` points git at `tools/githooks/` (`tools/gitHooks.mjs`). Its `pre-push` runs
  `tools/prePush.mjs`, which lints the files each pushed commit changes against main and checks the formatted ones
  with Prettier. It reads each file from the commit, so uncommitted edits, untracked files and line endings on disk
  do not count, and an error main already holds blocks nobody. A change to `eslint.config.js`, `.prettierrc.json` or
  ESLint's or Prettier's version checks every file, which takes a few minutes; a folder newly on
  `tools/formatted.json` has its files checked. A lint error or a file Prettier would change refuses the push, and the
  hook prints the `npx prettier --write` that fixes the format.
- **When the hook refuses.** Without `node_modules` it says to run `npm install`. It also refuses when
  `eslint.config.js`, `.prettierrc.json` or `tools/formatted.json` on disk differ from the pushed commit, because the
  checkers read those from disk: commit or stash them. The install leaves a checkout's own `core.hooksPath` alone,
  and sets nothing in GitHub Actions.
- **Mutants.** A record in `tools/mutants/*.json` names a source file, the exact text to replace (`old`), its
  replacement (`new`) and the tests that must kill it. `node tools/mutate.mjs <records>` judges them; `--jobs N` runs N
  at once, each in a workspace copy of the tree. A mutant is dead only when its tests pass unmutated and fail mutated.
  A record whose tests fail unmutated is no verdict, and the run fails. `test/tooling/mutantdrift.test.js` fails a
  record whose `old` text is no longer in its file.

## What a test must do

- **Have a unique file name.** The bible names a test by its file name alone (`test/bible/manifest.test.js`).
- **Run without game data, or skip by name.** Synthetic tests build their data in memory and always run. Real-data
  tests are gated on `ARENA2_PATH` (a `skipReal` reason) and pin observed counts, names, ids and checksums. CI has no
  ARENA2, so a real-data pin is a local gate only. When you change a law, grep the gated files for it too. Get the data
  with `sh tools/fetch-data.sh`, then `ARENA2_PATH=/home/claude/dfdata/arena2 npm test`. The script unpacks the zip
  only when its SHA-256 is the one it records (`test/tooling/fetchdata.test.js`).
- **Find Daggerfall Unity through `test/dfuRoot.mjs`.** Parity pins that regenerate a table from DFU's C# read
  `DFU_ROOT`: `DFU_PATH` first, then the sparse clone `tools/parity/prepare.sh` makes. With neither they skip. The
  clone is of the one DFU commit the script pins (`test/tooling/parityprepare.test.js`).
  `test/tooling/parityroot.test.js` fails a test that hardcodes the path.
- **Treat a skip as not a pass.** A pin that never runs proves nothing. Run gated pins where their data is.
- **Answer for Tamriel.** A world test pins a case past the Iliac Bay beside the Bay's, and a probe runs in another
  province, not only in Daggerfall (TAMRIEL-WIDE, the owner).
- **Measure coverage from both sides.** A pin that a set is covered must also say what happens outside the set, and
  its measure must be able to report a miss (`test/systems/effectcoverage.test.js`).
- **Test the mechanism, not its text.** A pin that greps for a mechanism does not test it: run it. A pin reads a whole
  function, never a fixed window of source lines.
- **Measure allocation through `test/allocChild.mjs`.** A suite that counts a frame's bytes spawns its child with
  `ALLOC_CHILD_ARGS` whole. `test/allocSettle.mjs` makes each `gc()` first finish V8's optimising queue, so the
  measure reads the optimised code the browser runs. `test/tooling/allocchild.test.js` holds the list to its purpose.

### Probes

A probe (`tools/*Probe.mjs`, many behind an `npm run` script) is run by hand, not by the suite: it needs a browser, a
real runtime or game data. It drives the real seam and the real markup, never markup of its own. A probe that cannot
reach its first check is as silent as one nobody ran, so a probe fails when a check has nothing to read.

- `npm run account` (`tools/accountProbe.mjs`) stands `server-account/` up in a real workerd with real migrations and
  drives the account lifecycle and a cloud-save round trip. It catches what an import cannot: a Worker that does not
  boot, or a binding that is not bound.
- `npm run shot [out.png]` (`tools/screenshot.mjs`) boots Vite and photographs a scene in Chromium. The scene query is
  `SHOT_QUERY`, not argv; `SHOT_TIMEOUT` raises the ready wait. SwiftShader runs heavy scenes at a few frames a second,
  so a time-based proof polls state.
- `npm run firsthour` (`tools/firstHourProbe.mjs`) plays one character through chargen, a dungeon, a fight, the road,
  a town, a shop and a bed, with a screenshot a stage (`SHOTS`). It needs game data and about twenty-five minutes. Run
  it when a host, a window or the boot path changes.

## Rules

- A pull request's check runs the tests its change can move. Main's verify runs every test file before every deploy
  and release, so a miss turns main red, never a player's build (the owner).
- `.github/workflows/intro-quality.yml` runs the intro's own test files before its probes, not the whole check in
  series (the owner).
- ARENA2 is freeware: fetch it with `tools/fetch-data.sh` before work that reads the game's files, and never report it
  missing (the owner).
- This page carries no table of test files and no suite total (`test/bible/manifest.test.js`).
- When an audit finds a defect, the fix includes the gate for its class (`bible/01-Overview/Hardening.md`).

## Code and tests

- `tools/testShards.mjs` - the runner and the shard split; `tools/testChanged.mjs` - the tests a change can move
- `tools/testTimes.mjs`, `tools/fileTimes.mjs` - recorded times; `tools/failSummary.mjs` - the failure summary
- `tools/mutate.mjs`, `tools/mutants/` - mutation records and their judge
- `test/dfuRoot.mjs`, `test/allocChild.mjs`, `test/allocSettle.mjs` - shared test helpers
- `test/workflowIf.mjs` - runs a workflow job's `if:` on a case, so a pin tries a deploy's gate rather than reading it.
  As on GitHub, an `if:` with no status function is skipped by a job skipped anywhere up its chain
  (`test/tooling/skipchain.test.js`)
- `test/tooling/flow1_ci.test.js` - every file in exactly one shard, the workflows' shard counts agree
- `test/tooling/fastsuite.test.js`, `test/tooling/citimes.test.js`, `test/tooling/cifast_failsummary.test.js` - the
  runner, the recorded times, the failure summary

## Open

- The real-data pins encode the English retail data by value. A German install fails them on its own data, and they
  read file names literally, so a mixed-case install fails them too.
- On a non-English install `src/systems/chargenSession.js` falls back to `CLASS_CAREERS` only for an empty class name,
  so an enciphered CLASS*.CFG name shows in the class list. No pin can catch it: the suite has no non-English data.
