// dfo-net scene_feed and pane_feed: the world scene's rows and the new panes' fields the JS fills from what the relay
// and the account service carry, recorded off the real JS. Writes fixtures/net8/feed.json, read by
// crates/dfo-net/tests/net8_feed.rs:
// - stars: the real Starfall host (scenes/starfall/starfallHost.js) stepped through a night with its cell's ledgers
//   and the hub's holds (`onStar`); at each step its stars in order (key, phase) and its sky's beacons (fade, held);
// - rocket: the Rocket's stage moment off the hub's live event (world/rocketEvent.js createRocket set);
// - elite: the breach's state folded from its words (net/eliteGates/egLink.js foldEg), the circle the hall stands in
//   (egCircleOfHall) and its five halls' specs as the circle host draws them (egCircleSpecs);
// - bank: the classic bank's four labels (ui/bankWindow.js labels) over the character's own record;
// - transport: the transport window's owned rows off the pack (hasHorse, hasCart, hasDragon);
// - staff: the staff message box's rows (ui/staffMessageBox.js).
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net8');
const src = '../../src/';
await import('../../test/modsOff.js');

// ---- stars ----
const { createStarfallHost } = await import(`${src}scenes/starfall/starfallHost.js`);
const { starNightAt, starTimes, P_WAVE, P_HELD, P_LOST } = await import(`${src}net/starfall/starfallLaw.js`);
const { starCovenOf, STAR_COVENS } = await import(`${src}systems/starfall/starfallCovens.js`);
const { findStarSites } = await import(`${src}systems/starfall/starfallSites.js`);
const { findGateSite } = await import(`${src}systems/gate/gateSite.js`);
const { FESTIVALS } = await import(`${src}net/festivalLaw.js`);

const N = starNightAt(FESTIVALS[0].fromMs) + 30;
const COVEN = starCovenOf(N);
// Each coven's region 400 pixels in a block of its own, each pixel its own town's (the host tests' scan).
function scanOf(regions) {
  const byRegion = new Map(), townAt = new Int32Array(1000 * 500).fill(-1), towns = [];
  regions.forEach((region, i) => {
    const pixels = [];
    for (let y = 20 + i * 30; y < 40 + i * 30; y++)
      for (let x = 300; x < 320; x++) {
        const id = y * 1000 + x;
        pixels.push(id);
        townAt[id] = towns.length;
        towns.push({ name: `Town ${towns.length}`, px: x, py: y, region });
      }
    byRegion.set(region, Int32Array.from(pixels));
  });
  return { byRegion, towns, townAt };
}
const SCAN = scanOf([...new Set(STAR_COVENS.map((c) => c.region))]);
const sitesOf = (n) =>
  findStarSites(n, SCAN, {
    gateSiteOf: (day) => {
      try {
        return findGateSite(day, SCAN);
      } catch {
        return null;
      }
    },
  });

