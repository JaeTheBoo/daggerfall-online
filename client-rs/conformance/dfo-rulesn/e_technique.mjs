// The technique key's runner, against the Rust (crates/dfo-rulesn technique_run): the real stepTechnique over random
// frames - the two keys pressed, held and let go, a window holding the world, the hands not ready, the aim set aside, the
// weapon changed (a swing's Whirlwind, an aimed Leaping Strike, bare hands), the strike taken or not, the machine at rest or
// swinging, the body paralyzed, fatigue spent - and after each frame the lines said, the strikes asked, the aim and the act,
// and the swing's blow (its feet and yaw). Each frame's aim target is aimFor's (pure, read the same way the runner does).
const src = '../../../src/';
await import(`${src}../test/modsOff.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const LR = await import(`${src}systems/loot/lootRarity.js`);
const T = await import(`${src}combat/techniques.js`);
const { createWeapon } = await import(`${src}combat/enemyEquipment.js`);
const { setSigilDueling } = await import(`${src}systems/sigil/sigil.js`);
const { setPlayerDoor } = await import(`${src}systems/playerDoor.js`);
const { Collider } = await import(`${src}player/collider.js`);
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8805);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const lcg = (seed) => { let s = (seed >>> 0) || 1; return () => { s = (Math.imul(s, 1664525) + 1013904223) >>> 0; return s / 4294967296; }; };
const piece = (tpl, id, known) => {
  const it = LR.applyRarity(createWeapon(tpl, 1), 'rare', lcg(7));
  it.isIdentified = known;
  LR.addTechniqueLine(it, () => 0.5, { id });
  LR.techniqueLineOf(it).value = 20;
  return it;
};
const col = new Collider(() => 0);
col.addMesh('ground', [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, 60], [0, 1, 2, 0, 2, 3], new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]));
const R = {};

for (let run = 0; run < 30; run++) {
  setPref('lootRarity', true);
  T._resetTechniquesForTests();
  setSigilDueling(false);
  setPlayerDoor({ foes: () => [] });
  const pieces = [piece(120, 'whirlwind', true), piece(120, 'leap', true), piece(124, 'slam', false), null];
  const ids = ['whirlwind', 'leap', 'slam', null];
  const me = { isPlayer: true, level: 8, items: [], fatigue: pick([6400, 2000, 900, 700]), health: 100, maxHealth: 100 };
  const fat0 = me.fatigue;
  const pw = { weapon: pieces[0], sheathed: false, machine: { state: 'Idle' } };
  const frames = [];
  const answers = [];
  let held = false, held2 = false, w = 0;
  for (let k = 0; k < 80; k++) {
    if (rng() < 0.08) w = Math.floor(rng() * 4);
    pw.weapon = pieces[w];
    if (rng() < 0.3) held = !held;
    if (rng() < 0.08) held2 = !held2;
    const f = {
      w, held, held2, dt: pick([1 / 60, 0.1, 0.5, 1.2, 0.25, 0.4, 0.3, 0, -1]),
      blocked: rng() < 0.05, ready: rng() < 0.92, cancel: rng() < 0.03, paralyzed: rng() < 0.05,
      start: rng() < 0.85, idle: rng() < 0.4,
      feet: rng() < 0.9 ? [Math.round(rng() * 40 - 20), 0, Math.round(rng() * 40 - 20)] : null, yaw: rng() < 0.9 ? Math.round(rng() * 60) / 10 : undefined,
      pitch: pick([-0.6, -0.3, -0.1, 0.2]),
    };
    pw.machine.state = f.idle ? 'Idle' : 'StrikeRight';
    const cam = { pos: f.feet ? [f.feet[0], 1.7, f.feet[2]] : [0, 1.7, 0], yaw: f.yaw, pitch: f.pitch, feet: f.feet };
    const hand = T.techniqueInHand(me, pw);
    const target = hand?.tech?.aim ? T.aimFor(hand.tech, cam, col) : null;
    f.target = target ? { ok: !!target.ok, why: target.why ?? null, point: !!target.point } : null;
    const said = [], started = [];
    const motor = { grounded: true, techniqueLaunch: () => false };
    T.stepTechnique(f.dt, {
      rig: R, entity: me, pw, cam, collider: col, held, held2, ready: f.ready, cancel: f.cancel, blocked: f.blocked,
      paralyzed: f.paralyzed, startSwing: (s) => { started.push(s); return f.start; },
      door: { motor: () => motor, drainFatigue: (n) => { me.fatigue -= n; } }, say: (l) => said.push(l),
    });
    const s = T.techniqueState();
    const b = pw.techniqueBlow;
    frames.push(f);
    answers.push([said, started, s.aiming, s.act, me.fatigue, b ? [b.feet, b.yaw] : null]);
  }
  add('runner', [ids, frames.map((f) => ({ ...f, yaw: f.yaw ?? null })), fat0], answers);
}
console.log(`dfo-rulesn e_technique: ${write('e_technique.json')} cases`);
