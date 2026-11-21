// The held map and its ink, run through the JS that owns each law: src/ui/heldMap.js (the stage, the thumbs' key,
// the cuffs), src/ui/ink/inkMap.js (tracing, rounding, the view, the names), src/ui/tamrielInk.js (the cut at the
// Bay's edge, the stitch, the contour), src/ui/ink/inkAutomap.js and inkDungeonSolid.js (the floor strip, the orbit),
// src/ui/map (the scale, the strip) and src/ui/exteriorAutomapWindow.js (the panel projection). The crate
// dfo-ui-world's tests/worldui_held.rs matches it. Numbers and geometry only.
import './_worldpins.mjs';

const P = (a) => a.map((p) => [p.x, p.y]);
const pts = (a) => a.map(([x, y]) => ({ x, y }));

export default async function () {
  const held = await import('../../../src/ui/heldMap.js');
  const ink = await import('../../../src/ui/ink/inkMap.js');
  const tam = await import('../../../src/ui/tamrielInk.js');
  const ow = await import('../../../src/ui/overworldModel.js');
  const auto = await import('../../../src/ui/ink/inkAutomap.js');
  const solid = await import('../../../src/ui/ink/inkDungeonSolid.js');
  const scale = await import('../../../src/ui/map/mapScale.js');
  const strip = await import('../../../src/ui/map/mapStrip.js');
  const ext = await import('../../../src/ui/exteriorAutomapWindow.js');
  const board = await import('../../../src/systems/eventBoard.js');

  const sizes = [[1920, 1080], [1280, 720], [800, 600], [2560, 1440], [640, 1136], [3840, 1600]];
  const stage = sizes.map(([w, h]) => [w, h, held.heldStageRect(w, h), held.heldStageRectArm(w, h)]);

  // a blob mask: an island with a bay cut in, a lake inside, a stray pixel
  const W = 24, H = 18;
  const land = (x, y) =>
    (Math.hypot(x - 11, y - 9) < 7.5 && !(x > 14 && Math.abs(y - 9) < 2) && Math.hypot(x - 9, y - 8) > 1.6) || (x === 2 && y === 2);
  const mask = [];
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) mask.push(land(x, y) ? 1 : 0);
  const segs = ink.boundarySegments(land, W, H);
  const chains = ink.linkSegments(segs);
  const zig = pts([[0, 0], [3, 0.4], [6, -0.3], [9, 0.2], [12, 4], [12.3, 8], [16, 8.5], [20, 8], [20, 0], [0, 0]]);
  const open = pts([[0, 0], [5, 1], [9, -2], [14, 0], [14.5, 6]]);

  const lim = { mapW: 1000, mapH: 500, paperW: 640, paperH: 400 };
  const limPast = { mapW: 3000, mapH: 2400, mapX0: -1400, mapY0: -1200, paperW: 700, paperH: 420 };
  const views = [
    { ox: -50, oy: 20, scale: 0.2 }, { ox: 300, oy: 100, scale: 3 }, { ox: 980, oy: 480, scale: 30 },
    { ox: -2000, oy: -1500, scale: 0.05 }, { ox: 100, oy: 50, scale: NaN },
  ];
  const clamp = [];
  for (const l of [lim, limPast]) for (const v of views) clamp.push([l, v, ink.clampView(v, l)]);
  const pan = { x0: 10, x1: 200, y0: 20, y1: 90, me: [250, 40] };
  const prev = { ox: 0, oy: 0, scale: 2 };
  for (const v of views.slice(0, 3)) clamp.push([{ ...lim, pan, prev }, v, ink.clampView(v, { ...lim, pan, prev })]);
  const zooms = [[views[1], 1.35, 100, 50], [views[0], 0.5, 320, 200]].map(([v, f, x, y]) => [v, f, x, y, ink.zoomAt(v, f, x, y)]);
  const fits = [ink.fitView(lim), ink.fitView(lim, { x: 400, y: 300 }), ink.fitView(limPast, { x: -900, y: 600 })];

  const marks = [];
  for (let i = 0; i < 60; i++) {
    const ci = [11, 12, 13, 8, 0, 5, 10, 3][i % 8];
    marks.push({ x: 20 + ((i * 37) % 160), y: 10 + ((i * 53) % 90), colorIndex: ci, kind: ink.markKind(ci), name: `Place ${i}`, carriage: i % 9 === 0, hub: i % 11 === 0, seat: i % 13 === 0 });
  }
  const measure = (t, size) => t.length * size * 0.5;
  const names = ['far', 'mid', 'near'].map((band) => [band, ink.placeNames(marks, { ox: 0, oy: 0, scale: band === 'far' ? 3 : band === 'mid' ? 4 : 6 }, band, { paperW: 640, paperH: 400, measure })
    .map((n) => [marks.indexOf(n.mark), n.x, n.y, n.size, n.w, [n.box.x, n.box.y, n.box.w, n.box.h]])]);

  const R = { x0: 0, y0: 0, x1: 1000, y1: 500 };
  const clipCases = [
    pts([[-10, 250], [1010, 250]]),
    pts([[-5, -5], [1005, -5], [1005, 505], [-5, 505], [-5, -5]]),
    pts([[500, 250], [-100, 250], [-100, 700], [600, 700], [500, 250]]),
    pts([[-50, 100], [50, 100], [50, 200], [-50, 200], [-80, 300]]),
    pts([[-20, -20], [1020, 520]]),
  ];
  const clip = clipCases.map((c) => [P(c), tam.clipOutsideRect(c, R).map(P)]);
  const edgeRuns = [pts([[-5, 10], [0, 10], [0, 50], [0.2, 80], [-10, 90], [-20, 100]])].map((c) => [P(c), tam.dropEdgeRuns(c, R).map(P)]);
  const bayCoast = [pts([[0, 120], [40, 140], [0, 200]]), pts([[300, 0], [320, 40]]), pts([[1000, 300], [960, 310]])];
  const ends = tam.bayCoastEnds(bayCoast);
  const stitchIn = [pts([[0, 100], [-50, 100]]), pts([[-30, 210], [0, 230]]), pts([[290, 0], [280, -40]]), pts([[1000, 290], [1030, 280]])];
  const stitched = tam.stitchToBay(stitchIn, ends);
  const contour = tam.contourSegments(land, W, H);
  const chaikin = [[zig, 3, Infinity], [open, 2, 0.75], [zig, 1, 0.4]].map(([c, n, m]) => [P(c), n, m === Infinity ? null : m, P(tam.chaikinCapped(c, n, m))]);
  const leaves = [[{ ox: 0, oy: 0, scale: 1 }, 1000, 500], [{ ox: 0, oy: 0, scale: 0.9 }, 1000, 500], [{ ox: -1, oy: 0, scale: 2 }, 100, 100], [{ ox: 990, oy: 490, scale: 2 }, 100, 100]]
    .map(([v, w, h]) => [v, w, h, tam.viewLeavesBay(v, w, h)]);

  const floors = (n) => Array.from({ length: n }, (_, i) => ({ index: i, label: `Floor ${i + 1}` }));
  const strips = [
    [floors(3), 1, 520, {}],
    [floors(20), 10, 700, { you: 10, exit: 0, quest: new Set([10, 12]) }],
    [floors(14), 0, 400, { seen: new Set([0, 1]), reserveTop: 30, hands: [{ x0: 300, x1: 400, y0: 150, y1: 300 }] }],
  ].map(([f, live, paperW, o]) => [f.length, live, paperW, { ...o, quest: o.quest ? [...o.quest] : [], seen: o.seen ? [...o.seen] : null, hands: o.hands ?? [] },
    auto.floorStripLayout(f, live, { paperW, ...o }).rows.map((r) => [r.index, r.more ?? 0, r.x, r.y, r.w, r.h, !!r.live, !!r.you, !!r.exit, !!r.quest, !!r.faint])]);
  const buttons = [[500, 300, []], [700, 420, [{ x0: 0, x1: 120, y0: 0, y1: 420 }, { x0: 600, x1: 700, y0: 0, y1: 420 }]]]
    .map(([w, h, hands]) => [w, h, hands.map((b) => [b.x0, b.y0, b.x1, b.y1]), solid.orbitButtonsLayout(w, h, hands).map((b) => [b.x, b.y, b.r])]);
  const orbits = [[{ yaw: 3, pitch: 1, goalYaw: -3, goalPitch: 1.4 }, 0.05], [{ yaw: 0, pitch: 0.5, goalYaw: 0.00005, goalPitch: 0.5 }, 0.016]]
    .map(([o, dt]) => [{ ...o }, dt, { ...solid.easeOrbit({ ...o }, dt) }]);

  const scales = [[900, 'auto'], [1440, 'auto'], [4320, 'auto'], [900, 3], [900, 0.5], [2000, 1.25]].map(([h, p]) => [h, p, scale.mapUiScale(h, p), scale.mapScaleLabel(p, h)]);
  const strips2 = [['town', 'world', 520, false], ['wilderness', null, 300, true], ['dungeon', null, 900, false], ['building', null, 520, false]]
    .map(([context, wanted, w, cont]) => { const slot = strip.createSheetSlot({ context, wanted }); return [context, wanted, w, cont, strip.stripLayout(slot, { paperW: w, continent: cont }).tabs.map((t) => [t.sheet, t.title, t.x, t.y, t.w, t.h, t.live])]; });
  const boxes = [{ x: 0, y: 0, w: 10, h: 10 }, { x: 0, y: 12, w: 10, h: 10 }, { x: 30, y: 0, w: 5, h: 5 }];
  const grabs = [[5, 11.5], [5, 10.5], [50, 10.5], [36, 6], [-5, -5]].map(([x, y]) => [x, y, strip.grabHit(boxes, x, y, 6)]);

  // a thumb zone: a steel blob from the left edge with a warm highlight inside, a dark warm crack apart from it
  const tw = 20, th = 14, thumb = new Uint8ClampedArray(tw * th * 4);
  for (let y = 0; y < th; y++) for (let x = 0; x < tw; x++) {
    const i = (y * tw + x) * 4;
    const steel = Math.hypot(x, y - 7) < 8;
    const hi = Math.hypot(x - 3, y - 7) < 1.5;
    const crack = x === 15 && y > 2;
    const c = crack ? [60, 40, 20] : steel && !hi ? [110, 105, 120] : [230, 205, 150];
    thumb.set([...c, 255], i);
  }
  const thumbIn = [...thumb];
  const keyed = [...held.keyThumbPixels(thumb, tw, th, 'left')];
  const box = held.thumbBox(keyed, tw, th, 300, 400, 1648, 1086);
  const cuffW = 6, cuffH = 20, cuff = new Uint8ClampedArray(cuffW * cuffH * 4);
  for (let x = 0; x < cuffW; x++) for (let y = 0; y < cuffH; y++) if (y <= 10 + x * 1.5) cuff.set([x * 30, 100, 200 - x * 10, 255], (y * cuffW + x) * 4);
  const cuffIn = [...cuff];
  const cuffOut = [...held.extendCuffs(cuff, cuffW, cuffH, 0.5)];

  const cams = [[{ center: [10, 0, 20], yawDeg: 0, orthoSize: 50 }, [0, 0, 200, 100], 10, 70], [{ center: [-5, 0, 3], yawDeg: 37, orthoSize: 120 }, [40, 30, 300, 180], 60, -20]]
    .map(([cam, r, x, z]) => [cam, r, x, z, ext.toPanelScreen(cam, { x: r[0], y: r[1], w: r[2], h: r[3] }, x, z)]);
  const ways = [[[0, 0], [0, 0]], [[0, 0], [10, -10]], [[0, 0], [0, 1]], [[0, 0], [-2000, 0]], [[-290, 900], [-300, 905]], [[100.5, 200.5], [103, 197]]]
    .map(([f, t]) => [f, t, board.eventWay({ x: f[0], y: f[1] }, { px: t[0], py: t[1] })?.text ?? null]);
  const settle = (() => { const s = held.createZoomSettle(150); return [[1, 0], [2, 10], [2, 159], [2, 160], [3, 1000], [3, 1149], [3, 1150]].map(([sc, t]) => [sc, t, s(sc, t)]); })();
  const fitsSheet = [[[[0, 0], [100, 0], [100, 100], [0, 100]], 100, 100], [[[-7, 0], [100, 0], [100, 100], [0, 100]], 100, 100], [[[-6, -6], [106, 0], [100, 106], [0, 100]], 100, 100]]
    .map(([c, w, h]) => [c, w, h, held.sheetFits(c, w, h)]);

  return {
    stage,
    mask: { w: W, h: H, bits: mask.join('') },
    segs: segs.length,
    chains: chains.map(P),
    simplify: [[P(zig), 0.7, P(ow.simplifyChain(zig, 0.7))], [P(open), 1.5, P(ow.simplifyChain(open, 1.5))]],
    round: [[P(zig), 1.5, P(ink.roundCorners(zig))], [P(open), 6, P(ink.roundCorners(open, 6))]],
    inkChains: chains.map((c) => P(ink.inkChain(c))),
    clamp,
    zooms,
    fits,
    marks: marks.map((m) => [m.x, m.y, m.colorIndex, !!m.carriage, !!m.hub, !!m.seat]),
    names,
    clip,
    edgeRuns,
    ends: P(ends),
    stitch: { input: stitchIn.map(P), out: stitched.chains.map(P), joined: stitched.joined },
    contour,
    chaikin,
    leaves,
    strips,
    buttons,
    orbits,
    scales,
    tabs: strips2,
    grabs,
    thumb: { w: tw, h: th, input: thumbIn, keyed, box },
    cuff: { w: cuffW, h: cuffH, input: cuffIn, out: cuffOut },
    cams,
    ways,
    settle,
    fitsSheet,
  };
}
