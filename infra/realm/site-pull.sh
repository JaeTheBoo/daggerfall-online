#!/bin/bash
# Serves dfo-website's page on this realm, from a tree that meets the rules dfo-website's CI holds. Following a branch,
# a new commit also needs GitHub to show that each change since the installed one merged one pull request someone other
# than its author and committers approved on its final head, and CI passed on the newest commit. setup and at are root's
# own commands: they check the tree's rules, and the review and CI proof applies to every commit the box follows after
# them. A timer runs it as dfo-site, shut out of /srv/dfo and the realm's secrets.
#   sudo bash /srv/dfo/app/infra/realm/site-pull.sh setup <commit>    once per box: install, token, first release
#   sudo dfo-site-pull token                                           replaces the read-only token and tests it
#   sudo dfo-site-pull on [rehearsal] | off [--no-page] | hold | back | at <commit>    by hand; status for anyone
set -euo pipefail
SITE_REPOSITORY=JaeTheBoo/dfo-website
SITE_REMOTE=https://github.com/$SITE_REPOSITORY.git
SITE_API=https://api.github.com/repos/$SITE_REPOSITORY
SITE_BRANCHES=(main rehearsal)
SITE_CI_PATH=.github/workflows/ci.yml
# A copy of the verify job's node matrix in dfo-website's .github/workflows/ci.yml, as GitHub names each job.
SITE_CI_JOBS=('verify (22.18.0)' 'verify (24)')
SITE_USER=dfo-site
SITE_HOME=/var/lib/dfo-site
SITE_MIRROR=$SITE_HOME/mirror
SITE_CONFIG=/etc/dfo-site
SITE_ENV=$SITE_CONFIG/site.env
SITE_STATE=$SITE_CONFIG/pull
SITE_TOKEN=$SITE_CONFIG/token
SITE_COMMAND=/usr/local/sbin/dfo-site-pull
SITE_UNIT=dfo-site-pull
SITE_UNITS=/etc/systemd/system
# The deploy door's lock and unit (deploy-door.sh): a swap never runs beside a game deploy.
SITE_DEPLOY_LOCK=/run/dfo-deploy.lock
SITE_DEPLOY_UNIT=dfo-deploy
# A copy of META_POLICY in dfo-website's tools/lib/headers.ts. The page must carry it exactly, in its one meta tag.
SITE_META_POLICY="default-src 'none'; style-src 'self'; font-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'"
# Browsers ignore frame-ancestors in a meta tag, so only the header carries it.
SITE_POLICY="$SITE_META_POLICY; frame-ancestors 'none'"
# The caps of dfo-website's tools/checks/fixedRules.ts, so a release that passes its CI passes here.
SITE_MAX_FILE_BYTES=262144
SITE_MAX_FILES=64
SITE_MAX_TOTAL_BYTES=4194304
SITE_MAX_NAME=64
# The characters of SAFE_NAME in its tools/checks/assets.ts, and the file types of FILE_TYPES in its tools/lib/project.ts.
SITE_PATH_PATTERN='^[A-Za-z0-9._/-]+$'
SITE_NAME_PATTERN='^[A-Za-z0-9_][A-Za-z0-9._-]*$'
SITE_EXTENSIONS=(.css .svg .avif .webp .woff2 .txt)
# Each commit walked costs three GitHub calls, and a round has five minutes. A longer walk is refused.
SITE_MAX_STEPS=100
# Rounds run five minutes apart, so twelve misses in a row are an hour without an answer.
SITE_MAX_MISSES=12
# GitHub starts a push's CI within minutes. Past this, a commit with no run never gets one.
SITE_CI_WAIT_SECONDS=1800
# Room left free once a release is written, so a swap never fills the disk the realm's services write to.
SITE_FREE_MARGIN=67108864
SITE_REFUSED_TOKEN="the token was refused: expired or revoked?"
# Git asks this helper for the token, and the helper reads it from its file, so it never stands on a command line.
# Every fetch runs git's own object checks, so a malformed tree never reaches the mirror.
SITE_CREDENTIAL="!f() { test \"\$1\" = get || exit 0; echo username=x-access-token; echo \"password=\$(cat $SITE_TOKEN)\"; }; f"
SITE_GIT=(git -c fetch.fsckObjects=true -c credential.helper= -c "credential.helper=$SITE_CREDENTIAL")

site_say() { printf '%s\n' "$*"; }
site_fail() {
  printf '%s\n' "$*" >&2
  exit 1
}
site_is_commit() { [[ ${1:-} =~ ^[0-9a-f]{40}$ ]]; }

# The realm's names, which root writes from realm.sh, since dfo-site cannot read the checkout.
site_load() {
  [ -f "$SITE_ENV" ] || site_fail "no $SITE_ENV: run site-pull.sh setup first"
  # shellcheck source=/dev/null
  . "$SITE_ENV"
  [ -n "${REALM:-}" ] && [ -n "${REALM_SITE:-}" ] || site_fail "$SITE_ENV names no realm or no folder"
}

# Records live beside the mirror: installed and previous (commit, digest), proven, seen, misses, decision.
site_record() { cat "$SITE_HOME/$1" 2> /dev/null || true; }
site_write() {
  printf '%s\n' "$2" > "$SITE_HOME/$1.new"
  mv "$SITE_HOME/$1.new" "$SITE_HOME/$1"
}
# Root reads a record dfo-site wrote: never through a link or a pipe dfo-site could plant, one short line at most, and
# printable characters only, so nothing it holds can reach root's terminal as a control sequence.
site_record_as_root() {
  { dd if="$SITE_HOME/$1" iflag=nofollow,nonblock bs=512 count=1 status=none 2> /dev/null || true; } |
    sed -n 1p | tr -cd ' -~'
}
# Which decision file stands. A round writes a new file and moves it over the old, so a new decision has a new inode
# even when its words and second match the last one's. stat reads the name, never what a link points at.
site_decision_stamp() { stat -c '%i %y' "$SITE_HOME/decision" 2> /dev/null || true; }
site_decide() {
  site_say "$1"
  site_write decision "$(date -u +%Y-%m-%dT%H:%M:%SZ) $1"
}

