// The sea's rule files against the Rust (crates/dfo-rulesg): navalRams.js (my helm's ram, the galleys', a peer's),
// navalPvp.js (the referee's seams) and peerHulls.js (the hulls passing my deck and the helm's sweep). The ships sail on
// the Bay's water and past it alike: the sea's frame is the world's metres, so the cases sit at far coordinates too.
const src = '../../../src/';
const { createNavalRams } = await import(`${src}scenes/naval/navalRams.js`);
const { createNavalPvp } = await import(`${src}scenes/naval/navalPvp.js`);
const hulls = await import(`${src}scenes/comeSailAway/peerHulls.js`);
const { setWildHere } = await import(`${src}systems/wild/wildZone.js`);
const { invertAffine } = await import(`${src}world/prefabColliders.js`);
const { createShipDamage } = await import(`${src}systems/naval/navalDamage.js`);
const { hullBuild, setShipStanding } = await import(`${src}systems/naval/navalShips.js`);
const { rulesgCases, mulberry32, recorder } = await import('./cases.mjs');

const ramCases = rulesgCases();
const { add, write } = rulesgCases();
const rng = mulberry32(1027);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const damage = (st, hull, maxHull, log, who) => ({
  state: st, hull, maxHull, maxSail: 80, apply: (h, now, o) => log.push([who, h.hull, h.crew, o?.floor ?? null]),
  hullShare: () => hull / maxHull,
});
const boxAt = (c, b, hw, hl) => ({ c, ax: [Math.cos(b), 0, -Math.sin(b)], az: [Math.sin(b), 0, Math.cos(b)], h: [hw, 2, hl] });

