// @ts-check
// The shell's code as one signed file, and the signed key list that can replace the keys it is checked with.
//
// A code pack carries the main process's own scripts (main.cjs and lib/), so a release that changes only them needs
// no installer. The loader (app/loader.cjs) runs a pack only when a key it trusts signed it, so whoever can write the
// release host still cannot run code on a player's PC. The loader is the part an installer alone can change, so a
// leaked key is replaced by a key list signed with a key the installer marked `signsKeyLists`. Pure: node:crypto
// and node:zlib only.
'use strict';

const crypto = require('node:crypto');
const zlib = require('node:zlib');
const { KEY_ID, PUBLIC_KEY, releaseKeyId, signedBy, publicKeyOf } = require('./signingKeys.cjs');
const { parseVersion } = require('./updateCheck.cjs');

/** The shape version of a pack, a key list and their envelopes. */
const CODE_PACK_FORMAT = 1;
/** What a signed pack is about, so a signature made for anything else never reads as a pack's. */
const CODE_PACK_KIND = 'dfo-shell-code';
/** What a signed key list is about. */
const KEY_LIST_KIND = 'dfo-release-keys';
/** The script a pack must carry: the one the loader runs. */
const CODE_PACK_ENTRY = 'main.cjs';
/** The files a pack never carries: the code it runs always reads the installed copy's. The trust root, the version
 *  and the realm, the loader itself, and the ARENA2 probe, which a utility process starts from its file on disk. */
const INSTALLED_ONLY = Object.freeze([
  'loader.cjs',
  'package.json',
  'lib/releaseKeys.json',
  'lib/arena2Probe.cjs',
  'lib/arena2Detect.cjs',
]);
/** The release's copy of the pack, signed, and of the key list when the owner has signed one. */
const CODE_PACK_RELEASE_FILE = 'Daggerfall-Online-code.json';
const KEY_LIST_RELEASE_FILE = 'Daggerfall-Online-keys.json';
/** The largest pack file read: the shell's scripts are about 400 KB, gzipped well under a quarter of that. */
const CODE_PACK_MAX_BYTES = 4 * 1024 * 1024;
/** The most a pack may unzip to, so a signed pack can never exhaust memory. */
const CODE_PACK_MAX_TEXT_BYTES = 16 * 1024 * 1024;
/** The largest key list file read, and the most keys one may name. */
const KEY_LIST_MAX_BYTES = 64 * 1024;
const KEY_LIST_MAX_KEYS = 16;

const HEX64 = /^[0-9a-f]{64}$/;
const HEX40 = /^[0-9a-f]{40}$/;
/** A file a pack may carry: plain segments under the app's folder, a script or its data. */
const PACK_PATH = /^(?:[A-Za-z0-9][A-Za-z0-9_-]*(?:\.[A-Za-z0-9_-]+)*\/)*[A-Za-z0-9][A-Za-z0-9_-]*(?:\.[A-Za-z0-9_-]+)*\.(?:cjs|json)$/;

/** The main process's own scripts and their data: main.cjs and everything under lib/. */
const MAIN_PROCESS_FILE = /^(?:main\.cjs|lib\/(?:[^/]+\/)*[^/]+\.(?:cjs|json))$/;

/**
 * Does a release's pack carry this file of the app? The release builds its pack from these files, and every other
 * file of the app is the fixed part, which only an installer changes.
 * @param {string} appPath the file's path from the app's folder, '/'-separated
 * @returns {boolean}
 */
const isCodePackFile = (appPath) =>
  MAIN_PROCESS_FILE.test(appPath) && PACK_PATH.test(appPath) && !INSTALLED_ONLY.includes(appPath);

/** A pack or a key list this copy must not use - `code` says which check it failed. */
class CodePackError extends Error {
  /** @param {string} code @param {string} message */
  constructor(code, message) {
    super(message);
    this.name = 'CodePackError';
    this.code = code;
  }
}

