# The CI box

One dedicated server keeps the game server's backups and watches it. It is an OVH RISE-1 (6 cores, 12 threads, 32 GB)
on Ubuntu 24.04, in a different data centre from the game server. `infra/ci/ci-box.sh` sets up its base,
`infra/backup/backup-store.sh` its backup store (`Backups.md`), and `infra/ops/` its watch (`Box-Watch.md`). Each
script is safe to run again. Players never meet it.

## Where CI runs

- **On GitHub's own runners.** Every Actions job runs on `ubuntu-latest`, a fresh machine each time, so nothing one
  job leaves behind meets another. `intro-quality.yml` runs on `ubuntu-24.04`, since Playwright has no Chromium for
  `ubuntu-latest`, and installs Chromium with its system libraries. The desktop release builds one leg each on Linux,
  Windows and macOS.
- **No runner on the box.** A runner registered to the repository takes any job that names its label, a fork's pull
  request included. So the box keeps none: `ci-box.sh` stops and removes each runner service and user it finds.
- **Secrets live in the `production` environment.** Every secret is an environment secret, and GitHub gives the
  environment only to jobs that run on main. Every job that holds a secret names `environment: production`, but one.
  `release-desktop.yml`'s `sign` names `release-signing`, which also serves main alone and holds only
  `RELEASE_SIGNING_KEY`, so no deploy job can read the release key. A workflow pushed on another branch gets no
  secret. A workflow that holds a secret and runs by hand also checks that the repository's owner started it.
- **The rules are tested.** `test/tooling/cirunners.test.js` fails when a job runs anywhere but GitHub's runners, or
  a workflow names a self-hosted runner or a runner variable. It fails when a job that holds a secret does not name
  its environment, or when any job but `sign` names `release-signing` or reads `RELEASE_SIGNING_KEY`. It fails when
  a workflow that holds a secret lets anyone but the owner start it by hand, and when `ci-box.sh` keeps a runner.

## Setting it up again

Copy the folder and run it as root, then set up the backup store and the watch (`Backups.md`, `Box-Watch.md`).

```
scp -r infra/ci ubuntu@CI_BOX:
ssh ubuntu@CI_BOX "sudo bash ci/ci-box.sh"
```

## Open

- Deploys to the beta game server are still made by hand. A deploy that waits for green CI needs the beta's branch
  green first.
