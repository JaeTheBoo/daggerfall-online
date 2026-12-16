// REL4 (2026-09-29, Mac: "How can we drastically improve the install
// experience? ... I really want to make it AAA grade"): THE RELEASE IS
// PUBLISHED WHOLE, ONCE, WITH NOTES A PLAYER CAN READ.
//
// What the releases looked like before this, read off GitHub:
//
//   - every release's notes stood two or three times over. Each of the
//     three OS legs created-or-updated the SAME release with
//     generate_release_notes on, so each appended its own copy - and
//     where two legs finished within a second of each other, one
//     append was lost to the other's write (app-v0.1.4582's Windows and
//     macOS files landed at 17:46:22 and :23, and the body has two
//     copies, not three). A race, visible in the text.
//   - the release went live the moment the FIRST leg attached its files.
//     app-v0.1.4605 was published at 19:46:32 and its Windows files,
//     latest.yml among them, arrived at 19:47:57: for eighty-five
//     seconds `releases/latest` was a release no Windows copy could
//     update from and no Windows player could download. A leg that died
//     after the gate would have left that state standing until the next
//     merge.
//   - the notes were pull-request titles ("REALM with AUDIT REALM2 and
//     account-wide Renown; main merged, voice chat reverted"), and the
//     player-facing notes written for nearly every merge reached no one.
//
// So the legs only BUILD now, and one publish job, which runs only when
// every leg passed, checks the set is complete (`check`), writes the
// notes once (`notes`), stages the release as a DRAFT with every file,
// and publishes it in one step - `latest` never names a release that is
// half there. The body is the patch notes the release brings, with
// GitHub's list of merged changes below them for the record; the
// desktop app's launcher shows the same body in its news (DA10).
//
// REL6 (2026-10-01, Mac: "Remove patch notes from the codebase and
// somehow refrain from patch notes filling up the codebase"): THE NOTES
// COME OFF THE PULL REQUEST. They were PATCH-NOTES-*.md files committed
// at the repository's root - 147 by #541, each read by one release and
// then kept in the tree for good. A pull request now carries its
// player-facing notes in its own description, under a `## Patch notes`
// heading (.github/pull_request_template.md), and `notes` reads that
// section off every pull request merged since the previous release. The
// published release is the archive; nothing is read from the working
// tree, and test/tooling/rel4_release.test.js fails any patch-notes file
// committed to it (PATCH_NOTES_PATH_RE).
//
// DA13 (2026-10-14, Mac: "B only: per-file channel"): THE GAME RIDES BESIDE THE INSTALLERS, A FILE AT A TIME. The
// installers carried the whole built site in one archive, and an update re-downloaded most of it (~130 MB of a 240 MB
// installer, measured off the published blockmaps). Every release now also carries the game as one pack of files each
// compressed on its own, and a manifest of where each stands (`pack`, app/lib/gameChannel.cjs), and every installer
// carries the index of the copy it bundles (`seed`) - so a copy fetches only the files that changed. Both name the shell
// they were built for (`shell`, a digest of the shell's sources at the commit): a release that changes the shell goes
// out by the installer. And the publish job measures the update a player of the release before takes (`delta`).
//
//   node scripts/desktopRelease.mjs alias <dir>           each download copied under its older names
//   node scripts/desktopRelease.mjs check <dir>           exit 1 naming any file missing
//   node scripts/desktopRelease.mjs notes <tag>           the release body, markdown, to stdout (gh api: GH_TOKEN)
//   node scripts/desktopRelease.mjs renotes <tag> <body>  a published release's body, its notes read again (REL7)
//   node scripts/desktopRelease.mjs latest <tag> [<cur>]  "true" when <tag> should be marked latest
//   node scripts/desktopRelease.mjs shell                 DA13: the shell's id at HEAD, to stdout
//   node scripts/desktopRelease.mjs fixed                 the id of the shell's fixed part at HEAD, to stdout
//   node scripts/desktopRelease.mjs codeseed <file>       the installer's code seed (VERSION, DAGGERFALL_ONLINE_FIXED)
//   node scripts/desktopRelease.mjs seed <dist> <file>    DA13: the bundled copy's index (VERSION, DAGGERFALL_ONLINE_SHELL)
//   node scripts/desktopRelease.mjs pack <dist> <dir>     DA13: the game's pack and manifest (VERSION, DAGGERFALL_ONLINE_UPDATE, DAGGERFALL_ONLINE_SHELL)
//   node scripts/desktopRelease.mjs delta <prev> <next> [<prev-tag>]  DA13: exit 1 on an update that is no longer per file
//   node scripts/desktopRelease.mjs stage                 the shell's files from the repo's tree, copied inside app/
//   node scripts/desktopRelease.mjs unstage               and taken out again after a local build
//   node scripts/desktopRelease.mjs sign <dir> <tag> <commit> <out>  the code pack and the signed statement
//                                                         (RELEASE_SIGNING_KEY, DAGGERFALL_ONLINE_SHELL, DAGGERFALL_ONLINE_FIXED)
//   node scripts/desktopRelease.mjs verify <dir> <tag> <commit>  exit 1 unless the statement in <dir> vouches for every
//                                                         file, and the code pack and key list check out
import {
  closeSync,
  copyFileSync,
  cpSync,
  existsSync,
  linkSync,
  mkdirSync,
  openSync,
  readdirSync,
  readFileSync,
  readSync,
  rmSync,
  statSync,
  writeFileSync,
  writeSync,
} from 'node:fs';
import { join, dirname, posix } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { isMain } from '../tools/lib/isMain.mjs';

const require = createRequire(import.meta.url);
const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');

/** The files the shell packs from the repo's own tree, staged inside app/ before electron-builder runs: its asarUnpack
 *  (the private server's runtime binary) holds every packed file to the app's own folder, and a file set read from
 *  `../` fails the build. Each lands where the shell reads it, so the archive's layout is unchanged. */
