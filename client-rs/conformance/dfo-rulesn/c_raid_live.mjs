// The raid foes this session stood, against the Rust (crates/dfo-rulesn raid_live): the real raidingParties.js runs its
// frames on a recording host that hands over foes of mine (raiders, leaders, a staff event's mini boss, a foe with no
// raid's key); foes fall with a body or are taken away; a jump clears the pool; I steer an event's boss and stop. After
// each step the list (`_raidRuntime().live`) and staffPilotBoss() are read.
const src = '../../../src/';
const R = await import(`${src}systems/raidingParties.js`);
const { pilotStart, pilotStop, resetPilot } = await import(`${src}systems/staffBossPilot.js`);
const { setSharedClock } = await import(`${src}systems/worldTick.js`);
const { MINUTES_PER_DAY } = await import(`${src}systems/gameDate.js`);
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8803);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const DAY = 400;
const KEYS = ['s.ev1', 's.ev2', `3:7:${DAY}`, undefined];
const EVENTS = ['ev1', 'ev2', 'ev3'];

for (let run = 0; run < 60; run++) {
  R._resetRaidingParties();
  resetPilot();
  const at = { now: DAY * MINUTES_PER_DAY + 610 };
  let own = [];
  let uid = 0;
  R.setRaidingPartiesHost({
    now: () => at.now, random: () => 0, wallNow: () => 100000, selfId: () => 'mmm-0002', maps: () => null, picker: () => null,
    regionIndex: () => 3, regionName: (r) => `Region${r}`, townHere: () => null, playerPixel: () => null,
    peersInTown: () => [], raidPuppets: () => [], ownRaidFoes: () => own,
    standRaider: () => new Promise(() => {}), standDefender: () => new Promise(() => {}),
    defenderCount: () => 0, defendersAllowed: () => false, removeFoe: (f) => { f.dead = true; }, outOfSight: () => true,
    reputation: () => ({ player: { legalRep: {} }, store: { dict: new Map() } }), say: () => {},
    relayRaids: () => false, sendRaid: () => true,
  });
  R.restoreRaidSaveData({ lastSelectedDay: DAY, raids: [] });
  setSharedClock(() => at.now);
  const all = [];
  const ops = [];
  const answers = [];
  const read = () => {
    const live = R._raidRuntime().live.map((e) => [e.foe.uid, e.key ?? null, e.kind, e.boss, e.leader, e.routed, e.counted]);
    return [live, R.staffPilotBoss()?.uid ?? null];
  };
  for (let k = 0; k < 30; k++) {
    const r = rng();
    let op;
    if (r < 0.3) {
      const f = { uid: ++uid, raidKey: pick(KEYS), dead: false, corpse: false, entity: { health: 10, maxHealth: 10 } };
      if (rng() < 0.3) f.entity.staffBoss = { size: 2 };
      if (rng() < 0.2) f.entity.raidLeader = true;
      all.push(f);
      own.push(f);
      op = ['own', f.uid, f.raidKey ?? null, !!f.entity.staffBoss, !!f.entity.raidLeader];
    } else if (r < 0.4 && own.length) {
      const f = pick(own);
      own = own.filter((g) => g !== f);
      op = ['drop', f.uid];
    } else if (r < 0.6 && all.length) {
      const f = pick(all);
      f.dead = true;
      f.corpse = rng() < 0.7;
      op = ['fall', f.uid, f.corpse];
    } else if (r < 0.85) {
      const dt = pick([0, 0.5, 1, 2.9, 3, 3.5]);
      R.raidFrame(dt);
      op = ['frame', dt];
    } else if (r < 0.9) {
      R.raidPoolCleared();
      op = ['cleared'];
    } else if (r < 0.97) {
      const id = pick(EVENTS);
      pilotStart(id, 0);
      op = ['pilot', `s.${id}`];
    } else {
      pilotStop();
      op = ['stop'];
    }
    ops.push(op);
    answers.push(read());
  }
  add('raidLive', [ops], answers);
}
resetPilot();

console.log(`dfo-rulesn c_raid_live: ${write('c_raid_live.json')} cases`);
