// The online page's homes, checkpoints, unsaved notice, home mutes and sync (systems/online/*.js) as the JS answers
// them. Storage is a fake localStorage; a law another module owns (homeMayEnter, rentDaysLeft) rides in as an argument.
const mem = new Map();
const fake = {
  get length() { return mem.size; },
  key: (i) => [...mem.keys()][i] ?? null,
  getItem: (k) => (mem.has(k) ? mem.get(k) : null),
  setItem: (k, v) => mem.set(k, String(v)),
  removeItem: (k) => mem.delete(k),
};
globalThis.localStorage = fake;
globalThis.location = { search: '' };

const OH = await import('../../../src/systems/online/onlineHomes.js');
const HL = await import('../../../src/net/homeLaw.js');
const HM = await import('../../../src/systems/online/homeMute.js');
const CP = await import('../../../src/systems/online/onlineCheckpoint.js');
const CL = await import('../../../src/systems/online/onlineCheckpointClock.js');
const UN = await import('../../../src/systems/online/realmUnsavedNotice.js');
const SC = await import('../../../src/systems/online/strandedCopy.js');
const SY = await import('../../../src/systems/online/onlineSync.js');
const OL = await import('../../../src/systems/online/onlineLane.js');
const ST = await import('../../../src/systems/settings/settings.js');
const MS = await import('../../../src/systems/modSettings.js');
const UP = await import('../../../src/systems/uiPrefs.js');

const ids = (rows) => (rows == null ? rows : rows.map((r) => r.id));