export const DESKTOP_STAGED = Object.freeze([
  Object.freeze({ from: 'src/ui/menu/menuPad.js', to: 'app/launcher/menuPad.js' }),
  Object.freeze({ from: 'src/assets/branding/daggerfall-online.png', to: 'app/launcher/daggerfall-online.png' }),
  Object.freeze({ from: 'dist', to: 'app/dist' }),
]);

/** Copy DESKTOP_STAGED into app/ under `root`, each place emptied first so nothing stale rides along. */
export function stageShell(root = ROOT) {
  unstageShell(root);
  for (const { from, to } of DESKTOP_STAGED) cpSync(join(root, from), join(root, to), { recursive: true });
}

/** Take the staged copies out of app/ again, so a local build leaves no second copy in the tree. */
export function unstageShell(root = ROOT) {
  for (const { to } of DESKTOP_STAGED) rmSync(join(root, to), { recursive: true, force: true });
}
const { DOWNLOAD_FILES, OLD_DOWNLOAD_FILES, RELEASES_URL } = require('../app/lib/downloads.cjs');
const { parseReleaseTag, MACOS_VERSION } = require('../app/lib/updateCheck.cjs');
const {
  GAME_CHANNEL,
  GAME_FILES,
  sha256,
  encodeFile,
  readManifest,
  readSeed,
  parseManifestFile,
  deltaOf,
} = require('../app/lib/gameChannel.cjs');
const {
  RELEASE_STATEMENT_FILE,
  STATEMENT_FORMAT,
  STATEMENT_KIND,
  signReleaseStatement,
  readReleaseStatement,
  trustedKeysOf,
} = require('../app/lib/releaseSignature.cjs');
const {
  CODE_PACK_RELEASE_FILE,
  KEY_LIST_RELEASE_FILE,
  codeSeedText,
  isCodePackFile,
  signCodePack,
  readCodePack,
  readKeyList,
} = require('../app/lib/codePack.cjs');

/** The key list the offline `backup` key signed (tools/signKeyList.mjs). While it is in the tree, every release carries
 *  it, so a copy that missed a key change still takes it. */
export const SIGNED_KEY_LIST = join(ROOT, 'tools/signedKeyList.json');

/** Each download and every older name it is still asked for by (app/lib/downloads.cjs OLD_DOWNLOAD_FILES) - [from, to]
 *  pairs, copied in the release's folder before the set is checked. */
export const ALIAS_COPIES = Object.freeze(
  OLD_DOWNLOAD_FILES.flatMap((names) =>
    Object.keys(DOWNLOAD_FILES).map((k) => Object.freeze([DOWNLOAD_FILES[k], names[k]])),
  ),
);

/** Every file a published release must carry: the four downloads, the
 *  three manifests electron-updater reads (one per OS), and the two
 *  blockmaps its differential download diffs against. The AppImage's
 *  blockmap is embedded in the AppImage; the portable exe has none. BR5:
 *  and the four downloads again under their names from before the rename
 *  (ALIAS_COPIES), which no manifest names - an updater reads the new. */
export const EXPECTED_RELEASE_FILES = Object.freeze([
  DOWNLOAD_FILES.winSetup,
  `${DOWNLOAD_FILES.winSetup}.blockmap`,
  DOWNLOAD_FILES.winPortable,
  DOWNLOAD_FILES.mac,
  `${DOWNLOAD_FILES.mac}.blockmap`,
  DOWNLOAD_FILES.linux,
  'latest.yml',
  'latest-mac.yml',
  'latest-linux.yml',
  ...ALIAS_COPIES.map(([, to]) => to),
  // DA13: the game a file at a time - the manifest every copy reads first, and the pack it fetches ranges of
  GAME_FILES.manifest,
  GAME_FILES.pack,
  // the shell's own scripts, signed, which a copy runs in place of its installed ones
  CODE_PACK_RELEASE_FILE,
  // the signed statement every copy checks the files above against before it uses one
  RELEASE_STATEMENT_FILE,
]);

/** The expected files a list of names does not have. */
export const missingReleaseFiles = (names) => {
  const have = new Set(names);
  return EXPECTED_RELEASE_FILES.filter((f) => !have.has(f));
};

/** Every file the signed statement must vouch for: each file the build legs make. The downloads' older names are
 *  copies the publish job makes after signing, which no updater reads, and the statement does not list itself. */
export const SIGNED_RELEASE_FILES = Object.freeze(
  EXPECTED_RELEASE_FILES.filter(
    (name) => name !== RELEASE_STATEMENT_FILE && !ALIAS_COPIES.some(([, aliasName]) => aliasName === name),
  ),
);

/** How much of a file is read at a time while it is hashed: installers run to hundreds of megabytes. */
const HASH_CHUNK_BYTES = 8 * 1024 * 1024;

/**
 * A file's size, its sha256 in hex and its sha512 in base64 (as latest.yml writes it), read a piece at a time.
 * @param {string} path
 * @returns {{ size: number, sha256: string, sha512: string }}
 */
export function fileDigestsOf(path) {
  const sha256Hash = createHash('sha256');
  const sha512Hash = createHash('sha512');
  const chunk = Buffer.alloc(HASH_CHUNK_BYTES);
  const descriptor = openSync(path, 'r');
  let size = 0;
  try {
    for (let bytesRead; (bytesRead = readSync(descriptor, chunk, 0, chunk.length, null)) > 0;) {
      const piece = chunk.subarray(0, bytesRead);
      sha256Hash.update(piece);
      sha512Hash.update(piece);
      size += bytesRead;
    }
  } finally {
    closeSync(descriptor);
  }
  return { size, sha256: sha256Hash.digest('hex'), sha512: sha512Hash.digest('base64') };
}

/** The plain files directly in `dir`, by name, sorted. @param {string} dir @returns {string[]} */
const plainFilesIn = (dir) =>
  readdirSync(dir)
    .filter((name) => statSync(join(dir, name)).isFile())
    .sort();

/**
 * The lowest macOS the shell's app opens on: app/package.json's `build.mac.minimumSystemVersion`, which
 * electron-builder also writes into the app's Info.plist, so the statement and the app never disagree.
 * @returns {unknown}
 */
