// @ts-check
// Signs the release keys the desktop app trusts (app/lib/releaseKeys.json) as a key list, with the offline `backup`
// key, into tools/signedKeyList.json. Every release carries that file while it is in the tree, and a copy that reads it
// checks packs and releases with its keys from then on (app/lib/codeStore.cjs keyListFor).
//   node tools/signKeyList.mjs <backup-private-key-file>
// Each list's serial is one more than the last one's, and a copy never takes a lower one.
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { isMain } from './lib/isMain.mjs';
import { RELEASE_KEYS_FILE } from './releaseKey.mjs';
import { SIGNED_KEY_LIST } from '../scripts/desktopRelease.mjs';

const require = createRequire(import.meta.url);
const { signKeyList, readKeyList } = require('../app/lib/codePack.cjs');
const { trustedKeysOf } = require('../app/lib/signingKeys.cjs');

/**
 * The serial the next list takes: one more than the signed list's in `listFile`, or 1 when there is none.
 * @param {string} listFile
 * @param {ReadonlyArray<{ name: string, publicKey: string, signsKeyLists?: boolean }>} installedKeyList
 * @returns {number}
 */
function nextSerial(listFile, installedKeyList) {
  let bytes;
  try {
    bytes = readFileSync(listFile);
  } catch {
    return 1;
  }
  return readKeyList(bytes, { installedKeys: trustedKeysOf(installedKeyList) }).serial + 1;
}

/**
 * Signs the trusted keys as the next key list. Refused unless the private key is one the app's keys mark
 * `signsKeyLists`: a copy would refuse any other's list.
 * @param {{ privateKeyPem: string, keysFile?: string, listFile?: string }} options
 * @returns {{ serial: number, names: string[] }}
 */
export function signTrustedKeys({ privateKeyPem, keysFile = RELEASE_KEYS_FILE, listFile = SIGNED_KEY_LIST }) {
  const installedKeyList = JSON.parse(readFileSync(keysFile, 'utf8')).keys;
  const serial = nextSerial(listFile, installedKeyList);
  const keys = installedKeyList.map((/** @type {{ name: string, publicKey: string }} */ key) => ({
    name: key.name,
    publicKey: key.publicKey,
  }));
  const listBytes = signKeyList({ serial, keys }, privateKeyPem);
  readKeyList(listBytes, { installedKeys: trustedKeysOf(installedKeyList) });
  writeFileSync(listFile, listBytes);
  return { serial, names: keys.map((key) => key.name) };
}

/** @param {string[]} argv @returns {number} the exit status */
function main([privateKeyFile]) {
  if (!privateKeyFile) {
    console.error('usage: node tools/signKeyList.mjs <backup-private-key-file>');
    return 2;
  }
  try {
    const { serial, names } = signTrustedKeys({ privateKeyPem: readFileSync(privateKeyFile, 'utf8') });
    console.log(`Key list ${serial} is signed: ${names.join(', ')}. Commit tools/signedKeyList.json.`);
    return 0;
  } catch (error) {
    console.error(`No key list was signed: ${/** @type {Error} */ (error).message}`);
    return 1;
  }
}

if (isMain(import.meta.url)) process.exit(main(process.argv.slice(2)));
