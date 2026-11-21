// The social screens' trade and land pages (group C), run through the JS that owns each rule: the Market tab's words
// (src/ui/marketTab.js), the Sigil Broker's labels (src/ui/brokerWindow.js), the Stable's words (src/ui/holdingsPages.js),
// the Seat tab's own sentences (src/ui/seatTab.js) and the Family tree's pan and zoom (src/ui/familyPages.js). The crate
// dfo-ui-social's tests/social_c.rs matches them. The UI's own words and numbers only; no game data is read.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

async function market() {
  const mt = await import('../../../src/ui/marketTab.js');
  const law = await import('../../../src/net/marketLaw.js');
  const secs = [-5, 0, 1, 59, 60, 61, 3599, 5340, 5400, 5401, 7200, 86400, 1e6];
  return {
    arrival: secs.map((s) => [s, mt.arrivalText(s, 0)]),
    views: law.MARKET_VIEWS.map((v) => [...v]),
    groups: mt.MARKET_VIEW_GROUPS.map(([p, ids]) => [p, [...ids]]),
    sorts: law.MARKET_SORTS,
    paged: [...law.MARKET_PAGED_VIEWS],
    shown: law.MARKET_SHOWN,
    pagesMax: law.MARKET_PAGES_MAX,
    words: mt.MARKET_WORDS,
  };
}

async function broker() {
  const bw = await import('../../../src/ui/brokerWindow.js');
  const sb = await import('../../../src/systems/sigil/sigilBroker.js');
  const eg = await import('../../../src/net/eliteGates/egPay.js');
  const ms = [0, 1, 59_999, 60_000, 60_001, 3_599_999, 3_600_000, 5 * 3_600_000 + 12 * 60_000, 86_400_000];
  const offers = [
    [{ ok: true, price: 4, have: 9 }],
    [{ ok: false, reason: 'stones', price: 12, have: 5 }],
    [{ ok: false, reason: 'bought', price: 4, have: 9 }],
    [{ ok: false, reason: 'gone', price: 4, have: 9 }],
  ].map(([s]) => [s, bw.buyLabel(s)]);
  const insig = [];
  for (const owned of [false, true])
    for (const worn of [false, true])
      for (const busy of [false, true])
        for (const pending of [false, true])
          for (const have of [10, 40])
            insig.push([owned, worn, busy, pending, have, bw.insigniaLabel({ owned, worn, price: 40 }, { have, busy, pending })]);
  const pan = [];
  for (const piece of [null, 'panoply-boots'])
    for (const have of [5, 20, 50])
      for (const pending of [false, true])
        bw.panoplyRows({ piece }).forEach((r, i) =>
          pan.push([piece, have, pending, i, r.bought, r.spent, bw.panoplyLabel(r, { have, pending }), bw.panoplyWhy(r, have)]),
        );
  return {
    turn: ms.map((m) => [m, bw.brokerTurnText(m)]),
    purse: [[0, 0], [1, 0], [3, 1], [12, 4]].map(([h, l]) => [h, l, bw.purseText(h, l)]),
    stones: [0, 1, 2, 20].map((n) => [n, sb.stonesText(n)]),
    refusals: sb.BROKER_REFUSALS,
    sold: bw.BROKER_SOLD('The Warden', 6),
    offers,
    insig,
    pan,
    sink: eg.EG_SINK_EMBERS,
    names: bw.panoplyRows(null).map((r) => [r.name, r.kind]),
  };
}

async function holdings() {
  const hp = await import('../../../src/ui/holdingsPages.js');
  const law = await import('../../../src/systems/horse/horseCartLaw.js');
  const sm = await import('../../../src/ui/settings/settingsMap.js');
  const cases = [];
  for (const hcc of [false, true])
    for (const persistence of [false, true])
      for (const transport of ['Foot', 'Horse', 'Cart'])
        for (const horseMode of Object.values(law.HORSE_MODE))
          for (const wagonMode of Object.values(law.WAGON_MODE))
            for (const stabled of [false, true])
              for (const [hasHorse, hasCart] of [[true, true], [true, false], [false, true]]) {
                const view = { persistence, hasHorse, hasCart, transport, horseMode, wagonMode, horseAt: 1500, wagonAt: 40.5, horseStabled: stabled, wagonStabled: !stabled };
                const w = hp.stableWords({ hcc, hasHorse, hasCart, view });
                const out = (x) => (x ? [x.state, x.tone === 'is-away', x.line] : null);
                cases.push({ hcc, persistence, transport, horseMode, wagonMode, stabled, hasHorse, hasCart, horse: out(w.horse), wagon: out(w.wagon) });
              }
  return {
    cases,
    far: [null, 0, 40, 40.5, 999, 1000, 1049, 1050, 1250, 12345].map((m) => [m, hp.farWords(m)]),
    paths: ['feat:mod-horse-cart-and-cargo', 'feat:mod-project-legacy', 'feat:living-world', 'nothing'].map((i) => [i, sm.optionPath(i)]),
  };
}

