// @ts-check
// Runs a code pack's scripts from the bytes already checked, never from a file that could change after the check.
//
// Each script is compiled from memory as if it stood in the installed app's folder: `__dirname` is that folder, so
// the preloads, the launcher's page and the game's files a script names are the installed copy's. A relative require
// is answered from the pack alone, or from the installed copy for the files only it may hold. A package or a
// built-in comes from the installed app, as any of its scripts would get it.
'use strict';

const path = require('node:path');
const vm = require('node:vm');
const { createRequire } = require('node:module');

/** The names a CommonJS script's code is given, in Node's order. */
const WRAPPER_PARAMETERS = Object.freeze(['exports', 'require', 'module', '__filename', '__dirname']);

/**
 * The error a require gives for a file it cannot answer, as Node words it.
 * @param {string} specifier what was asked for
 * @param {string} fromPath the pack file that asked
 * @returns {Error & { code: string }}
 */
function notFound(specifier, fromPath) {
  const error = /** @type {Error & { code: string }} */ (
    new Error(`Cannot find module '${specifier}' from the code pack's ${fromPath}`)
  );
  error.code = 'MODULE_NOT_FOUND';
  return error;
}

/**
 * Run `entry` of `files` from memory, and answer its exports.
 * @param {{ files: Map<string, string>, entry: string, appDir: string, installedOnly: readonly string[] }} pack
 *   `files` maps a '/'-separated path from the app's folder to the script's text; `installedOnly` names the files a
 *   require reads from the installed copy instead
 * @returns {unknown}
 */
function runFromMemory({ files, entry, appDir, installedOnly }) {
  const installedRequire = createRequire(path.join(appDir, entry));
  /** @type {Map<string, { exports: any }>} */
  const loaded = new Map();

  /** @param {string} packPath */
  function load(packPath) {
    const known = loaded.get(packPath);
    if (known) return known.exports;
    const filename = path.join(appDir, ...packPath.split('/'));
    const text = /** @type {string} */ (files.get(packPath));
    const module = { id: filename, filename, exports: {}, loaded: false };
    // in the map before it runs, so a require cycle gets the exports made so far, as Node gives them
    loaded.set(packPath, module);
    try {
      if (packPath.endsWith('.json')) {
        module.exports = JSON.parse(text);
      } else {
        const compiled = vm.compileFunction(text, [...WRAPPER_PARAMETERS], {
          filename,
          importModuleDynamically: vm.constants.USE_MAIN_CONTEXT_DEFAULT_LOADER,
        });
        compiled.call(module.exports, module.exports, requireFrom(packPath), module, filename, path.dirname(filename));
      }
    } catch (error) {
      loaded.delete(packPath);
      throw error;
    }
    module.loaded = true;
    return module.exports;
  }

  /** @param {string} fromPath */
  function requireFrom(fromPath) {
    /** @param {string} specifier */
    return function require(specifier) {
      if (typeof specifier !== 'string') throw new TypeError('a require names a module by a string');
      if (path.isAbsolute(specifier)) throw notFound(specifier, fromPath);
      if (!specifier.startsWith('./') && !specifier.startsWith('../')) return installedRequire(specifier);
      const target = path.posix.normalize(path.posix.join(path.posix.dirname(fromPath), specifier));
      if (installedOnly.includes(target)) return installedRequire(path.join(appDir, ...target.split('/')));
      if (!files.has(target)) throw notFound(specifier, fromPath);
      return load(target);
    };
  }

  return load(entry);
}

module.exports = { WRAPPER_PARAMETERS, runFromMemory };
