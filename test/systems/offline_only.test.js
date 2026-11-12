// A preview build (VITE_OFFLINE_ONLY=1) shares the live game's origin, so it must keep its storage apart and reach no
// server. The pure parts run here with the flag handed in; the doors that read the flag are held by their source.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

import {
  OFFLINE_ONLY,
  OFFLINE_PREFIX,
  ONLINE_PARAMS,
  storeName,
  offlineParams,
  prefixedStorage,
  ownStorage,
} from '../../src/world/offlineOnly.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (rel) => readFileSync(join(ROOT, rel), 'utf8');

/** localStorage's shape over a Map, in insertion order. */
function fakeStorage(entries = []) {
  const map = new Map(entries);
  return {
    map,
    get length() {
      return map.size;
    },
    key: (index) => [...map.keys()][index] ?? null,
    getItem: (key) => (map.has(String(key)) ? map.get(String(key)) : null),
    setItem: (key, value) => void map.set(String(key), String(value)),
    removeItem: (key) => void map.delete(String(key)),
  };
}

test('OFFLINE-ONLY node and the live build have no flag: the prefix is its own word', () => {
  assert.equal(OFFLINE_ONLY, false, 'import.meta.env is undefined in node, so the flag is off');
  assert.equal(OFFLINE_PREFIX, 'preview.next.');
  assert.deepEqual([...ONLINE_PARAMS], ['online', 'realm', 'realmnew', 'server']);
});

test('OFFLINE-ONLY storeName: the live build keeps every name as it is, the preview build prefixes it (mutant: the flag ignored)', () => {
  assert.equal(storeName('project-dagger'), 'project-dagger', 'the default is the flag, off in node');
  assert.equal(storeName('project-dagger', false), 'project-dagger');
  assert.equal(storeName('project-dagger', true), 'preview.next.project-dagger');
  assert.equal(storeName('dagger.online.seat', true), 'preview.next.dagger.online.seat');
});

test('OFFLINE-ONLY offlineParams: the preview build drops every online key and keeps the rest; the live build drops none', () => {
  const live = offlineParams(new URLSearchParams('online=1&realm=r1&realmnew=1&server=wss://x.test&world&load=1'), false);
  assert.equal(String(live), 'online=1&realm=r1&realmnew=1&server=wss%3A%2F%2Fx.test&world=&load=1');
  const params = new URLSearchParams('online=1&realm=r1&realmnew=1&server=wss://x.test&world&load=1');
  assert.equal(offlineParams(params, true), params, 'the same params, edited in place');
  assert.equal(String(params), 'world=&load=1');
});

test('OFFLINE-ONLY prefixedStorage: get, set, remove, key, length and clear stay inside the prefix (mutants: an unprefixed write; a foreign key listed; clear wiping the live keys)', () => {
  const raw = fakeStorage([
    ['dagger.settings', 'live'],
    ['preview.next.dagger.settings', 'preview'],
    ['dagger.save.1', 'live save'],
  ]);
  const view = prefixedStorage(raw, 'preview.next.');
  assert.equal(view.getItem('dagger.settings'), 'preview', 'reads its own key, never the live one');
  assert.equal(view.getItem('dagger.save.1'), null, 'the live save is out of sight');
  assert.equal(view.length, 1);
  assert.equal(view.key(0), 'dagger.settings', 'a key is named without its prefix');
  assert.equal(view.key(1), null);
  assert.equal(view.key(-1), null);
  view.setItem('dagger.save.1', 'preview save');
  assert.equal(raw.map.get('preview.next.dagger.save.1'), 'preview save');
  assert.equal(raw.map.get('dagger.save.1'), 'live save', 'the live save is untouched');
  assert.equal(view.length, 2);
  // the sweep idiom the storage owners use
  const swept = [];
  for (let index = 0; index < view.length; index++) swept.push(view.key(index));
  assert.deepEqual(swept, ['dagger.settings', 'dagger.save.1']);
  view.removeItem('dagger.settings');
  assert.equal(raw.map.get('dagger.settings'), 'live', 'a remove takes its own key alone');
  assert.equal(raw.map.has('preview.next.dagger.settings'), false);
  view.clear();
  assert.equal(view.length, 0);
  assert.deepEqual([...raw.map.keys()], ['dagger.settings', 'dagger.save.1'], 'clear leaves the live keys standing');
});

