// src/scenes/legacyHost.js createLegacyHost against the Rust (crates/dfo-rulesp legacy): the real host over fake deps,
// driven through scripted steps - a death at the door (onDeath), the reset's outcome (deathOutcome), a party's Resurrect
// (raise, the realm's answers), the tombstone's answers, the Succession's choice (succeed), the birth (takeBorn, onBorn),
// a child on the one played's clock (childrenStep, through tick) and the talk's answers (topicRows: answerTopic,
// answerDeed). Each case starts from the line as the host founded it; each step keeps what it answered, the lines said,
// the deps it called, the dice it drew and the line's record after it.
const src = '../../../src/';
// a founding mints its line's id off the wall clock: pinned, so a run writes the same fixture
Date.now = () => 1_800_000_000_000;
const { createLegacyHost } = await import(`${src}scenes/legacyHost.js`);
const { MODELS } = await import(`${src}systems/legacy/family.js`);
const { wed } = await import(`${src}systems/legacy/marriage.js`);
const { legacySettings } = await import(`${src}systems/legacy/settings.js`);
const { BIRTH_KEY } = await import(`${src}systems/legacy/store.js`);
const { rulespCases, mulberry32, canon, fnvText } = await import('./cases.mjs');

const ops = [];
const deathCases = rulespCases();
const kinCases = rulespCases();
const rng = mulberry32(50);
const pick = (a) => a[Math.floor(rng() * a.length)];
const J = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));
const flush = () => new Promise((r) => setImmediate(r));
const memStore = () => {
  const m = new Map();
  return { get length() { return m.size; }, key: (i) => [...m.keys()][i] ?? null, getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => { m.set(k, String(v)); }, removeItem: (k) => { m.delete(k); } };
};
const entityOf = (n) => ({
  name: pick(['Ysolde Hlaalu', 'Edwyn Lake', 'Ria']), gender: pick(['female', 'male']), race: pick(['DarkElf', 'Breton', 'Redguard', 'Nord']),
  raceId: 4, faceIndex: 3, careerIndex: 5,
  career: { name: 'Nightblade', primarySkills: [28, 22, 16], majorSkills: [19, 24, 13], minorSkills: [1, 2, 3, 4, 5, 6] },
  level: 7, characterId: `c-${n}`, chargenDone: true, levelingSystem: 'virtue', health: 0,
  stats: { strength: 60, intelligence: 72, willpower: 55, agility: 80, endurance: 50, personality: 40, speed: 70, luck: 50 },
  skills: Array.from({ length: 35 }, (_, i) => 10 + i),
  legalRep: rng() < 0.5 ? { 17: 12, 4: -30 } : undefined,
  items: [],
});
const HERE = { pixel: { x: 10, y: 20 }, region: 'Daggerfall', mode: 'exterior', loc: 'Gothway Garden', mapId: 1234 };

