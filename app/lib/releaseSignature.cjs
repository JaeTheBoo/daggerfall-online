// A release's signed statement: the one file that says which bytes the owner's key vouches for.
//
// Every update this shell takes comes from a public release. Whoever can write that release could otherwise ship code
// to every copy. So each release carries Daggerfall-Online-release.json: its tag, its commit, and each file's size, sha256 and
// sha512, signed with an Ed25519 key that only the release's signing job holds. The shell trusts the public keys in
// releaseKeys.json and refuses an update whose files the statement does not vouch for.
//
// Pure, no Electron (node:crypto only): app/main.cjs wires it, scripts/desktopRelease.mjs signs with it.
'use strict';

const crypto = require('node:crypto');
const { parseReleaseTag, MACOS_VERSION } = require('./updateCheck.cjs');
const { RELEASES_URL } = require('./downloads.cjs');

/** The statement's file name on every release. */
const RELEASE_STATEMENT_FILE = 'Daggerfall-Online-release.json';
/** The envelope's and the statement's shape version. */
const STATEMENT_FORMAT = 1;
/** What a statement is about, so a signature this key makes for anything else is never read as a release's. */
const STATEMENT_KIND = 'dfo-desktop-release';
/** The largest statement file read: a release has a few dozen files, each a short line. */
const STATEMENT_MAX_BYTES = 256 * 1024;
/** The most files one statement may list. */
const STATEMENT_MAX_FILES = 256;

const HEX64 = /^[0-9a-f]{64}$/;
const HEX40 = /^[0-9a-f]{40}$/;
const KEY_ID = /^[0-9a-f]{16}$/;
/** A raw Ed25519 public key in base64url: 32 bytes, 43 characters, no padding. */
const PUBLIC_KEY = /^[A-Za-z0-9_-]{43}$/;
/** A sha512 in base64, as electron-builder writes it in latest.yml: 64 bytes, 88 characters. */
const SHA512_BASE64 = /^[A-Za-z0-9+/]{86}==$/;
/** A release file's name: one plain segment, never a path. */
const FILE_NAME = /^[A-Za-z0-9][A-Za-z0-9._-]{0,199}$/;

/** A statement, a key or a file the statement does not vouch for - `code` says which check it failed. */
class ReleaseSignatureError extends Error {
  /** @param {string} code @param {string} message */
  constructor(code, message) {
    super(message);
    this.name = 'ReleaseSignatureError';
    this.code = code;
  }
}

/** @param {string} code @param {string} message @returns {never} */
const refuse = (code, message) => {
  throw new ReleaseSignatureError(code, message);
};

/**
 * The short id a statement names its key by: the first 8 bytes of the raw public key's sha256, in hex.
 * @param {string} publicKey a raw Ed25519 public key, base64url
 * @returns {string} 16 hex digits
 */
function releaseKeyId(publicKey) {
  return crypto.createHash('sha256').update(Buffer.from(publicKey, 'base64url')).digest('hex').slice(0, 16);
}

/**
 * The keys this shell trusts, by id, each checked to be a whole Ed25519 public key.
 * @param {ReadonlyArray<{ name: string, publicKey: string }>} keyList releaseKeys.json's `keys`
 * @returns {Map<string, { name: string, key: crypto.KeyObject }>}
 */
function trustedKeysOf(keyList) {
  const byId = new Map();
  for (const entry of Array.isArray(keyList) ? keyList : []) {
    if (typeof entry?.publicKey !== 'string' || !PUBLIC_KEY.test(entry.publicKey)) {
      refuse('key', `not an Ed25519 public key: ${entry?.name ?? '?'}`);
    }
    const key = crypto.createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: entry.publicKey }, format: 'jwk' });
    byId.set(releaseKeyId(entry.publicKey), { name: String(entry.name ?? ''), key });
  }
  return byId;
}

/**
 * The address of a release's statement on GitHub's release downloads, or null for anything but an app-v tag.
 * @param {string} tag a release tag, app-v<major>.<minor>.<patch>
 * @returns {string|null}
 */
function releaseStatementUrl(tag) {
  return parseReleaseTag(tag) ? `${RELEASES_URL}/download/${tag}/${RELEASE_STATEMENT_FILE}` : null;
}

/**
 * The signed file for a statement: the statement's JSON bytes, base64 in the envelope, so the bytes verified are
 * exactly the bytes signed.
 * @param {object} statement what releaseStatementOf builds
 * @param {crypto.KeyObject|string} privateKey an Ed25519 private key, or its PEM
 * @returns {Buffer} the file's bytes
 */
