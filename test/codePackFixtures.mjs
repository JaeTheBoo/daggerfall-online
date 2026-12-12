// @ts-check
// Keys, packs and folders the code-pack tests share (codepack, codestore and shellloader).
import { generateKeyPairSync } from 'node:crypto';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
export const codePack = require('../app/lib/codePack.cjs');

/** The installed copy's fixed part in these tests, and another installed copy's. */
export const FIXED = 'f'.repeat(64);
export const OTHER_FIXED = 'e'.repeat(64);
export const COMMIT = 'c'.repeat(40);
/** The whole shell's id a release's pack names. */
export const SHELL = 'b'.repeat(64);

/**
 * A fresh Ed25519 pair, its public half as releaseKeys.json lists it.
 * @param {string} name
 * @param {{ signsKeyLists?: boolean }} [marks]
 */
export function newKey(name, { signsKeyLists = false } = {}) {
  const { publicKey, privateKey } = generateKeyPairSync('ed25519');
  const entry = { name, publicKey: String(publicKey.export({ format: 'jwk' }).x), ...(signsKeyLists ? { signsKeyLists } : {}) };
  return { privateKey, entry };
}

/** The installed keys these tests trust: `main` signs releases and packs, `backup` also signs key lists. */
export const MAIN = newKey('main');
export const BACKUP = newKey('backup', { signsKeyLists: true });
export const INSTALLED_KEYS = Object.freeze([MAIN.entry, BACKUP.entry]);

/** A pack's scripts: main.cjs, which says it ran, and a library it requires. */
export const PACK_FILES = Object.freeze({
  'main.cjs': "'use strict';\nconst { word } = require('./lib/word.cjs');\nglobalThis.packRan = word;\n",
  'lib/word.cjs': "'use strict';\nmodule.exports = { word: 'the pack ran' };\n",
});

/**
 * A signed pack file.
 * @param {string} version
 * @param {{ key?: any, fixed?: string, shell?: string, files?: Record<string, string> }} [options]
 * @returns {Buffer}
 */
export function packOf(version, { key = MAIN.privateKey, fixed = FIXED, shell = SHELL, files = { ...PACK_FILES } } = {}) {
  return codePack.signCodePack({ version, commit: COMMIT, fixed, shell, files }, key);
}

/** The folders tempFolder made, deleted when the test file's process ends. */
const madeFolders = [];
process.on('exit', () => {
  for (const folder of madeFolders) rmSync(folder, { recursive: true, force: true });
});

/** A new empty folder under the system's temp folder. @param {string} label */
export function tempFolder(label) {
  const folder = mkdtempSync(join(tmpdir(), `dfo-${label}-`));
  madeFolders.push(folder);
  return folder;
}

/**
 * Bytes written to a file, its folder made first.
 * @param {string} file
 * @param {string | Buffer} bytes
 */
export function writeFile(file, bytes) {
  mkdirSync(join(file, '..'), { recursive: true });
  writeFileSync(file, bytes);
}