# A miss (GitHub unanswered) and a not-yet (CI unfinished) both wait for the next round. SITE_MAX_MISSES of them in a
# row fail the unit, which raises the box's alert.
site_wait() {
  local count
  count=$(site_record misses)
  [[ $count =~ ^[0-9]+$ ]] || count=0
  count=$((count + 1))
  site_write misses "$count"
  site_decide "$1 ($count in a row)"
  if [ "$count" -ge "$SITE_MAX_MISSES" ]; then exit 1; fi
  exit 0
}
# A refusal or an error fails the unit at once; the old release stays.
site_stop() {
  site_write misses 0
  site_decide "$1"
  exit 1
}
site_refuse() { site_stop "refused $1: $2"; }

# One page of one GitHub call: its status into SITE_STATUS, its answer and headers into $SITE_WORK. The token reaches
# curl on its standard input.
site_call() {
  SITE_STATUS=$(printf 'header = "Authorization: Bearer %s"\n' "$(cat "$SITE_TOKEN")" |
    curl --config - --silent --show-error --max-time 30 --proto =https \
      --header 'Accept: application/vnd.github+json' --header 'X-GitHub-Api-Version: 2022-11-28' \
      --dump-header "$SITE_WORK/head" --output "$SITE_WORK/reply" --write-out '%{http_code}' \
      "$SITE_API${1:+/$1}") || SITE_STATUS=000
}
# A round's call about one commit, named third. A second page is refused, since the box would decide on half a list.
site_api() {
  local call=$1 type=$2 subject=$3
  [ -r "$SITE_TOKEN" ] || site_stop "no token: run dfo-site-pull token"
  site_call "$call"
  case "$SITE_STATUS" in
    200) ;;
    401) site_stop "$SITE_REFUSED_TOKEN" ;;
    000 | 429 | 5??) site_wait "missed: GitHub did not answer $call" ;;
    *)
      if grep -qiE '^x-ratelimit-remaining:[[:space:]]*0[[:space:]]*$' "$SITE_WORK/head"; then
        site_wait "missed: GitHub's rate limit is spent"
      fi
      site_stop "GitHub answered $SITE_STATUS to $call"
      ;;
  esac
  if grep -qiE '^link:.*rel="next"' "$SITE_WORK/head"; then
    site_refuse "$subject" "GitHub's answer to $call has a second page"
  fi
  jq -e --arg type "$type" 'type == $type' "$SITE_WORK/reply" > /dev/null 2>&1 ||
    site_stop "GitHub's answer to $call is not the $type it should be"
}

# The box's own copy of dfo-website. Its refs/dfo/installed and refs/dfo/previous keep the served release and the
# one before it through a rewrite of main, so back works with GitHub down.
site_mirror() {
  [ -d "$SITE_MIRROR/objects" ] || git -c init.defaultBranch=main init --quiet --bare "$SITE_MIRROR"
}

# Whether what git said is GitHub refusing its token.
site_git_said_refused() {
  [[ $1 == *'Authentication failed'* || $1 == *'returned error: 401'* || $1 == *'returned error: 403'* ]]
}
# Sorts what git said when a fetch from GitHub failed. A refused token stops the round. Objects git's checks refuse
# are refused: $2 is the commit refused, and $3 names what was fetched. Anything else returns, and the caller waits as
# for GitHub unanswered.
site_git_failed() {
  if site_git_said_refused "$1"; then site_stop "$SITE_REFUSED_TOKEN"; fi
  case "$1" in *'fsck error'*) site_refuse "$2" "git's checks refuse what $3 holds" ;; esac
}

# Fetches one branch into the mirror by its full ref, as the deploy door does. Returns 1 when GitHub did not answer
# and 2 when it has no such branch. ls-remote fetches no objects, so only its token can be refused.
site_fetch() {
  local branch=$1 said head
  if ! said=$(timeout 30 "${SITE_GIT[@]}" -C "$SITE_MIRROR" ls-remote "$SITE_REMOTE" "refs/heads/$branch" 2>&1); then
    if site_git_said_refused "$said"; then site_stop "$SITE_REFUSED_TOKEN"; fi
    return 1
  fi
  head=$(awk -v ref="refs/heads/$branch" '$2 == ref { print $1 }' <<< "$said")
  site_is_commit "$head" || return 2
  if [ "$head" = "$(git -C "$SITE_MIRROR" rev-parse --verify --quiet "refs/heads/$branch" || true)" ]; then return 0; fi
  if ! said=$(timeout 120 "${SITE_GIT[@]}" -C "$SITE_MIRROR" fetch --quiet --no-tags "$SITE_REMOTE" \
    "+refs/heads/$branch:refs/heads/$branch" 2>&1); then
    site_git_failed "$said" "$head" "dfo-website's $branch"
    return 1
  fi
}

# A commit named by hand must be on a branch the pull follows, or be the served release or the one before it.
site_reachable() {
  local ref
  for ref in "${SITE_BRANCHES[@]/#/refs/heads/}" refs/dfo/installed refs/dfo/previous; do
    if git -C "$SITE_MIRROR" merge-base --is-ancestor "$1" "$ref" 2> /dev/null; then return 0; fi
  done
  return 1
}
site_fetch_commit() {
  local wanted=$1 branch rc=0
  if ! site_reachable "$wanted"; then
    for branch in "${SITE_BRANCHES[@]}"; do site_fetch "$branch" || [ $? = 2 ] || rc=1; done
  fi
  if site_reachable "$wanted"; then return 0; fi
  if [ "$rc" = 1 ]; then site_wait "missed: GitHub did not answer, and the mirror holds no $wanted on a branch"; fi
  site_refuse "$wanted" "it is on no branch the pull follows, and is not the served release or the one before it"
}