const realNow = Date.now;
const w = { t: starTimes(N, 0).omenAt - 1000, feet: null };
Date.now = () => w.t;
const noop = () => {};
const host = createStarfallHost({
  renderer: null,
  state: { pixelTranslation: (px, py, out) => ((out[0] = px * 100), (out[1] = 0), (out[2] = py * 100), out) },
  exteriorFoes: {
    newCampId: () => 1, spawnFoe: () => Promise.resolve(null), dropSiteFoes: noop, reclaimSite: noop, removeFoe: noop, foes: [],
  },
  gateScanOf: () => SCAN, warmGateScan: noop, surfaceAt: () => 0,
  player: { feetAt: () => w.feet }, walkMode: true, playerSpawned: true,
  online: { starReady: () => true, starGrantOk: true, sendStar: () => true },
  _wodPeerSprung: new Set(), wodPeerHeldAgo: () => 0, wodForgetPeer: noop, wodSprang: noop, wodUnsprang: noop,
  eventNotice: noop, labGrassField: { invalidate: noop }, _questRegionIndex: () => COVEN.region, gamePaused: () => false,
  townTalk: { hudHidden: false }, collider: null, _sharedOffsetMs: 0,
  audio: { playOneShot: noop, play3d: noop },
  storage: { getItem: () => null, setItem: noop },
});
const sites = [...sitesOf(N - 1), ...sitesOf(N)].map((s) => ({ n: s.n, k: s.k, px: s.px, py: s.py }));
const site = (k) => sites.find((s) => s.n === N && s.k === k);
const st = (k, over) => ({ k: 'st', n: N, s: k, px: site(k).px, py: site(k).py, p: P_WAVE, w: 1, wz: 3, kn: 0, wl: -1, lt: 100, nd: 2, b: 1, ow: 1, hc: 0, hd: 0, lo: 0, why: 0, ...over });
const T0 = starTimes(N, 0), T1 = starTimes(N, 1), T2 = starTimes(N, 2);
// each step: the clock, then the words heard (in order), then the frame and the sky read
const SCRIPT = [
  { t: T0.omenAt + 1000 },
  { t: T0.streakAt + 1000 },
  { t: T0.fallAt + 500 },
  { t: T0.fallAt + 5000 },
  { t: T0.fallAt + 5000, words: [st(0, { lt: 50 })] },
  { t: T0.fallAt + 6000, words: [st(0, { lt: 0 })] },
  { t: T0.fallAt + 7000, words: [st(0, { lt: 37.5 })] },
  { t: T0.fallAt + 8000, words: [st(0, { p: P_HELD, lt: 40, hd: T0.fallAt + 8000 })] },
  { t: T0.fallAt + 38_000 },
  { t: T1.fallAt + 5000 },
  { t: T1.fallAt + 5000, words: [st(1, { p: P_LOST, lt: 0, lo: T1.fallAt + 5000 })] },
  { t: T1.fallAt + 9000, words: [{ k: 'hd', n: N, s: 1, px: site(1).px, py: site(1).py, top: [], c: 2, at: T1.fallAt + 6000 }] },
  { t: T2.fallAt + 2000, words: [{ k: 'hds', l: [[N, 2, site(2).px, site(2).py, T2.fallAt + 1000]] }] },
  { t: T2.fallAt + 30_000 },
  { t: T2.fallAt + 30_000, words: [st(2, { p: P_HELD, hd: T2.fallAt + 500 })] },
  { t: T0.goneAt + 10 },
  { t: T2.endAt + 5000 },
];
const eye = [0, 2, 0];
const steps = SCRIPT.map((s) => {
  w.t = s.t;
  for (const word of s.words ?? []) host.onStar(word);
  host.frame();
  const sky = host.skyLists(eye);
  return {
    t: s.t,
    words: s.words ?? [],
    stars: host.state().map((S) => ({ key: S.key, phase: S.phase })),
    beacons: sky.beacons.map((b) => ({ fade: b.fade, held: b.held })),
  };
});
Date.now = realNow;
const stars = { sites, steps };

// ---- rocket ----
const { createRocket } = await import(`${src}world/rocketEvent.js`);
const ROCKET_EVENTS = [null, { kind: 'rocket', at: 1_700_000_000_000 }, { kind: 'sunbaby', at: 5 }, { kind: 'rocket', at: '1700000000123' }, { kind: 'rocket' }];
const rocket = ROCKET_EVENTS.map((ev) => {
  const r = createRocket();
  r.set(ev, { live: true });
  return { ev, on: r.on, at: r.on ? r.at : null };
});

// ---- elite ----
const { foldEg, EG_STATE_EMPTY } = await import(`${src}net/eliteGates/egLink.js`);
const { egCircleOfHall, egCircleSpecs } = await import(`${src}net/eliteGates/egLaw.js`);
const EG_WORDS = [
  { k: 'call', b: 'b1', seed: 424242, op: 0, rh: 0, n: 'Ada', ew: 0 },
  { k: 'st', b: 'b1', seed: 424242, egv: 10, op: 1700000000000, wk: 3, h: 3, sg: 'go', geo: 0, nx: [] },
  { k: 'st', b: 'b1', seed: 424242, egv: 10, op: 1700000000000, wk: 3, h: 7, sg: 'go', geo: 2, nx: [] },
  { k: 'st', b: 'b2', seed: 99, egv: 10, op: 1700000000500, wk: 1, h: 0, sg: 'wait', geo: 1, nx: [] },
];
let egState = EG_STATE_EMPTY;
const elite = EG_WORDS.map((word, i) => {
  egState = foldEg(egState, word, 1000 + i);
  const S = egState;
  const c = S.h > 0 ? egCircleOfHall(S.h) : null;
  return {
    word,
    b: S.b ?? null, seed: S.seed ?? 0, h: S.h ?? 0, geo: S.geo ?? 0, c,
    specs: c === null ? null : JSON.stringify(egCircleSpecs(S.seed >>> 0, c, S.geo | 0)),
  };
});

