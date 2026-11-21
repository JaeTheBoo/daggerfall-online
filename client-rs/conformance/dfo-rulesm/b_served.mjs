// src/scenes/gsBlowHost.js servedSwings and servedSwingHeld, and hostCombat.js zeroDamageHitSound as
// src/scenes/dungeonContext.js resolvePlayerHit holds it back, against the Rust (crates/dfo-rulesm served_swings).
//
// Each case is a run of swings over one set of foes: a stand-in weapon whose resolveHit reaches the swing's foes in
// order and, as combat/playerWeapon.js does, hands a served foe back at no damage; a stand-in held foes' door. The case
// records each pass's hits, the held foes' sends, servedSwingHeld for every foe, and the zero-damage sound.
const src = '../../../src/';
const { servedSwings, servedSwingHeld, sendServedSwing, _resetServedSwings } = await import(`${src}scenes/gsBlowHost.js`);
const { zeroDamageHitSound } = await import(`${src}scenes/hostCombat.js`);
const { swingSoundFor } = await import(`${src}systems/soundClips.js`);
const { setLedHost } = await import(`${src}systems/ledDoor.js`);
const { GS_FOE_OWNER } = await import(`${src}net/gsWire.js`);
const { rulesmCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesmCases();
const rng = mulberry32(23);
const pick = (a) => a[Math.floor(rng() * a.length)];

let sent = [];
setLedHost({ doorOf: () => ({ held: (f) => f.held === true, sent: (f) => sent.push(f.id) }) });

// zeroDamageHitSound alone, over the weapons a hand holds
const WEAPONS = [null, { werecreatureClaws: true }];
for (let t = 110; t <= 132; t++) WEAPONS.push({ templateIndex: t });
for (const w of WEAPONS)
  for (const arrowHit of [false, true])
    for (const parrySounds of [false, true])
      for (const roll of [0, 0.5, 0.999]) add('zeroDamageHitSound', [w?.templateIndex ?? (w ? 'claws' : null), arrowHit, parrySounds, roll, swingSoundFor(w)], zeroDamageHitSound({ weapon: w, arrowHit, parrySounds, roll }));

for (let n = 0; n < 150; n++) {
  _resetServedSwings();
  const foesFrom = pick([GS_FOE_OWNER, 'peer', null]);
  const foes = [];
  const count = 1 + Math.floor(rng() * 6);
  for (let i = 0; i < count; i++) {
    const f = { id: i, held: rng() < 0.3, room: rng() < 0.6 };
    if (rng() < 0.3) f._ownFrom = pick(['p1', 0]);
    if (rng() < 0.25) f._encId = pick([3, 0, 17, 2.5]);
    if (rng() < 0.25) f._gs = pick([5, 0, 99]);
    if (rng() < 0.3) f._surI = pick([0, 4, 12]);
    foes.push(f);
  }
  // a foe out of the dungeon's list (a puppet): its place is -1
  const listed = foes.filter(() => rng() < 0.85);
  const passes = [];
  const out = [];
  let now = rng() * 1e6;
  for (let k = 0; k < 6; k++) {
    now += pick([0, 16, 1200, 4999, 5000, 7000]);
    const reach = foes.filter(() => rng() < 0.6);
    const weapon = {
      *resolveHit(...a) {
        const { served } = a[a.length - 1];
        for (const foe of reach) yield served(foe) ? { foe, damage: 0, served: true } : { foe, damage: 3 };
      },
    };
    sent = [];
    const hits = [];
    for (const h of servedSwings(weapon, [], foesFrom, (f) => f.room, listed, [0, 0, -1], null, null, null, now)) hits.push([h.foe.id, h.damage, !!h.served]);
    const roll = rng(), parry = rng() < 0.5, w = pick([null, { templateIndex: 120 }, { templateIndex: 126 }]);
    const zero = foes.map((f) => (servedSwingHeld(f) ? null : zeroDamageHitSound({ weapon: w, arrowHit: false, parrySounds: parry, roll })));
    passes.push([now, reach.map((f) => f.id), roll, parry, w?.templateIndex ?? null, swingSoundFor(w)]);
    out.push([hits, sent, foes.map((f) => servedSwingHeld(f)), zero]);
  }
  // the swings still kept, by wire key: each key's unnumbered swings, numbered one by one until none waits
  const kept = [];
  for (const [i, xs] of [[3, 1], [0, 1], [17, 1], [2.5, 1], [5, 1], [99, 1], [-1, 0], [0, 0], [1, 0], [2, 0], [3, 0], [4, 0], [5, 0], [12, 0]]) {
    let c = 0;
    for (;;) {
      let q = null;
      sendServedSwing({ i, xs, kind: 'probe' }, (fr) => { q = fr.q ?? null; return true; });
      if (q == null) break;
      c++;
    }
    if (c) kept.push([`${xs ? 'x' : 'l'}${i}`, c]);
  }
  out.push(kept);
  add('servedSwings', [foesFrom === GS_FOE_OWNER, foes, listed.map((f) => f.id), passes], out);
}
console.log(`b_served: ${write('b_served.json')} cases`);
