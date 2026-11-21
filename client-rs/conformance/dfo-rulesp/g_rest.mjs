// src/scenes/legacyHost.js createLegacyHost's slow tick against the Rust (crates/dfo-rulesp legacy): the dead's deeds
// taken up (takeDeeds), the death quest (remainsStep: the remains found, taken, dropped, put back) and its rest
// (layToRest), the wedding at the temple (weddingStep, weddingNow) and an elder's mantle (passMantle) - the real host
// over fake deps, through the death and the birth that lead there. Each step keeps what it answered, the lines said,
// the deps it called, the dice it drew, the line's record by its print and what the one played carries.
const src = '../../../src/';
// a founding mints its line's id off the wall clock: pinned, so a run writes the same fixture
Date.now = () => 1_800_000_000_000;
const { createLegacyHost } = await import(`${src}scenes/legacyHost.js`);
const { MODELS } = await import(`${src}systems/legacy/family.js`);
const { legacySettings } = await import(`${src}systems/legacy/settings.js`);
const { BIRTH_KEY } = await import(`${src}systems/legacy/store.js`);
const { rulespCases, mulberry32, canon, fnvText } = await import('./cases.mjs');

const { add, write } = rulespCases();
const rng = mulberry32(70);
const pick = (a) => a[Math.floor(rng() * a.length)];
const J = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));
const famOf = (f) => (process.env.RULESP_FULL ? J(f) : fnvText(canon(f ?? null)));
const flush = () => new Promise((r) => setImmediate(r));
const memStore = () => {
  const m = new Map();
  return { get length() { return m.size; }, key: (i) => [...m.keys()][i] ?? null, getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => { m.set(k, String(v)); }, removeItem: (k) => { m.delete(k); } };
};
const SWORD = { group: 'Weapons', templateIndex: 113, name: 'Longsword', equipSlot: 9, value: 300, currentCondition: 100, maxCondition: 100 };
const HERE = { pixel: { x: 10, y: 20 }, region: 'Daggerfall', mode: 'exterior', loc: 'Gothway Garden', mapId: 1234 };
const HOUSES = [{ regionIndex: 17, mapId: 1234, buildingKey: 7, location: 'Gothway Garden' }, { regionIndex: 17, mapId: 999, buildingKey: 3, location: 'Wayrest' }];

