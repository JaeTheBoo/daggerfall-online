// SITE PARTS: the bot's panel cut for the website (Lattymoy/website.df.source), which runs the game's code as parts it
// does not edit. A part is a game module holding only the exports the site uses: tree-shaken by rolldown, printed
// plain by esbuild, under the line that says where it came from. The panel's sheet goes with the kit on its boxes.
//
//   node tools/siteParts.mjs <website checkout>           write the parts
//   node tools/siteParts.mjs <website checkout> --check   name the parts that differ; exit 1 if any does
//
// The names come from the site: its own code first, then each cut part's imports, until nothing new is named.
import { readFileSync, writeFileSync, readdirSync, existsSync, mkdirSync, statSync } from 'node:fs';
import { join, dirname, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { rolldown } from 'rolldown';
import { transform } from 'esbuild';
import { siteKitCss } from '../src/ui/enhanced/enhancedFrame.js';
import { isMain } from './lib/isMain.mjs';

export const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
/** The first line of every part, as the website's tests read it. */
export const PART_HEAD =
  "// From the game's source: only what the site uses. The game's tool writes this file; it is not edited here.";
/** The module the site starts the panel from; every part is reached from it. */
export const PANEL_ENTRY = 'src/panel/panelMain.js';
/** The panel's sheet, copied whole: its rules are all the panel's. */
export const PANEL_SHEET = 'src/panel/panel.css';
/** The kit's roles on the panel's own boxes, for the website, whose kit paints only its own. */
export const PANEL_KIT_ROLES = Object.freeze({
  window: ['.bot-panel > section'],
  header: ['.bot-panel > section > h2'],
  panel: ['.bot-panel .grid > div'],
  button: ['.bot-panel .plaque'],
  primary: ['.bot-panel .doorplaques .plaque:first-child'],
  well: [
    ".bot-panel input:not([type='checkbox']):not([type='color'])",
    '.bot-panel select',
    '.bot-panel textarea',
  ],
});

const IMPORTS = /\b(import|export)\s*([^;]*?)\s*from\s*['"](\.{1,2}\/[^'"]+)['"]/g;

/**
 * The relative modules a source imports, each with the names it takes: `*` for a namespace, `default` for a default.
 * @param {string} source @returns {Array<{ from: string, names: string[] }>}
 */
export function importsOf(source) {
  const found = [];
  for (const [, , clause, from] of source.matchAll(IMPORTS)) {
    const names = [];
    const braced = /\{([^}]*)\}/.exec(clause);
    for (const one of braced ? braced[1].split(',') : []) {
      const name = one.trim().split(/\s+as\s+/)[0].trim();
      if (name) names.push(name);
    }
    const outside = clause.replace(/\{[^}]*\}/, '').trim();
    if (/\*/.test(outside)) names.push('*');
    else if (/^[A-Za-z_$][\w$]*/.test(outside)) names.push('default');
    found.push({ from, names });
  }
  return found;
}

/** A repository-relative path, with forward slashes. @param {string} base @param {string} file */
const relPath = (base, file) => relative(base, file).split(sep).join('/');

/** The game modules reached from the entry by their relative imports: the panel's parts. @param {string} [root] */
export function partsOf(root = ROOT) {
  const parts = new Set([PANEL_ENTRY]);
  for (const part of parts) {
    for (const { from } of importsOf(readFileSync(join(root, part), 'utf8'))) {
      parts.add(relPath(root, resolve(root, dirname(part), from)));
    }
  }
  return [...parts].sort();
}

/**
 * One part: the game module with only `names` exported, tree-shaken, its comments gone, its own imports kept as written.
 * @param {string} file the module's absolute path @param {string[]} names
 */
