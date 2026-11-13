// The forge's render merge (tools/sprite-forge/fanout.py `_merge_index`): a shard's index laid over the tree's. Run in
// Python, where the forge runs; skipped where there is none.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const FORGE = fileURLToPath(new URL('../../tools/sprite-forge/', import.meta.url));
const python = spawnSync('python3', ['--version']).status === 0;

/** `_merge_index(base, theirs, began)` in Python, its answer as JSON. */
function mergeIndex(base, theirs, began) {
  const code = `import importlib.util, json, sys
spec = importlib.util.spec_from_file_location('fanout', 'fanout.py'); fo = importlib.util.module_from_spec(spec); spec.loader.exec_module(fo)
a = json.load(sys.stdin); print(json.dumps(fo._merge_index(a['base'], a['theirs'], a['began'])))`;
  const run = spawnSync('python3', ['-I', '-c', code], { cwd: FORGE, input: JSON.stringify({ base, theirs, began }), encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout);
}

test('FF1: a merge lets go of a layer\'s cell its shard let go (its strip now fits the animation\'s own), but keeps one drawn anew since and every other (mutant: cells only ever added)', { skip: !python && 'no python3' }, () => {
  const cells = (o) => ({ bodies: { male: { layers: { sheath: ['death', 'fallen'] }, cells: o } } });
  const began = cells({ sheath: { death: { cell: [9, 9] }, fallen: { cell: [8, 8] } }, other: { death: { cell: [7, 7] } } });
  const theirs = cells({ other: { death: { cell: [7, 7] } } });
  const base = cells({ sheath: { death: { cell: [9, 9] }, fallen: { cell: [5, 5] } }, other: { death: { cell: [7, 7] } } });
  assert.deepEqual(mergeIndex(base, theirs, began).bodies.male.cells, { sheath: { fallen: { cell: [5, 5] } }, other: { death: { cell: [7, 7] } } });
  const gone = cells({ sheath: { death: { cell: [9, 9] } } });
  assert.deepEqual(mergeIndex(structuredClone(gone), cells({}), gone).bodies.male.cells, {}, 'a layer with no cell left has none');
});

test('FF2: a plan takes the armour one set a run, every metal and every guild\'s, read from armour.py (mutant: the guilds never planned)', { skip: !python && 'no python3' }, () => {
  const code = `import importlib.util, json
spec = importlib.util.spec_from_file_location('fanout', 'fanout.py'); fo = importlib.util.module_from_spec(spec); spec.loader.exec_module(fo)
print(json.dumps(fo.armour_sets()))`;
  const run = spawnSync('python3', ['-I', '-c', code], { cwd: FORGE, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  const sets = JSON.parse(run.stdout);
  for (const set of ['Leather', 'Chain', 'Iron', 'Daedric', 'Thieves', 'Brotherhood', 'Mages', 'Fighters', 'Knights']) assert.ok(sets.includes(set), set);
  assert.equal(new Set(sets).size, sets.length, 'each once');
});

test('FF3: a shard is drawn only where the bare body is drawn in its animations (shard-first), and a group done is done for the code that drew it', { skip: !python && 'no python3' }, () => {
  const code = `import importlib.util, json, sys, tempfile, os, argparse
spec = importlib.util.spec_from_file_location('fanout', 'fanout.py'); fo = importlib.util.module_from_spec(spec); spec.loader.exec_module(fo)
d = tempfile.mkdtemp(); shard = os.path.join(d, 'shard-0.json')
json.dump({'runs': [{'body': 'male', 'set': 'classic', 'layers': ['sword'], 'anims': ['no_such_move'], 'cost': 1}]}, open(shard, 'w'))
try:
    fo.run(argparse.Namespace(shard=shard, jobs=1, out=d, until=0, group=fo.GROUP))
    print('ran')
except SystemExit as e:
    print(str(e))
src = open('fanout.py').read()
print('code-keyed' if "r['anims'], code]" in src else 'unkeyed')`;
  const run = spawnSync('python3', ['-I', '-c', code], { cwd: FORGE, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  const [said, keyed] = run.stdout.trim().split('\n');
  assert.match(said, /the bare body is not drawn in \[\('male', 'no_such_move'\)\]: run and commit shard-first\.json/, 'refused, not drawn on no body');
  assert.equal(keyed, 'code-keyed');
});
