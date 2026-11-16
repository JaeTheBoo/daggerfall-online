#!/usr/bin/env node
// The website as a repository of its own. This tool writes the tree a public repository holds: the site's files as
// they are here, the few parts of the game the site uses, and the files a repository needs to build and be hosted
// alone. After that the site's files are that repository's to change; the game's parts stay the game's.
//   node tools/siteRepo.mjs <folder>          write the whole tree into an empty folder (.git alone counts as empty)
//   node tools/siteRepo.mjs --game <folder>   in a checkout of that repository, write the game's parts again
import { readFileSync, writeFileSync, mkdirSync, readdirSync, existsSync, unlinkSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import { rollup } from 'rollup';
import { transformSync } from 'esbuild';
import { isMain } from './lib/isMain.mjs';
import { SITE_PAGES } from '../src/site/siteMap.js';
import { SITE_LOCALES, SITE_KEY_PREFIXES } from '../src/site/siteLocales.js';
import { parseStringTableCsv, formatStringTableCsv } from '../src/systems/textManager.js';
import { SITE_SKIN, SITE_KIT_ROLES } from '../scripts/siteSkin.mjs';
import { LOGO_FILES } from '../scripts/siteArtLogo.mjs';

export const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');

/** Where the files only the website's repository has are kept here, and the name each takes there. */
export const SITE_REPO_PARTS = '.github/website-copy';
// Here each has a name that starts no workflow, hides no file and joins no test run of this repository.
const PART_NAMES = Object.freeze({ gitignore: '.gitignore', 'verify.yml': '.github/workflows/verify.yml', 'site_repo_test.js': 'test/site_repo.test.js' });

/** The site's build scripts and its tests that stand without the game: copied as they are. */
export const SITE_REPO_SCRIPTS = Object.freeze(['scripts/siteHtml.mjs', 'scripts/siteArtCanvas.mjs', 'scripts/siteArtParts.mjs', 'scripts/siteArtScenes.mjs', 'scripts/siteArtChart.mjs', 'scripts/siteArtLogo.mjs']);
export const SITE_REPO_TESTS = Object.freeze(['test/site/site_art.test.js', 'test/site/site_pages.test.js', 'test/site/panel_page.test.js', 'test/siteDom.mjs']);

/** The skin module there: the strings as they stand here, and none of the game's code that makes them. */
export const SITE_SKIN_FILE = 'scripts/siteSkin.mjs';

/** The line that heads each part of the game the tree carries. */
export const GAME_PART_HEAD = "// From the game's source: only what the site uses. The game's tool writes this file; it is not edited here.\n";
/** The same line over a sheet of the game's, in a sheet's own comment. */
export const GAME_SHEET_HEAD = `/* ${GAME_PART_HEAD.slice(3, -1)} */\n`;

/** Calls that change nothing, so a constant made by one and never read is cut. */
const PURE_CALLS = Object.freeze(['Object.freeze', 'Object.keys', 'Object.values', 'Object.entries', 'Object.fromEntries', 'Object.assign', 'Array.from', 'Array.isArray', 'Number.isInteger', 'Number.isSafeInteger', 'Math.floor', 'Math.round', 'Date.UTC', 'Set', 'Map', 'String', 'Number']);

/**
 * A module's code with no comment left in it, laid out to be read. The game's notes on its own work stay in the
 * game: written tight, a module loses them all, and written out again it has its lines back.
 * @param {string} code
 */
export function plainCode(code) {
  const tight = transformSync(code, { format: 'esm', charset: 'utf8', minifyWhitespace: true }).code;
  return transformSync(tight, { format: 'esm', charset: 'utf8' }).code.replace(/\/\* @__PURE__ \*\/ /g, '');
}

// only what git holds: a file not added yet (a draft, a note, a key) is never published by accident
const tracked = (/** @type {string} */ root, /** @type {string[]} */ paths) =>
  execFileSync('git', ['ls-files', '--cached', '--', ...paths], { cwd: root, encoding: 'utf8' }).split('\n').filter(Boolean);

/** Every file under `dir` of `root`, by its path from `root`; none where the folder is not there. */
function filesUnder(root, dir) {
  if (!existsSync(join(root, dir))) return [];
  return readdirSync(join(root, dir), { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(root, join(entry.parentPath, entry.name)).split(sep).join('/'))
    .sort();
}

/** A path that stays where it says: no `..` takes it out of `src/`. @param {string} file */
const inPlace = (file) => !file.split('/').includes('..');
/** Whether a path of the tree is one of the game's parts: under `src/`, and neither the site's own nor a picture. */
export const isGamePart = (/** @type {string} */ file) => /^src\/(?!site\/|assets\/)[\w./-]+\.js$/.test(file) && inPlace(file);
/** Whether a path of the tree is one of the game's sheets: under `src/`, outside the site's own folder. */
export const isGameSheet = (/** @type {string} */ file) => /^src\/(?!site\/|assets\/)[\w./-]+\.css$/.test(file) && inPlace(file);

/**
 * The game's parts a public tree may carry: the bot's and the panel's, the wire's laws, the map, and the few helpers
 * the site reads. A page that reaches past them stops the tool, so nothing else of the game is published by an import.
 */
export const SITE_REPO_GAME_ROOTS = Object.freeze([
  'src/bot/',
  'src/panel/',
  'src/net/',
  'src/world/',
  'src/ui/menu/menuGlyphs.js',
  'src/systems/appStorage.js',
  'src/systems/localeCatalog.js',
  'src/systems/pageQuery.js',
  'src/systems/textManager.js',
]);
/** Never carried, whatever reaches it: the loot gate's numbers are not published (LOOT-GATE). */
const NEVER_CARRIED = Object.freeze(['src/systems/loot/']);
/** Whether a public tree may carry this part of the game. @param {string} file */
export const mayCarry = (file) =>
  inPlace(file) && !NEVER_CARRIED.some((root) => file.startsWith(root)) && SITE_REPO_GAME_ROOTS.some((root) => (root.endsWith('/') ? file.startsWith(root) : file === root));

/**
 * The game's sheets a tree's pages link (the bot's panel's), each whole under the line that says where it came from.
 * A page is a folder's `index.html` at the tree's root. @param {string} siteRoot @param {string} [root]
 * @returns {Map<string, string>}
 */
export function siteRepoGameSheets(siteRoot, root = ROOT) {
  const sheets = new Map();
  for (const entry of readdirSync(siteRoot, { withFileTypes: true })) {
    const page = join(siteRoot, entry.name, 'index.html');
    if (!entry.isDirectory() || !existsSync(page)) continue;
    for (const [, href] of readFileSync(page, 'utf8').matchAll(/<link rel="stylesheet" href="\.\.\/([^"]+\.css)"/g)) {
      if (!href.startsWith('src/') || href.startsWith('src/site/')) continue;
      if (!isGameSheet(href) || !mayCarry(href)) throw new Error(`site repo: ${entry.name}/index.html links ${href}, which is not a sheet of the game the site may carry`);
      sheets.set(href, GAME_SHEET_HEAD + readFileSync(join(root, href), 'utf8'));
    }
  }
  return new Map([...sheets].sort(([one], [two]) => (one < two ? -1 : 1)));
}

/** The files copied as they are: the pages, the site's modules, its build scripts, its logos, its tests, the licence. */
export function siteRepoCopies(root = ROOT) {
  return [
    ...SITE_PAGES.map((page) => `${page.dir}/index.html`),
    'account/push-sw.js',
    ...tracked(root, ['src/site']),
    ...SITE_REPO_SCRIPTS,
    ...Object.values(LOGO_FILES),
    ...SITE_REPO_TESTS,
    'LICENSE',
  ].sort();
}

/**
 * The parts of the game a site tree uses, each cut to what that tree reads from it and written without its comments.
 * The tree's pages, build scripts and tests say what is read; the game's modules are taken from `root`, whatever
 * the tree holds in their place. A part keeps its own path, so the site's files import it as they do here.
 * @param {string} siteRoot the tree whose files are read @param {string} [root] the game's tree
 * @returns {Promise<Map<string, string>>}
 */
export async function siteRepoGameParts(siteRoot, root = ROOT) {
  const input = [...filesUnder(siteRoot, 'src/site/pages'), ...filesUnder(siteRoot, 'scripts'), ...filesUnder(siteRoot, 'test')]
    .filter((file) => /\.m?js$/.test(file) && file !== SITE_SKIN_FILE)
    .map((file) => join(siteRoot, file));
  const fromGame = {
    name: 'from-game',
    resolveId(/** @type {string} */ source, /** @type {string|undefined} */ importer) {
      if (!importer || !source.startsWith('.')) return null;
      const asked = relative(siteRoot, resolve(dirname(importer), source)).split(sep).join('/');
      return isGamePart(asked) ? join(root, asked) : null;
    },
  };
  const bundle = await rollup({
    input,
    plugins: [fromGame],
    external: (id) => id.startsWith('node:') || id.endsWith(SITE_SKIN_FILE) || !/^[./]/.test(id),
    treeshake: { preset: 'smallest', moduleSideEffects: false, manualPureFunctions: [...PURE_CALLS] },
    onwarn: () => {},
  });
  const { output } = await bundle.generate({ format: 'es', preserveModules: true });
  await bundle.close();
  const parts = new Map();
  for (const chunk of output) {
    if (chunk.type !== 'chunk' || !chunk.facadeModuleId) throw new Error(`site repo: ${chunk.fileName} is not a module of the tree`);
    const inSite = relative(siteRoot, chunk.facadeModuleId).split(sep).join('/');
    const inGame = relative(root, chunk.facadeModuleId).split(sep).join('/');
    if (!isGamePart(inGame)) {
      // a file of the site's own tree; where the two trees are one, the site's files are the ones the tool copies
      if (inSite.startsWith('..') || isGamePart(inSite)) throw new Error(`site repo: the site reaches ${inGame}, which is neither its own nor a part of the game it may carry`);
      continue;
    }
    if (!mayCarry(inGame)) throw new Error(`site repo: the site reaches ${inGame}, which is not among the parts it may carry (SITE_REPO_GAME_ROOTS)`);
    parts.set(inGame, GAME_PART_HEAD + plainCode(chunk.code));
  }
  return new Map([...parts].sort(([one], [two]) => (one < two ? -1 : 1)));
}

/** The skin module the tree carries. Its mark of a build is the host's or the workflow's word for the commit. */
export function siteRepoSkin(skin = SITE_SKIN, roles = SITE_KIT_ROLES) {
  return [
    "// The site's skin: the game's own tokens, kit, ground, marks, face and fonts, each a finished string.",
    "// The game's tool writes this file; it is not edited here.",
    '',
    "/** The kit's roles on the site's own selectors. */",
    `export const SITE_KIT_ROLES = Object.freeze(${JSON.stringify(roles)});`,
    '',
    '/** Each part of the skin, as the text a page carries. */',
    `export const SITE_SKIN = Object.freeze(${JSON.stringify(skin, null, 2)});`,
    '',
    '/** The commit a build was made from, as the foot shows it. */',
    "export const siteBuildSha = () => String(process.env.VERCEL_GIT_COMMIT_SHA ?? process.env.GITHUB_SHA ?? '').slice(0, 12);",
    '',
  ].join('\n');
}

const rowsOf = (/** @type {string} */ csvText) => parseStringTableCsv(String(csvText ?? '').replace(/^﻿/, ''));
const siteKey = (/** @type {string} */ key) => SITE_KEY_PREFIXES.some((prefix) => key.startsWith(prefix));

/** A language's table cut to the keys the site reads, in the game's own format. @param {string} csvText */
export function siteRepoLocale(csvText) {
  return formatStringTableCsv(rowsOf(csvText).filter(([key]) => siteKey(key)));
}

/** The keys the game's parts say themselves: their sentences, and each language's rows for them, are the game's. */
export function gameSaidKeys(parts) {
  const keys = new Set();
  for (const code of parts.values()) for (const [, , key] of code.matchAll(/\bt\(\s*(['"])([^'"]+)\1/g)) keys.add(key);
  return keys;
}

/**
 * A language's table in the website's repository with the game's rows as they stand here: the rows for what the
 * game's parts say, and for every key that is not the site's own to name. The other rows are left as they are there.
 * @param {string} theirs the table there @param {string} ours the game's table @param {Set<string>} said
 */
export function siteRepoLocaleRefreshed(theirs, ours, said) {
  const games = (/** @type {string} */ key) => said.has(key) || !key.startsWith('site.');
  const kept = rowsOf(theirs).filter(([key]) => siteKey(key) && !games(key));
  const fresh = rowsOf(ours).filter(([key]) => siteKey(key) && games(key));
  return formatStringTableCsv([...kept, ...fresh].sort(([one], [two]) => (one < two ? -1 : one > two ? 1 : 0)));
}

/** The files only the website's repository has, by the name each takes there. */
export function siteRepoOwnParts(root = ROOT) {
  const out = new Map();
  for (const file of filesUnder(root, SITE_REPO_PARTS)) {
    const name = file.slice(SITE_REPO_PARTS.length + 1);
    out.set(PART_NAMES[name] ?? name, readFileSync(join(root, file)));
  }
  return out;
}

const put = (/** @type {string} */ folder, /** @type {string} */ file, /** @type {string|Buffer} */ bytes) => {
  mkdirSync(dirname(join(folder, file)), { recursive: true });
  writeFileSync(join(folder, file), bytes);
};

/**
 * In a tree of the website's repository, write the game's parts again: each part the tree's own files read, each sheet
 * its pages link, the skin, and the game's rows of each language. A part nothing reads any more is taken out.
 * Nothing else is touched.
 * @param {string} folder @param {string} [root] @returns {Promise<string[]>} the files written or taken out
 */
export async function refreshSiteRepo(folder, root = ROOT) {
  const parts = new Map([...(await siteRepoGameParts(folder, root)), ...siteRepoGameSheets(folder, root)]);
  const touched = [];
  for (const file of filesUnder(folder, 'src').filter((name) => isGamePart(name) || isGameSheet(name))) {
    if (parts.has(file)) continue;
    const head = isGameSheet(file) ? GAME_SHEET_HEAD : GAME_PART_HEAD;
    if (!readFileSync(join(folder, file), 'utf8').startsWith(head)) throw new Error(`site repo: ${file} stands where a part of the game would, and is not one`);
    unlinkSync(join(folder, file));
    touched.push(file);
  }
  for (const [file, code] of parts) put(folder, file, code);
  put(folder, SITE_SKIN_FILE, siteRepoSkin());
  const said = gameSaidKeys(parts);
  for (const code of SITE_LOCALES) {
    const file = `locales/${code}/Port_Strings.csv`;
    const theirs = existsSync(join(folder, file)) ? readFileSync(join(folder, file), 'utf8') : '';
    put(folder, file, siteRepoLocaleRefreshed(theirs, readFileSync(join(root, file), 'utf8'), said));
    touched.push(file);
  }
  return [...touched, ...parts.keys(), SITE_SKIN_FILE].sort();
}

/**
 * Write the whole tree into `folder`, which holds nothing yet but, at most, its own .git: the site's files as they
 * are here, each language's site rows, the repository's own files, then the game's parts.
 * @param {string} folder @param {string} [root] @returns {Promise<string[]>} every file of the tree
 */
export async function writeSiteRepo(folder, root = ROOT) {
  const there = existsSync(folder) ? readdirSync(folder).filter((name) => name !== '.git') : [];
  if (there.length) throw new Error(`site repo: ${folder} is not empty (${there.slice(0, 3).join(', ')})`);
  for (const file of siteRepoCopies(root)) put(folder, file, readFileSync(join(root, file)));
  for (const code of SITE_LOCALES) put(folder, `locales/${code}/Port_Strings.csv`, siteRepoLocale(readFileSync(join(root, `locales/${code}/Port_Strings.csv`), 'utf8')));
  for (const [file, bytes] of siteRepoOwnParts(root)) {
    if (existsSync(join(folder, file))) throw new Error(`site repo: ${file} is written twice`);
    put(folder, file, bytes);
  }
  await refreshSiteRepo(folder, root);
  return [...filesUnder(folder, '.')].filter((file) => !file.startsWith('.git/'));
}

if (isMain(import.meta.url)) {
  const [first, second] = process.argv.slice(2);
  if (!first || (first === '--game' && !second)) {
    console.error('usage: node tools/siteRepo.mjs <folder> | --game <folder>');
    process.exit(1);
  }
  if (first === '--game') console.log(`wrote the game's parts in ${second}: ${(await refreshSiteRepo(second)).length} files`);
  else console.log(`wrote ${(await writeSiteRepo(first)).length} files to ${first}`);
}
