// The gate's and the Elite Breach's screens, run through the JS that owns each rule: src/ui/gate/* and
// src/ui/eliteGates/*'s pure models and words, which the crate dfo-ui-world's tests/gate.rs matches. Numbers and the
// windows' own words only; no game data is read.
import './_worldpins.mjs';

const range = (n) => Array.from({ length: n }, (_, i) => i);

async function gate() {
  const chart = await import('../../../src/ui/gate/gateDamageChart.js');
  const title = await import('../../../src/ui/gate/gateTitleCard.js');
  const ground = await import('../../../src/ui/gate/gateGroundView.js');
  const mark = await import('../../../src/ui/gate/gateMapMark.js');
  const bar = await import('../../../src/ui/gate/gateBossBar.js');
  const law = await import('../../../src/net/gate/gateLaw.js');
  const brain = await import('../../../src/net/gate/gateBrain.js');

  const numbers = [0, 1, 999, 1000, 1234.5, 999999.5, 1e7, -3, NaN].map((v) => [Number.isNaN(v) ? null : v, chart.chartNumber(v)]);
  const shares = [[0, 10], [1, 200], [5, 200], [50, 200], [200, 200], [3, 0]].map(([p, w]) => [p, w, chart.chartShare(p, w)]);

  const dmOf = (n, { hosted = false, healed = false } = {}) =>
    range(n).map((i) => ({
      n: `Fighter${i}`,
      l: 10 + i,
      d: 10000 - i * 731,
      h: 40 - i,
      b: 900 - i * 13,
      x: i % 3,
      f: i % 2,
      ...(hosted ? { a: i * 17 } : {}),
      ...(healed && i % 2 ? { hl: i * 250 } : {}),
    }));
  const charts = [];
  for (const [n, o] of [[3, {}], [12, {}], [12, { hosted: true }], [5, { healed: true }], [14, { hosted: true, healed: true }]]) {
    const dm = dmOf(n, o);
    for (const me of [null, 'fighter1', 'Fighter11', 'nobody'])
      for (const now of [1000, 1500, 1600, 1800, 3000, 60_000, 61_000, 61_600])
        for (const fn of [undefined, n + 4]) {
          const m = chart.damageChartModel({ dm, n: fn }, { boss: 'The Warden', me, since: 0, now, crystals: 'Crystals' });
          charts.push({ dm, n: fn ?? null, me, now, m: m && { ...m, key: undefined, theme: undefined } });
        }
  }

  const titles = [];
  const beat = { kind: 'wake', at: 1000, until: 4000, kicker: 'K', main: 'Main', sub: 'Sub' };
  for (const now of [500, 1000, 1100, 1450, 2000, 3500, 3800, 4000]) titles.push({ now, m: title.titleCardModel(beat, now) });
  titles.push({ now: 1500, m: title.titleCardModel({ ...beat, main: '' }, 1500) });

  const grounds = [];
  const perils = [null, { name: 'Ground Slam', t: 0.5, arrow: 47 }, { name: 'X', t: 1.2, now: true, color: [0.2, 0.4, 1], order: 'Jump!' }];
  for (const inside of [false, true])
    for (const peril of perils)
      for (const biteAt of [-Infinity, 900])
        for (const blindAt of [-Infinity, 0])
          for (const now of [1000, 1300])
            grounds.push({
              inside, peril, biteAt: Number.isFinite(biteAt) ? biteAt : null, blindAt: Number.isFinite(blindAt) ? blindAt : null, now,
              m: ground.groundViewModel({ inside, ground: inside ? 'Rime' : '', color: [1, 0.5, 0.2], biteAt, biteColor: [1, 0, 0], now, peril, blindAt }),
            });

  const rings = [
    [{ cx: 10, cy: 10, r: 4 }, 0, 0, 20, 20],
    [{ cx: 10.3, cy: 7.8, r: 6.5 }, 4, 2, 9, 30],
    [{ cx: -3, cy: 50, r: 9 }, -10, 40, 15, 15],
  ].map(([m, ox, oy, w, h]) => ({ m, ox, oy, w, h, t: mark.gateRingTexels(m, ox, oy, w, h) }));

  const halves = [];
  const H = brain.HALF;
  for (const [kn, su, sh, lo] of [[1, 2500, 5000, 1], [0, 2500, 5000, 0], [2, 0, 0, 1], [0, 0, 0, 0]])
    for (const b of [H.blade, H.flame])
      for (const now of [0, 3000, 6000]) {
        const s = { stunUntil: su, shieldUntil: sh, sd: { kn: { [b]: kn }, fl: { su, sh }, lo: { [b]: lo } } };
        halves.push({ kn, su, sh, lo: !!lo, now, t: bar.halfState(s, b, now) });
      }

  const countdowns = [-5, 0, 1, 999, 1000, 59_001, 61_000, 3_600_000, NaN].map((v) => [Number.isNaN(v) ? null : v, law.countdownText(v)]);
  return { numbers, shares, charts, titles, grounds, rings, halves, countdowns };
}