function signReleaseStatement(statement, privateKey) {
  const key = typeof privateKey === 'string' ? crypto.createPrivateKey(privateKey) : privateKey;
  if (key.asymmetricKeyType !== 'ed25519') refuse('key', 'the signing key is not an Ed25519 key');
  const publicKey = crypto.createPublicKey(key).export({ format: 'jwk' }).x;
  const statementBytes = Buffer.from(JSON.stringify(statement), 'utf8');
  const envelope = {
    format: STATEMENT_FORMAT,
    keyId: releaseKeyId(publicKey),
    statement: statementBytes.toString('base64'),
    signature: crypto.sign(null, statementBytes, key).toString('base64'),
  };
  return Buffer.from(`${JSON.stringify(envelope, null, 2)}\n`, 'utf8');
}

/**
 * One file the statement lists, held to its shape.
 * @param {any} file
 * @returns {{ name: string, size: number, sha256: string, sha512: string }}
 */
function checkedFile(file) {
  if (typeof file?.name !== 'string' || !FILE_NAME.test(file.name)) refuse('shape', `a file with no plain name: ${file?.name}`);
  if (!Number.isSafeInteger(file.size) || file.size < 0) refuse('shape', `${file.name} has no size`);
  if (typeof file.sha256 !== 'string' || !HEX64.test(file.sha256)) refuse('shape', `${file.name} has no sha256`);
  if (typeof file.sha512 !== 'string' || !SHA512_BASE64.test(file.sha512)) refuse('shape', `${file.name} has no sha512`);
  return { name: file.name, size: file.size, sha256: file.sha256, sha512: file.sha512 };
}

/**
 * A release's statement file, verified: signed by a trusted key, about a desktop release, and about `tag` - or a
 * ReleaseSignatureError. Nothing in it is read before its signature checks out.
 * @param {Buffer} fileBytes the statement file as the release carries it
 * @param {{ keys: Map<string, { name: string, key: crypto.KeyObject }>, tag: string }} expected trustedKeysOf's
 *   answer, and the tag of the release the file was fetched from
 * @returns {{ tag: string, version: string, commit: string, files: Map<string, { name: string, size: number,
 *   sha256: string, sha512: string }>, minimumMacOS: string | null }} `minimumMacOS` is the lowest macOS the release's
 *   app opens on, or null when the statement names none
 */
function readReleaseStatement(fileBytes, { keys, tag }) {
  if (!Buffer.isBuffer(fileBytes) || fileBytes.length > STATEMENT_MAX_BYTES) refuse('shape', 'not a statement file');
  let envelope;
  try {
    envelope = JSON.parse(fileBytes.toString('utf8'));
  } catch {
    refuse('shape', 'the statement file does not read');
  }
  if (envelope?.format !== STATEMENT_FORMAT) refuse('format', `format ${envelope?.format} - this shell reads ${STATEMENT_FORMAT}`);
  if (typeof envelope.keyId !== 'string' || !KEY_ID.test(envelope.keyId)) refuse('shape', 'no key id');
  const trusted = keys.get(envelope.keyId);
  if (!trusted) refuse('unknown-key', `signed with key ${envelope.keyId}, which this copy does not trust`);
  if (typeof envelope.statement !== 'string' || typeof envelope.signature !== 'string') refuse('shape', 'no statement');
  const statementBytes = Buffer.from(envelope.statement, 'base64');
  const signature = Buffer.from(envelope.signature, 'base64');
  if (signature.length !== 64 || !crypto.verify(null, statementBytes, trusted.key, signature)) {
    refuse('signature', 'the signature does not match the statement');
  }
  let statement;
  try {
    statement = JSON.parse(statementBytes.toString('utf8'));
  } catch {
    refuse('shape', 'the signed statement does not read');
  }
  if (statement?.format !== STATEMENT_FORMAT || statement.kind !== STATEMENT_KIND) refuse('kind', 'not a desktop release statement');
  if (statement.tag !== tag || !parseReleaseTag(tag)) refuse('tag', `the statement is ${statement.tag}'s, the release ${tag}`);
  if (statement.version !== tag.replace(/^app-v/, '')) refuse('tag', `version ${statement.version} is not ${tag}'s`);
  if (typeof statement.commit !== 'string' || !HEX40.test(statement.commit)) refuse('shape', 'no commit');
  if (!Array.isArray(statement.files) || statement.files.length === 0 || statement.files.length > STATEMENT_MAX_FILES) {
    refuse('shape', 'no file list');
  }
  const files = new Map();
  for (const file of statement.files.map(checkedFile)) {
    if (files.has(file.name)) refuse('shape', `${file.name} is listed twice`);
    files.set(file.name, file);
  }
  const minimumMacOS = statement.minimumMacOS ?? null;
  if (minimumMacOS !== null && (typeof minimumMacOS !== 'string' || !MACOS_VERSION.test(minimumMacOS))) {
    refuse('shape', `not a macOS version: ${minimumMacOS}`);
  }
  return { tag: statement.tag, version: statement.version, commit: statement.commit, files, minimumMacOS };
}