/** @param {string} code @param {string} message @returns {never} */
const refuse = (code, message) => {
  throw new CodePackError(code, message);
};

/**
 * Is version `candidate` newer than version `current`? Each is `<major>.<minor>.<patch>`; either unreadable is not.
 * @param {string} candidate
 * @param {string} current
 * @returns {boolean}
 */
function isNewerVersion(candidate, current) {
  const newer = parseVersion(candidate);
  const older = parseVersion(current);
  if (!newer || !older) return false;
  for (let part = 0; part < 3; part++) {
    if (newer[part] !== older[part]) return newer[part] > older[part];
  }
  return false;
}

/**
 * Signed bytes in the envelope both files share, signed with `privateKey`.
 * @param {Buffer} signedBytes
 * @param {crypto.KeyObject|string} privateKey an Ed25519 private key, or its PEM
 * @returns {Buffer} the file's bytes
 */
function envelopeOf(signedBytes, privateKey) {
  const key = typeof privateKey === 'string' ? crypto.createPrivateKey(privateKey) : privateKey;
  const envelope = {
    format: CODE_PACK_FORMAT,
    keyId: releaseKeyId(publicKeyOf(key)),
    signed: signedBytes.toString('base64'),
    signature: crypto.sign(null, signedBytes, key).toString('base64'),
  };
  return Buffer.from(`${JSON.stringify(envelope)}\n`, 'utf8');
}

/**
 * The signed bytes of an envelope, once a key in `keys` is shown to have signed them - or a CodePackError. Nothing in
 * the envelope is trusted before its signature checks out.
 * @param {Buffer} fileBytes
 * @param {Map<string, { key: crypto.KeyObject }>} keys signingKeys.cjs trustedKeysOf's answer
 * @param {number} maxBytes the largest file of this kind
 * @returns {Buffer}
 */
function verifiedBytes(fileBytes, keys, maxBytes) {
  if (!Buffer.isBuffer(fileBytes) || fileBytes.length > maxBytes) refuse('shape', 'not a signed file of this kind');
  let envelope;
  try {
    envelope = JSON.parse(fileBytes.toString('utf8'));
  } catch {
    refuse('shape', 'the file does not read');
  }
  if (envelope?.format !== CODE_PACK_FORMAT) refuse('format', `format ${envelope?.format}, this copy reads ${CODE_PACK_FORMAT}`);
  if (typeof envelope.keyId !== 'string' || !KEY_ID.test(envelope.keyId)) refuse('shape', 'no key id');
  if (!keys.has(envelope.keyId)) refuse('unknown-key', `signed with key ${envelope.keyId}, which this copy does not trust`);
  if (typeof envelope.signed !== 'string' || typeof envelope.signature !== 'string') refuse('shape', 'nothing signed');
  const signed = Buffer.from(envelope.signed, 'base64');
  if (!signedBy(keys, envelope.keyId, signed, Buffer.from(envelope.signature, 'base64'))) {
    refuse('signature', 'the signature does not match');
  }
  return signed;
}

/**
 * A pack's statement held to its shape: about shell code, its version, commit, fixed part and whole shell named,
 * `main.cjs` among its files, every file a plain path under the app's folder and none of the installed-only files.
 * @param {any} statement
 * @returns {{ version: string, commit: string, fixed: string, shell: string, files: Map<string, string> }}
 */
