# The CI box

One dedicated server runs nearly all of the repository's CI jobs. It is an OVH RISE-1 (6 cores, 12 threads, 32 GB) on
Ubuntu 24.04, in a different data centre from the game server. The scripts in `infra/ci/` set it up and are safe to
run again. Players never meet it: it checks changes before they ship. It also keeps the game server's backups, set up
by `infra/backup/backup-store.sh` (`Backups.md`).

## Runners

Every runner is a GitHub Actions runner for this repository, and each is its own user without sudo and its own
systemd service. There are two kinds, because a runner keeps its files between jobs: what one job leaves behind, the
next job on that runner meets.

- **Four check runners.** `runner1` to `runner4`, with the label `dfo-ci`, run pull requests' code. Each is pinned to
  3 of the 12 CPUs. `tools/testShards.mjs` sets `--test-concurrency` from the CPUs a process may use, so a shard keeps
  to its share. A runner may use twice its share of memory, about 14 GB. The box has an 8 GB swap file as GitHub's
  runners do: the build's bundler needs both at its peak.
- **Six deploy runners.** `deploy1` to `deploy6`, with the label `dfo-deploy`, take every job that holds a secret or
  builds what ships. They never take a pull request's code, so nothing a pull request leaves on a runner meets a
  secret. Each may use any CPU, and as much memory as a check runner: the site's build is the check runners' build.
- **Only main runs on a deploy runner.** Each deploy runner runs `infra/ci/deploy-job-started.sh` before every job, as
  its job-started hook. The hook fails any job whose `GITHUB_REF` is not `refs/heads/main`, before its first step. So
  a workflow pushed on another branch, a tag or a pull request cannot leave anything on a deploy runner. `ci-box.sh`
  installs the hook as root's file, so no job can change it.
- **Secrets live in the `production` environment.** Every secret is an environment secret, and GitHub gives the
  environment only to jobs that run on main. Every job that holds a secret names `environment: production`, but one.
  `release-desktop.yml`'s `sign` names `release-signing`, which also serves main alone and holds only
  `RELEASE_SIGNING_KEY`, so no deploy job can read the release key. A workflow pushed on another branch gets no
  secret, even on GitHub's own runners.
- **A run by hand is the owner's alone.** Every workflow with a job on a deploy runner that can be run by hand checks
  that the repository's owner started the run. One that only runs by hand checks it in every job. `deploy.yml`,
  `release-desktop.yml` and `release-notes.yml` also run on their own, so they check it only for a run by hand, in
  the jobs every other job waits on. A collaborator's run, or a collaborator's re-run of the owner's run, skips.
- **Why six.** A deploy job can hold a runner a long time: `deploy.yml`'s box job waits while live's box holds the
  relay for a siege or a breach's trial, and the site waits for the box. The job being waited for needs a runner too. So there are more deploy runners than jobs that can wait at once.
- **Out of memory.** A job that runs out of memory fails on its own. Its runner stays up, and a runner that exits comes
  back by itself.
- **Which jobs.** The jobs of `verify.yml`, `eg-sweep.yml` and `test-times.yml`, `check.yml`'s `check` and
  `ste-notes.yml`'s `ste` run on `${{ vars.CI_RUNNER || 'ubuntu-latest' }}`. `intro-quality.yml` runs on
  `${{ vars.CI_RUNNER || 'ubuntu-24.04' }}`, since Playwright has no Chromium for `ubuntu-latest`. Every other job
  runs on `${{ vars.DEPLOY_RUNNER || 'ubuntu-latest' }}`. The repository variables `CI_RUNNER=dfo-ci` and
  `DEPLOY_RUNNER=dfo-deploy` send them to the box. When the box is down, `gh variable delete CI_RUNNER` and
  `gh variable delete DEPLOY_RUNNER` send them back to GitHub at once.
- **The rule is tested.** `test/tooling/cirunners.test.js` fails when a job that holds a secret is on a check runner,
  or does not name its environment, or when any job but `sign` names `release-signing` or reads
  `RELEASE_SIGNING_KEY`. It also fails when a workflow that can run code from outside main
  has a job on a deploy runner. Only main, a run by hand, or `pull_request_target` running main's own code may reach
  a deploy runner. A pushed tag may not: anyone with write access can push one. It fails a job such a workflow
  starts for a run by hand without the owner's check, or without waiting on a job that checks it. The test runs the
  hook too.
- **Tools as GitHub's runners have them.** The box installs `gh` and Node 22 for every runner. Some jobs call them
  without installing them first: the desktop release's `version` and `publish`. The
  test fails when such a job is on the box and `ci-box.sh` does not install the tool.
- **What stays on GitHub.** The desktop release's Windows and macOS legs need those systems. Its Linux leg runs on a
  deploy runner.
- **What the intro's probes need.** `intro-quality.yml` plays the intro in Chromium and checks it with `ffmpeg`. A
  runner has no sudo, so `ci-box.sh` installs `ffmpeg` and the packages Playwright names for Chromium on Ubuntu 24.04.
  `cirunners.test.js` fails when that list differs from the one in the Playwright the repository locks: after a
  Playwright upgrade, copy the new list and run `ci-box.sh` again. Each runner downloads Chromium itself, once.
- **Each runner sees only its own processes.** Every runner's service has `ProtectProc=invisible`. Every user can read
  any process's command line in `/proc`, and a deploy hands `curl` the Cloudflare token on one. Without this, a pull
  request's code on a check runner could read that token from a deploy running beside it.
- **What a runner keeps.** A runner keeps its checkout between jobs, so a checkout fetches only the new commit. Runners
  update themselves. With four check runners, a verify run's eight shards go in two rounds, and two runs at once queue.
- **Its own `/tmp`.** Each runner's service has `PrivateTmp=yes`, so it sees its own `/tmp` and `/var/tmp`. Workflow
  steps, and the tests that run them, write fixed names such as `/tmp/insights.err`. With one shared `/tmp`, the
  first runner to write a name owns the file, and the box refuses the others' writes to it.

## Setting it up again

Copy the folder and run it as root. The registration token is needed only for a runner that is not registered yet.
The box's watch and upkeep (`Box-Watch.md`) come from `infra/ops/`.

```
scp -r infra/ci ubuntu@CI_BOX:
TOKEN=$(gh api -X POST repos/JaeTheBoo/dfo-online-source/actions/runners/registration-token -q .token)
ssh ubuntu@CI_BOX "sudo RUNNER_TOKEN=$TOKEN bash ci/ci-box.sh"
```

## Open

- Deploys to the beta game server are still made by hand. A deploy that waits for green CI needs the beta's branch
  green first.