/** One page's host over a fresh world; `log` the step's said lines, calls and dice. */
function world(n, { online, model, kin }) {
  const w = { now: 1000, own: 600_000, wall: 1.7e12, sky: 5_000_000, gold: 300, killer: null, loadOk: false, hasSave: true, saveOk: true, day: 10 };
  const e = entityOf(n);
  const log = { said: [], calls: [], rolls: [] };
  const pend = { tomb: [], raise: [] };
  const deferred = (list, call) => new Promise((res, rej) => { log.calls.push(call); list.push({ res, rej }); });
  const rel = kin ? {
    regards: new Map(), deeds: new Map(),
    today: () => w.day,
    regard(id, day) { return this.regards.get(id) ?? 0; },
    note(id, kind, day, delta) { const r = (this.regards.get(id) ?? 0) + delta; this.regards.set(id, r); this.deeds.set(`${id}:${kind}`, day); log.calls.push(['note', id, kind, day, delta]); return r; },
    deedDay(id, kind) { return this.deeds.get(`${id}:${kind}`) ?? null; },
  } : null;
  const storage = memStore(), tab = memStore();
  const host = createLegacyHost({
    entity: e, storage: () => storage, tab: () => tab, on: () => true, online: () => online,
    now: () => w.now, own: () => w.own, wall: () => w.wall, sky: () => w.sky,
    here: (o) => ({ ...HERE, ...(o?.height ? { height: 3 } : {}) }),
    town: (h) => (h ? { region: h.region, loc: h.loc, mapId: h.mapId } : null),
    nearestTown: () => ({ region: 'Daggerfall', loc: 'Gothway Garden' }),
    gold: () => w.gold, killer: () => w.killer, say: (l) => log.said.push(l),
    boot: (s) => log.calls.push(['boot', s]), search: () => '?world',
    loadCharacter: (cid) => { log.calls.push(['load', cid]); return w.loadOk; },
    hasSave: (cid) => { log.calls.push(['hasSave', cid]); return w.hasSave; },
    saveNow: () => { log.calls.push(['save']); return w.saveOk; },
    inFight: () => false, payEstate: (g) => log.calls.push(['estate', g]),
    giveItems: (items) => log.calls.push(['give', items]),
    rng: () => { const r = rng(); log.rolls.push(r); return r; },
    ...(online ? { tombstone: (why, o) => deferred(pend.tomb, ['tomb', why, o]), raiseDeath: (at) => deferred(pend.raise, ['raiseDeath', at]) } : {}),
    whenGone: () => {},
    ...(rel ? { regards: () => rel, regardDay: () => w.day } : {}),
  });
  host.found(model);
  return { w, e, log, pend, host, tab, rel };
}
/** The line's record by its print (RULESP_FULL=1 keeps it whole, to find where a print parts). */
const famOf = (f) => (process.env.RULESP_FULL ? J(f) : fnvText(canon(f ?? null)));
const take = (log) => { const out = [log.said.splice(0), log.calls.splice(0), log.rolls.splice(0)]; return out; };

// ---- the death, the Resurrect, the Succession and the birth ----
for (let n = 0; n < 32; n++) {
  const online = rng() < 0.6;
  const model = online && rng() < 0.5 ? MODELS.bloodline : pick([MODELS.bloodline, MODELS.enduring]);
  const W = world(n, { online, model, kin: false });
  const { w, e, log, pend, host, tab } = W;
  const start = [online, J(e), J(host.family), J(legacySettings()), take(log)];
  const steps = [];
  // a death, its answers and the Succession in the order a page meets them, then a few steps at random
  const script = [['death']];
  if (rng() < 0.4) script.push(['tombAns']);
  if (online && rng() < 0.6) {
    script.push(['raise']);
    if (rng() < 0.4) script.push(['tombAns']);
    if (rng() < 0.7) script.push(['raiseAns']);
    if (rng() < 0.4) script.push(['raise']);
  }
  if (rng() < 0.3) script.push(['wall']);
  if (rng() < 0.7) script.push(['outcome']);
  script.push(['succeed']);
  if (rng() < 0.5) script.push(['tombAns']);
  script.push(['born']);
  for (let i = 0; i < 5; i++) script.push([null]);
  for (const [kind] of script) {
    const op = (() => {
      const r = kind == null ? rng() : { death: 0.1, outcome: 0.25, raise: 0.35, raiseAns: 0.45, tombAns: 0.55, wall: 0.65, succeed: 0.7, born: 0.85 }[kind];
      if (r < 0.2) return ['death', { gold: pick([0, 37, 300, 9999]), killer: pick([null, 'Wolf']), own: pick([0, 60, 5_000_000, 40_000_000]) }];
      if (r < 0.3) return ['outcome'];
      if (r < 0.42) return ['raise', pick([null, { at: 5, acct: 'a1', name: 'Mage' }, { at: 6, acct: 'a2', name: 'Priest' }])];
      if (r < 0.52) return ['raiseAns', pick([{ ok: true }, { ok: true }, { ok: false, error: 'offline' }, { ok: false, error: 'gone' }, null, 'throw'])];
      if (r < 0.62) return ['tombAns', pick([true, true, false, 'throw'])];
      if (r < 0.68) return ['wall', pick([1000, 200_000])];
      if (r < 0.8) {
        const living = (host.family?.people ?? []).filter((p) => !p.died && p.kind === 'member');
        return ['succeed', rng() < 0.4 ? { newborn: true } : { personId: living.length ? pick(living).id : 99 }, { loadOk: rng() < 0.3, hasSave: rng() < 0.7 }];
      }
      if (r < 0.9) {
        let b = null;
        try { b = JSON.parse(tab.getItem(BIRTH_KEY) ?? 'null'); } catch { b = null; }
        return ['born', b?.personId ?? 1, { saveOk: rng() < 0.85, hasSave: rng() < 0.5 }];
      }
      return ['pageGone'];
    })();
    let ret = null;
    w.now += 7;
    if (op[0] === 'death') {
      Object.assign(w, { gold: op[1].gold, killer: op[1].killer });
      w.own += op[1].own;
      ret = host.onDeath();
    } else if (op[0] === 'outcome') ret = host.deathOutcome();
    else if (op[0] === 'raise') ret = host.raise(op[1]);
    else if (op[0] === 'raiseAns' || op[0] === 'tombAns') {
      const p = (op[0] === 'raiseAns' ? pend.raise : pend.tomb).shift();
      if (!p) op[1] = 'none';
      else if (op[1] === 'throw') p.rej(new Error('lost'));
      else p.res(op[1]);
    } else if (op[0] === 'wall') w.wall += op[1];
    else if (op[0] === 'succeed') {
      Object.assign(w, op[2]);
      ret = host.succeed(op[1]);
    } else if (op[0] === 'born') {
      Object.assign(w, op[2]);
      const b = host.takeBorn(op[1]);
      ret = b ? [true, await host.onBorn()] : [false, null];
    } else host.pageGone();
    await flush();
    await flush();
    let birth = null;
    try { birth = JSON.parse(tab.getItem(BIRTH_KEY) ?? 'null'); } catch { birth = null; }
    if (birth) delete birth.at;
    steps.push([J(ret), ...take(log), famOf(host.family), birth]);
    op.push([w.now, w.own, w.wall, w.sky]);
    ops.push(op);
  }
  deathCases.add('death', [...start, ops.splice(0)], [...steps, J(host.family)]);
}