# Every first-parent commit after the installed one up to the wanted one, oldest first, into SITE_WALK. A walk that
# never meets the installed commit means a force-push, a rewrite or a side branch moved on. git's list is read only
# once git has finished it, as the tree's is.
site_walk() {
  local wanted=$1 installed=$2 commit
  SITE_WALK=()
  git -C "$SITE_MIRROR" rev-list --first-parent --max-count=$((SITE_MAX_STEPS + 1)) "$wanted" > "$SITE_WORK/walk" ||
    site_stop "git could not walk the first parents of $wanted"
  while read -r commit; do
    if [ "$commit" = "$installed" ]; then return 0; fi
    SITE_WALK=("$commit" "${SITE_WALK[@]}")
  done < "$SITE_WORK/walk"
  site_refuse "$wanted" "its first parents do not reach the installed $installed within $SITE_MAX_STEPS commits"
}

# CI on the wanted commit: a run of ci.yml on the branch, with each verify job passed. Its path counts, not a check's
# name, since a workflow on any branch can post a check of the same name. A green run that lacks a job, which a
# changed ci.yml can do, is refused by the job's name.
site_ci() {
  local wanted=$1 branch=$2 runs ids id names verdict lacking= first
  names=$(jq -cn '$ARGS.positional' --args "${SITE_CI_JOBS[@]}")
  site_api "actions/runs?head_sha=$wanted&event=push&per_page=100" object "$wanted"
  runs=$(jq -c --arg path "$SITE_CI_PATH" --arg branch "$branch" --arg sha "$wanted" \
    '[.workflow_runs[]? | select(.path == $path and .head_branch == $branch and .head_sha == $sha)]' "$SITE_WORK/reply")
  ids=$(jq -r '.[] | select(.status == "completed" and .conclusion == "success") | .id' <<< "$runs")
  while read -r id; do
    [[ $id =~ ^[0-9]+$ ]] || continue
    site_api "actions/runs/$id/jobs?per_page=100" object "$wanted"
    verdict=$(jq -r --argjson names "$names" '[.jobs[]? | select(.status == "completed" and .conclusion == "success")
      | .name] as $passed | [.jobs[]? | .name] as $listed
      | if all($names[]; . as $name | any($passed[]; . == $name)) then "pass"
        else first(($names[] | select(. as $name | any($listed[]; . == $name) | not)), "failed")
        end' "$SITE_WORK/reply") || verdict=failed
    case "$verdict" in
      pass) return 0 ;;
      failed) ;;
      *) lacking=$verdict ;;
    esac
  done <<< "$ids"
  if jq -e 'any(.[]; .status != "completed")' <<< "$runs" > /dev/null; then site_wait "not yet: CI running"; fi
  if [ -n "$lacking" ]; then site_refuse "$wanted" "${SITE_CI_PATH##*/} passed without $lacking"; fi
  if jq -e 'length > 0' <<< "$runs" > /dev/null; then site_refuse "$wanted" "CI failed"; fi
  # GitHub may not have started the run yet. SITE_CI_WAIT_SECONDS after the box first saw the commit, it never will.
  first=$(site_record seen)
  if [ "${first%% *}" != "$wanted" ] || ! [[ ${first#* } =~ ^[0-9]+$ ]]; then
    first="$wanted $(date +%s)"
    site_write seen "$first"
  fi
  if [ $(($(date +%s) - ${first#* })) -ge "$SITE_CI_WAIT_SECONDS" ]; then
    site_refuse "$wanted" "CI did not run on it within $((SITE_CI_WAIT_SECONDS / 60)) minutes"
  fi
  site_wait "not yet: no CI run"
}

# A one-parent commit is a squash or a one-commit rebase: its content is checked against the head GitHub keeps.
site_fetch_pull() {
  local commit=$1 number=$2 head=$3 said kept
  if ! said=$(timeout 120 "${SITE_GIT[@]}" -C "$SITE_MIRROR" fetch --quiet --no-tags "$SITE_REMOTE" \
    "+refs/pull/$number/head:refs/pull/$number/head" 2>&1); then
    site_git_failed "$said" "$commit" "PR #$number's head"
    site_wait "missed: could not fetch PR #$number's head"
  fi
  kept=$(git -C "$SITE_MIRROR" rev-parse --verify --quiet "refs/pull/$number/head^{commit}" || true)
  [ "$kept" = "$head" ] || site_refuse "$commit" "refs/pull/$number/head is ${kept:-missing}, not the head GitHub names"
}

# Proves one first-parent commit: the merge of exactly one pull request into the branch, adding nothing to it, and
# approved on its final head before it merged, by a person who neither opened it nor committed to it.
site_prove() {
  local commit=$1 branch=$2 pull number head author merged parents merged_tree tree verdict
  site_api "commits/$commit/pulls?per_page=100" array "$commit"
  pull=$(jq -c --arg branch "$branch" --arg commit "$commit" \
    '[.[] | select(.merged_at != null and .base.ref == $branch and .merge_commit_sha == $commit)]' "$SITE_WORK/reply")
  case $(jq length <<< "$pull") in
    1) ;;
    0) site_refuse "$commit" "it came from no merged pull request into $branch" ;;
    *) site_refuse "$commit" "GitHub names it the merge of more than one pull request" ;;
  esac
  number=$(jq -r '.[0].number' <<< "$pull")
  head=$(jq -r '.[0].head.sha' <<< "$pull")
  author=$(jq -r '.[0].user.login // ""' <<< "$pull")
  merged=$(jq -r '.[0].merged_at' <<< "$pull")
  [[ $number =~ ^[1-9][0-9]{0,8}$ ]] || site_refuse "$commit" "GitHub names no pull request number"
  site_is_commit "$head" || site_refuse "$commit" "PR #$number's head is not a full commit id"
  [[ $merged =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$ ]] || site_refuse "$commit" "PR #$number has no merge time"
  [ -n "$author" ] || site_refuse "$commit" "PR #$number names no author"

  read -r -a parents < <(git -C "$SITE_MIRROR" rev-list --parents --max-count=1 "$commit")
  case ${#parents[@]} in
    3) [ "${parents[2]}" = "$head" ] || site_refuse "$commit" "it merges ${parents[2]}, not PR #$number's head $head" ;;
    2) site_fetch_pull "$commit" "$number" "$head" ;;
    *) site_refuse "$commit" "it has $((${#parents[@]} - 1)) parents" ;;
  esac
  merged_tree=$(git -C "$SITE_MIRROR" merge-tree --write-tree "${parents[1]}" "$head" 2> /dev/null) || merged_tree=
  tree=$(git -C "$SITE_MIRROR" rev-parse "$commit^{tree}")
  if [ "${merged_tree%%$'\n'*}" != "$tree" ]; then
    site_refuse "$commit" "its tree is not the clean merge of its first parent and PR #$number's head"
  fi

  site_api "pulls/$number/reviews?per_page=100" array "$commit"
  cp "$SITE_WORK/reply" "$SITE_WORK/reviews"
  site_api "pulls/$number/commits?per_page=100" array "$commit"
  verdict=$(jq -rn --slurpfile reviews "$SITE_WORK/reviews" --slurpfile commits "$SITE_WORK/reply" \
    --arg author "$author" --arg head "$head" --arg merged "$merged" '
    def login: (.login // "") | ascii_downcase;
    ($author | ascii_downcase) as $author
    | [$commits[0][] | (.author, .committer) | select(. != null) | login | select(. != "")] as $committers
    | [$reviews[0][] | select(.state == "APPROVED" or .state == "CHANGES_REQUESTED" or .state == "DISMISSED")]
    | (group_by(.user | login) | map(last)) as $latest
    | if any($latest[]; .state == "CHANGES_REQUESTED") then "changes"
      else
        [$latest[] | select(.state == "APPROVED") | select((.user | login) != "" and (.user | login) != $author)] as $others
        # The .user.type of a review tells a person ("User") from an app.
        | [$others[] | select(.user.type == "User")] as $people
        | [$people[] | select((.user | login) as $who | any($committers[]; . == $who) | not)] as $outside
        | [$outside[] | select(.commit_id == $head)] as $onhead
        | [$onhead[] | select(.submitted_at != null and .submitted_at <= $merged)] as $intime
        | if ($intime | length) > 0 then "pass \($intime[0].user.login)"
          elif ($onhead | length) > 0 then "late"
          elif ($outside | length) > 0 then "stale"
          elif ($people | length) > 0 then "committer"
          elif ($others | length) > 0 then "app"
          else "none" end
      end')
  case "$verdict" in
    pass\ *) printf '%s %s %s %s\n' "$commit" "$branch" "$number" "${verdict#pass }" >> "$SITE_HOME/proven" ;;
    changes) site_refuse "$commit" "PR #$number: a reviewer asked for changes" ;;
    late) site_refuse "$commit" "PR #$number: approved after it merged" ;;
    stale) site_refuse "$commit" "PR #$number: approval is not on the final head" ;;
    committer) site_refuse "$commit" "PR #$number: approved only by someone who committed to it" ;;
    app) site_refuse "$commit" "PR #$number: approved only by an account that is not a person" ;;
    *) site_refuse "$commit" "PR #$number: no approval by anyone but its author" ;;
  esac
}

