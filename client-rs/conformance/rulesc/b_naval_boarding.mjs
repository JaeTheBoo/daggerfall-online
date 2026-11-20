// Boarding a ship (systems/naval/navalBoarding.js) against the Rust port.
import * as B from '../../../src/systems/naval/navalBoarding.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
for (const fl of [false, true]) add('raidQuestOf', [fl], B.raidQuestOf({ flagship: fl }));
const TASKS = [{}, { winner: true }, { retreat: true }, { retreat: true, endquestproper2: true }, { winner: 1, retreat: false }, { endquestproper5: true }];
for (const t of TASKS) {
  const quest = { tasks: { get: (n) => (n in t ? { getTriggerValue: () => t[n] } : undefined) } };
  add('raidQuest', [t], [B.raidQuestWon(quest), B.raidQuestRetreated(quest)]);
}
for (const f of ['pirate', 'merchant', 'navy', 'fisher', null]) add('crewTeamOf', [f], B.crewTeamOf({ faction: f }));
for (const c of [0, 5, 6, 13, 24, 30, 99, -6]) for (const crewed of [false, true]) add('handsOf', [c, crewed], B.handsOf(c, crewed));
for (const b of [0, 4, 7.5, 12, 30]) add('repelPartyOf', [b], B.repelPartyOf({ boarders: b }));
for (const [v, most] of [[0, null], [11, null], [11, 2], [-3, null], [NaN, 1], [4.4, 9]]) add('haulBrake', [v, most], B.haulBrake(v, most ?? undefined));
for (const [d, c, t] of [[0, false, 0], [3, false, 4], [3, true, 4], [2, true, 3], [2, true, 2], [5, false, 5], [1, true, 1]])
  add('boardingWon', [c, d, t], B.boardingWon({ captainDown: c, down: d, total: t }));
const r = mulberry32(77);
const rnd = (a, b) => a + (b - a) * r();
for (let i = 0; i < 40; i++) {
  const ha = i % 5, hs = (i * 3) % 6;
  const anchor = B.berthHull([rnd(-50, 50), 0, rnd(-50, 50)], rnd(-4, 4), ha);
  const ship = B.berthHull([anchor.pos[0] + rnd(-40, 40), rnd(0, 2), anchor.pos[2] + rnd(-40, 40)], rnd(-4, 4), hs);
  add('berthHull', [ship.pos, ship.yaw, hs], ship);
  const lie = i % 4 === 0 ? { side: -1, same: false } : null;
  const pose = B.berthPose(anchor, ship, lie);
  add('berthPose', [anchor.pos, anchor.yaw, ha, ship.pos, ship.yaw, hs, lie], pose);
  // A grapple run frame by frame toward the berth.
  const b = B.createBoarding({ kind: 'board', shipId: `s${i}`, from: { pos: ship.pos, yaw: ship.yaw }, to: pose, hull: hs });
  const frames = [];
  for (let k = 0; k < 40; k++) {
    const dt = k === 5 ? 0 : 0.05 + r() * 0.2;
    const anc = i % 7 === 3 && k > 30 ? null : { pos: anchor.pos, yaw: anchor.yaw, hull: ha };
    const at = b.haul({ pos: pose.pos, yaw: pose.yaw }, anc, dt);
    const st = b.step(dt);
    frames.push([dt, anc ? 1 : 0, at.pos, at.yaw, b.arrived, st, b.phase]);
    if (b.phase !== 'grapple') break;
  }
  const end = i % 3 === 0 ? 'win' : i % 3 === 1 ? 'abandon' : 'done';
  b[end]();
  add('boarding', [anchor.pos, anchor.yaw, ha, ship.pos, ship.yaw, hs, pose.pos, pose.yaw, frames.map((f) => [f[0], f[1]]), end], [frames.map((f) => f.slice(2)), b.phase, b.outcome]);
}
console.log('b_naval_boarding', write('b_naval_boarding.json'));
