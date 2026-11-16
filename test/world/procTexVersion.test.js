// The pack's version names exactly one set of pictures. A device keeps every picture it painted under PACK_VERSION
// (src/world/procTex/procPackCache.js), so a change to what any picture looks like - a recipe, the engine, the
// palette, the catalog, or a use the forges give a record - must come with a new version, or players keep the old
// pictures. This hashes all of that and holds it to the version's recorded law.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { PACK_VERSION } from '../../src/world/procTex/procPackCache.js';
import { packArchives, packUses, summerOf } from '../../src/world/procTex/procPack.js';

const ROOT = fileURLToPath(new URL('../../', import.meta.url));
/** The pack's own code that only keeps, hands on or installs pictures - it changes no picture. */
const KEEPERS = new Set(['procPackCache.js', 'procPackInstall.js', 'procPackWorker.js']);

/** Each version's law: the hash of the pack's painting code and of what it is asked to paint. */
const LAW = {
  pack1: '52ec220bba18e87c52da922ae62aee8cc3f6fb46e7945af50ec5b2e1a0463707',   // the first
  pack2: '97d2432e89c91db78362210b905ead05cc5abdf0f885adb288bb6d8bb09312ae',   // the forges' doors wear their own pictures
  pack3: '0b8fd4a48bd3fb8c522900308c0bb4e3d3f1287b467f321a56e90eb150176535',   // every thing's record shows its original's subject, in its shades
  pack4: '5b468e5f58842260fa1674433ef0b7ee0015d04c8efa998d9ebea3c97a5f2012',   // walls, winter, rooms and paintings to their originals; the forges' new picture uses
  pack5: '3114e38021a4a6435fcfb3dba063e3eb92b6793d021780664017c9aaa347f2e8',   // helpers only their own module reads are no longer exported
  pack6: '5c2e249f30d4bcf7c335c2a992e2ede0e660d6e9ed861c3d2d8dafaf9a5f1ae4',   // pictures the right way up on every forged face; the last records to their originals
  pack7: '79c780d71b2dab016f9395da10c335ae606e7fabbf908ab47f07d9e23bdb76d4',   // the Forge's dungeon sets, all the dungeon texture table reaches, and the way out, painted
  pack8: 'd8c3a8e7c08125f24f85c5489fe50b35f691c59953529f4568d22afc5c78f08b',   // the vaults' ceilings wear their undersides' pictures
};

function packLaw() {
  const dir = join(ROOT, 'src/world/procTex');
  const files = readdirSync(dir, { recursive: true })
    .map((f) => String(f).split('\\').join('/'))
    .filter((f) => f.endsWith('.js') && !KEEPERS.has(f))
    .sort();
  const h = createHash('sha256');
  for (const f of files) h.update(`${f}\n`).update(readFileSync(join(dir, f)));
  const uses = [...packUses()].map(([key, set]) => [key, [...set].sort()]).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
  h.update(JSON.stringify(uses));
  h.update(JSON.stringify(packArchives().map((archive) => [archive, summerOf(archive)])));
  return h.digest('hex');
}

test('procTex version: PACK_VERSION names exactly one set of pictures - change a picture without bumping it and this fails', () => {
  const law = packLaw();
  assert.ok(LAW[PACK_VERSION], `PACK_VERSION is '${PACK_VERSION}' and this file has no law for it - add the row`);
  assert.equal(
    law,
    LAW[PACK_VERSION],
    `THE PACK'S PICTURES CHANGED UNDER '${PACK_VERSION}'.\n` +
      '  Bump PACK_VERSION in src/world/procTex/procPackCache.js and add a row here in the same commit:\n' +
      `      <new version>: '${law}',\n` +
      '  A device keeps the pictures it painted under the version; the old ones would stay on every device.',
  );
});