# The review gate. The walk is local, so a rewrite is refused at once; GitHub's records are read once CI finished.
site_gate() {
  local wanted=$1 installed=$2 branch=$3 commit
  [ -n "$installed" ] || site_refuse "$wanted" "nothing is installed to prove it from: run dfo-site-pull at <commit> first"
  site_walk "$wanted" "$installed"
  site_ci "$wanted" "$branch"
  for commit in "${SITE_WALK[@]}"; do
    if grep -q "^$commit $branch " "$SITE_HOME/proven" 2> /dev/null; then continue; fi
    site_prove "$commit" "$branch"
  done
}

# The door holds this lock while it starts a game deploy, and the deploy then runs as its own unit. A round swaps only
# when it takes the lock and the unit is down. All network work comes before it, since the door waits on it. A lock
# that fails for another reason than a holder, or a state systemd should never name, stops the round with an alert.
site_lock() {
  local deploy rc=0
  [ -e "$SITE_DEPLOY_LOCK" ] || site_stop "no $SITE_DEPLOY_LOCK: the unit makes it before each round"
  exec 9< "$SITE_DEPLOY_LOCK"
  flock -n -E 3 9 || rc=$?
  case $rc in
    0) deploy=$(systemctl show -p ActiveState --value "$SITE_DEPLOY_UNIT" || true) ;;
    3) deploy=locked ;;
    *) site_stop "flock could not take $SITE_DEPLOY_LOCK (exit $rc), so the round stops" ;;
  esac
  case "$deploy" in
    inactive | failed) return 0 ;;
    locked | active | activating | deactivating | reloading | refreshing) ;;
    *) site_stop "systemd names $SITE_DEPLOY_UNIT's state as '$deploy', which the round does not know" ;;
  esac
  site_decide "a game deploy holds the box: the next round tries again"
  exit 0
}

