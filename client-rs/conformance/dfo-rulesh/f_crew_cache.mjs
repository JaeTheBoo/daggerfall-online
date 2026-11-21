// src/scenes/naval/crewDeal.js crewDealOf and src/scenes/naval/cacheHaul.js cacheHauled against the Rust
// (crates/dfo-rulesh crew_deal, cache_haul). The naval host's parts (her damage's muster and discharge, her roster's
// sync, the shore party, the captain, the pack) are made-up whole-number fakes the Rust test rebuilds.
const src = '../../../src/';
const { crewDealOf } = await import(`${src}scenes/naval/crewDeal.js`);
const { cacheHauled } = await import(`${src}scenes/naval/cacheHaul.js`);
const { CREW_TRADE_TEXT } = await import(`${src}systems/naval/crewTrade.js`);
const { playerCrewCount } = await import(`${src}systems/naval/crewLife.js`);
const { rulesCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesCases();
const rng = mulberry32(777);
const int = (lo, hi) => lo + Math.floor(rng() * (hi - lo + 1));
const ROLES = ['Deckhand', 'Deckhand', 'First Mate', 'Bard', 'Gunner', 'Bosun'];
const handOut = (h) => [h.name, h.role, h.hall, h.fights, h.boardings, h.prior];

for (let c = 0; c < 150; c++) {
  const hull = int(0, 5), maxCrew = [0, 6, 24, 48][int(0, 3)], crew = Math.min(maxCrew, int(0, 50));
  const hands = Array.from({ length: int(0, 7) }, (_, i) => ({
    name: `H${i}`, role: ROLES[int(0, ROLES.length - 1)], hall: rng() < 0.3, fights: int(0, 9), boardings: int(0, 4), prior: int(0, 3),
  }));
  const awayNames = hands.filter(() => rng() < 0.25).map((h) => h.name);
  const boat = { uid: c % 9 ? `u${c}` : null, crewed: c % 7 !== 0, hull, charter: c % 5 ? null : { to: { name: 'Port', px: 3, py: 4 } } };
  const init = { hull, maxCrew, crew, hands: hands.map(handOut), away: awayNames, uid: !!boat.uid, crewed: boat.crewed, charter: !!boat.charter, fight: c % 4 === 0 };
  let seq = 0;
  const d = {
    crew, maxCrew,
    muster(n) { this.crew = Math.min(this.maxCrew, n); },
    discharge(n) { this.crew = Math.max(0, n); },
  };
  const st = {
    damage: d, inFight: init.fight, lastCrew: -1,
    crew: { hands, release(name) { const i = this.hands.findIndex((h) => h.name === name); if (i >= 0) this.hands.splice(i, 1); } },
  };
  const sync = () => {
    const want = playerCrewCount(hull, d.crew);
    while (st.crew.hands.length < want) st.crew.hands.push({ name: `N${seq++}`, role: 'Deckhand', hall: false, fights: 0, boardings: 0, prior: 0 });
    while (st.crew.hands.length > want) st.crew.hands.pop();
    return st.crew.hands;
  };
  const companions = { awayOf: () => ({ has: (n) => awayNames.includes(n) }) };
  const deal = crewDealOf(boat, st, sync, companions);
  const whyOf = (w) => w == null ? null : w === CREW_TRADE_TEXT.lastMan ? ['lastMan'] : w === CREW_TRADE_TEXT.crossed ? ['crossed']
    : ['ashore', awayNames.find((n) => CREW_TRADE_TEXT.ashore(n) === w) ?? w];
  const ops = Array.from({ length: int(1, 5) }, () => [['stands', 'on', 'off'][int(0, 2)], [int(-2, 12), NaN, 2.7, 40][int(0, 3) === 0 ? int(1, 3) : 0]]);
  const out = ops.map(([op, k]) => {
    if (op === 'stands') {
      const s = deal.stands();
      return [s.crewed, s.charter, s.crew, s.maxCrew, s.fighting, s.room, s.spare, whyOf(s.why)];
    }
    const r = op === 'on' ? deal.signOn(k) : deal.signOff(k);
    return [r.n, (r.joined ?? r.left).map((h) => [h.name, h.role]), d.crew, st.lastCrew];
  });
  add('crewDeal', [init, ops], [out, st.crew.hands.map(handOut)]);
}

// cacheHauled: no captain, a captain's gold, a home's promise; lots of 0..3 items; a pack that overflows
const promised = [];
for (let c = 0; c < 60; c++) {
  const kind = c % 4, gold = [0, 25, 1200, 7.5][int(0, 3)], swim = rng() < 0.5;
  const lots = [int(0, 3), int(0, 3)], overflow = rng() < 0.4, giveNothing = rng() < 0.2;
  const log = [];
  let lot = 0, item = 0;
  const reply = rng() < 0.6 ? { ok: true, gold, things: int(0, 4) } : rng() < 0.5 ? { ok: false, text: 'No home.' } : { ok: false };
  const deps = {
    captain: kind === 0 ? null : { raiseCache: (site) => (kind === 3 ? Promise.resolve(reply) : kind === 1 ? gold : undefined) },
    hold: (key, tier) => { log.push(['hold', key, tier]); return Array.from({ length: lots[lot++] }, () => `i${item++}`); },
    say: (text, s) => log.push(['say', text, s]),
  };
  const give = (items) => { log.push(['give', [...items]]); return giveNothing ? undefined : { over: overflow }; };
  const note = (items) => log.push(['note', [...items]]);
  cacheHauled(`site${c}`, deps, give, note, swim);
  if (kind === 3) promised.push([c, log, [kind, gold, swim, lots, overflow, giveNothing, reply]]);
  else add('cache', [kind, gold, swim, lots, overflow, giveNothing], log);
}
await new Promise((r) => setTimeout(r, 0));
for (const [, log, args] of promised) add('cachePromise', args, log);

console.log(`f_crew_cache: ${write('f_crew_cache.json')} cases`);
