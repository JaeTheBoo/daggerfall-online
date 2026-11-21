// src/world/actionSystem.js ActionSystem (the dungeon's action graph: movers, flats, doors, effects, relays and their
// chains) against the Rust (crates/dfo-rulesq action_graph).
//
// Each case is a script: objects added, then entries (activate, receive, toggles, bashes, picks, ticks, a peer's and a
// save's records, answers to a riddle) run one by one. Every seam the system calls (the collider's buckets, the
// damage and magicka sinks, the scene's events) writes one line to a log, and each step answers its return value and
// the log lines it made.
const src = '../../../src/';
const { ActionSystem } = await import(`${src}world/actionSystem.js`);
const { trs } = await import(`${src}world/mat4.js`);
const { rulesqCases, mulberry32 } = await import('./cases.mjs');

console.warn = () => {};   // the JS's own complaints (no riddle, no teleport target) are not answers
console.error = () => {};
const CPU = { positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], indices: [0, 1, 2] };
const m16 = (m) => (m ? Array.from(m) : null);
const resolve = (ns, k) => (k == null || k % 3 === 0 ? null : { pos: [k, String(ns).length, 0.5], yawDeg: k * 10 });

function build(seed) {
  const rng = mulberry32(seed);
  const pick = (a) => a[Math.floor(rng() * a.length)];
  const int = (n) => Math.floor(rng() * n);
  const r1 = (k) => Math.round(rng() * k * 100) / 100;
  const action = (flags, pos) => ({
    actionFlag: pick(flags),
    triggerFlag: pick([0, 1, 2, 3, 5, 6, 8, 9, 10, 10, 2]),
    index: pick([0, 0, 3, 4, 6, 12, 23, 24, 64, 1, 2, 5, 11]),
    magnitude: int(12),
    axisRaw: int(10),
    isFlat: rng() < 0.3,
    duration: pick([0, 0, 10, 20, 37, 50]),
    rotation: { x: pick([0, 0, 90, -45]), y: pick([0, 90, 180]), z: pick([0, 0, 30]) },
    translation: { x: r1(2) - 1, y: pick([0, 1.5, -2]), z: r1(3) },
    // a chain runs forward: a loop recurses without end in the JS too
    nextObject: rng() < 0.15 ? -1 : pos + 1 + int(4),
  });
  const MOVE = [1, 2, 3, 4, 5, 6, 7, 8];
  const EFFECT = [0x15, 0x16, 0x17, 0x19, 0x1a, 0x1c, 0x09];
  const RELAY = [0x0e, 0x0b, 0x0c, 0x1f, 0x63, 0x1e, 0x00, 0x1d, 0x64];
  const DOORF = [0x00, 0x00, 0x10, 0x11, 0x12, 0x14, 0x63, 0x0e, 0x0b, 0x15, 1, 8];
  const base = () => [r1(20), r1(5), r1(20), 0, pick([0, 90, 270, 45]), 0];
  const ops = [];
  const keys = [];
  // an effect's or a relay's record left mid-tween throws in update (it has no translation): the JS crashes there
  const still = new Set();
  const n = 5 + int(8);
  for (let pos = 0; pos < n; pos++) {
    const kind = pick(['action', 'action', 'flat', 'effect', 'relay', 'relay', 'door', 'door', 'special']);
    const ns = rng() < 0.85 ? 0 : 7;
    const spec = { kind, ns, pos, base: base() };
    if (kind === 'action' || kind === 'flat') spec.action = action(MOVE, pos);
    else if (kind === 'effect') spec.action = action(EFFECT, pos);
    else if (kind === 'relay') spec.action = action(RELAY, pos);
    else if (kind === 'special') spec.action = action([0x12, 0x14], pos);
    else {
      spec.action = rng() < 0.3 ? null : action(DOORF, pos);
      spec.lock = pick([0, 0, 0, 4, 16, 25, 128]);
      spec.loadID = pick([0, 29331574, 29331622, 5]);
    }
    if (kind === 'flat' || kind === 'relay') spec.aabb = rng() < 0.6 ? { min: [0, 0, 0], max: [1, 2, 1] } : null;
    if (kind === 'flat' || kind === 'effect' || kind === 'relay') spec.origin = rng() < 0.8 ? [r1(10), r1(2), r1(10)] : null;
    if (kind === 'flat' && !spec.origin) spec.origin = [1, 2, 3];
    ops.push(['add', spec]);
    keys.push(`act:${ns}:${pos}`);
    if (kind === 'effect' || kind === 'relay') still.add(`act:${ns}:${pos}`);
  }
  // toggleDoor and lockpicked are a door's: the hosts call them on doors alone
  // placed doors (HOME-DOORS: their records may come before them)
  const decor = ['act:decor:1', 'act:decor:2'];
  const laterDoor = { kind: 'door', ns: 'decor', pos: 1 + int(2), base: base(), action: null, lock: 0, loadID: 0 };
  const rec = () => {
    if (rng() < 0.12) return pick([null, 5, 'x', [], { key: 3 }, { key: 'k', state: 'nope', t: 0 }, { key: pick(keys), state: 'end', t: 2 },
      { key: pick(keys), state: 'end', t: 1, lock: 3.5 }, { key: pick(keys), state: 'end', t: 'x' }]);
    const r = { key: rng() < 0.15 ? pick(decor) : pick(keys), state: pick(['start', 'forward', 'end', 'reverse']), t: pick([0, 1, 0.5, 0.25, 0.9]) };
    if (still.has(r.key) && (r.state === 'forward' || r.state === 'reverse')) r.state = 'end';
    if (rng() < 0.5) r.lock = pick([0, 3, 16, 30, 200]);
    if (rng() < 0.4) { r.moveState = pick(['start', 'forward', 'end', 'reverse']); r.moveT = pick([0, 1, 0.4]); }
    if (rng() < 0.2) r.failedSkillLevel = pick([0, 30, 40]);
    return r;
  };
  let asks = 0;
  const steps = 25 + int(30);
  for (let s = 0; s < steps; s++) {
    const k = pick(keys);
    const w = rng();
    if (w < 0.2) ops.push(['activate', rng() < 0.05 ? 'nope' : k, rng() < 0.3, rng() < 0.15 ? { kind: pick(['open', 'lock']), holderLevel: pick([1, 10, 30]), skeletonKey: rng() < 0.2 } : null]);
    else if (w < 0.3) ops.push(['receive', k, pick(['ActionObject', 'Direct', 'WalkOn', 'WalkInto', 'Attack', 'Door'])]);
    else if (w < 0.37) ops.push(['toggle', k, rng() < 0.5]);
    else if (w < 0.43) ops.push(['bash', k, rng() < 0.5 ? null : rng(), rng() < 0.8]);
    else if (w < 0.47) ops.push(['pick', k]);
    else if (w < 0.49) ops.push(['picked', k]);
    else if (w < 0.68) ops.push(['update', pick([0.05, 0.1, 0.5, 1, 2, 0])]);
    else if (w < 0.73) ops.push(['remote', Array.from({ length: 1 + int(3) }, rec)]);
    else if (w < 0.76) ops.push(['restore', Array.from({ length: 1 + int(3) }, rec).filter((r) => r && typeof r === 'object' && !Array.isArray(r) && typeof r.key === 'string' && ['start', 'forward', 'end', 'reverse'].includes(r.state) && typeof r.t === 'number' && (r.moveState == null || r.moveT != null)), rng() < 0.5, pick([null, 5, 50])]);
    else if (w < 0.79) ops.push(['answer', int(asks + 1), pick(['bow', 'BOW', 'one', 'no', 'Shut up', 'okay'])]);
    else if (w < 0.8) ops.push(['remove', pick([k, 'act:decor:1', 'act:decor:2'])]);
    else if (w < 0.81) ops.push(['shut']);
    else if (w < 0.83) ops.push(['targets']);
    else if (w < 0.85) ops.push(['next', k]);
    else if (w < 0.87) ops.push(['save']);
    else if (w < 0.89) ops.push(['ctx', rng() < 0.6 ? { playerTeleportedIntoDungeon: rng() < 0.8, isPlayerInsideDungeon: rng() < 0.9, currentMapId: pick([1291010263, 1291010263, 4]) } : null]);
    else if (w < 0.91) ops.push(['level', pick([1, 5, 20, 40])]);
    else if (w < 0.93) ops.push(['skill', pick([0, 30, 40, 95])]);
    else if (w < 0.94) ops.push(['castle', rng() < 0.5]);
    else if (w < 0.95) ops.push(['seal', k]);
    else if (w < 0.96) ops.push(['tumblers', rng() < 0.5]);
    else if (w < 0.97) ops.push(['add', laterDoor]);
    else ops.push(['changes', rng() < 0.7]);
    asks++;
  }
  ops.push(['save']);
  return ops;
}

