// The port-d host modules against the JS: world/landView.js, scenes/livingWorld/livingIndex.js (over the real
// worldPlaces registry and a mock of the land past the Bay), scenes/naval/passageQuay.js, treasureFleet.js and
// veilParty.js driven by mock hosts, every answer and every call the host saw written for dfo-app's unit tests.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const src = (p) => new URL(`../../src/${p}`, import.meta.url).href;
const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'portd-hosts');
mkdirSync(out, { recursive: true });
const write = (name, v) => writeFileSync(join(out, `${name}.json`), JSON.stringify(v));

// --- landView.js
{
  const L = await import(src('world/landView.js'));
  const vals = [undefined, '', '0', '1', '3', '4', '5', '6', '7', '2.5', 'x', -3, 9];
  const cases = [];
  for (const enhanced of [false, true]) for (const pref of vals) for (const setting of vals) {
    const s = (v) => (v === undefined || v === null ? null : String(v));
    cases.push([enhanced, s(pref), s(setting), L.landViewDistance({ enhanced, pref, setting })]);
  }
  const asRead = [];
  for (const enhanced of [false, true]) for (const v of ['1', '4', '5', '6', '9', 'x']) asRead.push([enhanced, v, L.landViewAsRead(v, { enhanced })]);
  write('landview', { cases, asRead, tiers: L.LAND_VIEW_TIERS });
}

// --- livingIndex.js
{
  const { createWorldPlaces } = await import(src('world/worldWide/worldPlaces.js'));
  const { createLivingIndex } = await import(src('scenes/livingWorld/livingIndex.js'));
  const { capitalPlaceId } = await import(src('world/tamrielCapitals.js'));
  const { portIdOf } = await import(src('world/worldWide/worldPorts.js'));
  const { areaOfDistrict, districtOf } = await import(src('world/worldWide/worldGrid.js'));
  const past = (px, py) => { const [cx, cy] = districtOf(px, py); return areaOfDistrict(3, cx, cy); };
  const bay = [
    { mapId: 11, name: 'Ashfield', px: 100, py: 100, type: 0, region: 17, w: 2, h: 2, port: true },
    { mapId: 12, name: 'Brook', px: 101, py: 101, type: 2, region: 17 },
    { mapId: 13, name: 'Crypt', px: 100, py: 102, type: 4, region: 17, dungeonType: 6 },
    { mapId: 14, name: 'Shrine', px: 99, py: 99, type: 5, region: 17, w: 3, h: 3 },
    { mapId: 15, name: 'Farm', px: 102, py: 100, type: 3, region: 17 },
    { mapId: 16, name: 'Edgeton', px: 998, py: 100, type: 1, region: 40, port: true },
    { mapId: 17, name: 'Keep', px: 997, py: 101, type: 7, region: 40, dungeonType: 2 },
  ];
  const far = [
    { mapId: 3001, name: 'Pastford', px: 1001, py: 100, type: 0, area: past(1001, 100), port: true },
    { mapId: 3002, name: 'Hollow', px: 1003, py: 101, type: 2, area: past(1003, 101) },
    { mapId: capitalPlaceId(2), name: 'Capital', px: 1010, py: 100, type: 0, area: past(1010, 100) },
    { mapId: capitalPlaceId(2, 3), name: 'Capital Street', px: 1011, py: 100, type: 0, area: past(1011, 100) },
    { mapId: 3005, name: 'Ruin', px: 1002, py: 99, type: 10, area: past(1002, 99), dungeonType: 11 },
    { mapId: 3006, name: 'Distant', px: 1300, py: 100, type: 0, area: past(1300, 100) },
  ];
  const rolled = [[1003, 101], [1001, 100], [1300, 100]];
  const places = createWorldPlaces();
  places.register('bay', bay);
  places.register('far', far);
  let landed = 0;
  const beyond = {
    epoch: () => 7,
    placesIn: (x0, y0, x1, y1) => rolled.filter(([x, y]) => x >= x0 && x < x1 && y >= y0 && y < y1).map(([x, y]) => ({ x, y })),
    landedIn: (x0, y0, x1, y1) => x1 <= 1200,
    landed: () => landed,
  };
  const populated = (t) => t <= 2 || t === 5 || t === 6;
  const peopleAt = (px) => px % 3;
  const rec = (t) => t && [t.mapId, t.name, t.px, t.py, t.type, t.region, t.area, t.people ?? null, t.blocks, t.w ?? null, t.h ?? null, !!t.port];
  const drec = (d) => d && [d.mapId, d.px, d.py, d.type, d.dungeonType];
  const run = (withBeyond) => {
    const ix = createLivingIndex({ places, populated, peopleAt, beyond: withBeyond ? beyond : null });
    const o = {};
    o.gen0 = ix.generation();
    o.towns = [...ix.towns().entries()].map(([k, t]) => [k, rec(t)]);
    o.dungeons = [...ix.dungeons().entries()].map(([k, d]) => [k, drec(d)]);
    o.near = [[100, 100, 2], [999, 100, 3], [1002, 100, 3], [1009, 100, 2], [1299, 100, 2], [-5, -5, 1]].map(([x, y, r]) => [x, y, r, ix.townsNear(x, y, r).map((t) => t.mapId)]);
    o.dnear = [[100, 100, 2], [999, 100, 3], [1002, 100, 2]].map(([x, y, r]) => [x, y, r, ix.dungeonsNear(x, y, r).map((t) => t.mapId)]);
    o.townsIn = [17, 40, past(1001, 100), past(1300, 100)].map((a) => [a, ix.townsIn(a).map((t) => t.mapId)]);
    o.at = [[100, 100], [100, 102], [1001, 100], [1011, 100], [5, 5]].map(([x, y]) => [x, y, rec(ix.townAt(x, y))]);
    o.ofId = [11, 3001, 13, 99].map((id) => [id, rec(ix.townOfId(id)), drec(ix.dungeonOfId(id))]);
    o.port = [11, 16, 3001, 12].map((id) => {
      const t = ix.townOfId(id);
      const pid = portIdOf(t);
      return [id, pid, ix.townOfPort(pid)?.mapId ?? null];
    });
    landed++;
    o.gen1 = ix.generation();
    places.register('extra', [{ mapId: 18, name: 'Late', px: 101, py: 99, type: 1, region: 17 }]);
    o.gen2 = ix.generation();
    o.nearAfter = ix.townsNear(100, 100, 2).map((t) => t.mapId);
    places.register('extra', []);
    return o;
  };
  write('livingindex', { bay, far, rolled, bayOnly: run(false), beyond: run(true) });
}

