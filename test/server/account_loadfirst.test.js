// @ts-check
// A file of the account service that reads another file's table as it loads fails when the two import each other
// and the wrong one is loaded first. The service's own first file hides that; a test or a tool that starts
// elsewhere meets it. So each file is loaded as the first of a fresh thread.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { Worker } from 'node:worker_threads';
import { availableParallelism } from 'node:os';

const FOLDER = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'server-account', 'src');

// The files that do not load first yet. The list only gets shorter: a file made to load is taken off it.
const NOT_YET = ['staffCases.js', 'staffHidden.js', 'staffMonsters.js', 'staffRealm.js'];

const PROBE = `
const { parentPort, workerData } = require('node:worker_threads');
import(workerData).then(() => parentPort.postMessage(''), (err) => parentPort.postMessage(String((err && err.message) || err)));
`;

/** What loading `file` first says: nothing, or the error. @param {string} file @returns {Promise<string>} */
const loadFirst = (file) =>
  new Promise((resolve) => {
    const worker = new Worker(PROBE, { eval: true, workerData: pathToFileURL(join(FOLDER, file)).href, stdout: true, stderr: true });
    const done = (/** @type {string} */ said) => {
      resolve(said);
      void worker.terminate();
    };
    worker.once('message', done);
    worker.once('error', (err) => done(String(err?.message ?? err)));
  });

test('every file of the account service loads as the first file of a thread, but the few listed', async () => {
  const files = readdirSync(FOLDER).filter((name) => name.endsWith('.js')).sort();
  assert.ok(files.length > 100, 'the folder was read');
  /** @type {Record<string, string>} */
  const said = {};
  const lanes = Array.from({ length: Math.min(8, availableParallelism()) }, async () => {
    for (let file = files.shift(); file; file = files.shift()) said[file] = await loadFirst(file);
  });
  await Promise.all(lanes);
  const failed = Object.keys(said).filter((file) => said[file] !== '').sort();
  for (const file of failed) assert.match(said[file], /before initialization/, `${file} fails for another reason: ${said[file]}`);
  assert.deepEqual(failed, NOT_YET, `a file reads a table of a file that is still loading. Keep such a table in a file that imports none of the service (siteRoutes.js is one): ${failed.map((file) => `${file}: ${said[file]}`).join('; ')}`);
});
