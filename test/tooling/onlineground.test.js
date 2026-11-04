// The online ground in node (tools/lib/onlineGround.mjs), which tools/settlementRevise.mjs lays its plans on. Every
// field the world host posts in a pixel's job is answered by it, composed or named as no plan's to read, so a new kernel
// input cannot leave the revise tool on another ground unseen. With ARENA2: it loads, the Bay fits the player's picture,
// and a Bay village grows on Basic Roads with the room's switches. Pins mutation-checked (tools/mutants/onlineground.json).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { ONLINE_JOB_FIELDS } from '../../tools/lib/onlineGround.mjs';

/** The top-level keys of the first object literal after `marker` in `src`, comments dropped. */
function jobKeys(src, marker) {
  const at = src.indexOf(marker);
  assert.ok(at >= 0, `${marker} is in the source`);
  const keys = [];
  let depth = 0, token = '', expectKey = true, quote = null;
  for (let i = at + marker.length; i < src.length; i++) {
    const c = src[i];
    if (quote) { if (c === '\\') i++; else if (c === quote) quote = null; continue; }
    if (c === '/' && src[i + 1] === '/') { while (i < src.length && src[i] !== '\n') i++; continue; }
    if (c === '\'' || c === '"' || c === '`') { quote = c; continue; }
    if ('([{'.includes(c)) { depth++; continue; }
    if (')]}'.includes(c)) { if (depth === 0) break; depth--; continue; }
    if (depth > 0) continue;
    if (expectKey && /[\w$]/.test(c)) { token += c; continue; }
    if (expectKey && token && (c === ':' || c === ',' || /\s/.test(c))) { keys.push(token); token = ''; expectKey = c === ','; continue; }
    if (c === ',') { expectKey = true; token = ''; }
  }
  if (token) keys.push(token);
  return keys;
}

test('the online ground answers every field the world host posts in a pixel\'s job: composed, or named as no plan\'s to read (mutant: a field unanswered)', () => {
  const posted = jobKeys(readFileSync(new URL('../../src/scenes/pixelBuild.js', import.meta.url), 'utf8'), 'await terrainGen.generate({');
  assert.ok(posted.length > 12 && posted.includes('growth') && posted.includes('jungle'), `the job's fields (${posted.join(', ')})`);
  assert.deepEqual([...posted].sort(), Object.keys(ONLINE_JOB_FIELDS).sort());
  const reasons = Object.entries(ONLINE_JOB_FIELDS).filter(([, v]) => v !== 'composed');
  for (const [k, why] of reasons) assert.ok(why.length > 12, `${k}: a reason`);
  const own = jobKeys(readFileSync(new URL('../../tools/lib/onlineGround.mjs', import.meta.url), 'utf8'), 'return terrainGen.generate({');
  const composed = Object.keys(ONLINE_JOB_FIELDS).filter((k) => ONLINE_JOB_FIELDS[k] === 'composed');
  assert.deepEqual([...own].sort(), composed.sort(), 'the ground\'s own job holds what it says it composes, and nothing else');
});

test('the revise tool stands on the online ground alone: no network, climate or ground of its own (mutant: the archive\'s network back)', () => {
  const src = readFileSync(new URL('../../tools/settlementRevise.mjs', import.meta.url), 'utf8');
  assert.match(src, /ground = await loadOnlineGround\(A2\);/);
  assert.equal((src.match(/await ground\.ground\(/g) ?? []).length, 2, 'a published row\'s pixel and a grown town\'s');
  assert.doesNotMatch(src, /buildRoadsFromArchives|CLIMATES\.Woodlands|generatePixelTerrain/);
});

const ARENA2 = process.env.ARENA2_PATH;
const HAVE = !!ARENA2 && existsSync(join(ARENA2, 'MAPS.BSA'));
test('the online ground with ARENA2: the Bay fits the player\'s picture as the atlas does, the network is Basic Roads\' with the room\'s rivers and smoothing, and a Bay village grows on it (mutants: the room\'s switches, the boot\'s repairs)', { skip: HAVE ? false : 'ARENA2_PATH not set' }, async () => {
  const { loadOnlineGround } = await import('../../tools/lib/onlineGround.mjs');
  const { growthJobAt } = await import('../../src/world/settlement/townGrowthJob.js');
  const g = await loadOnlineGround(/** @type {string} */ (ARENA2));
  const net = g.terrainGen.roads();
  assert.deepEqual([net.source, net.water, net.smooth], ['basic-roads', true, true]);
  assert.ok(g.maps.climatePak.undilated, 'the coastal climates dilated, as the boot does');
  const town = g.world.places.all().map((p) => ({ p, loc: g.locationAt(p.px, p.py) })).find(({ p, loc }) => loc?.name === 'Atriga' && growthJobAt(loc, p.px, p.py));
  assert.ok(town, 'Atriga, a village of the Alik\'r');
  const out = await g.ground(town.loc, town.p.px, town.p.py);
  assert.ok(out.withRoads && out.settlement?.growth, 'it grows on its roads');
  assert.deepEqual(out.settlement.input.roads, [88.5, 178.5, 271.5, 316.5], 'the bearings its four roads leave by: east, south, west and north-west, as painted (no ring round it, no way in read as a road)');
  // past the Bay (TAMRIEL-WIDE): a town of Cyrodiil grows on the roads the places host lays there, once they have landed
  const place = g.world.places.all().find((p) => p.px === 2643 && p.py === 1018), far = place ? { p: place, loc: g.world.tamriel?.provinceQuestPlaces.standAt(place.px, place.py) } : null;
  assert.equal(far?.loc?.name, 'Medorus', 'a town of Cyrodiil');
  const there = await g.ground(far.loc, far.p.px, far.p.py);
  assert.ok(there.withRoads && there.settlement?.growth, 'it grows on its roads');
  assert.equal(there.settlement.layout.layout, 'ribbon', 'along them');
  assert.deepEqual(there.settlement.input.roads, [20.5, 291.5], 'its two roads out');
});
