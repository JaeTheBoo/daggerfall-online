// The sea's screens, run through the JS that owns each rule: src/ui/naval/navalHud.js's layout laws, the plunder and
// yard windows' words, src/ui/fleetPage.js's words and src/ui/etherChartWindow.js's view and chart model, which the
// crate dfo-ui-world's tests/naval.rs matches. Numbers, geometry and the windows' own words only; no game data is read.
import './_worldpins.mjs';

async function hud() {
  const h = await import('../../../src/ui/naval/navalHud.js');
  const cardTop = [0.5, 1, 1.5, 2].flatMap((s) => [0, h.NAVAL_FOE_STEP, h.NAVAL_BLADE_STEP].map((f) => [s, f, h.cardTopPx(s, f)]));
  const centre = [
    [{ left: 100, width: 300 }, 1280, 1],
    [{ left: 0, width: 40 }, 1280, 1.5],
    [{ left: 1200, width: 80 }, 1280, 1],
    [{ left: 300, width: 200 }, 360, 2],
    [{ left: 300, width: 200 }, 0, 1],
  ].map(([b, w, k]) => ({ left: b.left, right: b.left + b.width, w, k, c: h.cardCentreUnder(b, w, k) }));
  const bars = [
    [[1, 2, 3], 1.8, null],
    [[1, 2, 3], 2.6, 1.2],
    [[0, -1, 0], 1.8, 0.1],
    [[5, 0, 5], 1.0, 9],
  ].map(([feet, height, up]) => ({
    feet,
    height,
    up,
    p: h.crewBarPoint(feet, height, up == null ? null : { raycast: () => up }),
  }));
  const says = ['', 'Aye', 'Hard to port, lads, and mind the guns there!', 'x'.repeat(120)].flatMap((t) =>
    [1, 1.5].map((s) => ({ t, s, b: h.crewSayBox(t, s) })),
  );
  const alphas = [0, 100, 150, 300, 600, 900].flatMap((d) => [[d, 600, h.tagAlpha(d, 600)], [d, 160, h.tagAlpha(d, 160)]]);
  const ship = (i, o = {}) => ({
    id: `s${i}`,
    name: ['Wren', 'Sea Hawk', 'The Long Patience', 'Gull'][i % 4],
    state: 'afloat',
    boarded: false,
    faction: 'navy',
    hostile: i % 2 === 1,
    friendly: false,
    bound: i % 3 ? 'bound for Wayrest' : null,
    line: 'Navy Cutter',
    distance: 120 + i * 90,
    x: 400 + (i % 3) * 30,
    y: 300 + i * 6,
    target: false,
    ...o,
  });
  const tagSets = [
    [0, 1, 2, 3, 4].map((i) => ship(i)),
    [0, 1, 2, 3, 4].map((i) => ship(i, { x: 100 + i * 160 })),
    [0, 1, 2].map((i) => ship(i, { target: i === 2 })),
    [ship(0, { state: 'sinking' }), ship(1, { state: 'struck', x: 700 }), ship(2, { boarded: true, x: 100 }), ship(3, { faction: 'unknown', state: 'prize', x: 900 })],
  ];
  const tags = [];
  for (const pts of tagSets)
    for (const [scale, focus, held] of [[1, null, null], [1.5, { x: 420, y: 300 }, null], [1, null, ['s1', 's3']]]) {
      const laid = h.layoutNavalTags(pts, { scale, focus, held: held ? new Set(held) : null });
      tags.push({
        pts,
        scale,
        focus,
        held,
        laid: laid.map((t) => [pts.findIndex((p) => p.id === t.id), t.detail]),
        boxes: pts.map((t) => [h.navalTagBox(t, false, scale), h.navalTagBox(t, true, scale)]),
        states: pts.map((t) => [h.tagState(t), h.tagLine(t)]),
      });
    }
  const vit = { left: 18, top: 900, right: 380, bottom: 1060 };
  const plates = [];
  for (const [w, hh] of [[1920, 1080], [1280, 720], [740, 360]])
    for (const scale of [0.5, 1, 1.5, 2])
      for (const o of [
        {},
        { plateH: 180 },
        { plateH: 180, vitals: { ...vit, top: hh - 160, bottom: hh - 20 } },
        { plateH: 180, over: [{ left: w - 400, right: w, top: 0, bottom: 120 }], bands: [{ bottom: hh / 2 + 90, half: 160 }] },
      ]) {
        const a = { scale, W: w, H: hh, plateW: h.NAVAL_PLATE_W, plateH: 0, ...o };
        plates.push({ a, r: h.platePlace(a) });
      }
  const cards = [];
  for (const H of [360, 720, 1080]) for (const scale of [0.5, 1, 1.5, 2]) for (const warn of [true, false]) {
    const top = h.cardTopPx(scale);
    cards.push({ scale, H, top, warn, k: h.cardScale({ scale, H, top, warn }) });
  }
  return { cardTop, centre, bars, says, alphas, tags, plates, cards };
}