for (let n = 0; n < 16; n++) {
  const model = n % 3 === 2 ? MODELS.enduring : MODELS.bloodline;
  const w = { now: 1000, own: 600_000, wall: 1.7e12, sky: 5_000_000, gold: 300, saveOk: true, atPlace: false, atRest: false, temple: null, inherit: 'given', held: rng() < 0.7 ? HOUSES.slice(0, 1 + Math.floor(rng() * 2)) : [], carried: [], lay: null, wed: null };
  const e = {
    name: pick(['Ysolde Hlaalu', 'Edwyn Lake']), gender: pick(['female', 'male']), race: pick(['Breton', 'Nord', 'HighElf']),
    raceId: 1, faceIndex: 3, careerIndex: 5, career: { name: 'Nightblade', primarySkills: [28, 22, 16], majorSkills: [19, 24, 13], minorSkills: [1, 2, 3, 4, 5, 6] },
    level: 7, chargenDone: true, levelingSystem: 'virtue', health: 0,
    stats: { strength: 60, intelligence: 72, willpower: 55, agility: 80, endurance: 50, personality: 40, speed: 70, luck: 50 },
    skills: Array.from({ length: 35 }, (_, i) => 10 + ((i * 7) % 30)), items: rng() < 0.6 ? [{ ...SWORD }] : [],
  };
  const log = { said: [], calls: [], rolls: [] };
  const storage = memStore(), tab = memStore();
  const host = createLegacyHost({
    entity: e, storage: () => storage, tab: () => tab, on: () => true, online: () => false,
    now: () => w.now, own: () => w.own, wall: () => w.wall, sky: () => w.sky,
    here: (o) => ({ ...HERE, ...(o?.height ? { height: 3 } : {}) }),
    town: (h) => (h ? { region: h.region, loc: h.loc, mapId: h.mapId } : null),
    nearestTown: () => ({ region: 'Daggerfall', loc: 'Gothway Garden' }),
    gold: () => w.gold, killer: () => null, say: (l) => log.said.push(l),
    boot: (s) => log.calls.push(['boot', s]), search: () => '?world',
    loadCharacter: (cid) => { log.calls.push(['load', cid]); return false; },
    hasSave: (cid) => { log.calls.push(['hasSave', cid]); return false; },
    saveNow: () => { log.calls.push(['save']); return w.saveOk; },
    inFight: () => false, payEstate: (g) => log.calls.push(['estate', g]),
    giveItems: (items) => log.calls.push(['give', items]),
    rng: () => { const r = rng(); log.rolls.push(r); return r; },
    whenGone: () => {},
    heldHouses: () => w.held, heldHousesWhole: () => false,
    inheritHouse: (h, fallen) => { log.calls.push(['inherit', `${h.mapId}:${h.buildingKey}`, fallen?.given ?? null]); return w.inherit; },
    carried: () => w.carried,
    atPlace: () => w.atPlace,
    openRemains: (r) => { log.calls.push(['open', r.id]); return true; },
    atRest: () => w.atRest,
    askRest: (name, lay) => { log.calls.push(['askRest', name]); w.lay = lay; return true; },
    takeItem: (it) => { log.calls.push(['takeItem', it.name ?? null]); const i = w.carried.indexOf(it); if (i >= 0) w.carried.splice(i, 1); },
    templeOf: () => w.temple,
    askWed: (name, house, wed) => { log.calls.push(['askWed', name, house]); w.wed = wed; return true; },
  });
  host.found(model);
  const me = host.current();
  const res = { id: `res${n}`, name: pick(['Aldo Brin', 'Mira Vell']), sex: pick(['female', 'male']), race: 'Breton', face: 2 };
  if (rng() < 0.5) me.courting = { [res.id]: { name: res.name, mapId: 1234, town: 'Gothway Garden', affection: 100, day: -1, betrothed: true, sex: res.sex, race: 'Breton', face: 2 } };
  const start = [model, J(e), J(host.family), J(legacySettings()), J(w.held)];
  log.said.length = 0; log.calls.length = 0; log.rolls.length = 0;

  const script = [['tick']];
  if (rng() < 0.5) script.push(['temple', 1234], ['tick'], ['wed', rng() < 0.5], ['tick'], ['temple', null], ['tick']);
  if (model === MODELS.enduring) script.push(['own', 20_000_000], ['tick'], ['own', 20_000_000], ['tick'], ['mantle', rng() < 0.8], ['tick'], ['succeed'], ['born'], ['tick']);
  else script.push(['death'], ['outcome'], ['succeed'], ['born'], ['tick'], ['inherit'], ['tick'], ['at', true], ['tick'], ['take'], ['tick'], ['at', false]);
  if (model !== MODELS.enduring && rng() < 0.4) script.push(['drop'], ['tick'], ['at', true], ['tick'], ['take'], ['tick']);
  if (model !== MODELS.enduring) script.push(['rest', true], ['tick'], ['lay'], ['tick'], ['rest', false], ['tick']);
  const ops = [];
  const steps = [];
  for (const sc of script) {
    const op = [...sc];
    let ret = null;
    w.now += 7;
    if (op[0] === 'tick') ret = host.tick();
    else if (op[0] === 'own') w.own += op[1];
    else if (op[0] === 'temple') w.temple = op[1];
    else if (op[0] === 'wed') ret = w.wed ? w.wed(op[1]) : 'none';
    else if (op[0] === 'mantle') { w.saveOk = op[1]; ret = host.passMantle(); w.saveOk = true; }
    else if (op[0] === 'death') ret = host.onDeath();
    else if (op[0] === 'outcome') ret = host.deathOutcome();
    else if (op[0] === 'succeed') {
      const living = (host.family?.people ?? []).filter((p) => !p.died && p.kind === 'member' && p.retired == null && p.id !== host.family.currentId);
      op.push(living.length && rng() < 0.6 ? { personId: pick(living).id } : { newborn: true });
      ret = host.succeed(op[1]);
    } else if (op[0] === 'born') {
      let b = null;
      try { b = JSON.parse(tab.getItem(BIRTH_KEY) ?? 'null'); } catch { b = null; }
      op.push(b?.personId ?? 1);
      ret = host.takeBorn(op[1]) ? [true, await host.onBorn()] : [false, null];
    } else if (op[0] === 'inherit') { op.push(pick(['given', 'waits', 'gone', null])); w.inherit = op[1]; }
    else if (op[0] === 'at') w.atPlace = op[1];
    else if (op[0] === 'rest') w.atRest = op[1];
    else if (op[0] === 'take') {
      // the window's Take All: the lying row's whole list into the one played's keeping
      const i = (host.family.remains ?? []).findIndex((r) => r.state === 'lying' && r.items.length);
      op.push(i);
      if (i >= 0) w.carried.push(...host.family.remains[i].items.splice(0));
    } else if (op[0] === 'drop') {
      const i = w.carried.findIndex((it) => it.legacyRemains);
      op.push(i);
      if (i >= 0) w.carried.splice(i, 1);
    } else if (op[0] === 'lay') ret = w.lay ? w.lay() : 'none';
    await flush();
    let birth = null;
    try { birth = JSON.parse(tab.getItem(BIRTH_KEY) ?? 'null'); } catch { birth = null; }
    if (birth) delete birth.at;
    steps.push([J(ret), log.said.splice(0), J(log.calls.splice(0)), log.rolls.splice(0), famOf(host.family), birth, J(w.carried), J(e.legacyBlessings ?? null)]);
    op.push([w.now, w.own]);
    ops.push(op);
  }
  add('rest', [...start, ops], [...steps, J(host.family)]);
}
console.log(`g_rest: ${write('g_rest.json')} cases`);