/**
 * The statement's entry for one release file, or a ReleaseSignatureError when it lists none by that name.
 * @param {ReturnType<typeof readReleaseStatement>} statement
 * @param {string} name the file's name on the release
 */
function signedFile(statement, name) {
  const file = statement.files.get(name);
  if (!file) refuse('unsigned-file', `${statement.tag}'s statement does not list ${name}`);
  return file;
}

/**
 * Bytes held to the statement's entry for `name`: its size and its sha256.
 * @param {ReturnType<typeof readReleaseStatement>} statement
 * @param {string} name
 * @param {Buffer} bytes
 */
function checkSignedBytes(statement, name, bytes) {
  const file = signedFile(statement, name);
  const sha256 = crypto.createHash('sha256').update(bytes).digest('hex');
  if (bytes.length !== file.size || sha256 !== file.sha256) refuse('mismatch', `${name} is not the file the statement signs`);
}

/** The file name at the end of an update entry's url, which electron-builder writes bare or as a full address. */
const fileNameOfUrl = (url) => {
  try {
    return decodeURIComponent(new URL(String(url), 'https://release.invalid/').pathname.split('/').pop() ?? '');
  } catch {
    return '';
  }
};

/**
 * What electron-updater read from latest.yml, held to the statement before it downloads anything. electron-updater
 * checks a download against these sha512s, so each must be the one the statement signs.
 * @param {ReturnType<typeof readReleaseStatement>} statement
 * @param {any} updateInfo electron-updater's UpdateInfo
 */
function checkUpdateInfo(statement, updateInfo) {
  if (updateInfo?.version !== statement.version) refuse('tag', `the update is v${updateInfo?.version}, the statement ${statement.tag}`);
  // A web installer fetches a second package that the files below do not cover.
  if (updateInfo.packages != null) refuse('unsigned-file', 'the update names packages the statement does not cover');
  const entries = Array.isArray(updateInfo.files) ? [...updateInfo.files] : [];
  if (updateInfo.path != null || updateInfo.sha512 != null) entries.push({ url: updateInfo.path, sha512: updateInfo.sha512 });
  if (entries.length === 0) refuse('unsigned-file', 'the update names no file');
  for (const entry of entries) {
    const name = fileNameOfUrl(entry?.url);
    const file = signedFile(statement, name);
    if (entry.sha512 !== file.sha512) refuse('mismatch', `${name}'s sha512 is not the one the statement signs`);
    if (entry.size != null && entry.size !== file.size) refuse('mismatch', `${name}'s size is not the one the statement signs`);
    if (entry.sha2 != null && entry.sha2 !== file.sha256) refuse('mismatch', `${name}'s sha256 is not the one the statement signs`);
  }
}

/**
 * The verified statements of the releases this copy has asked about, each fetched once. A failed fetch or a refused
 * statement is forgotten, so the next check asks again.
 * @param {{ fetch: (url: string, init?: object) => Promise<{ ok: boolean, status: number, arrayBuffer: () => Promise<ArrayBuffer> }>,
 *   keyList: ReadonlyArray<{ name: string, publicKey: string }>, timeoutMs?: number }} io `fetch` reaches only the
 *   release downloads; `keyList` is releaseKeys.json's `keys`
 * @returns {{ statementOf: (tag: string) => Promise<ReturnType<typeof readReleaseStatement>> }}
 */
function createSignedReleases({ fetch, keyList, timeoutMs = 30000 }) {
  const keys = trustedKeysOf(keyList);
  const asked = new Map();
  async function fetchStatement(tag) {
    const url = releaseStatementUrl(tag);
    if (!url) refuse('tag', `not a release tag: ${tag}`);
    if (keys.size === 0) refuse('unknown-key', 'this copy trusts no release key');
    const answer = await fetch(url, { headers: { 'User-Agent': 'daggerfall-js-app' }, signal: AbortSignal.timeout(timeoutMs) });
    if (!answer.ok) refuse('missing', `${tag}'s statement answered HTTP ${answer.status}`);
    return readReleaseStatement(Buffer.from(await answer.arrayBuffer()), { keys, tag });
  }
  return {
    statementOf(tag) {
      let pending = asked.get(tag);
      if (!pending) {
        pending = fetchStatement(tag);
        asked.set(tag, pending);
        pending.catch(() => asked.delete(tag));
      }
      return pending;
    },
  };
}

module.exports = {
  RELEASE_STATEMENT_FILE,
  STATEMENT_FORMAT,
  STATEMENT_KIND,
  ReleaseSignatureError,
  releaseKeyId,
  trustedKeysOf,
  releaseStatementUrl,
  signReleaseStatement,
  readReleaseStatement,
  signedFile,
  checkSignedBytes,
  checkUpdateInfo,
  createSignedReleases,
};