# The tree's rules, as dfo-website's tools/checks/fixedRules.ts and tools/checks/assets.ts hold them: plain files in
# the page's one layout, safe names on every folder and file, its file types, no names that differ only by case, and
# the caps. A path is held to its characters first, so no list below can hold a line break. It leaves what the later
# steps take: $SITE_WORK/blobs, each file's blob and path under public/, and SITE_TOTAL, their bytes in all.
site_check_tree() {
  local wanted=$1 entry meta path mode type object size name ext part prefix collided twice count=0 total=0 page=0
  local -a parts
  if [ "$(git -C "$SITE_MIRROR" cat-file -t "$wanted:public" 2> /dev/null)" != tree ]; then site_refuse "$wanted" "public is not a folder"; fi
  # A listing git cut short would pass as a smaller tree, so it is read only once git has finished it.
  git -C "$SITE_MIRROR" ls-tree -r -l -z --full-tree "$wanted" -- public > "$SITE_WORK/tree" ||
    site_stop "git could not list the tree of $wanted"
  : > "$SITE_WORK/blobs"
  : > "$SITE_WORK/names"
  while IFS= read -r -d '' entry; do
    meta=${entry%%$'\t'*}
    path=${entry#*$'\t'}
    [[ $path =~ $SITE_PATH_PATTERN ]] || site_refuse "$wanted" "${path//[^A-Za-z0-9._\/-]/?}: a path holds letters, digits, . _ - and / only"
    read -r mode type object size <<< "$meta"
    [ "$mode $type" = "100644 blob" ] || site_refuse "$wanted" "$path is not a plain file: $mode $type"
    if [ "$path" = public/index.html ]; then
      page=1
    else
      [[ $path == public/site/*/* ]] ||
        site_refuse "$wanted" "$path is outside the layout: public/index.html, or a file in a folder under public/site"
      name=${path##*/}
      ext=
      if [[ $name == *.* ]]; then ext=.${name##*.}; fi
      case " ${SITE_EXTENSIONS[*]} " in *" $ext "*) ;; *) site_refuse "$wanted" "$path is not a file type the site serves" ;; esac
    fi
    IFS=/ read -r -a parts <<< "$path"
    prefix=
    for part in "${parts[@]}"; do
      prefix=${prefix:+$prefix/}$part
      printf '%s\n' "$prefix" >> "$SITE_WORK/names"
      if ! [[ $part =~ $SITE_NAME_PATTERN ]] || [ "${#part}" -gt "$SITE_MAX_NAME" ]; then
        site_refuse "$wanted" "$prefix: a name starts with neither . nor -, and is $SITE_MAX_NAME characters at most"
      fi
    done
    if [ "${#parts[@]}" -ge 3 ] && [ "${parts[2],,}" = release ]; then
      site_refuse "$wanted" "public/site/${parts[2]}: RELEASE is kept for the release file, in any letter case"
    fi
    [ "$size" -le "$SITE_MAX_FILE_BYTES" ] || site_refuse "$wanted" "$path is $size bytes, over $SITE_MAX_FILE_BYTES"
    count=$((count + 1))
    total=$((total + size))
    printf '%s %s\n' "$object" "${path#public/}" >> "$SITE_WORK/blobs"
  done < "$SITE_WORK/tree"
  [ "$count" -le "$SITE_MAX_FILES" ] || site_refuse "$wanted" "public holds $count files, over $SITE_MAX_FILES"
  [ "$total" -le "$SITE_MAX_TOTAL_BYTES" ] || site_refuse "$wanted" "public holds $total bytes, over $SITE_MAX_TOTAL_BYTES"
  [ "$page" = 1 ] || site_refuse "$wanted" "it has no public/index.html"
  # A file's path stands once among the names unless a malformed tree lists it twice, or as a folder too. Then the
  # page checked and the page served could differ.
  twice=$(sort "$SITE_WORK/names" | uniq -d |
    comm -12 <(cut -d' ' -f2 "$SITE_WORK/blobs" | sed 's|^|public/|' | sort) - | sed -n 1p)
  [ -z "$twice" ] || site_refuse "$wanted" "$twice stands twice in the tree, or as a file and a folder"
  collided=$(sort -u "$SITE_WORK/names" | tr 'A-Z' 'a-z' | sort | uniq -d | sed -n 1p)
  [ -z "$collided" ] || site_refuse "$wanted" "two names differ only by case: $collided"
  SITE_TOTAL=$total
}

# How often a text stands in a file, read as bytes: a mention in a comment counts.
site_count() { { grep -a -o -F "$@" || true; } | wc -l | tr -d ' '; }

# The page's bytes as dfo-website's tools/lib/project.ts reads them (plainText): strict UTF-8, no byte order mark,
# and no control character but tab, line feed and carriage return. A browser that decodes it otherwise would read
# another page than the one checked. Then its policy, in its one tag written exactly, and no other http-equiv: a
# refresh would send / elsewhere, and no policy stops that.
site_check_page() {
  local wanted=$1 page=$SITE_WORK/page tag
  tag="<meta http-equiv=\"Content-Security-Policy\" content=\"$SITE_META_POLICY\""
  git -C "$SITE_MIRROR" cat-file blob "$wanted:public/index.html" > "$page"
  if ! iconv -f UTF-8 -t UTF-8 "$page" > /dev/null 2>&1 || [ "$(head -c 3 "$page" | od -An -tx1 | tr -d ' \n')" = efbbbf ] ||
    [ "$(tr -cd '\000-\010\013\014\016-\037\177' < "$page" | wc -c)" != 0 ] || grep -aq $'\xc2[\x80-\x9f]' "$page"; then
    site_refuse "$wanted" "public/index.html must be UTF-8 with no byte order mark and no control characters but tab and line ends"
  fi
  if [ "$(site_count -e "$tag" "$page")" != 1 ] || [ "$(site_count -i -e content-security-policy "$page")" != 1 ] ||
    [ "$(site_count -i -e http-equiv "$page")" != 1 ]; then
    site_refuse "$wanted" "public/index.html must hold its policy tag once, exactly, and no other content-security-policy or http-equiv"
  fi
}

# A df that fails gives no number, which is refused as no room rather than stopping the round with nothing decided.
site_check_space() {
  local free need=$((2 * SITE_TOTAL + SITE_FREE_MARGIN))
  free=$(df --output=avail -B1 "$REALM_SITE" | tail -n 1 | tr -d ' ') || free=
  if ! [[ $free =~ ^[0-9]+$ ]] || [ "$free" -lt "$need" ]; then
    site_refuse "$1" "disk full: $need bytes needed under $REALM_SITE, ${free:-none} free"
  fi
}

# Writes each checked path's blob beside the served release, so every byte served is the blob's by construction.
# The sums list is dfo-website's build listing (its tools/lib/release.ts): the files' sums in the order of their paths.
# Its sha256 is the build digest anyone can check the served files against, left in SITE_DIGEST for the swap.
site_extract() {
  local wanted=$1 object path digest next=$REALM_SITE/next
  rm -rf "$next" "$REALM_SITE/old"
  mkdir -p "$next"
  while read -r object path; do
    mkdir -p "$(dirname "$next/$path")"
    git -C "$SITE_MIRROR" cat-file blob "$object" > "$next/$path"
  done < "$SITE_WORK/blobs"
  cut -d' ' -f2 "$SITE_WORK/blobs" | sort > "$SITE_WORK/sorted"
  (cd "$next" && xargs -d '\n' sha256sum -- < "$SITE_WORK/sorted") > "$SITE_WORK/sums"
  digest=$(sha256sum < "$SITE_WORK/sums" | cut -c1-64)
  mkdir -p "$next/site"
  printf '%s\n%s\n' "$wanted" "$digest" > "$next/site/RELEASE"
  SITE_DIGEST=$digest
}

# A round cut off between the two moves leaves no served/, so the next round installs again.
site_swap() {
  local wanted=$1 before
  [ ! -d "$REALM_SITE/served" ] || mv "$REALM_SITE/served" "$REALM_SITE/old"
  mv "$REALM_SITE/next" "$REALM_SITE/served"
  rm -rf "$REALM_SITE/old"
  before=$(site_record installed)
  if [ -n "$before" ] && [ "${before%% *}" != "$wanted" ]; then
    site_write previous "$before"
    git -C "$SITE_MIRROR" update-ref refs/dfo/previous "${before%% *}"
  fi
  site_write installed "$wanted $SITE_DIGEST"
  git -C "$SITE_MIRROR" update-ref refs/dfo/installed "$wanted"
  site_write misses 0
  site_decide "the $REALM site serves $wanted, digest $SITE_DIGEST"
}

# The release moves aside before it goes, so Caddy finds all of it or none. The mirror keeps its commit for back and at.
site_off() {
  site_lock
  if [ -d "$REALM_SITE/served" ]; then
    rm -rf "$REALM_SITE/old"
    mv "$REALM_SITE/served" "$REALM_SITE/old"
    rm -rf "$REALM_SITE/old"
  fi
  site_write misses 0
  site_decide "/ serves the game's page"
  exit 0
}

# One round, as dfo-site. The state is one line root writes: off, on, on rehearsal, or at <commit>.
site_run() {
  local state mode=off branch=main wanted= installed rc
  site_load
  export GIT_TERMINAL_PROMPT=0
  umask 022
  SITE_WORK=$SITE_HOME/work
  mkdir -p "$SITE_WORK"
  site_mirror
  state=$(cat "$SITE_STATE" 2> /dev/null || true)
  case "$state" in
    '' | off) mode=off ;;
    on) mode=on ;;
    'on rehearsal') mode=on branch=rehearsal ;;
    at\ *) mode=at wanted=${state#at } ;;
    *) site_stop "$SITE_STATE holds no state the pull knows" ;;
  esac
  if [ "$branch" = rehearsal ] && [ "$REALM" = live ]; then
    site_stop "live follows main only, but $SITE_STATE says on rehearsal"
  fi
  if [ "$mode" = at ]; then site_is_commit "$wanted" || site_stop "$SITE_STATE names no full commit id"; fi
  if [ "$mode" = off ]; then site_off; fi

  installed=$(site_record installed)
  installed=${installed%% *}
  if [ "$mode" = on ]; then
    rc=0
    site_fetch "$branch" || rc=$?
    if [ "$rc" = 1 ]; then site_wait "missed: GitHub did not answer for $branch"; fi
    if [ "$rc" = 2 ]; then site_wait "missed: dfo-website has no branch $branch"; fi
    wanted=$(git -C "$SITE_MIRROR" rev-parse --verify "refs/heads/$branch^{commit}")
  else
    site_fetch_commit "$wanted"
  fi
  if [ "$wanted" = "$installed" ] && [ -d "$REALM_SITE/served" ]; then
    site_write misses 0
    site_decide "the $REALM site serves $wanted already"
    exit 0
  fi
  # The installed commit was accepted once already, so only a new one meets the gate.
  if [ "$mode" = on ] && [ "$wanted" != "$installed" ]; then site_gate "$wanted" "$installed" "$branch"; fi
  site_lock
  site_check_tree "$wanted"
  site_check_page "$wanted"
  site_check_space "$wanted"
  site_extract "$wanted"
  site_swap "$wanted"
}