export async function cutPart(file, names) {
  const bundle = await rolldown({
    input: 'site-entry',
    logLevel: 'silent',
    // a frozen table nothing reads is dropped like any other: freezing changes nothing outside it
    treeshake: { moduleSideEffects: 'no-external', manualPureFunctions: ['Object.freeze'] },
    plugins: [
      {
        name: 'site-part',
        resolveId(id, importer) {
          if (id === 'site-entry') return id;
          if (importer === 'site-entry') return file;
          return { id, external: true };
        },
        load(id) {
          if (id !== 'site-entry') return null;
          // a namespace import takes every export: the part keeps them all
          return names.includes('*') ? "export * from 'site-part';" : `export { ${names.join(', ')} } from 'site-part';`;
        },
      },
    ],
  });
  const { output } = await bundle.generate({ format: 'esm', comments: false });
  await bundle.close();
  const plain = await transform(output[0].code, { format: 'esm', legalComments: 'none' });
  return `${PART_HEAD}\n${plain.code}`;
}

/** The panel's sheet for the site: the game's, and the kit laid on the panel's own boxes after it. */
export function panelSheet(root = ROOT) {
  const head = `/* ${PART_HEAD.slice(3)} */`;
  return `${head}\n${readFileSync(join(root, PANEL_SHEET), 'utf8')}\n${siteKitCss(PANEL_KIT_ROLES)}`;
}

/** Every code file of the site's own, under a folder. @param {string} dir */
function codeUnder(dir) {
  if (!existsSync(dir)) return [];
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return name === 'node_modules' ? [] : codeUnder(path);
    return /\.m?js$/.test(name) ? [path] : [];
  });
}

/**
 * Every part the site needs, cut: path to text. The names each part keeps are what the site's own code imports from it,
 * and then what the other parts' cuts import, until a pass names nothing new.
 * @param {string} site the website checkout @param {string} [root]
 */
export async function siteParts(site, root = ROOT) {
  const parts = partsOf(root);
  /** @type {Map<string, Set<string>>} */
  const wanted = new Map(parts.map((part) => [part, new Set()]));
  /** @param {string} file @param {string} source */
  const take = (file, source) => {
    for (const { from, names } of importsOf(source)) {
      const part = relPath(site, resolve(dirname(file), from));
      for (const name of names) wanted.get(part)?.add(name);
    }
  };
  const own = [...codeUnder(join(site, 'src')), ...codeUnder(join(site, 'scripts'))];
  for (const file of own) if (!parts.includes(relPath(site, file))) take(file, readFileSync(file, 'utf8'));
  /** @type {Map<string, string>} */
  const cut = new Map();
  for (let changed = true; changed; ) {
    changed = false;
    for (const part of parts) {
      const names = [...(wanted.get(part) ?? [])].sort();
      if (!names.length || cut.get(`${part}?`) === names.join()) continue;
      const text = await cutPart(join(root, part), names);
      cut.set(part, text);
      cut.set(`${part}?`, names.join());
      take(join(site, part), text);
      changed = true;
    }
  }
  const out = new Map([...cut].filter(([key]) => !key.endsWith('?')));
  if (out.has(PANEL_ENTRY)) out.set(PANEL_SHEET, panelSheet(root));
  return out;
}

/** Write the parts into the site, or with `check` only compare: the parts that differ. @param {string} site */
export async function writeSiteParts(site, { check = false, root = ROOT } = {}) {
  const parts = await siteParts(site, root);
  const differ = [];
  for (const [part, text] of parts) {
    const path = join(site, part);
    if (existsSync(path) && readFileSync(path, 'utf8') === text) continue;
    differ.push(part);
    if (check) continue;
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
  return { parts: [...parts.keys()].sort(), differ: differ.sort() };
}

if (isMain(import.meta.url)) {
  const [where, flag] = process.argv.slice(2);
  if (!where || !existsSync(join(where, 'package.json'))) {
    console.error('usage: node tools/siteParts.mjs <website checkout> [--check]');
    process.exit(2);
  }
  const check = flag === '--check';
  const { parts, differ } = await writeSiteParts(resolve(where), { check });
  for (const part of differ) console.log(`${check ? 'differs' : 'wrote'} ${part}`);
  console.log(`${parts.length} parts, ${differ.length} ${check ? 'differ' : 'written'}`);
  if (check && differ.length) process.exit(1);
}