function run(ops, seed) {
  const log = [];
  const rolls = mulberry32(seed ^ 0x5bd1e995);
  const collider = {
    addMesh: (key, _p, _i, m) => log.push(['add', key, m16(m)]),
    removeBucket: (key) => log.push(['rm', key]),
    restand: (key, _p, _i, m) => log.push(['stand', key, m16(m)]),
  };
  let level = 1, skill = 0, castle = false, ctx = null;
  const sys = new ActionSystem(collider, {
    damagePlayer: (d) => log.push(['dmg', d]),
    drainMagicka: (d) => log.push(['drain', d]),
    castSpell: (i, at) => log.push(['cast', i, at ?? null]),
    setGlobalVar: (i, v) => log.push(['gvar', i, v]),
    playerLevel: () => level,
    lockpickSkill: () => skill,
    rolls,
    insideDungeonCastle: () => castle,
    magicDoorsContext: () => ctx,
  });
  const submits = [];
  sys.resolvePosition = resolve;
  sys.onTeleport = (d) => log.push(['tp', d]);
  sys.onTeleportPortal = (f, t) => log.push(['portal', f, t]);
  sys.onLockedDoor = (o) => log.push(['locked', o.key]);
  sys.onSealedDoor = (o) => log.push(['sealed', o.key]);
  sys.onActionSound = (o) => log.push(['sound', o.key]);
  sys.onPlayed = (o, t) => log.push(['played', o.key, t]);
  sys.onShowText = (id) => log.push(['text', id]);
  sys.onShowTextInput = (id, submit) => { log.push(['ask', id]); submits.push(submit); };
  sys.onDoorText = (id) => log.push(['dtext', id]);
  sys.onTrespass = () => log.push(['trespass']);
  sys.onDoorState = (o, opening) => log.push(['door', o.key, opening]);
  sys.onDoorBash = (o) => log.push(['bash', o.key]);
  sys.onMakeEnemiesHostile = () => log.push(['hostile']);
  sys.onLockpickTally = () => log.push(['tally']);
  sys.onLockpickResult = (o, ok) => log.push(['pickres', o.key, ok]);
  sys.onRelock = (o) => log.push(['relock', o.key]);
  sys.onFlatMoved = (o) => log.push(['flat', o.key, [...o.pos], o.aabb ? [[...o.aabb.min], [...o.aabb.max]] : null]);
  sys.onDoorSpell = (o, kind, r) => log.push(['spell', o.key, kind, r.opened ?? null, r.closed ?? null]);
  const onChanged = (recs) => log.push(['changed', recs]);
  sys.onChanged = onChanged;
  const tumbler = (o) => log.push(['tumbler', o.key]);
  const out = [];
  for (const op of ops) {
    log.length = 0;
    const o = typeof op[1] === 'string' ? sys.objects.get(op[1]) : null;
    let ret = null;
    switch (op[0]) {
      case 'add': {
        const s = op[1];
        const m = trs(...s.base);
        if (s.kind === 'action') ret = sys.addAction(s.ns, s.pos, CPU, m, s.action).key;
        else if (s.kind === 'flat') ret = sys.addMoveFlat(s.ns, s.pos, s.action, s.origin, s.aabb ? structuredClone(s.aabb) : null).key;
        else if (s.kind === 'effect') ret = sys.addEffect(s.ns, s.pos, s.action, s.origin).key;
        else if (s.kind === 'relay') ret = sys.addRelay(s.ns, s.pos, s.action, s.aabb ? structuredClone(s.aabb) : null, s.origin).key;
        else if (s.kind === 'door') ret = sys.addDoor(CPU, m, { ns: s.ns, positionKey: s.pos, action: s.action, startingLockValue: s.lock, loadID: s.loadID }).key;
        else ret = sys.addSpecialDoor(s.ns, s.pos, CPU, m, s.action).key;
        break;
      }
      case 'activate': ret = sys.activate(op[1], { steal: op[2], doorSpell: op[3] }); break;
      case 'receive': if (o) sys.receive(o, op[2]); break;
      case 'toggle': if (o?.kind === 'door') ret = sys.toggleDoor(o, op[2]); break;
      case 'bash': if (o) ret = op[2] == null ? sys.attemptBash(o, undefined, { byPlayer: op[3] }) : sys.attemptBash(o, op[2], { byPlayer: op[3] }); break;
      case 'pick': if (o?.kind === 'door') ret = sys.attemptLockpicking(o); break;
      case 'picked': if (o?.kind === 'door') ret = sys.lockpicked(o); break;
      case 'update': sys.update(op[1]); break;
      case 'remote': ret = sys.applyRemote(op[1]); break;
      case 'restore': sys.restoreSaveData(op[1], { remote: op[2], level: op[3] }); break;
      case 'answer': if (submits[op[1]]) submits[op[1]](op[2]); break;
      case 'remove': ret = sys.removeDoor(op[1]); break;
      case 'shut': ret = sys.withDoorsShut(() => { log.push(['fn']); return 7; }); break;
      case 'targets': ret = [...sys.chainTargets()]; break;
      case 'next': ret = o ? (sys.nextOf(o)?.key ?? null) : null; break;
      case 'save': ret = sys.collectSaveData(); break;
      case 'ctx': ctx = op[1]; break;
      case 'level': level = op[1]; break;
      case 'skill': skill = op[1]; break;
      case 'castle': castle = op[1]; break;
      case 'seal': if (o?.kind === 'door') o.sealed = true; break;
      case 'tumblers': sys.onLockpickAttempt = op[1] ? tumbler : null; break;
      case 'changes': sys.onChanged = op[1] ? onChanged : null; break;
    }
    // the collider's calls and the scene's events, as two streams (each in its own order)
    const lines = JSON.parse(JSON.stringify(log));
    const bucket = (l) => ['add', 'rm', 'stand', 'fn'].includes(l[0]);
    out.push([ret ?? null, lines.filter(bucket), lines.filter((l) => !bucket(l))]);
  }
  return out;
}

const { add, write } = rulesqCases();
for (let seed = 1; seed <= 110; seed++) {
  const ops = build(seed);
  add('script', [seed, ops], run(ops, seed));
}
console.log(`a_action: ${write('a_action.json')} cases`);