// ── navalRams: frames of my helm and the galleys, on the real damage model (navalDamage.js createShipDamage) ──
// A host's strike, as navalHost.js lays it: the ram's floor, or one hull in the strike's grace (STRUCK_GRACE_S, 2 s).
const STRUCK_GRACE_S = 2;
const realDamage = (log, who, state, hull, maxHull, crew, maxCrew, player) => {
  const d = createShipDamage({ hullHp: maxHull, sailHp: 80, crew: maxCrew, player });
  d.restore({ hull, sail: 80, crew, state });
  const apply = d.apply;
  d.apply = (h, at, o) => {
    log.push([who, h.hull, h.crew, o?.floor ?? null]);
    return apply(h, at, o);
  };
  return d;
};
const dmgOf = (d) => ({ state: d.state, hull: d.hull, maxHull: d.maxHull, crew: d.crew, maxCrew: d.maxCrew });
const stats = { twoOnOne: 0, changes: 0, renewed: 0, mod: 0, grace: 0 };
for (let run = 0; run < 6; run++) {
  const far = run % 2 ? 900000 : 0;
  let now = 0;
  const log = [];
  const r = recorder(run + 100);
  const ships = [];
  const frames = [];
  const rams = createNavalRams({
    ships: () => ships, get: (id) => ships.find((e) => e.id === id), myBoats: () => myBoats, myId: () => 'me', now: () => now, seaY: () => 0.5,
    random: r.roll, boatPose: (b) => b.pose, hullBox: (b) => b.box, state: (b) => b.st, boarding: () => ({ shipId: 's3' }), called: (e) => e.id,
    fair: (e) => e.fair,
    strike: (e, hurt, by) => {
      const grace = e.struck && e.struck.by === by && now - e.struck.at <= STRUCK_GRACE_S ? 1 : 0;
      if (grace && grace > hurt.floor) stats.grace++;
      const change = e.ship.damage.apply(hurt, now, { floor: Math.max(hurt.floor ?? 0, grace) });
      if (change) stats.changes++;
      log.push(['strike', e.id, hurt.hull, hurt.crew, hurt.floor, by, change]);
    },
    sendHit: (d) => log.push(['hit', d]), charge: (e) => log.push(['charge', e.id]), hit: () => {}, sound: () => {}, shake: () => {}, mid: () => {},
    due: () => ({ hull: run === 3 ? 0.8 : 1 }),
  });
  let myBoats = [];
  for (let f = 0; f < 40; f++) {
    now = f * 1.6;
    const yaw = rng() * Math.PI * 2;
    const fwd = [Math.sin(yaw), 0, Math.cos(yaw)];
    const speed = rng() < 0.2 ? 0.5 : 1 + rng() * 6;
    const hull = pick([0, 1, 2, 3, 4]);
    // the mod's own build stands for a port hull now and then (its stem is not the port hull's)
    const modBuild = (hull === 1 || hull === 2 || hull === 4) && rng() < 0.5;
    if (hull === 1 || hull === 2 || hull === 4) setShipStanding(hull, !modBuild);
    if (modBuild) stats.mod++;
    const bowZ = hullBuild(hull).bowZ;
    const pos = [far + rng() * 50, 0, -far + rng() * 50];
    const stem = [pos[0] + fwd[0] * bowZ, 1, pos[2] + fwd[2] * bowZ];
    // my hull sometimes just over her line (225 of 900), so a second galley finds no room left
    const myHull = rng() < 0.3 ? 226 + rng() * 60 : 50 + rng() * 800;
    const boat = rng() < 0.1 ? null : {
      charter: rng() < 0.05, hull, modBuild,
      pose: { position: pos, rotation: [0, Math.sin(yaw / 2), 0, Math.cos(yaw / 2)], velocity: [fwd[0] * speed, 0, fwd[2] * speed] },
      st: { damage: realDamage(log, 'me', rng() < 0.1 ? 'wrecked' : 'afloat', myHull, 900, 12, 12, true), guns: { braced: rng() < 0.3 } },
      box: boxAt([pos[0], 0.5, pos[2]], yaw, 3, bowZ),
    };
    const renew = [];
    for (let k = 0; k < 4; k++) {
      // now and then an entry dropped and made again under the same id: the rams' memory of her goes with the old one
      if (ships[k] && rng() < 0.08) { ships[k] = {}; renew.push(`s${k}`); stats.renewed++; }
      const off = rng() < 0.7 ? 0.5 + rng() * 2 : 30;
      const b = rng() * Math.PI;
      const sh = pick([0, 2, 3, 4]);
      const sy = rng() * Math.PI * 2;
      const tgt = pick(['me', 's0', 's1', 's2', 's3', 'zz']);
      const sp = rng() * 5;
      const spos = [stem[0] + off * Math.cos(b) * 2, 0, stem[2] + off * Math.sin(b) * 2];
      // a tiny hull (3) now and then, where a strike's grace of one hull is over her line (0.75)
      const maxHull = rng() < 0.25 ? 3 : 700;
      const shipHull = maxHull === 3 ? 1 + rng() * 2 : rng() < 0.3 ? 176 + rng() * 60 : 100 + rng() * 600;
      const maxCrew = 20, crew = rng() < 0.2 ? 1 : 5 + Math.floor(rng() * 15);
      // each ship's entry is one object across the frames, as the naval host keeps it (the rams' memory is by entry)
      ships[k] = Object.assign(ships[k] ?? {}, {
        id: `s${k}`, owner: k === 2 ? 'peer9' : null, n: 4 + k, fair: rng() < 0.8,
        struck: rng() < 0.5 ? { by: pick(['me', 's0', 's1', 's3']), at: now - rng() * 3 } : null,
        boat: rng() < 0.9 ? { box: boxAt([stem[0] + off * Math.cos(b), 0.5, stem[2] + off * Math.sin(b)], b, 4, 10 + rng() * 10) } : null,
        ship: { hull: sh, damage: realDamage(log, `s${k}`, rng() < 0.1 ? 'struck' : 'afloat', shipHull, maxHull, crew, maxCrew, false), boarded: rng() < 0.05,
          speed: sp, yaw: sy, pos: spos, mode: pick(['engage', 'board', 'flee']), target: tgt },
      });
    }
    // galleys driven at their targets: the bow on the target's hull, now and then a little off it
    const aim = (e, at) => {
      const f2 = [Math.sin(e.ship.yaw), 0, Math.cos(e.ship.yaw)];
      Object.assign(e.ship, { hull: 3, mode: rng() < 0.8 ? 'engage' : 'board', speed: 1 + rng() * 5,
        pos: [at[0] - f2[0] * 51.27 + rng() * 2 - 1, 0, at[2] - f2[2] * 51.27 + rng() * 2 - 1] });
    };
    const sc = rng();
    if (boat && sc < 0.35) {
      // two galleys on me in one step; a third on one of them
      ships[0].ship.target = 'me'; aim(ships[0], boat.box.c);
      ships[1].ship.target = 'me'; aim(ships[1], boat.box.c);
      if (ships[1].boat && rng() < 0.5) { ships[3].ship.target = 's1'; aim(ships[3], ships[1].boat.box.c); }
    } else if (ships[0].boat && sc < 0.6) {
      // two galleys on one sea ship in one step
      ships[1].ship.target = 's0'; aim(ships[1], ships[0].boat.box.c);
      ships[3].ship.target = 's0'; aim(ships[3], ships[0].boat.box.c);
      // now and then she is a tiny hull that s1 made strike a moment ago: her grace of one hull is over her line
      if (rng() < 0.5) {
        ships[0].ship.damage = realDamage(log, 's0', 'afloat', 2 + rng(), 3, 9, 20, false);
        ships[0].struck = { by: 's1', at: now - rng() * 2.5 };
      }
    } else {
      if (boat && rng() < 0.6) { ships[1].ship.target = 'me'; aim(ships[1], boat.box.c); }
      if (ships[0].boat && rng() < 0.6) { ships[3].ship.target = 's0'; aim(ships[3], ships[0].boat.box.c); }
    }
    myBoats = boat ? [boat, { ...boat, box: boxAt([stem[0], 0.5, stem[2]], yaw, 5, 30), st: { damage: realDamage(log, 'me2', 'afloat', 500, 900, 12, 12, true), guns: { braced: false } } }] : [];
    const strip = (v) => JSON.parse(JSON.stringify(v));
    const shipsIn = strip(ships.map((e) => ({ id: e.id, owner: e.owner, n: e.n, fair: e.fair, struck: e.struck, box: e.boat?.box ?? null, ...e.ship, damage: dmgOf(e.ship.damage) })));
    const mineIn = strip(myBoats.map((b) => ({ charter: b.charter, hull: b.hull, modBuild: b.modBuild, pose: b.pose, damage: dmgOf(b.st.damage), braced: b.st.guns.braced, box: b.box })));
    log.length = 0;
    const struck = rams.helm(boat);
    const helmLog = log.splice(0);
    rams.galleys();
    const galleyLog = log.splice(0);
    if (galleyLog.filter((l) => l[0] === 'me' || l[0] === 'me2' || l[0] === 'strike').length >= 2) stats.twoOnOne++;
    const peer = ships.map((e) => { const h = {}; return rams.peer(e, h) ? h.floor : null; });
    if (f === 25) rams.clear();
    frames.push({
      now, renew, myBoats: mineIn, ships: shipsIn,
      struck: struck?.id ?? null, helmLog, galleyLog, peer, clear: f === 25,
      after: { ships: ships.map((e) => dmgOf(e.ship.damage)), mine: myBoats.map((b) => dmgOf(b.st.damage)) },
    });
  }
  ramCases.add('navalRams', [run === 3 ? 0.8 : 1, r.rolls], frames);
}
for (const h of [1, 2, 4]) setShipStanding(h, true);
if (!stats.twoOnOne || !stats.changes || !stats.renewed || !stats.mod || !stats.grace) throw new Error(`navalRams cases miss a kind: ${JSON.stringify(stats)}`);