async function eg() {
  const board = await import('../../../src/ui/eliteGates/egBoardWindow.js');
  const hud = await import('../../../src/ui/eliteGates/egHud.js');
  const party = await import('../../../src/ui/eliteGates/egParty.js');
  const spire = await import('../../../src/ui/eliteGates/egSpireHud.js');
  const access = await import('../../../src/ui/eliteGates/egAccess.js');
  const start = await import('../../../src/ui/eliteGates/egStartWindow.js');
  const beats = await import('../../../src/ui/eliteGates/egBeats.js');
  const law = await import('../../../src/net/eliteGates/egLaw.js');

  const clocks = [-1, 0, 59.9, 60, 3599, 3600, 3725, 86399].map((s) => [s, board.egBoardClock(s)]);
  const counts = [-1, 0, 1, 999, 1000, 61_001, 600_000].map((ms) => [ms, law.egCountText(ms)]);
  const ranks = [0, 1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 101, 111, 112].map((n) => [n, hud.egRankText(n)]);
  const lines = [];
  for (const k of ['descent', 'depths', 'other'])
    for (const br of ['alone', 'few', 'company', 'nope'])
      for (const rank of [0, 1, 2, 13]) lines.push({ k, br, rank, t: hud.egBoardLine({ k, br, rank }) });
  const P = beats.EG_PRES_TEXT;
  const words = { left: P.recapLeft, recall: P.recapRecall, share: P.recapShare, healed: P.recapHealed };
  const members = [];
  for (const left of ['home', 'forsaken', 'fallen', 'standing', 'away'])
    for (const falls of [0, 1, 3])
      for (const share of [null, '25%'])
        for (const healed of [null, 0, 12345]) {
          const m = { numeral: 'II', name: 'Ann', falls, recall: falls ? 'spent' : 'held', left, share, healed };
          members.push({ m, t: hud.egRecapMemberLine(m, words) });
        }
  const names = [[], ['A'], ['A', 'B'], ['A', 'B', 'C']].map((n) => [n, start.egNamesText(n)]);

  // a company: [sub, name, n, alive, home, inn, wit, forsaken, falls, recall]
  const co = [
    ['s1', 'Ann', 1, 1, 0, 1, 0, 0, 0, 1],
    ['s2', 'Bo', 2, 1, 0, 1, 0, 0, 2, 0],
    ['s3', 'Cy', 3, 0, 0, 1, 1, 0, 1, 1],
    ['s4', 'Di', 4, 1, 1, 1, 0, 0, 0, 1],
    ['s5', 'Ed', 5, 0, 0, 1, 0, 1, 3, 0],
    ['s6', 'Fa', 9, 0, 0, 1, 0, 0, 1, 1],
  ];
  const company = hud.egCompanyRows({ co });
  const parties = [];
  for (const sg of ['trial', 'rest'])
    for (const hw of [0, 5000])
      for (const split of [false, true]) {
        const E = {
          b: 1, sg, hw, co,
          fight: { mk: [['s1', 2, 99_999], ['s1', 3, 99_999], ['s1', 2, 99_999], ['s2', 5, 99_999], ['s2', 3, 10]] },
          mm: [['s3', 4, 0, 0, 's2']],
        };
        const absent = new Map([['s1', 1000], ['s2', 8000]]);
        const roads = new Map(split ? [['s1', 0], ['s2', 1]] : [['s1', 0]]);
        const rows = party.egPartyRows(E, 60_000, { absent, roads });
        parties.push({ sg, hw, split, rows: [...rows.entries()].map(([k, r]) => [k, { ...r, sigilKeys: undefined }]) });
      }

  const falls = [];
  for (const f of [{ at: 1000 }, { at: 1000, down: true }, { at: 1000, final: true, lost: 3 }])
    for (const still of [false, true])
      for (const now of [900, 1000, 1600, 2200, 3000, 4800, 5000, 5100, 5400, 5600, 6000])
        falls.push({ f: { at: f.at, down: !!f.down, fin: !!f.final, lost: f.lost ?? 0 }, still, now, m: (({ card, ...r }) => ({ ...r, card: card && { main: card.main, sub: card.sub, lost: card.lost, alpha: card.alpha } }))(spire.egFallModel(f, now, { still }) ?? { card: null, none: true }) });
  const dither = [0, 0.1, 0.25, 0.5, 0.74, 1, 2].map((l) => [l, spire.egDitherCells(l).length]);
  const doors = [];
  for (const yaw of [0, 0.5, 1.6, -2.4, 3.1])
    for (const [x, z] of [[0, 10], [5, 5], [-8, 2], [0, -6], [3, 0.1]])
      doors.push({ yaw, x, z, m: spire.egDoorMarker({ x: 1, z: 2 }, { x, z }, yaw) });
  const ff = [[1280, 720], [560, 900], [900, 560], [400, 300], [561, 900]].map(([w, h]) => [w, h, spire.egFormFactor({ w, h })]);
  const touch = [];
  for (const witness of [false, true])
    for (const rest of [false, true])
      for (const bridge of [false, true])
        for (const ping of [0, 2500]) touch.push({ witness, rest, bridge, ping, b: spire.egTouchButtons({ witness, rest, bridge, ping }) });
  const pads = [];
  for (const dir of ['up', 'down', 'left', 'right'])
    for (const kind of ['tap', 'hold', 'release'])
      for (const o of [{}, { recap: true }, { panel: true }, { witness: true }, { bridge: true }, { bridge: true, panel: true }])
        pads.push({ dir, kind, o, a: spire.egPadAct(dir, kind, o) });
  const colours = [[1, 0.24, 0.28], [1, 0.82, 0.38], [0.2, 0.95, 1], [0, 0, 0], [1, 1, 1], [0.03, 0.5, 0.97]];
  const cvd = [];
  for (const c of colours) for (const k of [null, 'protan', 'deutan', 'tritan']) cvd.push({ c, k, lab: access.egCvd(c, k) });
  const dist = [];
  for (const k of [null, 'deutan']) dist.push({ k, d: access.egCvdDistance(colours[0], colours[1], k) });
  const fills = ['x', 0, 0.4, 0.7, 1, 2].map((v) => [v, access.egFillOf(v)]);
  const palettes = ['standard', 'contrast', 'deutan', 'tritan', 'nope'].map((k) => {
    const p = access.egPaletteOf(k);
    return { k, key: p.key, name: p.name, danger: p.danger, safety: p.safety, hazard: p.hazard, keyline: p.keyline, hatch: p.hatch };
  });
  return { clocks, counts, ranks, lines, members, names, co, company, parties, falls, dither, doors, ff, touch, pads, cvd, dist, fills, palettes };
}

export default async function () {
  return { gate: await gate(), eg: await eg() };
}
