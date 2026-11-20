// The places' windows, run through the JS that owns each law: src/ui/nameplateLayout.js and src/ui/ink/inkTown.js (the
// town sheet's plates and field), src/ui/wild (the zone map's rings, view and fog, the marks' fade),
// src/ui/travel (the paths overlay, the junction map, the travel view's route and edge marks, the info rows) and
// src/ui/poi/poiReviewPanel.js (the history's words). The crate dfo-ui-world's tests/places_*.rs match it.
import './_worldpins.mjs';

export default async function () {
  const plates = await import('../../../src/ui/nameplateLayout.js');
  const town = await import('../../../src/ui/ink/inkTown.js');
  const zone = await import('../../../src/ui/wild/wildZoneMap.js');
  const fog = await import('../../../src/ui/wild/wildMapInk.js');
  const marks = await import('../../../src/ui/wild/wildMarks.js');
  const paths = await import('../../../src/ui/travel/travelPathsOverlay.js');
  const view = await import('../../../src/ui/travel/travelViewHud.js');
  const opts = await import('../../../src/ui/travel/travelMapOptions.js');
  const review = await import('../../../src/ui/poi/poiReviewPanel.js');
  const names = await import('../../../src/world/buildingNames.js');

  // nameplates: a tangle of boxes, crowded enough that some end as stars
  const boxes = [];
  for (let i = 0; i < 40; i++) boxes.push({ x: (i * 37) % 200, y: (i * 53) % 90, w: 30 + (i % 4) * 9, h: 10 });
  const solved = plates.resolveNameplates(boxes).map((p) => [p.offY, !!p.replaced]);
  const anchors = [
    [0, 0, [0, 0, 0]], [2, 3, [1024, 0, 3000]], [-1, 4, [4095, 7, 12.5]], [5, -2, [-80, 1, 2048]],
  ].map(([bx, by, pos]) => [bx, by, pos, plates.nameplateAnchor(bx, by, pos)]);

  // the town field: two blocks of a 3x2 grid, one off its own grid
  const blk = (x, y, seed) => ({ x, y, autoMap: Uint8Array.from({ length: 64 * 64 }, (_, i) => (i * seed) & 0xff) });
  const field = town.townBytes(3, 2, [blk(0, 0, 7), blk(2, 1, 13), blk(3, 0, 5)]);
  let sum = 0;
  for (let i = 0; i < field.bytes.length; i++) sum = (sum * 31 + field.bytes[i] * (i + 1)) % 1000000007;

  // the wild zone: a 6x6 zone past the Bay's west edge, and the same on a coarse grid
  const W = 8, H = 8, inside = [], depth = [];
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const on = x >= 1 && x <= 6 && y >= 1 && y <= 6;
      inside.push(on ? 1 : 0);
      depth.push(on ? 1 + Math.min(x, y, 7 - x, 7 - y) - 1 : 0);
    }
  const masks = [
    { ox: -1600, oy: -400, cell: 1, width: W, height: H, box: { x0: 1, y0: 1, x1: 6, y1: 6 }, inside, depth, maxDepth: 3 },
    { ox: -2400, oy: 300, cell: 4, width: W, height: H, box: { x0: 1, y0: 1, x1: 6, y1: 6 }, inside, depth, maxDepth: 3 },
  ];
  const digest = (p) => {
    if (!p) return null;
    let s = 0;
    for (let i = 0; i < p.data.length; i++) s = (s * 31 + p.data[i] * (i + 1)) % 1000000007;
    return { w: p.w, h: p.h, x0: p.x0, y0: p.y0, sum: s };
  };
  const pap = [[600, 400], [1280, 720], [400, 900]];
  const wild = masks.map((m) => ({
    mask: { ox: m.ox, oy: m.oy, cell: m.cell },
    rings: digest(zone.ringPixels(m)),
    fog: digest(fog.fogPixels(m)),
    views: pap.map(([w, h]) => zone.zoneMapView(m, { paperW: w, paperH: h })),
    limits: pap.map(([w, h]) => zone.zoneMapLimits(m, { paperW: w, paperH: h })),
  }));
  const chain = [[0, 0], [4, 0], [4, 1], [6, 1], [6, 5], [2, 5], [2, 3], [0, 3], [0, 0]];
  const asPts = (c) => c.map(([x, y]) => ({ x, y }));
  const flat = (c) => c.map((p) => [p.x, p.y]);
  const smooth = [1, 2, 3].map((n) => flat(zone.smoothChain(asPts(chain), n)));
  const contour = flat(zone.smoothContour(asPts(chain)));
  const swatches = [0, 1, 2, 3, 4, 5].map((r) => zone.tierSwatch(r));
  const noise = [];
  for (let i = 0; i < 24; i++) noise.push([i * 1.37 - 7, i * 0.61 + 3, fog.fogNoise(i * 1.37 - 7, i * 0.61 + 3)]);
  const fade = [-5, 0, 40, 90, 100, 120, 139, 140, 200].map((d) => [d, marks.wildMarkScale(d), marks.wildMarkAlpha(d)]);

  // the paths overlay: every path byte into a 5x5 cell, a location small and large, lit
  const px = paths.packColor(paths.ROAD_COLOR);
  const pathCells = [];
  for (let b = 0; b < 256; b += 7) {
    const buf = new Uint32Array(15 * 15);
    paths.drawPath(buf, 5 * 15 + 5, 15, b, px);
    pathCells.push([b, [...buf]]);
  }
  const locs = [false, true].flatMap((large) =>
    [false, true].map((hi) => {
      const buf = new Uint32Array(7 * 7);
      paths.drawLocation(buf, 7 + 1, 7, px, large, hi ? { highlight: true, markColor: 0xff00ff00 } : {});
      return [large, hi, [...buf]];
    }),
  );
  const junction = [0, 1, 2, 4, 8, 16, 32, 64, 128, 3].map((d) => [d, paths.junctionDirectionIndex(d)]);

  // the travel view: route runs clipped to a screen, edge holds, chevrons, the crowd
  const routes = [
    [[[10, 10, true], [116, 10, true], null, [20, 20, true], [30, 30, true]], 800, 600],
    [[[-50, 300, true], [400, 300, true], [900, 300, true], [400, -90, true]], 800, 600],
    [[[10, 10, false], [50, 50, true], [60, 70, true]], 800, 600],
  ].map(([pts, w, h]) => [pts, w, h, view.routePath(pts.map((p) => (p ? { x: p[0], y: p[1], front: p[2] } : null)), w, h)]);
  const holds = [
    [400, 300, true], [-20, 300, true], [900, 10, true], [400, 300, false], [10, 700, true], [400, 40, true],
  ].map(([x, y, front]) => [x, y, front, view.edgeHold({ x, y, front }, 800, 600, 28, 60, 90)]);
  const chevrons = [
    [[100, 100, true], [100, 50, true]], [[100, 100, true], [150, 100, true]], [[0, 0, true], [-3, 4, true]],
    [[0, 0, true], [0, 0, true]], [[0, 0, false], [1, 1, true]],
  ].map(([a, b]) => [a, b, view.chevronDegrees({ x: a[0], y: a[1], front: a[2] }, { x: b[0], y: b[1], front: b[2] })]);
  const placedIn = [];
  for (let i = 0; i < 14; i++)
    placedIn.push({
      m: { key: `t${(i * 5) % 14}`, label: `T${i}`, kind: i % 5 === 0 ? 'party' : i % 3 ? 'traveller' : 'traveller ship', badge: i % 2 ? 'b' : undefined },
      x: 300 + ((i * 29) % 120), y: 200 + ((i * 17) % 80), held: i > 10,
    });
  const crowd = view
    .declutterTravellers(placedIn, { x: 320, y: 220 })
    .map((q) => [q.m.key, q.m.label, q.m.kind, q.x, q.y, q.m.badge ?? null]);

  // the location info rows (type 1 a town, 13 refused)
  const bld = (t, n) => ({ buildingType: t, displayName: n });
  const infos = [
    [1, [bld(11, 'The Mages Guild'), bld(11, 'The Fighters Guild'), bld(2, 'The Rusty Mug'), bld(2, 'Ale House'), bld(7, 'Shop'), bld(11, 'The Mages Guild')]],
    [13, [bld(2, 'Tavern')]],
    [1, []],
    [1, [bld(7, 'x'), bld(3, 'y')]],
  ].map(([t, b]) => [t, b.map((x) => [x.buildingType, x.displayName, names.isNamedBuildingType(x.buildingType)]), opts.locationInfoRows(t, b, (ty) => `type ${ty}`)]);

  const states = ['draft', 'submitted', 'approved', 'rejected', 'withdrawn', 'odd'].map((s) => [s, review.revStateText(s)]);

  return {
    plates: { boxes, solved, anchors, sheetY: [[128, 0], [128, 127], [192, 40.5]].map(([h, y]) => [h, y, town.sheetY(h, y)]) },
    field: { w: field.w, h: field.h, sum },
    wild, chain, smooth, contour, swatches, noise, fade,
    paths: { px, pathCells, locs, junction },
    routes, holds, chevrons, placedIn: placedIn.map((q) => [q.m.key, q.m.label, q.m.kind, q.x, q.y, q.held, q.m.badge ?? null]), crowd,
    infos, states,
  };
}