async function plunder() {
  const p = await import('../../../src/ui/naval/navalPlunderWindow.js');
  const taken = [
    null,
    { taken: 0, left: 0 },
    { taken: 0, left: 3 },
    { taken: 1, left: 0, where: 'pack' },
    { taken: 4, left: 2, where: 'hold' },
  ].flatMap((r) => [null, 'Wren'].map((n) => ({ r, n, text: p.takenText(r, n) })));
  const items = (n) => Array.from({ length: n }, (_, i) => ({ name: `Thing ${i}` }));
  const models = [
    { name: 'Sea Hawk', classLine: 'Navy Cutter', captain: 'Orla', raid: false, items: items(3), mine: 'Wren', claim: 'A cutter of your own' },
    { name: 'Gull', classLine: null, captain: null, raid: true, items: items(11), mine: 'Wren', claim: 'never' },
    { name: 'Ash', classLine: 'Sloop', captain: null, raid: false, items: [], mine: null, claim: null },
  ];
  const text = models.map((m) => ({
    m,
    t: p.plunderText({
      ...m,
      mine: () => (m.mine ? { name: m.mine } : null),
      claimOffer: () => (m.claim ? { detail: m.claim } : null),
    }),
  }));
  return { taken, text };
}

async function yard() {
  const y = await import('../../../src/ui/naval/navalYardWindow.js');
  const results = [
    { bought: [], ok: false },
    { bought: [1], ok: true, whole: true, cost: 1234 },
    { bought: [1], ok: true, whole: false, cost: 80 },
    { id: 'hull', ok: true, n: 1, cost: 40 },
    { id: 'hull', ok: true, n: 12, cost: 4800 },
    { id: 'sail', ok: false, short: 3 },
    { id: 'crew', ok: false },
    { id: 'grog', ok: true, n: 1, cost: 25 },
    { id: 'nope', ok: true, n: 1, cost: 1 },
  ];
  return { notes: results.map((r) => ({ r, note: y.yardNote(r) })) };
}

async function fleet() {
  const f = await import('../../../src/ui/fleetPage.js');
  const { UPGRADE_LINES } = await import('../../../src/systems/fleet.js');
  const ships = [
    { where: 'sailing' },
    { where: 'here', docked: 'Wayrest', metres: 120 },
    { where: 'here', docked: '', metres: 40 },
    { where: 'here', metres: 2500 },
    { where: 'away', docked: 'Sentinel', metres: 12345, way: 'north' },
    { where: 'away', docked: 'Sentinel' },
    { where: 'away', metres: 999, way: 'east' },
    { where: 'away' },
    { where: 'laidup', port: 'Daggerfall' },
    { where: 'laidup' },
    { where: 'packed' },
    { where: 'gone' },
  ].map((s) => ({ s, w: f.whereWords(s) }));
  const ids = UPGRADE_LINES.map((l) => l.id);
  const lines = [{}, { [ids[0]]: 2 }, { [ids[0]]: 1, [ids[ids.length - 1]]: 3 }, Object.fromEntries(ids.map((id, i) => [id, i + 1]))].map((u) => ({ u, line: f.refitLine(u) }));
  const rows = [
    { label: 'Hold', tier: 0, what: 'More cargo', share: 0 },
    { label: 'Hold', tier: 2, what: 'More cargo', share: 0.4, next: { share: 0.6, gold: 12500, mats: [{ n: 4, label: 'timber', have: 2, melt: 0 }, { n: 2, label: 'iron', have: 9, melt: 3 }], locked: true, level: 20 } },
    { label: 'Guns', tier: 5, what: 'Heavier shot', share: 1.005 },
  ].map((r) => ({ r, w: f.refitRowWords(r) }));
  return { ships, lines, rows };
}

