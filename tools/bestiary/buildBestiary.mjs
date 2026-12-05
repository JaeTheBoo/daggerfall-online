// @ts-check
// npm run bestiary:build - THE BESTIARY'S NUMBERS: every enemy rolled through the game's own loot code many thousand
// times in every place, at every Luck, level and Renown the page offers, its stats read off a foe built as the game
// builds one, and the game's rules beside them, written to the file the staff site's Bestiary tab reads
// (server-account/src/staffBestiaryData.json). Lanes run in parallel workers, each on a fresh copy of the game.
// Needs ARENA2_PATH. --quick rolls a twentieth of the bodies, for a check; --out=<file> writes elsewhere.
//
//     ARENA2_PATH=/path/to/arena2 node tools/bestiary/buildBestiary.mjs [--quick] [--out=file]
import { Worker } from 'node:worker_threads';
import { availableParallelism } from 'node:os';
import { writeFileSync } from 'node:fs';
import { execSync } from 'node:child_process';
import { arena2PathOf } from './lootGame.mjs';
import { bestiaryLanes } from './bestiaryLanes.mjs';
import { mergeBestiary } from './mergeBestiary.mjs';

const DEFAULT_OUT = 'server-account/src/staffBestiaryData.json';
const argumentValue = (name) => process.argv.find((argument) => argument.startsWith(`--${name}=`))?.slice(name.length + 3);
const quick = process.argv.includes('--quick');
const scale = quick ? 0.05 : Number(argumentValue('scale') ?? 1);
const out = argumentValue('out') ?? DEFAULT_OUT;
const arena2Path = arena2PathOf();

/** A lane's seed from its name (FNV-1a), so a rerun of the same code gives the same numbers. */
function seedOf(name) {
  let hash = 0x811c9dc5;
  for (let i = 0; i < name.length; i++) hash = Math.imul(hash ^ name.charCodeAt(i), 0x01000193) >>> 0;
  return hash;
}

/** Run one job in a fresh worker. */
function runJob(workerData) {
  return new Promise((resolve, reject) => {
    const worker = new Worker(new URL('./laneWorker.mjs', import.meta.url), { workerData });
    worker.once('message', resolve);
    worker.once('error', reject);
    worker.once('exit', (code) => {
      if (code !== 0) reject(new Error(`a bestiary worker stopped with code ${code}`));
    });
  });
}

const lanes = bestiaryLanes(scale);
const workers = Math.max(1, availableParallelism() - 1);
const started = Date.now();
console.log(`bestiary: ${lanes.length} lanes on ${workers} workers${quick ? ' (quick)' : ''}`);
const statsJob = runJob({ job: 'stats', arena2Path, seed: seedOf('stats'), kitSamples: quick ? 40 : 400, metalDropCalls: quick ? 1000 : 20000 });
/** @type {Map<string, any>} */
const results = new Map();
let next = 0;
let done = 0;
async function worker() {
  while (next < lanes.length) {
    const lane = lanes[next++];
    results.set(lane.id, await runJob({ job: 'lane', arena2Path, seed: seedOf(lane.id), lane }));
    done++;
    if (done % 10 === 0 || done === lanes.length) console.log(`bestiary: ${done}/${lanes.length} lanes, ${Math.round((Date.now() - started) / 1000)} s`);
  }
}
await Promise.all(Array.from({ length: workers }, worker));
const { rows, rules } = /** @type {any} */ (await statsJob);
let commit = null;
try {
  commit = execSync('git rev-parse --short HEAD', { encoding: 'utf8' }).trim();
} catch {
  commit = null;
}
const data = mergeBestiary({
  lanes: results,
  stats: rows,
  rules,
  generated: { at: new Date().toISOString().slice(0, 10), commit, scale, bodies: { outdoors: Math.round(20000 * scale), luckStep: Math.round(8000 * scale), place: Math.round(4000 * scale), grid: Math.round(3000 * scale) } },
});
writeFileSync(out, `${JSON.stringify(data)}\n`);
console.log(`bestiary: wrote ${out} (${Math.round(JSON.stringify(data).length / 1024)} KB) in ${Math.round((Date.now() - started) / 1000)} s`);