test('OFFLINE-ONLY ownStorage: the live build hands the storage back itself; the preview build one view per storage; null stays null', () => {
  const raw = fakeStorage();
  assert.equal(ownStorage(raw), raw, 'the default is the flag, off in node');
  assert.equal(ownStorage(raw, false), raw);
  assert.equal(ownStorage(null, false), null);
  assert.equal(ownStorage(undefined, false), null);
  assert.equal(ownStorage(null, true), null);
  const view = ownStorage(raw, true);
  assert.notEqual(view, raw);
  assert.equal(ownStorage(raw, true), view, 'the same view each time, so a caller that compares sees one storage');
  view.setItem('k1', 'v');
  assert.deepEqual([...raw.map.entries()], [['preview.next.k1', 'v']]);
});

/** Every file under `dir` whose source matches `pattern`. */
function filesMatching(dir, pattern) {
  const out = [];
  for (const entry of readdirSync(join(ROOT, dir), { withFileTypes: true })) {
    const rel = `${dir}/${entry.name}`;
    if (entry.isDirectory()) out.push(...filesMatching(rel, pattern));
    else if (entry.name.endsWith('.js') && pattern.test(read(rel))) out.push(rel);
  }
  return out.sort();
}

test('OFFLINE-ONLY every database, cache and channel the game opens is named through storeName (mutant: a new database opened by its bare name)', () => {
  // the game's own doors into IndexedDB and Cache Storage; a new one joins this list once its name is routed
  const opens = filesMatching('src', /\b(?:indexedDB|indexedDBRef|idb)\.open\(|\bcaches\.open\(/).filter((file) => !file.startsWith('src/tools/'));
  assert.deepEqual(opens, ['src/poi/poiFeed.js', 'src/scenes/dataSource.js', 'src/scenes/translationStore.js', 'src/systems/shotGallery.js', 'src/world/roadsCache.js']);
  const names = [
    ['src/scenes/dataSource.js', 'project-dagger'],
    ['src/world/roadsCache.js', 'daggerfall-roads'],
    ['src/world/deepWater/deepWatersBakeCache.js', 'daggerfall-deepwaters'],
    ['src/world/tamriel/tamrielBootCache.js', 'dfo-tamriel-boot'],
    ['src/scenes/translationStore.js', 'daggerfall-translations'],
    ['src/systems/shotGallery.js', 'dagger-shots'],
    ['src/poi/poiFeed.js', 'dagger-poi'],
    ['src/net/oneSeat.js', 'dagger.online.seat'],
  ];
  for (const [file, name] of names) {
    const src = read(file);
    assert.ok(src.includes(`storeName('${name}')`), `${file} names ${name} through storeName`);
    const bare = src.split('\n').filter((line) => line.includes(`'${name}'`) && !line.includes(`storeName('${name}')`) && !/^\s*(\/\/|\*|\/\*\*)/.test(line));
    assert.deepEqual(bare, [], `${file} uses ${name} bare`);
  }
  assert.match(read('src/poi/poiFeed.js'), /caches\.open\(storeName\('dagger-poi'\)\)/, 'the Cache Storage box too');
});

test('OFFLINE-ONLY the doors that read the flag: the browser storage seam, the service, the relay, the boot URL and the menu (mutants: each guard dropped)', () => {
  const seam = read('src/systems/appStorage.js');
  assert.match(seam, /return ownStorage\(globalThis\.localStorage \?\? null\);/);
  assert.match(seam, /return ownStorage\(globalThis\.sessionStorage \?\? null\);/);
  assert.match(read('src/scenes/staffViewHost.js'), /ownStorage\(win\?\.localStorage\)\?\.getItem/);
  assert.match(read('src/scenes/staffViewHost.js'), /ownStorage\(win\?\.localStorage\)\?\.setItem/);
  const account = read('src/net/accountClient.js');
  assert.match(account, /if \(privateRunOn\(\) \|\| OFFLINE_ONLY\) return PRIVATE_NO_SERVICE;/);
  assert.match(account, /base = OFFLINE_ONLY \? PRIVATE_NO_SERVICE : DEFAULT_ACCOUNT_SERVICE/);
  assert.match(read('src/net/online.js'), /this\.url = OFFLINE_ONLY \? null : relayUrl\(url \|\| DEFAULT_SERVER\);/);
  const main = read('src/main.js');
  const drop = main.indexOf('if (OFFLINE_ONLY) publishBootParams(offlineParams(params));');
  assert.ok(drop > main.indexOf('const params = new URLSearchParams(location.search);'), 'after the params are read');
  assert.ok(drop < main.indexOf('return boot'), 'before any scene boots');
  const menu = read('src/ui/enhanced/enhancedMenu.js');
  assert.match(menu, /function paneOnline\(body\) \{\n\s*if \(OFFLINE_ONLY\) \{ body\.append\(empty\([^\n]*\); return; \}/);
  assert.match(menu, /\.append\(OFFLINE_ONLY \? el\('p', 'px-pagenote', previewOfflineText\(\)\) : doorBtn\('online'/);
  assert.match(menu, /onAction = OFFLINE_ONLY \? \(act, \.\.\.rest\) => \{ if \(!String\(act\)\.startsWith\('online'\)\) handler\(act, \.\.\.rest\); \} : handler;/);
});

test('OFFLINE-ONLY the preview\'s other doors: the POI feed asks no service, the menu\'s notice and the stale-chunk reload are the tab\'s own keys', () => {
  assert.match(read('src/poi/poiFeed.js'), /const base = \(\) => \(OFFLINE_ONLY \? null : serviceBase\(\)\);/);
  assert.match(read('src/scenes/testPresetHost.js'), /setRealmNotice\(tabStorage\(\), `The heir could not be born:/);
  const main = read('src/main.js');
  assert.equal((main.match(/ownStorage\(globalThis\.sessionStorage\)\??\.(getItem|setItem|removeItem)\(RELOAD_KEY/g) ?? []).length, 3, 'the reload\'s flag read, set and cleared in the prefixed view');
});

test('OFFLINE-ONLY prefixedStorage keeps its keys between writes: a sweep reads the real storage once; a write through it, or the real storage\'s size moving, reads it again', () => {
  const real = fakeStorage([['live.a', '1'], [`${OFFLINE_PREFIX}x`, '2'], [`${OFFLINE_PREFIX}y`, '3']]);
  let reads = 0;
  const key = real.key;
  real.key = (i) => { reads++; return key(i); };
  const view = prefixedStorage(real, OFFLINE_PREFIX);
  const sweep = () => { const out = []; for (let i = 0; i < view.length; i++) out.push(view.key(i)); return out; };
  assert.deepEqual(sweep(), ['x', 'y']);
  assert.equal(reads, 3, 'one pass over the real storage for the whole sweep');
  sweep();
  assert.equal(reads, 3, 'and none for the next');
  view.setItem('z', '4');
  assert.deepEqual(sweep(), ['x', 'y', 'z'], 'a write through the view is seen');
  real.removeItem(`${OFFLINE_PREFIX}x`);
  assert.deepEqual(sweep(), ['y', 'z'], 'the real storage\'s size moved: read again');
  real.setItem('live.b', '5');
  assert.deepEqual(sweep(), ['y', 'z']);
  view.clear();
  assert.deepEqual(sweep(), []);
  assert.deepEqual([...real.map.keys()], ['live.a', 'live.b'], 'clear keeps the live keys');
});