// ---- bank ----
const { BankWindow } = await import(`${src}ui/bankWindow.js`);
const { createBankAccounts } = await import(`${src}systems/banking.js`);
const { setSharedClock, setOwnMinutes, ownTimeLeftShort } = await import(`${src}systems/worldTick.js`);
const { isOnlinePage } = await import(`${src}systems/online/onlineLane.js`);
const { totalGoldAmount } = await import(`${src}systems/court.js`);
const OWN = 600_000;
setSharedClock(() => OWN);
setOwnMinutes(OWN);
// scenes/worldModes.js openBank's dueDateText, its short form (the parchment's)
const dueShort = (minutes) => {
  if (!(minutes > 0)) return '';
  const left = ownTimeLeftShort(minutes);
  if (left === 'now') return 'now';
  const own = left && `${left} of your time`;
  return own ? `in ${own}` : '';
};
const account = (r, gold, loan = 0, due = 0) => {
  const a = createBankAccounts(62);
  a[r].accountGold = gold;
  a[r].loanTotal = loan;
  a[r].loanDueDate = due;
  return a;
};
const LETTER = { group: 'MiscItems', templateIndex: 275, value: 250 };
const BANKS = [
  { region: 5, entity: { goldPieces: 120, bankAccounts: account(5, 4000) } },
  { region: 5, entity: { goldPieces: 120, bankAccounts: account(17, 9000), items: [LETTER] } },
  { region: 17, entity: { goldPieces: 0, bankAccounts: account(17, 0, 1500, OWN + 3 * 1440 + 7), wagonItems: [{ group: 'Currency', stackCount: 77 }] } },
  { region: 3, entity: { goldPieces: 9, bankAccounts: account(3, 1, 200, OWN + 90) } },
  { region: 3, entity: { goldPieces: 9, bankAccounts: account(3, 1, 200, OWN + 59.5) } },
  { region: 3, entity: { goldPieces: 9, bankAccounts: account(3, 1, 200, OWN - 5) } },
  { region: 70, entity: { goldPieces: 1, bankAccounts: account(1, 1) } },
];
// each case read offline, then on the online page (the Empire's account at every branch)
const readBank = ({ region, entity }) => {
  const win = new BankWindow({
    accounts: () => entity.bankAccounts,
    regionIndex: () => region,
    player: { gold: () => entity.goldPieces ?? 0, totalGold: () => totalGoldAmount(entity) },
    wagonGold: () => (entity.wagonItems ?? []).find((i) => i.group === 'Currency')?.stackCount ?? 0,
    dueDateText: (m, o) => (o?.short ? dueShort(m) : ''),
  });
  let labels = null;
  try {
    labels = win.labels();
  } catch {
    labels = null;
  }
  return { region, entity, labels };
};
const bank = BANKS.map(readBank);
const realLocation = globalThis.location;
globalThis.location = { search: '?online' };
const bankOnline = BANKS.map(readBank);
const onlineSeen = isOnlinePage();
globalThis.location = realLocation;
const timeLeft = [OWN + 1, OWN + 59, OWN + 60, OWN + 1439, OWN + 1440, OWN + 2881, OWN, OWN - 1, OWN + 0.25].map((m) => [m, ownTimeLeftShort(m)]);

// ---- transport ----
const { hasHorse, hasCart } = await import(`${src}systems/inventorySession.js`);
const { hasDragon, DRAGON_MOUNT_TEMPLATE: DRAGON } = await import(`${src}systems/dragon/dragonMount.js`);
const PACKS = [
  [],
  [{ group: 'Transportation', templateIndex: 94 }],
  [{ group: 'Transportation', templateIndex: 93 }, { group: 'Transportation', templateIndex: 94 }],
  [{ group: 'Transportation', templateIndex: 93 }, { templateIndex: DRAGON }],
];
const transport = PACKS.map((items) => ({ items, horse: hasHorse(items), cart: hasCart(items), dragon: hasDragon(items) }));

// ---- staff ----
const { staffMessageTitle, staffMessageFrom } = await import(`${src}ui/staffMessageBox.js`);
const staff = { title: staffMessageTitle(), from: staffMessageFrom('Asynian') };

mkdirSync(OUT, { recursive: true });
writeFileSync(
  join(OUT, 'feed.json'),
  JSON.stringify({ online: onlineSeen, stars, rocket, elite, bank, bankOnline, timeLeft, transport, staff }, null, 1),
);
