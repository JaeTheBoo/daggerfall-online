// The character's standing with the law (crates/dfo-sysb/src/sw/standing.rs): standing.js run as seeded scripts of
// banishments, pardons, the watch's stops, fines, warnings and penances, on the event clock and on the sky's calendar,
// in regions of the Bay and past it (61, 69).
import * as st from '../../../src/systems/standing.js';
import { setSkyCalendar } from '../../../src/systems/skyCalendar.js';
import { mulberry32 } from '../../../src/combat/blood/bloodArt.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const REGIONS = [0, 1, 17, 61, 69, 70];
const OPS = ['banish', 'lift', 'isBanished', 'left', 'daysLeft', 'pardonPrice', 'grantPardon', 'knownCriminal',
  'challengeDue', 'noteChallenge', 'grantGrace', 'patrolHalts', 'settle', 'sentenceMends', 'fine', 'warningDue',
  'noteWarning', 'penancePrice', 'penanceHelps', 'doPenance', 'rewardContract', 'setRep'];
const NOWS = [0, 600, 1440, 523530, 600000, 2_000_000, NaN, 720_000.5];

for (const [seed, sky] of [[1, false], [2, true], [3, false], [4, true], [5, true]]) {
  setSkyCalendar(sky);
  const r = mulberry32(seed);
  const pick = (a) => a[Math.floor(r() * a.length)];
  const conds = [];
  for (const i of [0, 1, 17, 61, 69]) conds[i] = { severePunishmentFlags: i === 17 ? 1 : 0, banishedUntil: null };
  const player = { regionConditions: conds, legalRep: { 1: -30, 61: -12 } };
  const ops = [];
  const out = [];
  for (let k = 0; k < 160; k++) {
    const op = pick(OPS), reg = pick(REGIONS), own = pick(NOWS), world = r() < 0.5 ? own : pick(NOWS);
    const v = Math.floor(r() * 140) - 100;
    const crime = Math.floor(r() * 16);
    const from = r() < 0.3 ? null : Math.floor(r() * 40) - 30;
    const useOwn = r() < 0.5;
    ops.push([op, reg, own, world, v, crime, from, useOwn]);
    const at = { ownNow: own, worldNow: world };
    let a;
    switch (op) {
      case 'banish': a = st.banish(player, reg, world); break;
      case 'lift': a = st.liftBanishment(player, reg); break;
      case 'isBanished': a = st.isBanished(player, reg, world); break;
      case 'left': a = st.banishmentLeft(player, reg, world); break;
      case 'daysLeft': a = st.banishmentDaysLeft(player, reg, world); break;
      case 'pardonPrice': a = st.pardonPrice(player, reg); break;
      case 'grantPardon': a = st.grantPardon(player, reg, own); break;
      case 'knownCriminal': a = st.knownCriminal(player, reg, at); break;
      case 'challengeDue': a = st.challengeDue(player, reg, at); break;
      case 'noteChallenge': a = st.noteChallenge(player, reg, own); break;
      case 'grantGrace': a = st.grantGrace(player, reg, own); break;
      case 'patrolHalts': a = st.patrolHalts(player, reg, at); break;
      case 'settle': a = st.settleChallenge(player, reg); break;
      case 'sentenceMends': a = st.sentenceMends(player, reg, { from, ownNow: useOwn ? own : null }); break;
      case 'fine': a = st.challengeFine(player, reg, at); break;
      case 'warningDue': a = st.warningDue(player, reg, crime, at); break;
      case 'noteWarning': a = st.noteWarning(player, reg, own); break;
      case 'penancePrice': a = st.penancePrice(player, reg); break;
      case 'penanceHelps': a = st.penanceHelps(player, reg); break;
      case 'doPenance': a = st.doPenance(player, reg); break;
      case 'rewardContract': a = st.rewardContract(player, reg); break;
      default: player.legalRep[reg] = v; a = null;
    }
    out.push(a === undefined ? null : a);
  }
  c.add('standingScript', [sky, ops], [out, st.snapshotStanding(player), player.legalRep, player.regionConditions.map((x) => x ?? null)]);
}
setSkyCalendar(false);
for (const snap of [null, 5, { challengeAt: { 1: 5, 2: 'x', 3: NaN }, pardons: [3], warned: { 61: 0 } }, { penance: null, graceUntil: { a: Infinity, b: 7 } }])
  c.add('restoreStanding', [snap], st.restoreStanding({}, snap));
console.log(`sysb sw_standing: ${c.write('sw_standing.json')} cases`);