site_root() { [ "$(id -u)" = 0 ] || site_fail "run it as root: sudo dfo-site-pull ${1:-}"; }

# A hand command writes the state and starts one round at once. Once its words are checked, it waits out a round
# already running: that round acts on the old state, and hold and back read the records it leaves.
site_hand() {
  local said=$1 arg=${2:-} line result=0 record before
  site_root "$said"
  site_load
  case "$said" in
    on)
      arg=${arg:-main}
      case "$arg" in
        main) line=on ;;
        rehearsal) line='on rehearsal' ;;
        *) site_fail "on follows main or rehearsal, not $arg: nothing changed" ;;
      esac
      if [ "$arg" = rehearsal ] && [ "$REALM" = live ]; then site_fail "live follows main only: nothing changed"; fi
      ;;
    off)
      if [ "$arg" != --no-page ] && [ ! -f "${REALM_WWW:-}/index.html" ]; then
        site_fail "the game serves no page at / here, so off would leave / empty: run off --no-page to do it anyway"
      fi
      line=off
      ;;
    at)
      site_is_commit "$arg" || site_fail "at takes a commit's full id: nothing changed"
      line="at $arg"
      ;;
  esac
  while [ "$(systemctl show -p ActiveState --value "$SITE_UNIT" || true)" = activating ]; do sleep 2; done
  # off takes the release down but keeps its record, so hold reads the folder to know whether anything is served.
  if [ "$said" = hold ] && [ ! -d "$REALM_SITE/served" ]; then
    site_fail "the site serves nothing, so there is nothing to hold: nothing changed"
  fi
  if [ "$said" = hold ] || [ "$said" = back ]; then
    if [ "$said" = hold ]; then record=installed; else record=previous; fi
    arg=$(site_record_as_root "$record")
    arg=${arg%% *}
    site_is_commit "$arg" || site_fail "no $record release is recorded as a full commit id: nothing changed"
    line="at $arg"
  fi
  printf '%s\n' "$line" > "$SITE_STATE.new"
  chmod 644 "$SITE_STATE.new"
  mv "$SITE_STATE.new" "$SITE_STATE"
  if [ "$said" = on ]; then site_say "the $REALM site follows $arg"; fi
  # A round that dies or times out writes no decision, and the one left is an older round's.
  before=$(site_decision_stamp)
  systemctl start "$SITE_UNIT.service" || result=$?
  if [ "$said" = hold ]; then site_say "the $REALM site holds $arg"; fi
  if [ "$(site_decision_stamp)" = "$before" ]; then
    site_fail "the round wrote no decision: journalctl -u $SITE_UNIT says why"
  fi
  line=$(site_record_as_root decision)
  site_say "${line#* }"
  exit "$result"
}