// ── navalPvp ──
{
  for (let c = 0; c < 60; c++) {
    const log = [];
    const hull = c % 6;
    const boat = c % 9 === 8 ? null : { uid: c % 7 === 0 ? 0 : 100 + c, hull, Cargo: { Items: [{ uid: 'a', group: 'Gems', templateIndex: 1 }, { uid: 'b', group: 'Gems', templateIndex: 2 }, { provenance: 'p1' }] } };
    const dmg = damage(c % 5 === 0 ? 'wrecked' : 'afloat', 30 + c * 13, 900, log, 'me');
    let guns = c % 4 === 0 ? null : { live: c % 3 !== 0, open: (id) => id !== 'x' };
    const peers = [{ id: 'p1', pos: [c * 20, 0, 5] }, { id: 'x', pos: [10, 0, 10] }, { id: 'p2', pos: null }, { id: 'p3', pos: [1e6, 0, 1e6] }];
    const pvp = createNavalPvp({
      enabled: () => c % 10 !== 9, boat: () => boat, stateOf: () => ({ damage: dmg }), build: () => ({ hullHp: 500 + c * 7 }),
      pose: () => ({ position: [c * 3, 0, -c * 3] }), boats: () => (boat ? [boat] : []), peers: () => peers, clock: () => 4, shake: () => {},
      due: () => ({ hull: c % 8 === 0 ? 0 : 0.9 }),
    });
    if (guns) pvp.attach(guns);
    const helm = pvp.helm();
    const struck = [];
    for (const w of [{ frac: 0.5, sail: 0.2, fire: true, left: 0.3 }, { frac: 0, left: -1 }, { sail: -2, left: 2 }, {}]) {
      log.length = 0;
      pvp.struck(w);
      struck.push([w, [...log]]);
    }
    log.length = 0;
    pvp.wreck();
    const wreck = [...log];
    const took = [{ f: 'hold', u: 'b' }, { f: 'hold', p: 'p1' }, { f: 'bag', u: 'a' }, { f: 'hold', u: 'zz' }];
    const holdBefore = boat ? JSON.parse(JSON.stringify(boat.Cargo.Items)) : null;
    const taken = pvp.takeHold(boat?.uid ?? 0, took);
    add('navalPvp', [c, boat && { uid: boat.uid, hull, wrecked: c % 5 === 0, hullShare: dmg.hullShare(), hull_: dmg.hull }, holdBefore, peers, guns && { live: guns.live }],
      { helm: helm && { ...helm, boat: undefined }, struck, wreck, taken: JSON.parse(JSON.stringify(taken)), near: pvp.captainNear() });
  }
}

