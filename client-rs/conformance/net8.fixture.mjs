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
// Writes fixtures/net8/routes.json too, read by crates/dfo-net/tests/net8_routes.rs: the requests the panes' presses
// send, driven through the real windows (ui/guild/guildRanksPage.js over the real GuildBook, ui/homeTransferWindow.js
// over the real onlineHomes, net/staffMessages.js) and the account client over a fake fetch, each request kept.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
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
  // scenes/eliteGates/egClient.js spireFrame's own gates (`!E.b`, `!(E.h > 0)`), inline in a frame that needs a whole
  // breach to run; the circle and its halls are the law's own
  const c = S.b && S.h > 0 ? egCircleOfHall(S.h) : null;
  return {
    word,
    b: S.b ?? null, seed: S.seed ?? 0, h: S.h ?? 0, geo: S.geo ?? 0, c,
    specs: c === null ? null : JSON.stringify(egCircleSpecs(S.seed >>> 0, c, S.geo | 0)),
  };
});

// ---- bank ----
const { BankWindow } = await import(`${src}ui/bankWindow.js`);
const { createBankAccounts } = await import(`${src}systems/banking.js`);
const { setSharedClock, setOwnMinutes, ownTimeLeftShort, ownTimeLeftText } = await import(`${src}systems/worldTick.js`);
const { dateString, dateFromClassicMinutes } = await import(`${src}systems/gameDate.js`);
const { isOnlinePage } = await import(`${src}systems/online/onlineLane.js`);
const { totalGoldAmount } = await import(`${src}systems/court.js`);
const OWN = 600_000;
setSharedClock(() => OWN);
setOwnMinutes(OWN);
// scenes/worldModes.js openBank's own dueDateText, its text taken from the file (a closure inside createWorldModes,
// which cannot run here) and run over the names it reads
const dueDateText = (() => {
  const text = readFileSync(join(here, '../../src/scenes/worldModes.js'), 'utf8');
  const at = text.indexOf('dueDateText: (minutes,');
  if (at < 0) throw new Error('worldModes.js dueDateText is gone');
  const from = text.indexOf('(', at);
  let i = text.indexOf('{', text.indexOf('=>', from)), depth = 0;
  for (; i < text.length; i++) {
    if (text[i] === '{') depth++;
    else if (text[i] === '}' && --depth === 0) break;
  }
  const fn = text.slice(from, i + 1);
  return new Function('ownTimeLeftShort', 'ownTimeLeftText', 'dateString', 'dateFromClassicMinutes', `return (${fn});`)(
    ownTimeLeftShort, ownTimeLeftText, dateString, dateFromClassicMinutes);
})();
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
  // the record's fields as they come, printed raw: no gold field, a count as text, a due date as text
  { region: 5, entity: { goldPieces: 120, bankAccounts: account(5, undefined, '3', '600100'), wagonItems: [{ group: 'Currency', stackCount: '5' }] } },
  { region: 5, entity: { goldPieces: 120, bankAccounts: account(5, 7, 2, null), wagonItems: [{ group: 'Currency', stackCount: null }] } },
];
// each case read offline, then on the online page (the Empire's account at every branch)
const readBank = ({ region, entity }) => {
  const win = new BankWindow({
    accounts: () => entity.bankAccounts,
    regionIndex: () => region,
    player: { gold: () => entity.goldPieces ?? 0, totalGold: () => totalGoldAmount(entity) },
    wagonGold: () => (entity.wagonItems ?? []).find((i) => i.group === 'Currency')?.stackCount ?? 0,
    dueDateText,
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
// with no shared clock, as offline: the classic dates
setSharedClock(null);
const bankNoClock = BANKS.map(readBank);
setSharedClock(() => OWN);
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
  JSON.stringify({ online: onlineSeen, stars, rocket, elite, bank, bankOnline, bankNoClock, timeLeft, transport, staff }, null, 1),
);
writeFileSync(join(OUT, 'routes.json'), JSON.stringify(await routes(), null, 1));

// ---- routes: the panes' presses through the real windows, over a fake fetch ----
async function routes() {
  const ac = await import(`${src}net/accountClient.js`);
  const { GuildBook } = await import(`${src}net/guild/guildBook.js`);
  const { guildRanksNodes } = await import(`${src}ui/guild/guildRanksPage.js`);
  const { GUILD_POWERS_EDITABLE } = await import(`${src}net/guild/guildLaw.js`);
  const { openHomeTransfer, answerHomeTransfer } = await import(`${src}ui/homeTransferWindow.js`);
  const { createOnlineHomes } = await import(`${src}systems/online/onlineHomes.js`);
  const { createStaffMessages } = await import(`${src}net/staffMessages.js`);

  const BASE = 'https://acct.example';
  const SESSION = { id: 'a1', name: 'Ada', kind: 'account', sessionId: 's1', secret: 'sec-1' };
  const store = new Map([[ac.SERVICE_KEY, BASE], [ac.SESSION_KEY, JSON.stringify(SESSION)]]);
  const storage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => { store.set(k, String(v)); }, removeItem: (k) => { store.delete(k); } };
  let sent = [];
  let reply = () => ({ ok: true });
  const fetch = async (url, init = undefined) => {
    const req = { path: String(url).slice(BASE.length), method: init?.method ?? 'GET', body: typeof init?.body === 'string' ? JSON.parse(init.body) : null };
    sent.push(req);
    const body = reply(req);
    const h = { 'content-type': 'application/json' };
    return { ok: true, status: 200, headers: { get: (k) => h[k.toLowerCase()] ?? null }, json: async () => body, text: async () => JSON.stringify(body) };
  };
  const settle = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
  const CH = 'c-ada1';

  // the guild window's Ranks page: its buttons as the window's kit gets them, pressed only while enabled
  const node = () => ({ append() {}, replaceChildren() {}, setAttribute() {}, addEventListener() {}, textContent: '' });
  const guild = [];
  const ranksCase = async (name, v, busy, press) => {
    const g = new GuildBook({ door: ac.accountGuilds({ fetch, storage }), character: () => CH, wallet: null });
    const armed = new Set();
    let buttons = [];
    const k = {
      draft: {}, doc: { createElement: () => node() }, el: () => node(), field: () => {}, paint() {}, redraw() {},
      btn: (label, o) => { buttons.push({ label, enabled: () => o.enabled !== false, run: o.run }); return node(); },
      live: (label, state, o) => { buttons.push({ label, enabled: () => state().enabled, run: o.run }); return node(); },
      act: (p) => p, arm: (key) => armed.add(key), armed: (key) => armed.has(key),
    };
    const draw = () => { buttons = []; guildRanksNodes(k, g, v, v.rank); };
    g.busy = busy;
    draw();
    let label;
    if (press.names) { k.draft.rankNames = [...press.names]; label = 'Save ranks'; }
    else if (press.grid) { k.draft.powers = Object.fromEntries(GUILD_POWERS_EDITABLE.map((p) => [p, press.grid[p] ?? []])); label = 'Save permissions'; }
    else {
      const use = buttons.find((b) => b.label === 'Use the defaults');
      if (use?.enabled()) use.run();
      label = 'Sure? Defaults';
    }
    draw();
    const b = buttons.find((x) => x.label === label);
    sent = [];
    let request = null;
    if (b && b.enabled()) {
      g.busy = false;
      await b.run();
      await settle();
      request = sent[0] ?? null;
    }
    const args = press.names ?? (press.grid ? GUILD_POWERS_EDITABLE.map((p) => `${p}=${(press.grid[p] ?? []).join(',')}`) : []);
    guild.push({ name, view: v, busy, verb: press.names ? 'renameRanks' : 'setPowers', args, request });
  };
  const SIX = { id: 'g1', rank: 0, ranks: ['A', 'B', 'C', 'D', 'E', 'F'], powers: { invite: [1] } };
  const FOUR = { id: 'g2', rank: 0, ranks: ['A', 'B', 'C', 'D'], powers: null };
  await ranksCase('six ranks: rank 5 and the six-rank defaults', SIX, false, { grid: { invite: [1], withdraw: [1, 5], deposit: [1, 2, 3] } });
  await ranksCase('six ranks: the defaults kept out', SIX, false, { grid: { invite: [1, 2], deposit: [1, 2, 3, 4, 5] } });
  await ranksCase('powers unchanged', SIX, false, { grid: { invite: [1] } });
  await ranksCase('powers while busy', SIX, true, { grid: { invite: [1, 2] } });
  await ranksCase('the defaults', SIX, false, {});
  await ranksCase('the defaults while busy', SIX, true, {});
  await ranksCase('a member has no grid to save', { ...SIX, rank: 3 }, false, { grid: { invite: [1, 2] } });
  await ranksCase('rename', FOUR, false, { names: ['Lord', 'Knight', 'Squire', 'Page'] });
  await ranksCase('rename to more ranks', FOUR, false, { names: ['A', 'B', 'C', 'D', 'E'] });
  await ranksCase('rename unchanged', FOUR, false, { names: ['A', 'B', 'C', 'D'] });
  await ranksCase('rename the defaults unchanged', { id: 'g3', rank: 0 }, false, { names: ['Guildmaster', 'Officer', 'Member', 'Recruit'] });
  await ranksCase('rename two the same', FOUR, false, { names: ['A', 'A', 'B', 'C'] });
  await ranksCase('rename while busy', FOUR, true, { names: ['W', 'X', 'Y', 'Z'] });
  await ranksCase('rename as a member', { ...FOUR, rank: 2 }, false, { names: ['W', 'X', 'Y', 'Z'] });

  // a house's own door: the window's questions answered in turn, the offer sent at its confirm
  const homes = [];
  const homeCase = async (name, character, press) => {
    const onlineHomes = createOnlineHomes({ api: ac.accountHomes({ fetch, storage }), character: () => character });
    const host = { onlineHomes, realmAct: null };
    let shown = [];
    const show = (w) => shown.push(w);
    const last = () => shown[shown.length - 1];
    const pick = (code) => last()?.options?.find((o) => o.code === code)?.action();
    sent = [];
    const [map, bk] = [7, 3];
    if (press.op === 'offer') {
      openHomeTransfer(map, bk, host, () => {}, (c) => c, null, show);
      const n = shown.length;
      last().onSubmit(press.to);
      if (shown.length > n && last().options === undefined && last().label?.startsWith('Price')) {
        last().onSubmit(press.price);
        pick(press.decor ? 'KeyY' : 'KeyN');
        if (press.decor) pick(press.goods ? 'KeyY' : 'KeyN');
        pick('KeyY');
      }
    } else if (press.op === 'cancel') {
      openHomeTransfer(map, bk, host, () => {}, (c) => c, press.home.giving, show);
      pick('KeyW');
    } else {
      answerHomeTransfer(map, bk, press.home, false, host, () => {}, (c) => c, show);
      pick('KeyY');
    }
    await settle();
    const args = press.op === 'offer'
      ? [String(map), String(bk), press.to, press.price, String(press.decor), String(press.goods)]
      : [String(map), String(bk), String(press.op === 'cancel' ? press.home.giving : press.home.offer?.id)];
    homes.push({ name, character, verb: press.op, args, home: press.home ?? null, request: sent[0] ?? null });
  };
  await homeCase('an offer', CH, { op: 'offer', to: 'bob', price: '100', decor: true, goods: false });
  await homeCase('the goods too', CH, { op: 'offer', to: 'bob', price: '0', decor: true, goods: true });
  await homeCase('the furnishings taken back', CH, { op: 'offer', to: 'bob', price: '5', decor: false, goods: true });
  await homeCase('a price under 0', CH, { op: 'offer', to: 'bob', price: '-5', decor: true, goods: false });
  await homeCase('a price over the most', CH, { op: 'offer', to: 'bob', price: '200000000', decor: true, goods: false });
  await homeCase('a part of a gold piece', CH, { op: 'offer', to: 'bob', price: '12.9', decor: true, goods: false });
  await homeCase('a price that is no number', CH, { op: 'offer', to: 'bob', price: 'lots', decor: true, goods: false });
  await homeCase('a name trimmed', CH, { op: 'offer', to: ' bob ', price: '1', decor: true, goods: false });
  await homeCase('no account name', CH, { op: 'offer', to: 'a b!', price: '1', decor: true, goods: false });
  await homeCase('a name too short', CH, { op: 'offer', to: 'bo', price: '1', decor: true, goods: false });
  await homeCase('no character', null, { op: 'offer', to: 'bob', price: '1', decor: true, goods: false });
  await homeCase('a withdraw', CH, { op: 'cancel', home: { giving: 'o1' } });
  await homeCase('a withdraw by a number', CH, { op: 'cancel', home: { giving: 7 } });
  await homeCase('a decline', CH, { op: 'decline', home: { offer: { id: 5, price: 1 } } });

  // the staff box: the hub's nudge, the service asked at once, the box's OK said, and the ones past the bound asked
  let clock = 10_000;
  const boxes = [];
  const answers = [
    { messages: [{ id: 'm1', from: 'Asynian', text: 'Hi' }], more: true },
    {},
    { messages: [{ id: 'm2', from: 'Asynian', text: 'Again' }] },
    {},
  ];
  let n = 0;
  reply = () => answers[n++] ?? {};
  sent = [];
  const staffLog = [];
  const sm = createStaffMessages(null, { fetch, storage, show: (b) => boxes.push(b), now: () => clock, wait: () => {} });
  const step = (at, what) => staffLog.push({ at, what, sent: sent.length, box: boxes.length });
  sm.heard('m1');
  await settle();
  step(clock, 'heard');
  clock = 20_000;
  boxes[0].onOk();
  await settle();
  step(clock, 'ok');
  clock = 30_000;
  boxes[1].onOk();
  await settle();
  step(clock, 'ok');
  const staffRoutes = { requests: sent, answers: answers.map((data) => ({ ok: true, data, status: 200 })), steps: staffLog, boxes: boxes.map((b) => [b.from, b.text]) };
  return { character: CH, guild, homes, staff: staffRoutes };
}