function checkedCodeStatement(statement) {
  if (statement?.format !== CODE_PACK_FORMAT || statement.kind !== CODE_PACK_KIND) refuse('kind', 'not a code pack');
  if (!parseVersion(statement.version)) refuse('shape', `not a version: ${statement.version}`);
  if (typeof statement.commit !== 'string' || !HEX40.test(statement.commit)) refuse('shape', 'no commit');
  if (typeof statement.fixed !== 'string' || !HEX64.test(statement.fixed)) refuse('shape', 'no fixed part named');
  if (typeof statement.shell !== 'string' || !HEX64.test(statement.shell)) refuse('shape', 'no shell named');
  if (!statement.files || typeof statement.files !== 'object' || Array.isArray(statement.files)) refuse('shape', 'no files');
  const files = new Map();
  for (const [filePath, text] of Object.entries(statement.files)) {
    if (!PACK_PATH.test(filePath)) refuse('path', `not a file a pack may carry: ${filePath.slice(0, 80)}`);
    if (INSTALLED_ONLY.includes(filePath)) refuse('path', `${filePath} is the installed copy's alone`);
    if (typeof text !== 'string') refuse('shape', `${filePath} has no text`);
    files.set(filePath, text);
  }
  if (!files.has(CODE_PACK_ENTRY)) refuse('shape', `no ${CODE_PACK_ENTRY}`);
  return { version: statement.version, commit: statement.commit, fixed: statement.fixed, shell: statement.shell, files };
}

/**
 * A pack file, signed with `privateKey`: the statement's JSON, gzipped, is what the key signs. `shell` is the whole
 * shell's id at the release, so a copy running the pack knows which game builds it may play.
 * @param {{ version: string, commit: string, fixed: string, shell: string, files: Record<string, string> }} pack
 * @param {crypto.KeyObject|string} privateKey
 * @returns {Buffer}
 */
function signCodePack({ version, commit, fixed, shell, files }, privateKey) {
  const statement = { format: CODE_PACK_FORMAT, kind: CODE_PACK_KIND, version, commit, fixed, shell, files };
  checkedCodeStatement(statement);
  return envelopeOf(zlib.gzipSync(Buffer.from(JSON.stringify(statement), 'utf8'), { level: 9 }), privateKey);
}

/**
 * A pack file, verified: signed by a key in `keys`, then unzipped and held to its shape - or a CodePackError.
 * @param {Buffer} fileBytes
 * @param {{ keys: Map<string, { key: crypto.KeyObject }> }} trust the keys packs are checked with
 * @returns {{ version: string, commit: string, fixed: string, shell: string, files: Map<string, string> }}
 */
function readCodePack(fileBytes, { keys }) {
  const signed = verifiedBytes(fileBytes, keys, CODE_PACK_MAX_BYTES);
  let statement;
  try {
    statement = JSON.parse(zlib.gunzipSync(signed, { maxOutputLength: CODE_PACK_MAX_TEXT_BYTES }).toString('utf8'));
  } catch {
    refuse('shape', 'the pack does not unzip and read');
  }
  return checkedCodeStatement(statement);
}

/**
 * A key list's keys held to their shape: one to KEY_LIST_MAX_KEYS, each a named Ed25519 key, none twice.
 * @param {any} keys
 * @returns {Array<{ name: string, publicKey: string }>}
 */
function checkedListKeys(keys) {
  if (!Array.isArray(keys) || keys.length === 0 || keys.length > KEY_LIST_MAX_KEYS) refuse('shape', 'no keys');
  const seen = new Set();
  return keys.map((entry) => {
    if (typeof entry?.name !== 'string' || typeof entry.publicKey !== 'string' || !PUBLIC_KEY.test(entry.publicKey)) {
      refuse('shape', `not a named Ed25519 key: ${entry?.name ?? '?'}`);
    }
    if (seen.has(entry.publicKey)) refuse('shape', `${entry.name} is listed twice`);
    seen.add(entry.publicKey);
    return { name: entry.name, publicKey: entry.publicKey };
  });
}

/**
 * A key list file, signed with `privateKey`. `serial` orders lists: a copy never goes back to a lower one.
 * @param {{ serial: number, keys: Array<{ name: string, publicKey: string }> }} list
 * @param {crypto.KeyObject|string} privateKey one of the installed keys marked `signsKeyLists`
 * @returns {Buffer}
 */