export default async function (rec) {
  // ── homes ──
  for (const n of [0, 1, 2, 3, 5, 6, 7, 40, -2, 2.5, NaN]) rec.call('homeRetryMs', OH.homeRetryMs, n);
  const bds = [
    { buildingKey: 5, buildingType: 1 }, { buildingKey: 5, buildingType: 17 }, { buildingKey: 5, buildingType: 18, factionId: 42 },
    { buildingKey: 5, buildingType: 18, factionId: 0 }, { buildingKey: 5, buildingType: 18 }, { buildingKey: 5, buildingType: 20 },
    { buildingKey: 5, buildingType: 21 }, { buildingKey: 5, buildingType: 22, hasInterior: false }, { buildingKey: 5, buildingType: '19' },
    { buildingKey: 5, buildingType: 23 }, { buildingKey: 0, buildingType: 17 }, { buildingKey: 2 ** 24 + 1, buildingType: 17 },
    { buildingKey: 1.5, buildingType: 17 }, { buildingKey: 5, buildingType: 18, factionId: '0' }, null, {},
  ];
  for (const bd of bds) {
    rec.call('homeCandidate', OH.homeCandidate, bd);
    for (const q of [false, true]) rec.call('homePurchasable', (b, q) => OH.homePurchasable(b, { isActiveQuestBuilding: () => q, mapId: 0 }), bd, q);
  }
  for (const nm of ['OnlineHome [MapID=12, BuildingKey=34]', 'OnlineHome [MapID=4294967295, BuildingKey=16777216]|L2', 'OnlineHome [MapID=0, BuildingKey=3]',
    'OnlineHome [MapID=4294967296, BuildingKey=3]', 'OnlineHome [MapID=5, BuildingKey=16777217]', 'OnlineHome [MapID=-5, BuildingKey=3]', 'Other', '', null])
    rec.call('homeSceneOf', OH.homeSceneOf, nm);
  for (const [m, k] of [[12, 34], [-1, 7], [4294967297, 2]]) rec.call('homeSceneName', OH.homeSceneName, m, k);
  for (const p of [1000, 1001, 0, -5, 2.5, '100', null, 2 ** 53, 333]) {
    rec.call('homeRefund', OH.homeRefund, p);
    for (const h of [{ refund: 70 }, { refund: -1 }, { refund: 2.5 }, {}, null]) rec.call('homeSaleOffer', OH.homeSaleOffer, h, p);
  }
  for (const d of [{ exterior: { exteriorData: { width: 3, height: 4 } } }, { exterior: { exteriorData: { width: 0, height: 4 } } }, {}, null, { exterior: { exteriorData: { width: '2', height: 2 } } }])
    rec.call('homeTownBlocks', OH.homeTownBlocks, d);
  for (const [s, sc] of [[{ x: 10, z: 20 }, 0.025], [{ x: -1, z: 2 }, 1], [null, 1], [{ x: 3 }, 2], [{ x: '2', z: 3 }, 1.5]]) rec.call('homeFootprintM2', OH.homeFootprintM2, s, sc);

  const homes = [null, { own: true }, { owner: 'Ann', entry: 'public' }, { owner: 'Ann', entry: 'party' }, { owner: 'Ann', entry: 'private' },
    { owner: 'Ann', mine: true }, { owner: 'Ann', deed: true }, { owner: 'Ann', myVote: 1 }, { owner: 'Ann', myVote: -1, deed: true },
    { owner: 'Ann', rent: { from: 40 } }, { owner: 'Ann', rent: { from: 40 }, mine: true }, { owner: 'Ann', offer: { price: 0 } },
    { owner: 'Ann', tenant: 2e9, rent: { from: 1 }, offer: { price: 5 } }, { owner: 'Ann', own: true, keeper: true },
    { hall: { name: 'SH' }, member: true, keeper: true, hallEntry: 'guild', hallSell: true }, { hall: { name: 'SH' }, entry: 'public' },
    { hall: { name: 'SH' }, insider: true, myVote: -1 }, { hall: { name: 'SH' }, member: true, hallSell: 'yes' }];
  const nowS = 1_900_000_000;
  for (const h of homes) {
    for (const party of [[], ['ann']]) {
      const may = HL.homeMayEnter(h, { partyNames: party, nowS });
      for (const qs of [false, true]) rec.call('homeDoorAnswer', (h, may, qs) => OH.homeDoorAnswer(h, { partyNames: party, questSite: qs }), h, may, qs);
    }
    rec.call('homeOutsideKept', OH.homeOutsideKept, h);
    rec.call('homeStationsServe', OH.homeStationsServe, h);
    rec.call('homeVotable', OH.homeVotable, h);
    rec.call('homeVoteRows', (h) => ids(OH.homeVoteRows(h)), h);
    rec.call('homeVoteChoices', (h) => OH.homeVoteChoices(h).map((c) => [c.code, c.vote]), h);
    for (const v of [0, 1, -1]) rec.call('homeVotePressable', OH.homeVotePressable, h, v);
    rec.call('hallManaged', (h) => [OH.hallEntryTurnable(h), OH.hallSellable(h), OH.hallManaged(h)], h);
    const days = HL.rentDaysLeft(h?.tenant, nowS);
    for (const door of ['enter', 'locked', 'none']) {
      rec.call('homeVisitorRows', (h, door, days) => ids(OH.homeVisitorRows(h, door, nowS)), h, door, days);
    }
  }
  for (const id of ['home-vote-up', 'home-vote-down', 'home-vote-clear', 'home-enter', '']) rec.call('homeVoteOfVerb', OH.homeVoteOfVerb, id);
  rec.note('rows', [], { buy: ids(OH.homeBuyRows(100)), owner: ids(OH.homeOwnerRows('party')) });
  for (const g of [null, { rank: 0, name: 'G' }, { rank: 1, name: 'G' }, { rank: 0, name: 'G', hall: 3 }])
    rec.call('homeHallBuyRow', (g) => OH.homeHallBuyRow(1000, g) !== null, g);
  const doors = ['none', 'own', 'enter', 'locked'];
  for (const door of doors) for (const mode of ['info', 'grab', 'steal']) for (const price of [0, 500]) for (const declined of [false, true])
    for (const [asked, isBash, hallMenu] of [[false, false, false], [true, false, false], [false, true, false], [false, false, true]])
      rec.call('homeDoorPrompt', OH.homeDoorPrompt, { door, mode, price, declined, asked, isBash, hallMenu });
  for (const c of [undefined, true, false, { ok: true }, { ok: 1 }, null, 'yes']) rec.call('checkpointLanded', OH.checkpointLanded, c);

  // ── home mute ──
  const store = { getItem: (k) => fake.getItem(k), setItem: (k, v) => fake.setItem(k, v) };
  mem.clear();
  mem.set(HM.HOME_MUTE_STORE, JSON.stringify(['a:1:x', 7, 'b'.repeat(201), 'c:2:']));
  HM.setHomeMuteStore(store);
  const ops = [];
  const mh = [{ buildingKey: 4, owner: 'Ann' }, { buildingKey: 4 }, { buildingKey: 9, owner: 'Bo', mine: true }, { buildingKey: 1, owner: 'x' }];
  for (const [verb, m, h] of [['home-mute-hide', 7, mh[0]], ['home-mute-hide', 7, mh[0]], ['home-mute-hide', 7, mh[1]], ['home-mute-hide', 7, mh[2]],
    ['home-mute-show', 7, mh[0]], ['other', 7, mh[0]], ['home-mute-hide', 'a', mh[3]], ['home-mute-show', 'a', mh[3]]]) {
    const before = mem.get(HM.HOME_MUTE_STORE);
    const r = HM.pressHomeMute(verb, m, h, null, null);
    ops.push([verb, m, h, r, mem.get(HM.HOME_MUTE_STORE) !== before, HM.homeMuted(m, h), ids(HM.homeMuteRows(h, m)), HM.homeDecorShownHere(h, m), mem.get(HM.HOME_MUTE_STORE)]);
  }
  rec.note('muteRun', [JSON.stringify(['a:1:x', 7, 'b'.repeat(201), 'c:2:'])], ops);
  // the cap: 505 hides keep the newest 500
  mem.clear(); HM.setHomeMuteStore(store);
  for (let i = 0; i < 505; i++) HM.setHomeMuted(1, { buildingKey: i + 1, owner: 'o' }, true);
  rec.note('muteCap', [], JSON.parse(mem.get(HM.HOME_MUTE_STORE)).slice(0, 2));
  for (const raw of ['{bad', '5', '"x"', null]) {
    mem.clear(); if (raw != null) mem.set(HM.HOME_MUTE_STORE, raw); HM.setHomeMuteStore(store);
    HM.setHomeMuted(1, { buildingKey: 2 }, true);
    rec.note('muteLoad', [raw], mem.get(HM.HOME_MUTE_STORE));
  }

  // ── checkpoints ──
  const flags = ['online', 'spawned', 'seatOut', 'duel', 'walkWaiting', 'realm'];
  for (let m = 0; m < 64; m++) {
    const o = {};
    flags.forEach((f, i) => { if (m & (1 << i)) o[f] = true; });
    rec.call('checkpointAllowed', CP.checkpointAllowed, o);
  }
  for (const [n, l] of [[300000, 0], [299999, 0], [NaN, 0], [Infinity, 0], [5e5, 2e5], [5e5, NaN]]) rec.call('checkpointDue', CP.checkpointDue, n, l);
  // save-soon: a script of changed / ready / run, the saves counted
  {
    const q = []; let saves = 0;
    const s = CP.createSaveSoon((run) => q.push(run));
    const log = [];
    const step = (what) => {
      const before = q.length;
      if (what === 'changed') s.changed();
      else if (what === 'ready') s.ready(() => saves++);
      else if (what === 'run') q.shift()?.();
      log.push([what, q.length - before, saves, s.due]);
    };
    for (const w of ['changed', 'changed', 'run', 'ready', 'run', 'changed', 'changed', 'run', 'run', 'ready', 'changed', 'run']) step(w);
    rec.note('saveSoon', [], log);
  }
  // the clock: frames with a stand switch, a session, its gate
  {
    const log = [];
    let last = 0, lost = null, gateOpen = true, stands = false;
    const session = { savedAt: 0, missedSince: null, busy: false, lost: null, onCheckpointAnswered: null, idle: (run) => { log.push('idle'); run(); } };
    const clock = CL.createOnlineCheckpointClock({ session, checkpoint: () => { log.push('cp'); if (gateOpen) last = now; }, lastAt: () => last, say: (t) => log.push('say'), now: () => now, stands: () => stands });
    let now = 0;
    const script = [['frame', 1000], ['ask'], ['frame', 2000], ['stand'], ['shut'], ['frame', 3000], ['open'], ['frame', 4000], ['frame', 5000], ['frame', 304000],
      ['seatLost'], ['lose'], ['seatLost'], ['ask'], ['frame', 700000]];
    for (const [op, t] of script) {
      if (op === 'frame') { now = t; clock.frame(t); }
      else if (op === 'ask') CL.askCheckpoint();
      else if (op === 'stand') stands = true;
      else if (op === 'shut') gateOpen = false;
      else if (op === 'open') gateOpen = true;
      else if (op === 'seatLost') clock.seatLost();
      else if (op === 'lose') session.lost = 'gone';
      log.push(`${op}:${last}`);
    }
    rec.note('clock', [], log);
    void lost;
  }
  // the unsaved notice: a session's states over time
  {
    const out = [];
    const s = { savedAt: 0, missedSince: null, busy: false, lost: null, onCheckpointAnswered: null };
    let now = 0;
    const w = UN.watchRealmUnsaved(s, { say: (t) => out.push(t), now: () => now });
    const steps = [[1000, {}], [300000, {}], [400000, {}], [600000, {}], [600001, { busy: true }], [900000, { busy: true }], [900000, { missedSince: 5 }],
      [1200000, { missedSince: 5, busy: true }], [1300000, { savedAt: 1250000, missedSince: null, busy: false }], [1400000, {}], [1600000, { lost: 'x' }], [2000000, { lost: null }]];
    const log = [];
    for (const [t, ch] of steps) {
      Object.assign(s, ch); now = t; out.length = 0; w.tick();
      log.push([t, { savedAt: s.savedAt, missedSince: s.missedSince, busy: s.busy, lost: s.lost != null }, out.slice()]);
    }
    rec.note('unsaved', [], log);
    rec.note('unsavedText', [], [UN.realmUnsavedText(1), UN.realmUnsavedText(7), UN.realmNotSavedText(1), UN.realmSavedAgainText()]);
  }
  // stranded
  mem.clear();
  mem.set('dagger.realm.stranded.c1.at', '5');
  for (const id of ['c1', 'c2']) rec.call('hasStranded', (id) => SC.hasStranded(fake, id), id);

  // ── sync ──
  rec.note('forcedPrefs', [], Object.entries(OL.ONLINE_FORCED_PREFS));
  const syncStores = [
    { settings: null, mods: null, prefs: null },
    { settings: JSON.stringify({ Controls: { AllowMagicRepairs: ' true ' }, Experimental: { SmallerDungeons: 'True' } }),
      mods: JSON.stringify({ 'roads-hazelnut': { SmoothRoads: false }, pcaao: { Enabled: true, equipmentDamageEnhanced: true }, 'world-of-daggerfall': { Mountains: false } }),
      prefs: null },
  ];
  let first = true;
  for (const st of syncStores) {
    mem.clear();
    if (st.settings) mem.set('dagger.settings.v1', st.settings);
    if (st.mods) mem.set('dfjs-mod-settings', st.mods);
    ST._resetForTests(); MS._resetModSettings(); if (st.mods) mem.set('dfjs-mod-settings', st.mods);
    const plan = SY.onlineSyncPlan({ search: '' });
    const offPrefs = Object.fromEntries(Object.keys(OL.ONLINE_FORCED_PREFS).map((k) => [k, UP.getPref(k) ?? null]));
    const strip = (rows) => rows?.map(({ label, ...r }) => r);
    rec.note('syncPlan', [st.settings, st.mods, offPrefs], strip(plan));
    if (first) { rec.note('syncPlanOnline', [], SY.onlineSyncPlan({ search: '?online' })); first = false; }
    const lastText = JSON.stringify({ at: 1, rows: [{ store: 'settings', section: 'Controls', key: 'AllowMagicRepairs', was: 'False' }, { store: 'prefs', key: 'zzz', was: 1 }] });
    for (const last of [null, lastText, '{bad', '{"rows":5}']) {
      const plan2 = SY.onlineSyncPlan({ search: '' });
      const s2 = { getItem: () => last, setItem: () => {}, removeItem: () => {} };
      rec.call('syncRecord', (planRows, last) => JSON.parse(JSON.stringify(SY.applyOnlineSync(plan2, { storage: s2, now: 12345 }))), strip(plan2), last);
    }
  }
  for (const t of [null, '{bad', '{"rows":[]}', '{"rows":5}', '5', '{"rows":[{"store":"prefs","key":"a"},{"store":"x","key":"b"},{"store":"mods","key":3},null]}'])
    rec.call('lastOnlineSync', (t) => SY.lastOnlineSync({ storage: { getItem: () => t } }), t);
}