site_release() { if [ -n "$1" ]; then printf '%s, digest %s' "${1%% *}" "${1#* }"; else printf 'nothing'; fi; }
site_status() {
  local misses
  site_load
  misses=$(site_record_as_root misses)
  site_say "the $REALM site's pull: $(cat "$SITE_STATE" 2> /dev/null || echo off)"
  # The installed record outlives off, so what is served is read from the folder.
  if [ -d "$REALM_SITE/served" ]; then
    site_say "serves: $(site_release "$(site_record_as_root installed)")"
  else
    site_say "serves: nothing"
  fi
  site_say "previous: $(site_release "$(site_record_as_root previous)")"
  site_say "last decision: $(site_record_as_root decision)"
  site_say "misses in a row: ${misses:-0}"
  site_say "the token expires: $(cat "$SITE_CONFIG/token-expires" 2> /dev/null || echo unknown)"
}

# Puts back the token stored before the one refused, or leaves none if there was none, so setup asks again.
site_token_refused() {
  if [ -f "$SITE_TOKEN.old" ]; then
    mv "$SITE_TOKEN.old" "$SITE_TOKEN"
    site_fail "$1: the old token is kept"
  fi
  rm -f "$SITE_TOKEN"
  site_fail "$1: no token is stored"
}
# Stores the token so only root and dfo-site read it, then proves it reads dfo-website through the API and, as
# dfo-site, through git. A token refused outright never takes the place of the one stored before it. A token GitHub
# gives no clear answer on stays stored.
site_token() {
  local token expires said
  site_root token
  site_load
  if [ -t 0 ]; then
    printf 'paste the token, then Enter: ' >&2
    IFS= read -r -s token || true
    printf '\n' >&2
  else
    IFS= read -r token || true
  fi
  token=${token%$'\r'}
  [[ $token =~ ^[A-Za-z0-9_]{20,255}$ ]] || site_fail "that is not a GitHub token: nothing changed"
  (umask 077 && printf '%s\n' "$token" > "$SITE_TOKEN.new")
  chown "root:$SITE_USER" "$SITE_TOKEN.new"
  chmod 0440 "$SITE_TOKEN.new"
  SITE_WORK=$(mktemp -d)
  trap 'rm -rf "$SITE_WORK" "$SITE_TOKEN.old"' EXIT
  rm -f "$SITE_TOKEN.old"
  if [ -f "$SITE_TOKEN" ]; then ln "$SITE_TOKEN" "$SITE_TOKEN.old"; fi
  mv "$SITE_TOKEN.new" "$SITE_TOKEN"
  site_call ""
  case "$SITE_STATUS" in
    200) ;;
    401) site_token_refused "GitHub refused the new token" ;;
    # GitHub answers 404 for a repository the token cannot see, such as with a token made for another repository.
    404) site_token_refused "GitHub cannot see dfo-website with the new token (404)" ;;
    *) site_fail "GitHub answered $SITE_STATUS: the token is stored but not proven" ;;
  esac
  [ "$(jq -r '.full_name // "" | ascii_downcase' "$SITE_WORK/reply")" = "${SITE_REPOSITORY,,}" ] ||
    site_token_refused "the new token reads another repository than $SITE_REPOSITORY"
  # The API took the token, so only git's own refusal undoes that. A git that cannot reach GitHub proves nothing.
  if ! said=$(sudo -u "$SITE_USER" -H timeout 30 "${SITE_GIT[@]}" ls-remote "$SITE_REMOTE" refs/heads/main 2>&1); then
    if site_git_said_refused "$said"; then site_token_refused "git refused the new token, read as $SITE_USER"; fi
    site_fail "git did not answer as $SITE_USER: the token is stored but not proven"
  fi
  expires=$(sed -n 's/^github-authentication-token-expiration:[[:space:]]*//Ip' "$SITE_WORK/head" | tr -cd ' -~')
  printf '%s\n' "${expires:-never}" > "$SITE_CONFIG/token-expires"
  site_say "the token reads dfo-website; it expires ${expires:-never}"
}