function signKeyList({ serial, keys }, privateKey) {
  if (!Number.isSafeInteger(serial) || serial < 1) refuse('shape', 'a key list serial is a whole number from 1');
  const statement = { format: CODE_PACK_FORMAT, kind: KEY_LIST_KIND, serial, keys: checkedListKeys(keys) };
  return envelopeOf(Buffer.from(JSON.stringify(statement), 'utf8'), privateKey);
}

/**
 * A key list file, verified: signed by an installed key marked `signsKeyLists`, about release keys, with its serial
 * and its keys - or a CodePackError. A key that only signs releases can never change the list.
 * @param {Buffer} fileBytes
 * @param {{ installedKeys: Map<string, { key: crypto.KeyObject, signsKeyLists: boolean }> }} trust the installed
 *   copy's own keys (releaseKeys.json), never a list's
 * @returns {{ serial: number, keys: Array<{ name: string, publicKey: string }> }}
 */
function readKeyList(fileBytes, { installedKeys }) {
  const listSigners = new Map([...installedKeys].filter(([, entry]) => entry.signsKeyLists));
  if (listSigners.size === 0) refuse('unknown-key', 'this copy has no key that signs key lists');
  const signed = verifiedBytes(fileBytes, listSigners, KEY_LIST_MAX_BYTES);
  let statement;
  try {
    statement = JSON.parse(signed.toString('utf8'));
  } catch {
    refuse('shape', 'the key list does not read');
  }
  if (statement?.format !== CODE_PACK_FORMAT || statement.kind !== KEY_LIST_KIND) refuse('kind', 'not a key list');
  if (!Number.isSafeInteger(statement.serial) || statement.serial < 1) refuse('shape', 'no serial');
  return { serial: statement.serial, keys: checkedListKeys(statement.keys) };
}

/** The installed copy's own word on its code, written into the app when a release builds it. */
const CODE_SEED_FILE = 'code-seed.json';

/**
 * The code seed's text for an installer of `version` whose fixed part is `fixed`.
 * @param {{ version: string, fixed: string }} seed
 * @returns {string}
 */
function codeSeedText({ version, fixed }) {
  if (!parseVersion(version)) refuse('shape', `not a version: ${version}`);
  if (typeof fixed !== 'string' || !HEX64.test(fixed)) refuse('shape', 'no fixed part named');
  return `${JSON.stringify({ format: CODE_PACK_FORMAT, version, fixed })}
`;
}

/**
 * The fixed part the installed copy was built with, from its code seed - or null when the seed is missing, does not
 * read, or was written for another version. Without it no pack can be held to the installed copy, so none runs.
 * @param {string | null} seedText code-seed.json's text, or null when the app has none
 * @param {string} installedVersion the installed app's version
 * @returns {string | null} the fixed part's id, 64 hex digits
 */
function fixedOfSeed(seedText, installedVersion) {
  if (typeof seedText !== 'string') return null;
  let seed;
  try {
    seed = JSON.parse(seedText);
  } catch {
    return null;
  }
  if (seed?.format !== CODE_PACK_FORMAT || seed.version !== installedVersion) return null;
  return typeof seed.fixed === 'string' && HEX64.test(seed.fixed) ? seed.fixed : null;
}

module.exports = {
  CODE_SEED_FILE,
  CODE_PACK_RELEASE_FILE,
  KEY_LIST_RELEASE_FILE,
  codeSeedText,
  fixedOfSeed,
  isCodePackFile,
  CODE_PACK_FORMAT,
  CODE_PACK_KIND,
  KEY_LIST_KIND,
  CODE_PACK_ENTRY,
  INSTALLED_ONLY,
  CODE_PACK_MAX_BYTES,
  CODE_PACK_MAX_TEXT_BYTES,
  KEY_LIST_MAX_BYTES,
  KEY_LIST_MAX_KEYS,
  CodePackError,
  isNewerVersion,
  signCodePack,
  readCodePack,
  signKeyList,
  readKeyList,
};
