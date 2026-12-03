// What the account service's deploy stands on, held where a test can hold it: the migrations' numbers, the tool that
// mints its signing pair, the Worker's entrypoint and its bundle, and the import walk that says what a service runs
// (infra/realm/runningCode.mjs). The deploy itself is the box's (realm-stack.sh, test/tooling/boxdeploy.test.js).
// The two pins that matter most are the destructive ones: a pair minted again signs out every token in flight, and a
// migration applied twice fails on its ALTER TABLE.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { join, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { tmpdir } from 'node:os';
import { graph } from '../importGraph.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const rd = (p) => readFileSync(join(root, p), 'utf8');
const TOOL = 'tools/mintIdentityKeys.mjs';

/** The prefixes two branches both used before they met, each kept on both sides: a database's ledger keys a migration
 *  by its whole name, and both of each pair were applied under these names, so renaming either would apply it again. */
const SHARED_BEFORE_THE_BRANCHES_MET = Object.freeze(['0212', '0213', '0214', '0215', '0216', '0217', '0218', '0219', '0220', '0221', '0222', '0223', '0224']);

test('MIGRATION-PREFIX: every migration\'s four-digit prefix is its own, and each is the one before it plus one', () => {
  // Two branches that each add migrations take the same next numbers, and git merges them without a word: the names
  // differ, so nothing conflicts. Both of a pair would apply, in name order rather than the order they were written.
  // A merge renumbers its side's migrations past the other's; this is the pin that makes forgetting it red.
  const dir = 'server-account/migrations';
  const files = readdirSync(join(root, dir)).filter((f) => f.endsWith('.sql')).sort();
  assert.deepEqual(files.filter((f) => !/^\d{4}_[a-z0-9_]+\.sql$/.test(f)), [], 'a migration not named NNNN_name.sql');
  const byPrefix = new Map();
  for (const f of files) byPrefix.set(f.slice(0, 4), [...(byPrefix.get(f.slice(0, 4)) ?? []), f]);
  const shared = [...byPrefix].filter(([, named]) => named.length > 1);
  assert.deepEqual(shared.filter(([prefix, named]) => !SHARED_BEFORE_THE_BRANCHES_MET.includes(prefix) || named.length > 2).map(([, named]) => named.join(' + ')), [],
    'two migrations share a prefix - renumber the merged side\'s past the other\'s');
  assert.deepEqual(shared.map(([prefix]) => prefix), [...SHARED_BEFORE_THE_BRANCHES_MET], 'each pair kept is still a pair');
  const nums = [...byPrefix.keys()].map(Number);
  assert.equal(nums[0], 1, 'the first migration is not 0001');
  const gaps = nums.filter((n, i) => i > 0 && n !== nums[i - 1] + 1).map((n) => `${String(n).padStart(4, '0')} after ${String(nums[nums.indexOf(n) - 1]).padStart(4, '0')}`);
  assert.deepEqual(gaps, [], 'a migration is not the one before it plus one');
});

test('ACC1-CI: --pipe emits ONE pair, private first, and there is no way to ask for half', async () => {
  // Run the real tool. Two lines, in the documented order, and they must be each other's halves: the failure this
  // prevents is a service that signs with a key its own /v1/pubkey disowns, which looks exactly like a forged token.
  const out = execFileSync('node', [join(root, TOOL), '--pipe'], { encoding: 'utf8' });
  const lines = out.split('\n').filter((l) => l !== '');
  assert.equal(lines.length, 2, `--pipe emitted ${lines.length} lines; the stack reads exactly two`);
  const [priv, pub] = lines;

  const { subtle } = globalThis.crypto;
  const msg = new TextEncoder().encode('the two halves are one pair');
  const sk = await subtle.importKey('pkcs8', Buffer.from(priv, 'base64'), { name: 'Ed25519' }, false, ['sign']);
  const vk = await subtle.importKey('raw', Buffer.from(pub, 'base64url'), { name: 'Ed25519' }, false, ['verify']);
  const sig = await subtle.sign({ name: 'Ed25519' }, sk, msg);
  assert.ok(await subtle.verify({ name: 'Ed25519' }, vk, sig, msg),
    'the private half and the public half printed by ONE run are not a pair - the order may have flipped');

  // The order is the contract: the stack reads private, then public. Swapped, the public half would be stored as the
  // secret and every token would be unsignable, so ask which is which rather than trusting the shape.
  assert.ok(priv.length > pub.length, 'a PKCS8 private key is longer than a raw public key - these look swapped');

  // There is no single-half flag: two calls would mint two unrelated pairs.
  const tool = rd(TOOL);
  assert.doesNotMatch(tool, /'--private'|'--public'/,
    'the tool offers a way to ask for one half alone, which mints two unrelated pairs across two calls');
  assert.doesNotMatch(tool, /writeFile|appendFile|createWriteStream/, 'the key tool writes a key to disk');
});