const minimumMacOSOf = () =>
  JSON.parse(readFileSync(new URL('../app/package.json', import.meta.url), 'utf8')).build?.mac?.minimumSystemVersion;

/**
 * The statement a release's signing job signs: the release's tag and commit, the lowest macOS its app opens on, and
 * the size and digests of every file the build legs handed on. A set short of any signed file is refused: nothing half
 * there is vouched for.
 * @param {string} dir the folder holding the legs' files
 * @param {{ tag: string, commit: string, minimumMacOS?: unknown }} release `minimumMacOS` is app/package.json's unless given
 * @returns {{ format: number, kind: string, tag: string, version: string, commit: string, minimumMacOS: string,
 *   files: Array<{ name: string, size: number, sha256: string, sha512: string }> }}
 */
export function releaseStatementOf(dir, { tag, commit, minimumMacOS = minimumMacOSOf() }) {
  if (!parseReleaseTag(tag)) throw new Error(`not a release tag: ${tag}`);
  if (!/^[0-9a-f]{40}$/.test(commit ?? '')) throw new Error(`not a commit: ${commit}`);
  if (typeof minimumMacOS !== 'string' || !MACOS_VERSION.test(minimumMacOS)) {
    throw new Error(`not a macOS version: ${minimumMacOS} - set app/package.json build.mac.minimumSystemVersion`);
  }
  const names = plainFilesIn(dir).filter((name) => name !== RELEASE_STATEMENT_FILE);
  const missing = SIGNED_RELEASE_FILES.filter((name) => !names.includes(name));
  if (missing.length) throw new Error(`the release is missing ${missing.join(', ')} - nothing is signed`);
  return {
    format: STATEMENT_FORMAT,
    kind: STATEMENT_KIND,
    tag,
    version: tag.replace(/^app-v/, ''),
    commit,
    minimumMacOS,
    files: names.map((name) => ({ name, ...fileDigestsOf(join(dir, name)) })),
  };
}

/** The public keys the shell ships with, which the statement must be signed by. */
const shellKeyList = () => JSON.parse(readFileSync(join(ROOT, 'app/lib/releaseKeys.json'), 'utf8')).keys;

/**
 * What is wrong with the statement in a release's folder, or nothing: it must be signed by a key the shell trusts, be
 * about `tag`, list every signed file, and name exactly the bytes of each file it lists.
 * @param {string} dir the release's folder, the statement among its files
 * @param {string} tag
 * @param {ReadonlyArray<{ name: string, publicKey: string }>} [keyList] the shell's keys by default
 * @returns {string[]} each problem, said plainly
 */
export function statementProblems(dir, tag, keyList = shellKeyList()) {
  let statement;
  try {
    statement = readReleaseStatement(readFileSync(join(dir, RELEASE_STATEMENT_FILE)), {
      keys: trustedKeysOf(keyList),
      tag,
    });
  } catch (error) {
    return [`the statement does not check out: ${error.message}`];
  }
  const problems = SIGNED_RELEASE_FILES.filter((name) => !statement.files.has(name)).map(
    (name) => `the statement does not list ${name}`,
  );
  const present = new Set(plainFilesIn(dir));
  for (const file of statement.files.values()) {
    if (!present.has(file.name)) {
      problems.push(`${file.name} is listed but not in the release`);
      continue;
    }
    const actual = fileDigestsOf(join(dir, file.name));
    if (actual.size !== file.size || actual.sha256 !== file.sha256 || actual.sha512 !== file.sha512) {
      problems.push(`${file.name} is not the file the statement signs`);
    }
  }
  return problems;
}

/** A path that is a patch-notes file, or sits in a patch-notes folder -
 *  "PATCH-NOTES-X.md", "patch_notes.md", "PatchNotes/x.md" - the words
 *  standing on their own ("dispatch-notes.md", "patchNotesPanel.js" are
 *  not). None belongs in the tree (REL6): notes live on the pull request. */
export const PATCH_NOTES_PATH_RE = /(?:^|\/)(?:[^/]*[^/a-z])?patch(?:[^\w/]|_)*notes(?:[^/a-z][^/]*)?(?:\/|$)/i;

/** The most of one pull request's notes a release body carries. */
export const NOTES_MAX = 64 * 1024;

/** What a release says when no patch notes came with it. On GitHub the
 *  generated list of merged changes follows it; the launcher's news panel
 *  cuts the list (app/lib/launcherState.cjs playerNotes) and lists a
 *  release that says only this when it is marked NEW or UPDATE, or when
 *  no release says more. */
export const NO_NOTES_TEXT = 'Fixes and improvements.';

/** Whose descriptions become notes: the repository's own people. A
 *  description stays editable by its author after the merge, and the
 *  publish job prints it as the release - an outside contributor's
 *  notes are a maintainer's to carry. */
export const NOTES_AUTHORS = Object.freeze(['OWNER', 'MEMBER', 'COLLABORATOR']);

/**
 * The release body: each pull request's notes, whole and in the order
 * given, then nothing else - GitHub appends its generated list of merged
 * changes under whatever this returns. Notes are trimmed and separated by
 * a blank line; a release with none says so plainly.
 *
 * @param {Array<{ text: string }>} notes
 * @returns {string}
 */
export function composeReleaseNotes(notes) {
  const parts = (notes ?? []).map((n) => String(n?.text ?? '').trim()).filter(Boolean);
  return `${parts.length ? parts.join('\n\n') : NO_NOTES_TEXT}\n`;
}

/** GitHub's generated list of merged changes, which it appends under the
 *  notes when the release is staged. The launcher cuts its news at the
 *  same place (app/lib/launcherState.cjs GENERATED_RE): a player reads
 *  the notes, never the list. */
