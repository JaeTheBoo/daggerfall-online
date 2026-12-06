#!/bin/bash
# The deploy runners' job-started hook (ACTIONS_RUNNER_HOOK_JOB_STARTED): a job runs there only from main. A deploy
# runner keeps its files between jobs and later holds live's keys, so a workflow from another branch, a tag or a pull
# request must not run a single step on one. GitHub sets GITHUB_REF for the job, and a workflow cannot change it.
# A hook that exits non-zero fails the job before its first step.
set -u
if [ "${GITHUB_REF:-}" != refs/heads/main ]; then
  echo "::error::a deploy runner runs only main's workflows, not ${GITHUB_REF:-a job with no ref}"
  exit 1
fi
echo "a job from main: $GITHUB_REF"