// ---- children and the talk ----
for (let n = 0; n < 30; n++) {
  const W = world(100 + n, { online: false, model: MODELS.bloodline, kin: true });
  const { w, e, log, host } = W;
  const me = host.current();
  const res = { id: `res${n}`, name: pick(['Aldo Brin', 'Mira Vell', 'Ondo']), sex: pick(['female', 'male']), race: 'Breton', face: 2, mapId: 1234, roll: 'h' };
  if (rng() < 0.3) { wed(host.family, me, res, w.now); me.childDay = null; }
  // a courtship well along: the proposal and the wedding's word
  else if (rng() < 0.5) me.courting = { [res.id]: { name: res.name, mapId: 1234, town: 'Gothway Garden', affection: pick([90, 100]), day: -1, betrothed: rng() < 0.3, sex: res.sex, race: 'Breton', face: 2 } };
  const other = { id: `res-o${n}`, name: 'Sela Dorn', ...(rng() < 0.7 ? { roll: 'h' } : {}) };
  const start = [J(e), J(host.family), J(legacySettings()), J(res), take(log)];
  const steps = [];
  for (let s = 0; s < 20; s++) {
    const r = rng();
    let op, ret = null;
    if (r < 0.45) {
      op = ['tick', pick([1440, 1440 * 31, 1440 * 5, 1440 * 60])];
      w.own += op[1];
      ret = host.tick();
    } else {
      const who = rng() < 0.7 ? res : other;
      const ctx = { regard: pick([0, 20, 60, 90]), personality: 50, etiquette: 40, townName: 'Gothway Garden' };
      const rows = host.topicRows(who, ctx);
      const own = rows.filter((x) => !x.topic.startsWith('deed:'));
      const row = own.length && rng() < 0.7 ? pick(own) : rows.length ? pick(rows) : null;
      const tone = pick(['polite', 'normal', 'blunt']), taste = pick([-1, 0, 1]);
      w.day += pick([0, 1]);
      op = ['talk', J(who), ctx, row?.topic ?? null, tone, taste, w.day];
      if (row) ret = [row.label, row.legacy.question(tone), row.legacy.answer(tone, taste, () => log.calls.push(['heard']))];
    }
    steps.push([J(ret), ...take(log), famOf(host.family)]);
    op.push([w.now, w.own]);
    ops.push(op);
  }
  kinCases.add('kin', [...start, ops.splice(0)], [...steps, J(host.family)]);
}

console.log(`e_legacy: ${deathCases.write('e_legacy.json')} death cases, ${kinCases.write('f_kin.json')} kin cases`);
