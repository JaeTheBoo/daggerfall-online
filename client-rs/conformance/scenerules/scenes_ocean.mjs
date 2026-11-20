// Ocean Holes' abyss: its save data, the Recall binding, the way up's stand, the door and the load's rebuild
// (ocean_holes_abyss.rs), driven through createOceanHolesAbyss with stub seams.
import { createOceanHolesAbyss, newAbyssSaveData, matchesRecallAnchor } from '../../../src/scenes/oceanHolesAbyss.js';
import { getAbyssMapId } from '../../../src/world/oceanHoles.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
c.add('newAbyssSaveData', [], newAbyssSaveData());
const B = (x, z, p) => ({ AnchorWorldX: x, AnchorWorldZ: z, AnchorPosition: p });
const A = (x, z, p, inside = true) => ({ worldPosX: x, worldPosZ: z, position: p, insideDungeon: inside });
const bindings = [null, B(10, 20, [1, 2, 3]), B(10, 20, [1.05, 2, 3.05]), B('10', 20, [1, 2, 3]), B(10, 20, [1.0999, 2, 3])];
const anchors = [null, A(10, 20, [1, 2, 3]), A(10, 20, [1, 2, 3], false), A(11, 20, [1, 2, 3]), A(10, 20, [1.0707, 2.0707, 3]), A(10, 20, [NaN, 2, 3]), A(10, 20, [1e9, 2, 3])];
for (const b of bindings) for (const a of anchors) c.add('matchesRecallAnchor', [b, a], matchesRecallAnchor(b, a));

const tick = () => new Promise((r) => setTimeout(r, 0));
async function run(scn) {
  const placed = [];
  const tpl = { regionIndex: 17, locationIndex: 40 };
  const gpsAt = { x: scn.gps?.[0] ?? 5000, z: scn.gps?.[1] ?? 7000 };
  const pixel = scn.pixel ?? { x: 300, y: 200 };
  const dungeon = scn.inside
    ? {
        location: () => scn.loc ?? tpl,
        summaryName: () => scn.name ?? 'The Drowned Hall',
        summaryId: () => scn.id ?? getAbyssMapId(scn.saved?.PitMapX ?? 0, scn.saved?.PitMapY ?? 0),
        startMarkerY: () => null, rename() {}, removeQuestResources() {}, removeLightFixtures() {}, foes: () => [], setBlockWaterLevel() {},
      }
    : null;
  const api = createOceanHolesAbyss({
    settings: () => ({ dungeonVisualIntensity: 0.5, dungeonVisualDarkness: 0.5 }),
    maps: null, siteLinks: () => [], isMainStoryDungeon: () => false,
    gps: { worldX: () => gpsAt.x, worldZ: () => gpsAt.z, currentMapPixel: () => pixel, currentLocation: () => tpl },
    teleportToWorld: async (x, z) => { gpsAt.x = x; gpsAt.z = z; return true; },
    renameGps() {},
    player: {
      isInside: () => !!scn.inside, isInsideDungeon: () => !!scn.inside, isSwimming: () => false, anchor: () => scn.anchor ?? null,
      teleportedIntoDungeon: () => false, isRespawning: () => !!scn.respawning, loadInProgress: () => false,
      placeFeet: (p) => placed.push(['feet', p]), placeCentreY: (y) => placed.push(['centre', y]), clearFallingDamage() {},
    },
    modes: { enterAbyss: async () => false, dungeon: () => dungeon },
    pitEntrance: () => scn.entrance ?? null,
    oceanSurfaceY: () => scn.surface ?? null,
    pitPlacement: () => ({ x: 1234.5, z: -77.25 }),
    terrainReady: () => true,
    hud() {}, roster: () => [], nowSeconds: () => 0, online: () => false, waitFrame: () => Promise.resolve(),
  });
  api.restoreSaveData(scn.saved);
  await tick();
  const out = { bound: api.isBoundAbyssDungeon(), loadRebuilds: api.loadRebuilds(scn.saved), loadRebuildsNull: api.loadRebuilds(null), returnPoint: api.returnPoint(), pending: api.shouldUpgradeLoot() };
  out.save = api.getSaveData();
  if (scn.stand) { await api.standAtPit({ worldX: gpsAt.x, worldZ: gpsAt.z }); out.placed = placed.splice(0); }
  return out;
}
const save = (o) => ({ ...newAbyssSaveData(), Active: true, PitMapX: 300, PitMapY: 200, ReturnWorldX: 5000, ReturnWorldZ: 7000, TemplateRegionIndex: 17, TemplateLocationIndex: 40, TemplateMapX: 300, TemplateMapY: 200, DungeonName: 'The Drowned Hall', ...o });
const bound = B(5000, 7000, [1, 2, 3]);
const scns = [
  { saved: null },
  { saved: { Active: false, PitMapX: 9, junk: 1, RecallBinding: bound }, anchor: A(5000, 7000, [1, 2, 3]) },
  { saved: { Active: false, RecallBinding: bound }, anchor: A(5000, 7000, [1.5, 2, 3]) },
  { saved: save({}), inside: false },
  { saved: save({}), inside: true, anchor: A(5000, 7000, [4, 5, 6]) },
  { saved: save({ RecallBinding: bound }), inside: true, anchor: A(5000, 7000, [1.01, 2, 3]) },
  { saved: save({}), inside: true, anchor: A(5000, 7000, [4, 5, 6], false) },
  { saved: save({}), inside: true, anchor: A(5001, 7000, [4, 5, 6]) },
  { saved: save({}), inside: true, pixel: { x: 301, y: 200 }, anchor: A(5000, 7000, [4, 5, 6]) },
  { saved: save({ TemplateMapX: -1 }), inside: true, anchor: A(5000, 7000, [4, 5, 6]) },
  { saved: save({}), inside: true, name: 'Other', anchor: A(5000, 7000, [4, 5, 6]) },
  { saved: save({ PitMapX: -3000, PitMapY: 2500 }), inside: true, anchor: A(5000, 7000, [4, 5, 6]) },
  { saved: save({}), inside: true, stand: true, surface: 50, entrance: { position: [10, 20, 30], topY: 12.3 } },
  { saved: save({ HasReturnPitDepth: true, ReturnPitDepth: 7.7 }), inside: true, stand: true, surface: 50.1 },
  { saved: save({ HasReturnPitDepth: false, ReturnPitDepth: 7.7 }), inside: true, stand: true, surface: 50.1 },
];
for (const scn of scns) c.add('oceanAbyss', [scn, scn.saved ? getAbyssMapId(scn.saved.PitMapX ?? 0, scn.saved.PitMapY ?? 0) : null], await run(scn));
console.log('scenes_ocean', c.write('scenes_ocean.json'));
