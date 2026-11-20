// The small systems files (books' titles, the unload guard, the shell's update words, the standing pieces, rarity
// tiers, Deep Waters' player state, the revenant's voice, the boat's pixel, actions and loaded wind) against the Rust.
import { BOOK_ID_TITLES } from '../../../src/systems/booksData.js';
import * as U from '../../../src/systems/unloadGuard.js';
import * as S from '../../../src/systems/shellUpdates.js';
import * as SP from '../../../src/systems/standingPieces.js';
import * as R from '../../../src/systems/rarityTier.js';
import * as D from '../../../src/systems/deepWater/deepWaterPlayer.js';
import * as V from '../../../src/systems/revenant/revenantVoice.js';
import * as P from '../../../src/systems/comeSailAway/csaPixel.js';
import { BOAT_ACTIONS } from '../../../src/systems/comeSailAway/comeSailAwayActions.js';
import { windStaleOutdoors } from '../../../src/systems/comeSailAway/csaLoadWind.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();

add('bookTitles', [], [...BOOK_ID_TITLES]);
for (const id of [0, 9, 10, 20, 999, -1]) add('bookTitle', [id], BOOK_ID_TITLES.get(id) ?? null);

// The guard: a script of arms, disarms, asks.
{
  U.resetUnloadGuard();
  const out = [];
  let risk = [false, false];
  const d0 = U.armUnloadGuard(() => risk[0], null);
  out.push(U.unloadGuardArmed(), U.unloadGuardWouldAsk());
  risk[0] = true;
  out.push(U.unloadGuardWouldAsk());
  U.armUnloadGuard(() => risk[1], null);
  d0();
  out.push(U.unloadGuardArmed(), U.unloadGuardWouldAsk());
  risk[1] = true;
  out.push(U.unloadGuardWouldAsk());
  U.releaseUnloadGuard();
  out.push(U.unloadGuardArmed(), U.unloadGuardWouldAsk());
  add('unloadGuard', [], out);
}

const INFOS = [null, {}, { version: '1.2.3' }, { version: '1.2.3', manual: true }, { version: '1.2' }, { version: 'v1.2.3' },
  { version: '10.20.30', manual: 0 }, { version: 123 }, { version: '1.2.3.4' }, { version: '1..3' }, { version: '١.2.3' }];
for (const info of INFOS) {
  add('updateReadyText', [info], S.updateReadyText(info));
  for (const can of [true, false]) add('shellRestartsFor', [can, info], S.shellRestartsFor(can ? { restartForUpdate() {} } : {}, info));
}
{
  // The forced listener: forced twice, an update heard between.
  S.resetShellUpdates();
  let hear = null;
  const started = [];
  const shell = { onUpdateReady: (fn) => { hear = fn; }, restartForUpdate() {} };
  const out = [S.forceShellUpdates(shell, (i) => started.push(['a', i]))];
  hear({ version: '1.0.0', manual: true });
  hear({ version: '2.0.0' });
  out.push(S.forceShellUpdates(shell, (i) => started.push(['b', i])));
  hear({ version: '3.0.0' });
  add('forceShellUpdates', [], [out, started]);
}

{
  const a = () => [{ a: 1 }, null, 3, 'x', [1]];
  const b = () => { throw new Error('no'); };
  const c = () => null;
  const d = () => [{ d: 1 }];
  SP.standingListed(a); SP.standingListed(b); SP.standingListed(c); SP.standingListed(d);
  const one = SP.standingPieces();
  SP.standingUnlisted(a);
  add('standingPieces', [], [one, SP.standingPieces()]);
}

for (const it of [null, {}, { rarity: 'magic' }, { rarity: 'rare' }, { rarity: 'legendary' }, { rarity: 'aetheric' },
  { rarity: 'gilded' }, { rarity: 'common' }, { rarity: 3 }]) {
  add('rolledTier', [it], R.rolledTier(it));
  add('stampedTier', [it], R.stampedTier(it));
}

{
  const told = [];
  D.deepWaterPlayer.onStateChanged(() => told.push('told'));
  D.deepWaterPlayer.onStateChanged(() => { throw new Error('x'); });
  const out = [];
  const step = (args) => {
    if (args) D.publishState(...args);
    else D.clearState();
    out.push([D.deepWaterPlayer.isInWater, D.deepWaterPlayer.isSwimming, D.deepWaterPlayer.isHeadSubmerged, D.deepWaterPlayer.isUnderwater]);
    const before = told.length;
    D.flushStateChange();
    out.push(told.length > before);
  };
  const plan = [[true, false, false, false], [true, false, false, false], [true, true, true, false], null, null, [false, false, false, true]];
  plan.forEach(step);
  add('deepWaterPlayer', [plan], out);
  const votes = [[], [true], [false, null], [null, false, true], [false]];
  for (const v of votes) {
    const offs = v.map((x) => D.deepWaterPlayer.shouldSuppressOutdoorSwimming(() => { if (x === null) throw new Error('t'); return x; }));
    add('swimmingSuppressed', [v], D.evaluateSwimmingSuppression());
    offs.forEach((o) => o());
  }
}

for (const [ev, presenter] of [[null, null], [{ line: 'Hail' }, null], [{ line: 'Hail' }, true], [{ line: 'Hail' }, false], [{ line: '' }, false],
  [{}, 'throw'], [{ line: 'X' }, 'throw']]) {
  V.setRevenantPresenter(presenter === null ? null : () => { if (presenter === 'throw') throw new Error('t'); return presenter; });
  const said = [];
  const r = V.revenantSay(ev, (l) => said.push(l));
  add('revenantSay', [ev, presenter], [r, said]);
}

const T0 = { mapPixelX: 1400, mapPixelY: 700, position: [0, 0, 0] };
for (const p of [[0, 0, 0], [819.2, 0, 819.2], [-1, 5, -1], [100000, 0, -200000], [409.6, 0, -0.001]]) {
  add('pixelUnderOn', [T0, p, 819.2], P.pixelUnderOn(T0, p, 819.2));
  add('pixelUnderOn', [{ mapPixelX: 200, mapPixelY: 300, position: [50, 0, -50] }, p, 1024], P.pixelUnderOn({ mapPixelX: 200, mapPixelY: 300, position: [50, 0, -50] }, p, 1024));
}
for (const [own, bIn, pIn, tile] of [[null, false, false, true], [{ X: 3, Y: 4 }, false, false, true], [null, true, false, true], [null, false, true, true], [null, false, false, false]]) {
  const boat = { MapPixel: own, inside: bIn, GameObject: { position: [1000, 0, 2000] } };
  const r = P.boatPixel(boat, { isPlayerInside: () => pIn, playerTerrain: () => (tile ? T0 : null), currentMapPixel: () => ({ X: 9, Y: 8 }) }, 819.2);
  add('boatPixel', [own, bIn, pIn, tile], [r, boat.MapPixel]);
}
add('boatActions', [], Object.entries(BOAT_ACTIONS));
for (const [inside, wind] of [[false, [0, 0, 0]], [true, [0, 0, 0]], [false, [0, 1, 0]], [false, [0, 0]], [false, null], [false, [-0, 0, 0]]])
  add('windStaleOutdoors', [inside, wind], windStaleOutdoors(inside, wind));
console.log('b_small', write('b_small.json'));
