// Makes a release signing key: an Ed25519 pair whose private half goes to a file outside the repository and whose
// public half joins the keys the desktop app trusts (app/lib/releaseKeys.json). The private half is never printed.
//   node tools/releaseKey.mjs <name> <private-key-file>
// Make two: `main`, which the release's signing job holds, and `backup`, kept offline. The app trusts both, so a key
// that is lost or leaked is replaced by a release signed with the other one.
import { generateKeyPairSync } from 'node:crypto';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, isAbsolute, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';
import { isMain } from './lib/isMain.mjs';

const require = createRequire(import.meta.url);
const { releaseKeyId } = require('../app/lib/releaseSignature.cjs');

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
/** The public keys the desktop app ships with. */
export const RELEASE_KEYS_FILE = join(ROOT, 'app/lib/releaseKeys.json');
/** A key's name: short, lowercase, such as main or backup. */
const KEY_NAME = /^[a-z][a-z0-9-]{0,31}$/;

/** Whether `path` lies inside the folder `root`. @param {string} root @param {string} path */
const isInside = (root, path) => {
  const fromRoot = relative(resolve(root), path);
  return fromRoot === '' || (!fromRoot.startsWith('..') && !isAbsolute(fromRoot));
};

/**
 * Makes a key: its private half written to `privateKeyFile` as a PEM only its owner may read, and never over a file
 * that is there; its public half added to the keys file under `name`.
 * @param {{ name: string, privateKeyFile: string, keysFile?: string, root?: string }} options `root` is the
 *   repository the private half must stay out of
 * @returns {{ id: string, publicKey: string }} the key's id, as a statement names it, and its public half
 */
export function makeReleaseKey({ name, privateKeyFile, keysFile = RELEASE_KEYS_FILE, root = ROOT }) {
  if (!KEY_NAME.test(name ?? '')) throw new Error('name the key in lowercase letters, digits and hyphens, such as main');
  const target = resolve(privateKeyFile);
  if (isInside(root, target)) throw new Error('the private key must be written outside the repository');
  if (existsSync(target)) throw new Error(`${target} already exists, and a key is never written over another`);
  const trusted = JSON.parse(readFileSync(keysFile, 'utf8'));
  if (trusted.keys.some((key) => key.name === name)) throw new Error(`a key named ${name} is already trusted`);
  const { publicKey, privateKey } = generateKeyPairSync('ed25519');
  const publicKeyText = publicKey.export({ format: 'jwk' }).x;
  writeFileSync(target, privateKey.export({ format: 'pem', type: 'pkcs8' }), { mode: 0o600, flag: 'wx' });
  trusted.keys.push({ name, publicKey: publicKeyText });
  writeFileSync(keysFile, `${JSON.stringify(trusted, null, 2)}\n`);
  return { id: releaseKeyId(publicKeyText), publicKey: publicKeyText };
}

/** @param {string[]} argv @returns {number} the exit status */
function main([name, privateKeyFile]) {
  if (!name || !privateKeyFile) {
    console.error('usage: node tools/releaseKey.mjs <name> <private-key-file>');
    return 2;
  }
  try {
    const { id } = makeReleaseKey({ name, privateKeyFile });
    const target = resolve(privateKeyFile);
    console.log(`Key ${name} (${id}) is made. Its private half is in ${target}.`);
    console.log('app/lib/releaseKeys.json now trusts it. Commit that file.');
    if (name === 'main') {
      console.log(`Hand it to the signing job: gh secret set RELEASE_SIGNING_KEY --env release-signing < "${target}"`);
    }
    return 0;
  } catch (error) {
    console.error(error.message);
    return 1;
  }
}

if (isMain(import.meta.url)) process.exit(main(process.argv.slice(2)));
