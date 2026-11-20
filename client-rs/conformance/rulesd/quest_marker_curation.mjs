// quest/markerCuration.js against crates/dfo-rulesd/src/systems/quest/marker_curation.rs: the curated spot of every
// listed marker and of near misses (another record, position, pack, an unserved block), a site's markers curated in
// place, and the mended foe spot of a parsed quest's Places.
import { CURATED_QUEST_MARKERS, curatedMarkerSpot, curateSiteMarkers, mendedFoeSpot } from '../../../src/systems/quest/markerCuration.js';
import { registerWorldDataAsset, _resetWorldDataReplacement } from '../../../src/formats/worldData/worldDataReplacement.js';
import { parseQuest } from './quest_kit.mjs';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const rnd = mulberry32(6060);
const b = (p) => rnd() < p;
const n = (k) => Math.floor(rnd() * k);
const pick = (a) => a[n(a.length)];
const UNIT = 0.025;

/** The asset registry holding these (pack, file) pairs alone. */
function packs(list) {
  _resetWorldDataReplacement();
  for (const [vendor, file] of list) registerWorldDataAsset(file, {}, null, { vendor });
}

/** A listed marker, or a near miss of one. */
function probe() {
  const d = pick(CURATED_QUEST_MARKERS);
  const [vendor, block, record] = pick(d.where);
  const m = pick(d.markers);
  const c = {
    block: { name: block, servedName: null, fromWorldData: true },
    record,
    texture: m.record,
    at: [...m.at],
    packs: [[vendor, `${block}.json`]],
  };
  const miss = n(9);
  if (miss === 0) c.texture = m.record === 11 ? 18 : 11;
  if (miss === 1) c.at[n(3)] += pick([1, -1]);
  if (miss === 2) c.packs = [[vendor === 'beautiful-cities' ? 'beautiful-villages' : 'beautiful-cities', `${block}.json`]];
  if (miss === 3) c.block.fromWorldData = false;
  if (miss === 4) c.block = { name: 'OTHER.RMB', servedName: block, fromWorldData: true };
  if (miss === 5) c.block = { name: block, servedName: 'OTHER.RMB', fromWorldData: true };
  if (miss === 6) c.record = record + 1;
  if (miss === 7) c.packs = [];
  return c;
}

for (let k = 0; k < 300; k++) {
  const c = probe();
  packs(c.packs);
  add('curatedMarkerSpot', [c], curatedMarkerSpot(c.block, c.record, c.texture, ...c.at));
}
packs([]);
add('curatedMarkerSpot', [{ block: null, record: 0, texture: 11, at: [0, 0, 0], packs: [] }], curatedMarkerSpot(null, 0, 11, 0, 0, 0));

const flat = (at) => ({ x: at[0] * UNIT, y: -at[1] * UNIT, z: at[2] * UNIT });
for (let k = 0; k < 150; k++) {
  const c = probe();
  packs(c.packs);
  const d = CURATED_QUEST_MARKERS.find((x) => x.where.some(([, bl, r]) => bl === (c.block.servedName ?? c.block.name) && r === c.record));
  const at = () => (b(0.5) && d ? pick(d.markers).at : [n(400) - 200, n(200) - 100, n(400) - 200]);
  const mk = (type) => ({ markerType: type, at: at() });
  const sd = {
    spawns: Array.from({ length: n(3) }, () => mk(11)),
    items: Array.from({ length: n(3) }, () => mk(18)),
    selected: b(0.2) ? null : mk(pick([11, 18])),
  };
  const js = (m) => ({ markerType: m.markerType, flatPosition: flat(m.at) });
  const site = {
    questSpawnMarkers: sd.spawns.map(js),
    questItemMarkers: sd.items.map(js),
    selectedMarker: sd.selected ? js(sd.selected) : undefined,
  };
  const moved = curateSiteMarkers(site, c.block, c.record);
  const read = (m) => [m.flatPosition, m.curatedFrom ?? null];
  add('curateSiteMarkers', [c, sd], {
    moved,
    spawns: site.questSpawnMarkers.map(read),
    items: site.questItemMarkers.map(read),
    selected: site.selectedMarker ? read(site.selectedMarker) : null,
  });
}

for (let k = 0; k < 80; k++) {
  const quest = parseQuest('40C00Y00').quest;
  quest.uid = 30;
  const names = [...quest.resources.values()].map((r) => r.symbol.name);
  const places = {};
  for (const r of quest.resources.values()) {
    if (!r.isPlace) continue;
    const m = () => ({
      targets: Array.from({ length: n(3) }, () => pick(names)),
      pos: [n(100) / 4, n(100) / 4, n(100) / 4],
      from: b(0.75) ? [n(100) / 4, n(100) / 4, n(100) / 4] : null,
    });
    const p = { selected: m(), spawns: Array.from({ length: n(3) }, m) };
    places[r.symbol.name] = p;
    const js = (x) => ({
      targetResources: x.targets.map((t) => ({ name: t })),
      flatPosition: { x: x.pos[0], y: x.pos[1], z: x.pos[2] },
      ...(x.from ? { curatedFrom: { x: x.from[0], y: x.from[1], z: x.from[2] } } : {}),
    });
    r.siteDetails = { selectedMarker: js(p.selected), questSpawnMarkers: p.spawns.map(js) };
  }
  const who = b(0.1) ? '' : pick(names);
  const uid = b(0.1) ? 31 : 30;
  const machine = { getQuest: (u) => (u === 30 ? quest : null) };
  const at = mendedFoeSpot(machine, { questUID: uid, targetSymbol: { name: who } });
  add('mendedFoeSpot', [{ places, who, uid }], at ? [[at.from.x, at.from.y, at.from.z], [at.to.x, at.to.y, at.to.z]] : null);
}

console.log(`quest_marker_curation: ${write('quest_marker_curation.json')} cases`);