async function seat() {
  const st = await import('../../../src/ui/seatTab.js');
  const law = await import('../../../src/net/townSeatLaw.js');
  const seatOf = { key: 7, name: 'Wayrest', region: 17, tier: 'palace' };
  const next = [];
  const datas = [];
  for (const phase of ['muster', 'reckoning'])
    for (const rank of [0, 2])
      for (const pledges of [[], [{ region: 17, key: 9 }], [{ region: 17, key: 7 }], [{ region: 17, key: 7, held: true }], [1, 2, 3, 4, 5].map((r) => ({ region: r, key: r }))])
        for (const seasoned of [false, true])
          for (const bound of [null, 'g1', 'g2'])
            datas.push({ phase, reckoningAt: 20000, turningAt: 400000, mine: { guild: 'g1', rank, pledges, seasoned, bound } });
  datas.push({ phase: 'muster', mine: null });
  for (const d of datas)
    next.push({
      d,
      step: st.seatNextStep(seatOf, d, { nameOf: (k) => (k === 9 ? 'Kambria' : null), nowS: 1000 }),
      may: st.seatMayPledgeHere(seatOf, d),
      open: st.seatGuideOpen(seatOf, d),
    });
  return {
    about: st.seatAbout(seatOf),
    next,
    span: [-5, 0, 59, 60, 3599, 3600, 3661, 86399, 86400, 90061, 1e6].map((s) => [s, law.seatSpanWords(s)]),
    tribute: [0, 5, 10, 45, 1250].map((r) => [r, law.seatTributeLine(r)]),
    panels: st.SEAT_PANELS,
    phases: st.SEAT_PHASES.map((p) => [...p]),
    words: st.SEAT_TAB_WORDS,
    pledge: [law.SEAT_PLEDGE_WORDS.pledge(seatOf), law.SEAT_PLEDGE_WORDS.move(seatOf), law.SEAT_PLEDGE_WORDS.drop, law.SEAT_PLEDGE_WORDS.full],
    relinquish: law.SEAT_RELINQUISH_WORDS,
    consts: [law.SEAT_PLEDGE_REGIONS_MAX, law.SEAT_MEMBER_WAIT_S, law.TRIBUTE_MARKS_PER_INFLUENCE, st.SEAT_RELINQUISH_ARM_MS],
  };
}

async function family() {
  const fp = await import('../../../src/ui/familyPages.js');
  const fam = await import('../../../src/systems/legacy/family.js');
  const zooms = [];
  for (const zoom of [0.4, 1, 1.5])
    for (const factor of [fp.TREE_ZOOM_STEP, 1 / fp.TREE_ZOOM_STEP, 3, 0.1]) {
      const v = fp.zoomAbout({ zoom, x: 12, y: -30 }, factor, 100, 60);
      zooms.push([zoom, factor, v.zoom, v.x, v.y]);
    }
  const centres = [[0, 0], [2, 1], [5, 3]].flatMap(([x, y]) =>
    [0.5, 1].map((z) => [x, y, z, ...Object.values(fp.centreOn({ x, y }, 520, 340, z))]),
  );
  return {
    tree: [fp.TREE_NODE_W, fp.TREE_NODE_H, fp.TREE_SLOT_W, fp.TREE_ROW_H, fp.TREE_ZOOM_MIN, fp.TREE_ZOOM_MAX, fp.TREE_ZOOM_STEP],
    zooms,
    centres,
    pages: fp.FAMILY_PAGE_SECTIONS.map(([, t]) => t),
    howto: fp.FAMILY_HOWTO_WORDS,
    seatHint: fp.SEAT_HINT,
    models: [fam.MODELS.bloodline, fam.MODELS.enduring].map((m) => [fp.modelWord(m), fp.modelLine(m)]),
    noFamily: [
      fp.noFamilyLine(null),
      fp.noFamilyLine({ on: () => false }),
      fp.noFamilyLine({ on: () => true, choice: () => fam.NO_LINEAGE }),
      fp.noFamilyLine({ on: () => true, choice: () => null, online: () => true }),
      fp.noFamilyLine({ on: () => true, choice: () => null, online: () => false }),
    ],
  };
}

export default async function () {
  return {
    market: await market(),
    broker: await broker(),
    holdings: await holdings(),
    seat: await seat(),
    family: await family(),
  };
}