// --- passageQuay.js
{
  const { createPassageQuay } = await import(src('scenes/naval/passageQuay.js'));
  const { createWaterGrid } = await import(src('systems/naval/shipLife.js'));
  const harbour = {
    key: 'h1',
    name: 'Wayrest',
    harbour: { mouth: [0, 300], hull: 4, berths: [{ pos: [0, 400], yaw: 0, normal: [-1, 0], approach: [-40, 360] }] },
  };
  const scenario = (aheadAt) => {
    const calls = [];
    let pose = { position: [0, 0, 0], rotation: 0 };
    let t = 0;
    const paths = [];
    const host = {
      harbours: new Map([['h1', harbour]]),
      isWater: () => true,
      dockFree: () => true,
      putOff: (k, i) => calls.push(['putOff', k, i]),
      boatPose: () => pose,
      ahead: (p) => (aheadAt && p[2] > aheadAt ? { d: 10, way: 0 } : { d: Infinity, way: 0 }),
      enabled: () => true,
      yawOf: (r) => r,
      now: () => t,
    };
    const boat = { uid: 5, hull: 1, charter: { to: { name: 'Wayrest', px: 1, py: 2 } }, GameObject: { position: [0, 0, 0] } };
    const q = createPassageQuay(host);
    const began = q.begin(boat);
    const grid = createWaterGrid({ isWater: () => true, hull: 1 });
    paths.push(grid.path([0, 0], [-40, 360]));
    const steps = [];
    for (let i = 0; i < 600; i++) {
      const s = q.step(boat, 0.5);
      t += 0.5;
      const st = q.state(boat);
      steps.push([s ? [s.pos[0], s.pos[1], s.yaw] : null, st]);
      if (s) {
        pose = { position: [s.pos[0], 0, s.pos[1]], rotation: s.yaw };
        boat.GameObject.position = pose.position;
      }
      if (st === 'foul' || st === null) break;
    }
    return { began, calls, steps };
  };
  const { alongside } = await import(src('systems/naval/shipLife.js'));
  const b = harbour.harbour.berths[0];
  const side = alongside(b, 1, 4);
  const end = [side[0] + b.normal[0] * 20, side[1] + b.normal[1] * 20];
  const grid = createWaterGrid({ isWater: () => true, hull: 1 });
  write('passagequay', {
    legs: [[[0, 0], b.approach, grid.path([0, 0], b.approach)], [b.approach, end, grid.path(b.approach, end)]],
    clear: scenario(0),
    foul: scenario(200),
  });
}

