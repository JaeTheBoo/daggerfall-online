// The import graph of a module, as a bundler walks it. Each file is parsed (acorn), never matched with a regex: a
// regex over the text cannot tell an import from one inside a comment or a string. A file that is not JavaScript (a
// JSON table) is a leaf. The relay's version is bound to the order this walk visits its files
// (test/net/relayversion.test.js), so the order is part of the contract.
import { readFileSync } from 'node:fs';
import { posix } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'acorn';

const REPOSITORY_ROOT = fileURLToPath(new URL('../../', import.meta.url));

/** A file's text, read from the repository's root. @param {string} file */
const readFromRoot = (file) => readFileSync(REPOSITORY_ROOT + file, 'utf8');

/**
 * What a module's text imports: each relative specifier of an import, a re-export or a literal import(), in the order
 * they are written, and how many import() calls name their module only at run time (a template or a variable).
 * @param {string} text the module's source
 * @returns {{ relative: string[], dynamicCount: number }}
 */
export function moduleImports(text) {
  const ast = parse(text, { ecmaVersion: 'latest', sourceType: 'module' });
  const sources = [];
  let dynamicCount = 0;
  const visit = (node) => {
    if (Array.isArray(node)) {
      for (const child of node) visit(child);
      return;
    }
    if (!node || typeof node.type !== 'string') return;
    const literal = node.source?.type === 'Literal' && typeof node.source.value === 'string';
    const declares =
      node.type === 'ImportDeclaration' ||
      node.type === 'ExportAllDeclaration' ||
      node.type === 'ExportNamedDeclaration';
    if (literal && (declares || node.type === 'ImportExpression')) sources.push(node.source);
    else if (node.type === 'ImportExpression') dynamicCount += 1;
    for (const key of Object.keys(node))
      if (key !== 'source' && node[key] && typeof node[key] === 'object') visit(node[key]);
  };
  visit(ast);
  const relative = sources
    .sort((first, second) => first.start - second.start)
    .map((source) => source.value)
    .filter((specifier) => specifier.startsWith('.'));
  return { relative, dynamicCount };
}

/**
 * @typedef {{ read?: (file: string) => string, onDynamic?: (file: string, count: number) => void }} WalkOptions how a
 *   file's text is read (from the repository by default), and who hears of a file whose import() names its module only
 *   at run time, which no walk can follow
 */

/**
 * Every module the entries reach through relative imports, depth first, each file once, in the order the imports are
 * written, one entry after another. Paths are from the repository's root, with forward slashes.
 * @param {string[]} entries @param {WalkOptions} [options] @returns {string[]}
 */
export function importClosure(entries, { read = readFromRoot, onDynamic = () => {} } = {}) {
  const visited = [];
  const seen = new Set();
  const walk = (file) => {
    if (seen.has(file)) return;
    seen.add(file);
    visited.push(file);
    if (!/\.m?js$/.test(file)) return;
    const { relative, dynamicCount } = moduleImports(read(file));
    if (dynamicCount > 0) onDynamic(file, dynamicCount);
    for (const specifier of relative) walk(posix.normalize(posix.join(posix.dirname(file), specifier)));
  };
  for (const entry of entries) walk(entry);
  return visited;
}

/** Every module one entry reaches, as importClosure walks it. @param {string} entry @param {WalkOptions} [options] */
export const importGraph = (entry, options) => importClosure([entry], options);