async function chart() {
  const c = await import('../../../src/ui/etherChartWindow.js');
  const sea = await import('../../../src/world/ethericSea.js');
  const { isleGood, goodById } = await import('../../../src/systems/naval/tradeGoods.js');
  const views = [
    { cx: 8000, cy: -5200, zoom: 2 },
    { cx: 100, cy: -7600, zoom: 0 },
    { cx: 4000, cy: -5000, zoom: 4 },
  ];
  const W = 800, H = 520;
  const pts = [[0, 0], [400, 260], [799, 519], [-50, 300]];
  const screen = views.flatMap((v) => pts.map(([x, y]) => ({ v, x, y, s: c.toScreen(v, x + v.cx, y + v.cy, W, H), c: c.toChart(v, x, y, W, H) })));
  const zooms = views.flatMap((v) => [-1, 1, 3].map((d) => ({ v, d, r: c.chartZoomAt(v, d, 200, 100, W, H) })));
  const clamps = [{ cx: -500, cy: 0, zoom: 1 }, { cx: 9000, cy: -9000, zoom: 3 }].map((v) => ({ v, r: c.clampChartView(v) }));
  const scales = c.CHART_ZOOMS.map((_, z) => ({ z, r: c.scaleBar(z) }));
  const ways = [[0, 0], [3, 0], [100, 0], [0, -100], [-300, 40], [-1000, -1000], [12, 30]].map(([dx, dy]) => ({
    dx,
    dy,
    w: c.wayWords({ px: 8000, py: -5200 }, { px: 8000 + dx, py: -5200 + dy }),
  }));
  const edges = [[1000, 260], [400, -800], [-300, -300], [400, 260], [400, 900]].map(([x, y]) => ({ x, y, e: c.edgePointer(x, y, W, H) }));
  const home = sea.veilhaven();
  const resolve = (i) => ({
    key: i.key,
    name: i.name,
    kind: i.kind,
    px: i.px,
    py: i.py,
    r: i.r,
    good: i.kind === 'port' ? (goodById(isleGood({ key: `${i.px},${i.py}` }))?.name ?? null) : null,
  });
  const near = sea.islesNear(home.px, home.py, 400).slice(0, 60);
  const words = [
    { px: home.px - 30, py: home.py + 4, yaw: 1.2, charted: near.slice(0, 40).map((i) => i.key), stats: { charted: 40, deepest: 3, crossings: 1 }, pvp: true },
    { px: home.px - 2000, py: home.py - 900, yaw: -0.4, charted: near.map((i) => i.key), stats: { charted: 1, deepest: 12, crossings: 2, legends: 1 }, pvp: false, storm: { x: home.px - 120, y: home.py, r: 60 } },
  ];
  const models = [];
  for (const word of words)
    for (const v of [{ cx: home.px - 40, cy: home.py, zoom: 2 }, { cx: home.px - 20, cy: home.py + 10, zoom: 4 }, { cx: home.px - 300, cy: home.py, zoom: 0 }])
      for (const pick of [null, near[3].key]) {
        const m = c.chartModel(word, v, W, H, { pick });
        models.push({
          word,
          v,
          picked: pick,
          isles: m.isles.map((i) => ({ key: i.key, x: i.x, y: i.y, r: i.r, icon: i.icon, home: i.home, label: i.label, box: i.box })),
          bands: m.bands,
          veil: m.veil,
          ruler: m.ruler,
          depths: m.depths,
          edge: m.edge,
          grid: m.grid,
          ship: m.ship,
          peace: m.peace,
          storm: m.storm,
          pick: m.pick,
          title: m.title,
          sub: m.sub,
        });
      }
  return { W, H, screen, zooms, clamps, scales, ways, edges, home: resolve(home), isles: near.map(resolve), models };
}

export default async function () {
  return { hud: await hud(), plunder: await plunder(), yard: await yard(), fleet: await fleet(), chart: await chart() };
}