// --- treasureFleet.js
{
  const { createTreasureFleet } = await import(src('scenes/naval/treasureFleet.js'));
  const calls = [];
  const sea = new Map();
  let next = 1;
  let feet = [0, 0, 0];
  const deps = {
    sea,
    launch: (spec) => {
      calls.push(['launch', spec.seed, spec.classId, spec.pos, spec.yaw, spec.ether]);
      const e = { id: next++, ship: { seed: spec.seed, damage: { state: 'afloat' }, pos: [...spec.pos], course: null, names: { name: `S${spec.seed}` } }, owner: false };
      sea.set(e.id, e);
      return e;
    },
    retire: (e) => { e.retiring = true; calls.push(['retire', e.id]); },
    busy: (e) => e.ship.seed === 33,
    feet: () => feet,
    isWater: (x, z, hull) => !(x > 900 && hull >= 4),
    seaY: () => -1,
    launches: () => true,
  };
  const f = createTreasureFleet(deps);
  const list = (n) => ({
    n,
    band: 'deep',
    ships: [
      { seed: 11, classId: 'pirateSloop', flag: false, pos: [500, 0, 0], yaw: 0.5, ahead: [520, 0, 10] },
      { seed: 22, classId: 'pirateBrig', flag: false, pos: [1500, 0, 0], yaw: 1, ahead: [1500, 0, 30] },
      { seed: 33, classId: 'pirateFlagship', flag: true, pos: [950, 0, 0], yaw: 2, ahead: [960, 0, 0] },
      { seed: 44, classId: 'pirateFlagship', flag: true, pos: [0, 0, 800], yaw: 3, ahead: [0, 0, 820] },
    ],
  });
  // a peer's copy of seed 22
  sea.set(99, { id: 99, ship: { seed: 22, damage: { state: 'afloat' }, pos: [1500, 0, 0], course: null }, owner: 'peer' });
  const snap = () => [...sea.values()].map((e) => [e.id, e.ship.seed, e.ship.course, e.fleet ?? null]);
  const frames = [];
  const frame = (l, o) => { calls.length = 0; f.step(l, o); frames.push({ calls: [...calls], sea: snap(), spent: [...f.spent()] }); };
  frame(list(1));
  frame(list(1));
  feet = [0, 0, 2000];
  frame(list(1));
  sea.get(1).ship.damage.state = 'sinking';
  feet = [0, 0, 0];
  frame(list(1));
  frame(list(2), { sunk: true });
  frame(null);
  write('treasurefleet', { frames });
}

// --- veilParty.js
{
  const { createVeilParty } = await import(src('scenes/naval/veilParty.js'));
  const said = [];
  const travels = [];
  let here = { x: 900, y: 100 };
  let owner = 'peerA';
  let captain = { acct: 'acctA', name: 'Mira', online: true, p: { px: 900, py: 100, in: 0 } };
  let ready = true;
  let settle = null;
  const deps = {
    social: () => ({ others: () => [captain], accountOfPeer: (p) => (p === 'peerA' ? 'acctA' : null), isPartyPeer: (p) => p === 'peerA' }),
    aboard: () => (owner ? { owner } : null),
    here: () => here,
    across: (x, y) => x >= 1000,
    ready: () => ready,
    travel: (pick, opts, computed) => {
      travels.push([pick.pixel, pick.name, pick.besideText, opts, computed]);
      return new Promise((r) => (settle = r));
    },
    say: (t) => said.push(t),
  };
  const v = createVeilParty(deps);
  const frames = [];
  const fr = async (dt) => { v.step(dt); await null; frames.push([v.following(), [...said], travels.length]); };
  await fr(0.016);
  owner = null;
  await fr(0.5);
  captain = { ...captain, p: { px: 1005, py: 100, in: 0 } };
  await fr(0.5);
  settle(false);
  await new Promise((r) => setTimeout(r, 0));
  await fr(0.5);
  captain = { ...captain, p: { px: 1006, py: 100, in: 0 } };
  await fr(0.5);
  settle(true);
  await new Promise((r) => setTimeout(r, 0));
  await fr(0.5);
  write('veilparty', { frames, travels, said, kin: [v.kin('peerA'), v.kin('peerB')] });
}
