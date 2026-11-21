// src/scenes/foeTraitsHost.js against the Rust (crates/dfo-rulesp foe_traits): a copy's trait fields on the room's
// record (traitWire, traitWireKey), a joiner's copy taking them (readTraitWire: promoteEliteFoe and giveBossTraits off the
// wire), the room changing hands (traitsAuthority), a lord's traits (hostLordTraits), the striker's door (strikeTraits)
// and a frame of the room's foes (traitsFrame). Each case's entity is written whole before and after.
const src = '../../../src/';
const H = await import(`${src}scenes/foeTraitsHost.js`);
const B = await import(`${src}systems/bossTraits.js`);
const { rulespCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulespCases();
const rng = mulberry32(30);
const pick = (a) => a[Math.floor(rng() * a.length)];
const J = (v) => JSON.parse(JSON.stringify(v, (_k, x) => (typeof x === 'number' && !Number.isFinite(x) ? `#num:${x}` : x)));
const FIELDS = ['bossTraits', 'bossTitle', 'bossWard', 'bossWardShown', 'maxHealth', 'bossFoughtS', 'bossWrathFrom', 'bossWrath', 'damageScale', 'eliteFoe', 'raidLeader'];
const snap = (e) => J(Object.fromEntries(FIELDS.filter((k) => e[k] !== undefined).map((k) => [k, e[k]])));

let wall = 0;
performance.now = () => wall;
const advance = () => {
  const n = Math.floor(rng() * 4);
  for (let i = 0; i < n; i++) {
    wall += pick([16, 400, 1000, 5000]);
    B.tickBossClock(wall);
  }
  return B.bossClockS();
};

const entity = () => {
  const e = { maxHealth: pick([0, 1, 100, 2500, NaN]) };
  if (rng() < 0.5) e.bossTraits = B.rollBossTraits(1 + Math.floor(rng() * 3), rng);
  else if (rng() < 0.2) e.bossTraits = [];
  if (rng() < 0.3) e.bossWard = { f: pick([0, 0.4, 1]), at: pick([-Infinity, 0, 3, 12]) };
  if (rng() < 0.3) e.bossWardShown = pick([0, 0.25, 1, 1.5, NaN]);
  if (rng() < 0.3) e.bossWrathFrom = pick([0, 2, 40]);
  if (rng() < 0.3) e.bossFoughtS = pick([0, 5, 70]);
  if (rng() < 0.2) e.bossWrath = true;
  if (rng() < 0.5) e.damageScale = pick([1, 1.5, 0, -1, NaN]);
  if (rng() < 0.4) e.eliteFoe = true;
  if (rng() < 0.3) e.raidLeader = 'Ulfgar';
  return e;
};

for (let n = 0; n < 700; n++) {
  const s = advance();
  const e = entity();
  const before = snap(e);
  const op = pick(['wire', 'read', 'auth', 'lord', 'strike']);
  const said = [];
  const say = (l) => said.push(l);
  let args, answer;
  if (op === 'wire') {
    const seeded = rng() < 0.5;
    const w = H.traitWire(e, seeded);
    args = [seeded];
    answer = [w, H.traitWireKey(w)];
  } else if (op === 'read') {
    const r = {};
    if (rng() < 0.4) r.z = pick([1, 0, '1']);
    if (rng() < 0.5) r.bt = pick([0, 1, 3, 6, 1023, 2047, 1.5, -2, '3']);
    if (rng() < 0.4) r.bw = pick([1, 0]);
    if (rng() < 0.5) r.bv = pick([0, 30, 100, null]);
    H.readTraitWire(e, r, say, () => 'Foe');
    args = [r];
    answer = null;
  } else if (op === 'auth') {
    const on = rng() < 0.5;
    H.traitsAuthority(e, on);
    args = [on];
    answer = null;
  } else if (op === 'lord') {
    const q = { lord: rng() < 0.8, entity: e, mobile: pick(['Lich', 'Vampire Ancient', 'Daedra Lord']), ...(rng() < 0.6 ? { name: pick(['Morvayn', 'The Warden', 'Kesh']) } : {}) };
    if (rng() < 0.4) e.name = 'Nameless';
    const before2 = snap(e);
    H.hostLordTraits(q, say);
    args = [{ lord: q.lord, mobile: q.mobile, name: q.name ?? null, ename: e.name ?? null }, before2];
    answer = null;
  } else {
    // the striker's door: a spell (no weapon) or a bow's arrow - the resisted kinds that need no item law
    const damage = pick([0, 1, 7, 40, 333]);
    const kind = pick(['spell', 'arrow']);
    const element = pick([0, 1, 2, 3, 4, 7, null]);
    const whole = rng() < 0.5;
    const thorns = [];
    const d = H.strikeTraits(e, damage, kind, null, element, whole, (t) => thorns.push(t), say);
    args = [damage, kind, element, whole];
    answer = [d, thorns];
  }
  add(op, [s, before, ...args], [answer, said, snap(e)]);
}

// traitsFrame: a room's foes ticked on the clock; the client that steps them turns a wrath come due
for (let n = 0; n < 150; n++) {
  advance();
  const dt = pick([0, 0.016, 1]);
  wall += pick([0, 16, 1000, 2000]);
  const foes = Array.from({ length: 1 + Math.floor(rng() * 3) }, (_, i) => {
    const e = entity();
    if (rng() < 0.5) e.bossTraits = ['wrathful'];
    if (rng() < 0.6) e.bossWrathFrom = pick([0, B.bossClockS() - 80, B.bossClockS() - 10]);
    return { dead: rng() < 0.15, name: `F${i}`, entity: e };
  });
  const authority = rng() < 0.7;
  const before = foes.map((f) => ({ dead: f.dead, name: f.name, entity: snap(f.entity) }));
  const said = [];
  H.traitsFrame(foes, authority, dt, (l) => said.push(l), (f) => f.name);
  // the clock's own tick is dfo-rulesf's BossClock: the case hands the Rust the clock as the frame ticked it
  add('frame', [B.bossClockS(), authority, before], [said, foes.map((f) => snap(f.entity))]);
}

console.log(`c_traits: ${write('c_traits.json')} cases`);
