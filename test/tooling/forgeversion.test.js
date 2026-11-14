// The forge's drawing version (tools/sprite-forge/rendercache.py VERSION): a strip's key holds keys/version.json's
// numbers, never the forge's code, so the file records the code's digest beside them. Where the code moves, its
// author raises `draw` (or `cloth`) if it draws differently, and records the digest either way.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const FORGE = fileURLToPath(new URL('../../tools/sprite-forge/', import.meta.url));
const CACHE = readFileSync(join(FORGE, 'rendercache.py'), 'utf8');

/** A tuple of file names in rendercache.py (`CORE = ('layers.py', ...)`). */
const namesOf = (name) => [...CACHE.match(new RegExp(`^${name} = \\(([^)]*)\\)`, 'm'))[1].matchAll(/'([^']+)'/g)].map((m) => m[1]);

/** rendercache.py `sources`: each file's name and bytes, in order, as one SHA-1. */
function sources(names) {
  const h = createHash('sha1');
  for (const n of names) {
    const path = join(FORGE, n);
    if (!existsSync(path)) continue;
    h.update(n);
    h.update(readFileSync(path));
  }
  return h.digest('hex');
}

test('FV1: keys/version.json records the forge code it was raised for - raise draw or cloth where the code draws differently, then python3 tools/sprite-forge/rendercache.py --record', () => {
  const version = JSON.parse(readFileSync(join(FORGE, 'keys', 'version.json'), 'utf8'));
  assert.ok(Number.isInteger(version.draw) && version.draw > 0 && Number.isInteger(version.cloth) && version.cloth > 0, 'draw and cloth are versions');
  assert.ok(namesOf('CORE').includes('layers.py') && namesOf('CLOTH').includes('drape.py'), 'the code lists read');
  assert.equal(version.core, sources(namesOf('CORE')), 'the drawing code moved: raise draw if it draws differently, then --record');
  assert.equal(version.cloth_code, sources(namesOf('CLOTH')), 'the cloth code moved: raise cloth if it hangs differently, then --record');
});

test('FV2: a key holds the version, never the code - no key is made from the code\'s own digest', () => {
  const layers = readFileSync(join(FORGE, 'layers.py'), 'utf8');
  assert.doesNotMatch(layers, /rendercache\.sources\(/, 'layers.py keys by VERSION');
  assert.match(layers, /\('forge', rendercache\.VERSION\['draw'\]\)/);
  assert.match(CACHE, /def plain\(name\)/, 'a name hashed without Blender\'s .001');
});