# The command, its units, its folders and the realm's names, written again from this checkout. install does it, and
# each game deploy does it again once install has run, so a change here ships with the deploy and a new realm's folder
# is there before its first round.
site_refresh() {
  local source said
  source=$(readlink -f "${BASH_SOURCE[0]}")
  mkdir -p "$SITE_HOME" "$REALM_SITE"
  chown "$SITE_USER:$SITE_USER" "$SITE_HOME" "$REALM_SITE"
  chmod 755 "$SITE_HOME" "$REALM_SITE"
  printf 'REALM=%s\nREALM_SITE=%s\nREALM_WWW=%s\n' "$REALM" "$REALM_SITE" "$REALM_WWW" > "$SITE_ENV.new"
  chmod 644 "$SITE_ENV.new"
  mv "$SITE_ENV.new" "$SITE_ENV"
  cp "$source" "$SITE_COMMAND.new"
  chown root:root "$SITE_COMMAND.new"
  chmod 755 "$SITE_COMMAND.new"
  mv "$SITE_COMMAND.new" "$SITE_COMMAND"
  # The round runs as dfo-site with the doors' accounts, the backup's settings and Caddy's keys out of its sight. The
  # + step runs as root, to make the door's lock again after a reboot empties /run.
  cat > "$SITE_UNITS/$SITE_UNIT.service" <<EOF
[Unit]
Description=Daggerfall Online website pull: dfo-website's page for the $REALM realm
Wants=network-online.target
After=network-online.target

[Service]
Type=oneshot
User=$SITE_USER
Group=$SITE_USER
ExecStartPre=+/usr/bin/touch $SITE_DEPLOY_LOCK
ExecStart=$SITE_COMMAND run
TimeoutStartSec=5min
UMask=0022
NoNewPrivileges=yes
PrivateTmp=yes
ProtectHome=yes
ProtectSystem=strict
ReadWritePaths=$SITE_HOME $REALM_SITE
InaccessiblePaths=-/srv/dfo -/etc/dfo-backup -/var/lib/dfodoor -/var/lib/dfodeploy -/var/lib/dfooperation -/var/lib/caddy
EOF
  cat > "$SITE_UNITS/$SITE_UNIT.timer" <<'EOF'
[Unit]
Description=Daggerfall Online website pull, every 5 minutes

[Timer]
OnCalendar=*:0/5
RandomizedDelaySec=30
Persistent=true

[Install]
WantedBy=timers.target
EOF
  systemctl daemon-reload
  # enable names each link it makes on stderr, so what it says is shown only when it fails.
  said=$(systemctl enable --now "$SITE_UNIT.timer" 2>&1) ||
    site_fail "systemctl could not enable $SITE_UNIT.timer: $said"
}

site_git_new_enough() { [[ $1 =~ ([0-9]+)\.([0-9]+) ]] && [ $((BASH_REMATCH[1] * 1000 + BASH_REMATCH[2])) -ge 2038 ]; }

# The pull's user must not reach the realm's secrets or the backup's settings, and must have what a round runs. It
# runs after realm.sh, which names the realm's folder.
site_self_check() {
  local version
  [ -n "${REALM_DIR:-}" ] || site_fail "realm.sh names no folder for the realm"
  [ -d "$REALM_DIR/secrets" ] || site_fail "no $REALM_DIR/secrets to check: set up the realm's stack first"
  # systemd shuts the rounds out of /srv/dfo, so this checks the secrets themselves. Entering the folder is all a read
  # of a file in it needs, so that is what is tried.
  if sudo -u "$SITE_USER" test -x "$REALM_DIR/secrets"; then
    site_fail "$SITE_USER can enter $REALM_DIR/secrets: set it back to mode 700"
  fi
  if [ -f /etc/dfo-backup/client.env ] && sudo -u "$SITE_USER" cat /etc/dfo-backup/client.env > /dev/null 2>&1; then
    site_fail "$SITE_USER can read /etc/dfo-backup/client.env"
  fi
  version=$(sudo -u "$SITE_USER" git --version 2> /dev/null) || version='no git'
  site_git_new_enough "$version" || site_fail "a round needs git 2.38 or later for merge-tree --write-tree; this box has $version"
  sudo -u "$SITE_USER" jq --version > /dev/null || site_fail "a round needs jq"
  sudo -u "$SITE_USER" curl --version > /dev/null || site_fail "a round needs curl"
  sudo -u "$SITE_USER" iconv --version > /dev/null || site_fail "a round needs iconv"
}

# install and refresh run from the checkout, which names the realm.
site_from_checkout() {
  site_root "$1"
  APP=/srv/dfo/app
  # shellcheck source=infra/realm/realm.sh
  . "$APP/infra/realm/realm.sh"
}

site_install() {
  site_from_checkout install
  echo "== the user"
  id "$SITE_USER" > /dev/null 2>&1 || useradd --system --home-dir "$SITE_HOME" --shell /usr/sbin/nologin "$SITE_USER"
  echo "== its settings"
  install -d -m 755 -o root -g root "$SITE_CONFIG"
  [ -f "$SITE_STATE" ] || printf 'off\n' > "$SITE_STATE"
  echo "== its folders, the command and its units"
  site_refresh
  echo "== what it may reach"
  site_self_check
  site_say "the website pull is installed and $(cat "$SITE_STATE")"
}

# The owner's first time on a box, in one command: install, the token unless one is stored, and with a commit the
# first release, as at serves it. Each step runs on its own, so its failure stops setup with its own message. Setup
# never turns the pull on.
site_setup() {
  local commit=${1:-}
  if [ -n "$commit" ]; then site_is_commit "$commit" || site_fail "setup takes a commit's full id: nothing changed"; fi
  (site_install)
  if [ -s "$SITE_TOKEN" ]; then
    site_say "a token is stored and kept: dfo-site-pull token replaces it"
  else
    (site_token)
  fi
  if [ -z "$commit" ]; then
    site_say "the website pull is installed and $(cat "$SITE_STATE"): setup <commit> serves a first release"
    exit 0
  fi
  (site_hand at "$commit")
  site_status
  site_say "next: run \"sudo dfo-site-pull on\" to follow main"
}

# Sourced by realm-page.sh for the policies, and by a test, the script only defines its names.
if [[ ${BASH_SOURCE[0]} != "$0" ]]; then return 0; fi
export LC_ALL=C
case "${1:-}" in
  install) site_install ;;
  setup) site_setup "${2:-}" ;;
  token) site_token ;;
  refresh)
    site_from_checkout refresh
    site_refresh
    ;;
  run) site_run ;;
  on | off | hold | back | at) site_hand "$@" ;;
  status) site_status ;;
  *)
    echo "usage: $0 setup [COMMIT]|install|token|refresh|run|on [rehearsal]|off [--no-page]|hold|back|at COMMIT|status" >&2
    exit 2
    ;;
esac