// ── peerHulls ──
{
  const yawM = (a, x, z) => [Math.cos(a), 0, -Math.sin(a), 0, 0, 1, 0, 0, Math.sin(a), 0, Math.cos(a), 0, x, 2, z, 1];
  const mkBoat = (name, peerKey) => {
    const root = { _treeStamp: 1, parent: null, activeSelf: true, children: [], m: null, worldMatrix() { return this.m; },
      components: [{ type: 'BoxCollider', m_Center: { x: rng() - 0.5, y: 1, z: rng() * 2 - 1 }, m_Size: { x: 4 + rng() * 4, y: 3, z: 12 + rng() * 20 } },
        { type: 'BoxCollider', m_IsTrigger: true, m_Center: { x: 0, y: 0, z: 0 }, m_Size: { x: 100, y: 100, z: 100 } }] };
    return { name, GameObject: root, variant: 1, peerKey };
  };
  const mine = [mkBoat('m0'), mkBoat('m1')];
  const peerBoats = [mkBoat('p0', 'ann:0'), mkBoat('p1', 'ann:1'), mkBoat('p2', 'bob:0'), mkBoat('p3', 7)];
  const sea = [{ name: 'sea0', GameObject: null }];
  // a peer's boat gone from the pool's lists: her key is read off the boat itself when she is my deck
  const stray = mkBoat('p4', 'ann:5');
  const all = [...mine, ...peerBoats, stray];
  const frames = [];
  hulls.resetHullLatch();
  for (let f = 0; f < 70; f++) {
    for (const b of all) {
      b.GameObject.activeSelf = rng() > 0.03;
      b.GameObject.m = yawM(rng() * 0.3 + (b.name.charCodeAt(1) % 4) * 0.1, 900000 + rng() * 12 - 6, -400000 + rng() * 30 - 15);
    }
    const meet = f % 17 > 10;
    setWildHere(meet);
    const deckName = pick([null, 'm0', 'm1', 'p0', 'p2', 'p4', 'gone']);
    const deck = deckName === 'gone' ? { name: 'gone', GameObject: null } : all.find((b) => b.name === deckName) ?? null;
    const press = f % 9 === 4 ? pick(['m0', 'p1', null]) : undefined;
    if (press !== undefined) hulls.deckPressed(all.find((b) => b.name === press) ?? null);
    const feet = rng() < 0.15 ? null : [900000 + rng() * 10 - 5, 3, -400000 + rng() * 20 - 10];
    const boats = [...all, ...sea];
    const stood = hulls.hullsStood(boats, deck, feet, { boats: mine, peerBoats }, null);
    const sweep = hulls.peerHullSweep(() => [{ root: all[1].GameObject }, { root: peerBoats[0].GameObject }, { root: null }], { peerBoats })();
    frames.push({
      meet, deck: deckName, press: press === undefined ? false : press, feet,
      poses: all.map((b) => ({ name: b.name, on: b.GameObject.activeSelf, m: b.GameObject.m, inv: invertAffine(b.GameObject.m),
        box: b.GameObject.components.map((c) => [c.m_IsTrigger ?? false, c.m_Center, c.m_Size]) })),
      stood: stood.map((b) => b.name), passes: all.filter((b) => hulls.hullPassesMyDeck(b)).map((b) => b.name),
      sweep: sweep.map((h) => (h.root ? all.find((b) => b.GameObject === h.root).name : null)),
    });
  }
  add('peerHulls', [all.map((b) => [b.name, b.peerKey ?? null])], frames);
  setWildHere(false);
}

console.log(`rulesg c_naval: ${ramCases.write('c_naval_rams.json')} + ${write('c_naval.json')} cases`);