export const GENERATED_LIST_RE = /^(##\s*What['’]s Changed\b|\*\*Full Changelog\*\*|##\s*New Contributors\b)/m;

/**
 * REL7: a published release's body with its notes written again - `notes`
 * (composeReleaseNotes) above GitHub's generated list, which stays as it
 * was. A body with no list is replaced whole.
 *
 * @param {string|null|undefined} current
 * @param {string} notes
 * @returns {string}
 */
export function renotedBody(current, notes) {
  const text = String(current ?? '').replace(/\r\n/g, '\n');
  const cut = text.search(GENERATED_LIST_RE);
  return cut < 0 ? notes : `${notes}\n\n${text.slice(cut)}`;
}

/**
 * Should `tag` become the repository's latest release? Yes when nothing
 * is latest yet, and when it is at least the current latest by REL3's
 * numeric compare. A hand-cut re-release of an OLD build (the tag door,
 * a dispatch) must not take `latest` - every releases/latest/download
 * link on the site, and every updater, follows it. An unparseable tag
 * is never made latest.
 *
 * @param {string} tag
 * @param {string|null|undefined} currentLatest
 */
export function shouldMarkLatest(tag, currentLatest) {
  const mine = parseReleaseTag(tag);
  if (!mine) return false;
  const cur = parseReleaseTag(currentLatest);
  if (!cur) return true;
  for (let i = 0; i < 3; i++) {
    if (mine[i] !== cur[i]) return mine[i] > cur[i];
  }
  return true;
}

const git = (args) => execFileSync('git', args, { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 }).trim();

/** The release tag before `tag` in the history of `at` (HEAD, or REL7 the tag itself), or null. */
export function previousReleaseTag(tag, run = git, at = 'HEAD') {
  try {
    return run(['describe', '--tags', '--abbrev=0', '--match', 'app-v*', '--exclude', tag, at]) || null;
  } catch {
    return null;
  }
}

/**
 * The pull requests merged from `from` (the previous release's tag) to
 * `to` (HEAD, or REL7 the release's own tag), newest first, by number:
 * every commit on the first-parent line that is GitHub's "Merge pull
 * request #N" or a squash's "... (#N)", once. A commit pushed straight to
 * the branch names none.
 */
export function pullRequestsSince(from, run = git, to = 'HEAD') {
  if (!from) return [];
  const numbers = new Set();
  for (const subject of run(['log', '--first-parent', '--format=%s', `${from}..${to}`]).split('\n')) {
    const pr = pullRequestOfSubject(subject);
    if (pr !== null) numbers.add(pr);
  }
  return [...numbers];
}

/**
 * The pull request a first-parent commit merged, read off its subject: GitHub's "Merge pull request #N" or a squash's
 * "... (#N)". null for a commit pushed straight to the branch.
 * @param {string} subject
 * @returns {number | null}
 */
export function pullRequestOfSubject(subject) {
  const found = /^Merge pull request #(\d+)\b/.exec(subject) ?? /\(#(\d+)\)\s*$/.exec(subject);
  return found ? Number(found[1]) : null;
}

/** An ATX heading: its #s, then its text without any closing #s. */
const HEADING_RE = /^ {0,3}(#{1,6})(?:[ \t]+(.*?))?(?:[ \t]+#+)?[ \t]*$/;
/** A heading's text that opens patch notes: "Patch notes", then any title. */
const NOTES_HEADING_RE = /^patch[ \t-]?notes\b[ \t]*[:\-–—]?[ \t]*(.*)$/i;
/** A code fence's opening run of backticks or tildes. */
const FENCE_RE = /^ {0,3}(`{3,}|~{3,})/;
/** A thematic break - the rule a description's footer stands under. */
const BREAK_RE = /^ {0,3}([-*_])(?:[ \t]*\1){2,}[ \t]*$/;
/** A section that only says there is nothing to say. */
const NOTHING_RE = /^[*_]*(?:none|n\/a|nothing)[*_.]*(?:[ \t]*[-–—:,;(].*)?$/i;

/**
 * The patch notes a pull request's description carries, as the release
 * prints them: each section under a "Patch notes" heading (`## Patch
 * notes`, or `## Patch notes: <title>`), lifted so its heading is
 * `# Patch Notes: <title>` and its own sub-headings follow one level
 * below it - the shape the launcher's news reads (app/launcher). A
 * section runs to the next heading of its level or above, a thematic
 * break, or the line a description's "🤖 Generated with" footer opens.
 * HTML comments are not notes (the template's guidance is one), a
 * section with nothing in it but headings or a "None" is none, and a
 * heading inside a code fence is text. '' when there are no notes.
 *
 * @param {string|null|undefined} description
 * @returns {string}
 */
export function patchNotesOf(description) {
  return patchNoteSections(description)
    .map((section) => `# Patch Notes${section.title ? `: ${section.title}` : ''}\n\n${section.body}`)
    .join('\n\n');
}

/**
 * The patch notes sections of a description, as patchNotesOf reads them: each one's title (after "Patch notes:", or
 * '') and its text, its sub-headings lifted to follow one level below it.
 * @param {string|null|undefined} description
 * @returns {Array<{ title: string, body: string }>}
 */
export function patchNoteSections(description) {
  const lines = String(description ?? '')
    .replace(/\r\n?/g, '\n')
    .replace(/<!--[\s\S]*?(?:-->|$)/g, '')
    .split('\n');
  const sections = [];
  let section = null;
  let fence = null;
  const close = () => {
    if (section) sections.push(section);
    section = null;
  };
  for (const line of lines) {
    if (fence) {
      section?.lines.push(line);
      if (fence.test(line)) fence = null;
      continue;
    }
    const opens = FENCE_RE.exec(line);
    if (opens) {
      fence = new RegExp(`^ {0,3}${opens[1][0] === '`' ? '`' : '~'}{${opens[1].length},}[ \\t]*$`);
      section?.lines.push(line);
      continue;
    }
    const heading = HEADING_RE.exec(line);
    if (heading) {
      const level = heading[1].length,
        text = heading[2] ?? '';
      if (section && level <= section.level) close();
      if (section) {
        section.lines.push(`${'#'.repeat(Math.min(6, level - section.level + 1))} ${text}`);
        continue;
      }
      const notes = NOTES_HEADING_RE.exec(text);
      if (notes) section = { level, title: notes[1].trim(), lines: [] };
      continue;
    }
    if (section && (BREAK_RE.test(line) || /^\s*🤖/u.test(line))) {
      close();
      continue;
    }
    section?.lines.push(line);
  }
  close();
  const found = [];
  for (const s of sections) {
    const body = s.lines.join('\n').trim();
    if (!body.split('\n').some((l) => l.trim() && !HEADING_RE.test(l)) || NOTHING_RE.test(body)) continue;
    found.push({ title: s.title, body });
  }
  return found;
}

/** At most NOTES_MAX of a text, cut at a line. */
const capped = (text) => {
  if (text.length <= NOTES_MAX) return text;
  return text.slice(0, text.lastIndexOf('\n', NOTES_MAX) + 1 || NOTES_MAX);
};

/**
 * `gh api <path>`, parsed (it reads GH_TOKEN). null for a 404 - no such
 * pull request - and any other failure thrown: notes that could not be
 * read are never published as notes there were none of, because a
 * published release is never re-cut (AUDIT INSTALL L3-2) and a re-run of
 * the publish job reads them again.
 */
export function githubApi(path, exec = execFileSync) {
  try {
    return JSON.parse(
      exec('gh', ['api', path], { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024, stdio: ['ignore', 'pipe', 'pipe'] }),
    );
  } catch (e) {
    if (/HTTP 404/.test(String(e?.stderr ?? ''))) return null;
    throw e;
  }
}

/** The repository the pull requests are read from: the workflow's own, or the one the downloads name. */
const repository = () =>
  process.env.GITHUB_REPOSITORY || new URL(RELEASES_URL).pathname.split('/').slice(1, 3).join('/');

/**
 * The notes a release brings: for each pull request merged since `from`,
 * newest first, its patch notes (patchNotesOf), at most NOTES_MAX of them
 * - [{ pr, text }]. A pull request that is not merged, or that was opened
 * by anyone but NOTES_AUTHORS, brings none, and the job's log says why.
 * With no previous release there is nothing to read since, and the body
 * says "fixes and improvements" rather than every note ever written.
 */
export function pullRequestNotesSince(
  from,
  { run = git, api = githubApi, repo = repository(), log = console.error, to = 'HEAD' } = {},
) {
  const notes = [];
  for (const pr of pullRequestsSince(from, run, to)) {
    const got = api(`repos/${repo}/pulls/${pr}`);
    if (!notedPullRequest(pr, got, { repo, log })) continue;
    const text = capped(patchNotesOf(got.body));
    if (text) notes.push({ pr, text });
  }
  return notes;
}

/**
 * Whether a pull request's notes are published: it is merged, and one of NOTES_AUTHORS opened it. The log says why not.
 * @param {number} pr its number
 * @param {any} got the pull request as GitHub's API answers it, or null
 * @param {{ repo: string, log: (line: string) => void }} where the repository named in the log, and the log
 * @returns {boolean}
 */
export function notedPullRequest(pr, got, { repo, log }) {
  if (!got?.merged_at) {
    log(`#${pr} is no merged pull request in ${repo} - no notes from it`);
    return false;
  }
  if (!NOTES_AUTHORS.includes(got.author_association)) {
    log(
      `#${pr} was opened by ${got.user?.login ?? 'someone'} (${got.author_association}) - its notes are a maintainer's to carry`,
    );
    return false;
  }
  return true;
}

// ---- DA13: the game a file at a time ----------------------------------------

/**
 * What the shell is made of, as paths from the repository's root: app/ whole, and every file its build takes from
 * outside it (app/package.json's `build.icon`, each `build.files` set copied in from `../` - its filter's names - and
 * each file `staged` copies into app/ first), the game's own dist excepted: that is what the channel carries. Derived
 * from the build config and the stage, so a file the shell starts to pack from elsewhere is part of its id.
 */
export function shellInputs(
  pkg = JSON.parse(readFileSync(new URL('../app/package.json', import.meta.url), 'utf8')),
  staged = DESKTOP_STAGED,
) {
  const out = ['app'];
  const fromApp = (p) => join('app', p).split('\\').join('/');
  if (typeof pkg.build?.icon === 'string') out.push(fromApp(pkg.build.icon));
  for (const f of pkg.build?.files ?? []) {
    if (typeof f !== 'object' || !f.from?.startsWith('../') || f.from === '../dist') continue;
    for (const name of f.filter ?? []) out.push(fromApp(join(f.from, name)));
  }
  for (const { from } of staged) if (from !== 'dist' && !out.includes(from)) out.push(from);
  return out;
}

/**
 * The shell's id at `at`: the sha256 of each input's git object id there - app/'s tree and each outside file's blob.
 * The same commit gives the same id on every runner (git objects, not checked-out bytes: a Windows checkout's line
 * endings are not the commit's), and any change to the shell gives another - which sends that release out by the
 * installer (app/lib/gameChannel.cjs routeFor).
 */
export function shellId(run = git, at = 'HEAD', inputs = shellInputs()) {
  return sha256(Buffer.from(inputs.map((p) => `${p} ${run(['rev-parse', `${at}:${p}`])}\n`).join('')));
}

/** Did any of the shell's inputs change between two commits? (git diff --quiet: exit 1 is a difference.) */
export function shellChangedSince(from, run = execFileSync, to = 'HEAD', inputs = shellInputs()) {
  try {
    run('git', ['diff', '--quiet', from, to, '--', ...inputs], { stdio: 'ignore' });
    return false;
  } catch (e) {
    if (e?.status === 1) return true;
    throw e;
  }
}

/**
 * Every file of app/ at `at`, as git holds it: its path from app/ and its object id, in path order.
 * @param {(args: string[]) => string} run
 * @param {string} at
 * @returns {Array<{ path: string, object: string }>}
 */
export function appFilesAt(run = git, at = 'HEAD') {
  return run(['ls-tree', '-r', '-z', '--full-tree', at, '--', 'app'])
    .split('\0')
    .filter(Boolean)
    .map((entry) => {
      const [meta, filePath] = entry.split('\t');
      return { path: filePath.slice('app/'.length), object: meta.split(' ')[2] };
    })
    .sort((left, right) => (left.path < right.path ? -1 : left.path > right.path ? 1 : 0));
}

/**
 * The id of the shell's fixed part at `at`: the shell's inputs, as shellId reads them, less the files a code pack
 * carries (app/lib/codePack.cjs isCodePackFile). Only an installer changes the fixed part, so a release that keeps it
 * reaches every copy built with it by a code pack, and one that moves it goes out by the installer.
 * @param {(args: string[]) => string} run
 * @param {string} at
 * @param {string[]} inputs
 * @returns {string} 64 hex digits
 */
export function fixedId(run = git, at = 'HEAD', inputs = shellInputs()) {
  const lines = [];
  for (const input of inputs) {
    if (input !== 'app') {
      lines.push(`${input} ${run(['rev-parse', `${at}:${input}`])}\n`);
      continue;
    }
    for (const appFile of appFilesAt(run, at)) {
      if (!isCodePackFile(appFile.path)) lines.push(`app/${appFile.path} ${appFile.object}\n`);
    }
  }
  return sha256(Buffer.from(lines.join('')));
}

/**
 * A release's code pack, unsigned: the text of every file of app/ a pack carries, read from `root`'s checkout, which
 * must be the release's commit. Its version, commit, fixed part and whole shell are the release's.
 * @param {{ version: string, commit: string, fixed: string, shell: string }} release
 * @param {{ root?: string, run?: (args: string[]) => string }} [from]
 * @returns {{ version: string, commit: string, fixed: string, shell: string, files: Record<string, string> }}
 */
export function codePackOf({ version, commit, fixed, shell }, { root = ROOT, run = git } = {}) {
  const files = {};
  for (const appFile of appFilesAt(run, 'HEAD')) {
    if (isCodePackFile(appFile.path)) files[appFile.path] = readFileSync(join(root, 'app', appFile.path), 'utf8');
  }
  return { version, commit, fixed, shell, files };
}

/** A relative require in a script, its specifier captured: one that starts with `./` or `../`. */
const RELATIVE_REQUIRE = /\brequire\(\s*(['"])(\.{1,2}\/[^'"]+)\1\s*\)/g;

/**
 * The relative requires in a pack's files that the pack cannot answer from memory: not one of its files and not an
 * installed-only file (app/lib/memoryModules.cjs refuses those, so the pack would fail on every copy).
 * @param {Record<string, string>} files a pack's files by their path from app/
 * @param {readonly string[]} installedOnly
 * @returns {string[]} each as "<file> requires <specifier>"
 */
export function unansweredRequires(files, installedOnly) {
  const answered = new Set([...Object.keys(files), ...installedOnly]);
  const unanswered = [];
  for (const [filePath, source] of Object.entries(files)) {
    for (const [, , specifier] of source.matchAll(RELATIVE_REQUIRE)) {
      const target = posix.normalize(posix.join(posix.dirname(filePath), specifier));
      if (!answered.has(target)) unanswered.push(`${filePath} requires ${specifier}`);
    }
  }
  return unanswered;
}

/** Every file under `dir`, by its path from it ('/'-separated), in path order. */
export function gameFilesOf(dir) {
  const out = [];
  const walk = (rel) => {
    for (const name of readdirSync(join(dir, rel)).sort()) {
      const p = rel ? `${rel}/${name}` : name;
      if (statSync(join(dir, p)).isDirectory()) walk(p);
      else out.push(p);
    }
  };
  walk('');
  return out.sort();
}

/** The env a release step hands the game's two writers: its version, update number and shell id, held to their shapes. */
function releaseEnv({ update = false } = {}) {
  const version = process.env.VERSION ?? '';
  const shell = process.env.DAGGERFALL_ONLINE_SHELL ?? '';
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error(`VERSION must be <major>.<minor>.<patch> (${version})`);
  if (!/^[0-9a-f]{64}$/.test(shell))
    throw new Error('DAGGERFALL_ONLINE_SHELL must be the shell id (desktopRelease.mjs shell)');
  const u = process.env.DAGGERFALL_ONLINE_UPDATE ?? '';
  return { version, shell, update: update && /^\d+\.\d+\.\d+$/.test(u) ? u : null };
}

/** The fixed part's id a release step is handed (DAGGERFALL_ONLINE_FIXED), held to its shape. */
function fixedEnv() {
  const fixed = process.env.DAGGERFALL_ONLINE_FIXED ?? '';
  if (!/^[0-9a-f]{64}$/.test(fixed))
    throw new Error('DAGGERFALL_ONLINE_FIXED must be the fixed part id (desktopRelease.mjs fixed)');
  return fixed;
}

/**
 * The bundled copy's index - every file of `dir`, its size and sha256 - for an installer of `version` built for
 * `shell` (app/game-seed.json, read by app/lib/gameStore.cjs loadSeed).
 */
export function gameSeed(dir, { version, shell }) {
  const files = gameFilesOf(dir).map((p) => {
    const bytes = readFileSync(join(dir, p));
    return { path: p, size: bytes.length, sha256: sha256(bytes) };
  });
  return readSeed({ channel: GAME_CHANNEL, version, shell, files });
}

/**
 * The game's pack and manifest for `dir`, written into `outDir` (GAME_FILES): each file encoded on its own
 * (gameChannel.cjs encodeFile) and laid end to end in path order, its place recorded. Answers the manifest, held to
 * gameChannel.cjs readManifest - the law every copy reads it by.
 */
export function packGame(dir, outDir, { version, update = null, shell }) {
  mkdirSync(outDir, { recursive: true });
  const fd = openSync(join(outDir, GAME_FILES.pack), 'w');
  const files = [];
  let offset = 0;
  try {
    for (const p of gameFilesOf(dir)) {
      const bytes = readFileSync(join(dir, p));
      const { encoding, data } = encodeFile(p, bytes);
      writeSync(fd, data);
      files.push({ path: p, size: bytes.length, sha256: sha256(bytes), offset, length: data.length, encoding });
      offset += data.length;
    }
  } finally {
    closeSync(fd);
  }
  const manifest = readManifest(
    { channel: GAME_CHANNEL, version, update, shell, pack: { file: GAME_FILES.pack, size: offset }, files },
    { version },
  );
  writeFileSync(join(outDir, GAME_FILES.manifest), gzipSync(Buffer.from(JSON.stringify(manifest)), { level: 9 }));
  return manifest;
}

/** The most of the game one update the channel carries may re-download: past it, the update is no longer the files
 *  that changed (DA11's regression re-downloaded 53-56% of the installer). A release that truly replaces most of the
 *  game goes out by the installer - raise GAME_CHANNEL, a change to the shell. */
export const MAX_UPDATE_SHARE = 0.5;

/**
 * DA13's publish-step check: the update a player of `prev` takes to `next`, measured, and why it fails if it does -
 * the shell's id moved with no shell file changed (every update would be the installer's again), or the channel would
 * re-download more than MAX_UPDATE_SHARE of the game. The game rides the channel when the shell is the same, or when
 * only the shell's code changed (`fixedSame`): a code pack carries that. A release that moves the fixed part is the
 * installer's: measured, never failed.
 */
export function judgeDelta(prev, next, { shellChanged = null, fixedSame = null } = {}) {
  const d = deltaOf(prev, next);
  const sameShell = prev.shell === next.shell;
  const byChannel = sameShell || fixedSame === true;
  const problems = [];
  if (!sameShell && shellChanged === false)
    problems.push("the shell id moved with no shell file changed - every update would be the installer's");
  if (byChannel && d.share > MAX_UPDATE_SHARE)
    problems.push(
      `the update re-downloads ${(100 * d.share).toFixed(1)}% of the game (more than ${100 * MAX_UPDATE_SHARE}%) - it is no longer the files that changed`,
    );
  const route = sameShell
    ? ''
    : byChannel
      ? ' - the shell code changed: this release goes out as a code pack'
      : ' - the shell changed: this release goes out by the installer';
  const said = `v${prev.version} -> v${next.version}: ${d.files} files, ${(d.bytes / 1e6).toFixed(2)} MB of ${(d.total / 1e6).toFixed(1)} MB (${(100 * d.share).toFixed(2)}%)${route}`;
  return { ...d, sameShell, problems, said };
}

/**
 * What is wrong with the code pack and key list in a release's folder, or nothing: the pack must read with the shell's
 * keys and be the release's own version and commit, and a key list there must read with the shell's own keys.
 * @param {string} dir
 * @param {string} tag
 * @param {string} commit
 * @param {ReadonlyArray<{ name: string, publicKey: string, signsKeyLists?: boolean }>} [keyList]
 * @returns {string[]}
 */
export function codePackProblems(dir, tag, commit, keyList = shellKeyList()) {
  const problems = [];
  const keys = trustedKeysOf(keyList);
  try {
    const pack = readCodePack(readFileSync(join(dir, CODE_PACK_RELEASE_FILE)), { keys });
    if (`app-v${pack.version}` !== tag) problems.push(`the code pack is v${pack.version}, the release ${tag}`);
    if (pack.commit !== commit)
      problems.push(`the code pack was built from ${pack.commit}, the release from ${commit}`);
  } catch (error) {
    problems.push(`the code pack does not check out: ${error.message}`);
  }
  if (existsSync(join(dir, KEY_LIST_RELEASE_FILE))) {
    try {
      readKeyList(readFileSync(join(dir, KEY_LIST_RELEASE_FILE)), { installedKeys: keys });
    } catch (error) {
      problems.push(`the key list does not check out: ${error.message}`);
    }
  }
  return problems;
}

/**
 * Signs a release in `dir`: its code pack is built from this checkout and signed, the signed key list is added when
 * there is one, and the statement over every file is signed last. The statement, signed with the same key as the pack,
 * is read back with the shell's own keys, so a key the shell does not trust signs nothing. Writes the pack, the key list and the statement into `dir` and `outDir`.
 * @param {{ dir: string, outDir: string, tag: string, commit: string, fixed: string, shell: string, privateKey: string }} release
 * @param {{ root?: string, run?: (args: string[]) => string, keyListFile?: string, keyList?: ReadonlyArray<object> }} [from]
 */
export function signRelease({ dir, outDir, tag, commit, fixed, shell, privateKey }, from = {}) {
  const { keyListFile = SIGNED_KEY_LIST, keyList = shellKeyList() } = from;
  const keys = trustedKeysOf(keyList);
  const version = tag.replace(/^app-v/, '');
  const pack = signCodePack(codePackOf({ version, commit, fixed, shell }, from), privateKey);
  writeFileSync(join(dir, CODE_PACK_RELEASE_FILE), pack);
  const added = [CODE_PACK_RELEASE_FILE];
  if (existsSync(keyListFile)) {
    const listBytes = readFileSync(keyListFile);
    readKeyList(listBytes, { installedKeys: keys });
    writeFileSync(join(dir, KEY_LIST_RELEASE_FILE), listBytes);
    added.push(KEY_LIST_RELEASE_FILE);
  }
  const signed = signReleaseStatement(releaseStatementOf(dir, { tag, commit }), privateKey);
  readReleaseStatement(signed, { keys, tag });
  mkdirSync(outDir, { recursive: true });
  for (const name of added) copyFileSync(join(dir, name), join(outDir, name));
  writeFileSync(join(outDir, RELEASE_STATEMENT_FILE), signed);
  return [...added, RELEASE_STATEMENT_FILE];
}

function main(argv) {
  const [cmd, a, b] = argv;
  if (cmd === 'shell') {
    console.log(shellId());
    return 0;
  }
  if (cmd === 'fixed') {
    console.log(fixedId());
    return 0;
  }
  if (cmd === 'codeseed') {
    writeFileSync(a, codeSeedText({ version: releaseEnv().version, fixed: fixedEnv() }));
    console.log(`the installer's code seed written into ${a}`);
    return 0;
  }
  if (cmd === 'stage') {
    stageShell();
    console.log(`staged inside app/: ${DESKTOP_STAGED.map((s) => s.to).join(', ')}`);
    return 0;
  }
  if (cmd === 'unstage') {
    unstageShell();
    console.log('the staged copies taken out of app/');
    return 0;
  }
  if (cmd === 'seed') {
    writeFileSync(b, JSON.stringify(gameSeed(a, releaseEnv())));
    console.log(`the bundled game indexed into ${b}`);
    return 0;
  }
  if (cmd === 'pack') {
    const m = packGame(a, b, releaseEnv({ update: true }));
    console.log(`${m.files.length} files packed: ${(m.pack.size / 1e6).toFixed(1)} MB`);
    return 0;
  }
  if (cmd === 'delta') {
    const prevTag = argv[3] ?? null;
    const prev = parseManifestFile(readFileSync(a));
    const next = parseManifestFile(readFileSync(b));
    const shellMoved = Boolean(prevTag) && prev.shell !== next.shell;
    const j = judgeDelta(prev, next, {
      shellChanged: shellMoved ? shellChangedSince(prevTag) : null,
      fixedSame: shellMoved ? fixedId(git, prevTag) === fixedId() : null,
    });
    console.log(j.said);
    if (j.problems.length) {
      console.error(`the game's update has regressed - nothing is published: ${j.problems.join('; ')}`);
      return 1;
    }
    return 0;
  }
  if (cmd === 'alias') {
    const have = new Set(readdirSync(a));
    const absent = [...new Set(ALIAS_COPIES.filter(([from]) => !have.has(from)).map(([from]) => from))];
    if (absent.length) {
      console.error(`nothing to copy under its old name: ${absent.join(', ')} - nothing is published`);
      return 1;
    }
    // A hard link, not a copy: twelve installers' worth of copies ran the publish runner out of disk. The upload reads
    // the same bytes under each name.
    for (const [from, to] of ALIAS_COPIES) {
      rmSync(join(a, to), { force: true });
      try {
        linkSync(join(a, from), join(a, to));
      } catch {
        copyFileSync(join(a, from), join(a, to));
      }
    }
    console.log(`${ALIAS_COPIES.length} downloads linked under their older names`);
    return 0;
  }
  if (cmd === 'check') {
    const missing = missingReleaseFiles(readdirSync(a));
    if (missing.length) {
      console.error(`the release is missing ${missing.join(', ')} - nothing is published`);
      return 1;
    }
    console.log(`all ${EXPECTED_RELEASE_FILES.length} release files present`);
    return 0;
  }
  // The key comes from the environment alone, never an argument a process listing shows. What is signed is checked
  // against the shell's own keys before the job ends: a key the shell does not trust fails here, not on players.
  if (cmd === 'sign') {
    const [, dir, tag, commit, outDir] = argv;
    const privateKey = process.env.RELEASE_SIGNING_KEY;
    if (!privateKey) {
      console.error('RELEASE_SIGNING_KEY is not set - nothing is signed');
      return 1;
    }
    let written;
    try {
      const { shell } = releaseEnv();
      written = signRelease({ dir, outDir, tag, commit, fixed: fixedEnv(), shell, privateKey });
    } catch (error) {
      console.error(`the release could not be signed - nothing is published: ${error.message}`);
      return 1;
    }
    console.log(`${tag} signed: ${written.join(', ')} in ${outDir}`);
    return 0;
  }
  if (cmd === 'verify') {
    const commit = argv[3] ?? '';
    const problems = [...statementProblems(a, b), ...codePackProblems(a, b, commit)];
    if (problems.length) {
      console.error(`the release's signature does not hold - nothing is published: ${problems.join('; ')}`);
      return 1;
    }
    console.log(`${RELEASE_STATEMENT_FILE} vouches for every file of ${b}`);
    return 0;
  }
  if (cmd === 'notes') {
    let notes;
    try {
      notes = pullRequestNotesSince(previousReleaseTag(a));
    } catch (e) {
      console.error(
        `the notes could not be read - nothing is published: ${String(e?.stderr || e?.message || e).trim()}`,
      );
      return 1;
    }
    process.stdout.write(composeReleaseNotes(notes));
    return 0;
  }
  // REL7: the pull requests between the previous release and <tag> ITSELF,
  // whatever is checked out - release-notes.yml runs this from main, and a
  // release's own commit may predate this command.
  if (cmd === 'renotes') {
    let notes;
    try {
      try {
        git(['rev-parse', '--verify', '--quiet', `refs/tags/${a}^{commit}`]);
      } catch {
        throw new Error(`no tag ${a} in this checkout`);
      }
      notes = pullRequestNotesSince(previousReleaseTag(a, git, a), { to: a });
    } catch (e) {
      console.error(
        `the notes could not be read - the release is left as it is: ${String(e?.stderr || e?.message || e).trim()}`,
      );
      return 1;
    }
    process.stdout.write(renotedBody(readFileSync(b, 'utf8'), composeReleaseNotes(notes)));
    return 0;
  }
  if (cmd === 'latest') {
    console.log(String(shouldMarkLatest(a, b)));
    return 0;
  }
  console.error(
    'usage: desktopRelease.mjs alias <dir> | check <dir> | notes <tag> | renotes <tag> <body-file> | latest <tag> [<current>] | shell | fixed | codeseed <file> | seed <dist> <file> | pack <dist> <dir> | delta <prev> <next> [<prev-tag>] | sign <dir> <tag> <commit> <out-dir> | verify <dir> <tag> <commit>',
  );
  return 2;
}

if (isMain(import.meta.url)) process.exit(main(process.argv.slice(2)));