test('AUDIT-ACC F2: the Worker entrypoint exports ONLY a handler, or workerd will not start', () => {
  // In a module Worker every named export of the entrypoint is read as an entrypoint (a WorkerEntrypoint, a Durable
  // Object, a Workflow), and a plain string or Set is not one: workerd refuses to start, before a single request.
  // No node test can see it, since a pin that imports those names proves only that they exist.
  const entry = rd('server-account/src/index.js');
  const named = [...entry.matchAll(/^export\s+(?!default\b)(\w+)\s+(\w+)/gm)];
  assert.deepEqual(named.map((m) => m[2]), [],
    `server-account/src/index.js has named exports (${named.map((m) => m[2]).join(', ')}) - workerd reads each as an entrypoint and refuses to start`);
  assert.match(entry, /^export default \{/m, 'the entrypoint no longer exports a handler at all');

  // The relay is the control: it exports `default` and Durable Object classes, and a class is a legal entrypoint. So
  // the pin forbids named value exports, not named exports outright.
  const relay = rd('server/src/index.js');
  assert.match(relay, /^export default \{/m);
  const relayNamed = [...relay.matchAll(/^export\s+(?!default\b)(\w+)\s+(\w+)/gm)];
  assert.ok(relayNamed.length > 0 && relayNamed.every((m) => m[1] === 'class'),
    'the relay entrypoint grew a non-class named export - the same startup failure is one deploy away');
});

test('IMPORT-GRAPH1: the walk is what the bundler bundles - each Worker\'s graph is exactly the files esbuild bundles from its entry, a JSON table a leaf; the relay\'s order is the hash\'s (mutants: a re-export unread; a named re-export unread; a dynamic import unread; a table parsed; a package walked)', async () => {
  // tools/lib/importGraph.mjs parses each file: a regex over the text once let a stray `/*` in a line comment swallow
  // the account Worker's imports of nine files. Held here to the bundler itself: the Workers are bundled with esbuild,
  // so its inputs ARE the Worker.
  const { build } = await import('esbuild');
  for (const entry of ['server/src/index.js', 'server-account/src/index.js']) {
    const r = await build({ entryPoints: [entry], bundle: true, write: false, metafile: true, format: 'esm', platform: 'neutral', logLevel: 'silent', external: ['cloudflare:*', 'node:*'], loader: { '.json': 'json' } });
    const bundled = Object.keys(r.metafile.inputs).filter((f) => !f.includes('node_modules')).sort();
    assert.deepEqual([...graph(entry)].sort(), bundled, `${entry}: the walk and the bundle`);
  }
  const account = graph('server-account/src/index.js');
  for (const f of ['src/systems/party/partyScale.js', 'src/systems/books.js', 'src/formats/rscTable.js', 'src/systems/loot/lootThemes.js']) assert.ok(account.includes(f), `${f}: one of the nine the comment hid`);
  assert.ok(account.some((f) => f.endsWith('.json')), 'a JSON table the Worker imports is in the graph, a leaf');
  // every shape the walk reads, in one fixture: the stray `/*`, an import, a re-export, a literal dynamic import(), a
  // double-quoted specifier, a JSON leaf, a named re-export and a built-in the bundler leaves outside (never walked),
  // in the order they are written; a block comment's text never walked
  const dir = 'test/fixtures/importgraph/';
  assert.deepEqual(graph(dir + 'entry.js'), ['entry.js', 'a.js', 'b.js', 'c.js', 'e.js', 'd.json', 'f.js'].map((f) => dir + f));
  const fx = await build({ entryPoints: [dir + 'entry.js'], bundle: true, write: false, metafile: true, format: 'esm', platform: 'neutral', logLevel: 'silent', external: ['node:*'], loader: { '.json': 'json' } });
  assert.deepEqual([...graph(dir + 'entry.js')].sort(), Object.keys(fx.metafile.inputs).sort(), 'the fixture: the walk and the bundle');
});

test('INT1 (its audit): THE ACCOUNT WORKER LOADS WHERE A MODULE\'S URL IS NO URL - bundled as wrangler bundles it, `import.meta.url` undefined (a Worker need not have one), and imported: nothing the item law carries into the Worker reads it as it loads (the audit: comeSailAwayModels.js made its model URLs so, through the boats\' items - "TypeError: Invalid URL", the deploy\'s start refused)', async () => {
  const { build } = await import('esbuild');
  const r = await build({
    entryPoints: [fileURLToPath(new URL('../../server-account/src/index.js', import.meta.url))], bundle: true, format: 'esm', write: false,
    platform: 'neutral', define: { 'import.meta.url': 'undefined' }, logLevel: 'silent',
  });
  const dir = mkdtempSync(join(tmpdir(), 'worker-'));
  const file = join(dir, 'worker.mjs');
  writeFileSync(file, r.outputFiles[0].text);
  try {
    const m = await import(pathToFileURL(file).href);
    assert.equal(typeof m.default?.fetch, 'function', 'the Worker\'s fetch, loaded');
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
