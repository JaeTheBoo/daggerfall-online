// The player files' rules against the Rust (crates/dfo-rulesf player): interactionMode.js, socialPick.js and
// moveScanner.js's probe sizes.
import * as im from '../../../src/player/interactionMode.js';
import * as sp from '../../../src/player/socialPick.js';
import * as ms from '../../../src/player/moveScanner.js';
import { rulesfCases } from './cases.mjs';

const { add, write } = rulesfCases();

add('modes', [], [im.MODES, im.MODE_ACTIONS]);
for (const m of [...im.MODES, 'fly', 'constructor', ''])
  add('interactionModeText', [m], im.interactionModeText(m)), add('nextInteractionMode', [m], im.nextInteractionMode(m));
const steps = [['get'], ['set', 'info'], ['get'], ['set', 'nope'], ['get'], ['ask', 'steal'], ['ask', 'steal'], ['ask', 'x'],
  ['asks', 'steal'], ['asks', 'grab'], ['asks', 'x'], ['set', 'dialogue'], ['next'], ['get']];
add('modeSteps', [steps], steps.map(([k, m]) =>
  k === 'get' ? im.getInteractionMode() : k === 'set' ? im.setInteractionMode(m) : k === 'ask' ? im.askInteractionMode(m)
    : k === 'asks' ? im.interactionModeAsks(m) : im.nextInteractionMode()));

add('socialConsts', [], [sp.SOCIAL_REACH, sp.PEER_KEY_PREFIX]);
const peers = [{ id: 'a' }, { id: 'b', cv: 1 }, { id: 'c', cv: true }, null, { id: 'd', cv: 0 }, { id: 'e', cv: '' }, { id: 'f', cv: 'x' }];
const mates = ['c', 'f'];
add('openPeers', [peers, mates], sp.openPeers(peers, (id) => mates.includes(id)));
add('openPeers', [peers, null], sp.openPeers(peers, null));
for (const k of ['peer:abc', 'peer:', 'peerabc', 'xpeer:a', 'peer:peer:a']) add('peerIdOfKey', [k], sp.peerIdOfKey(k));
for (const hit of [{ peer: { id: 'p1' }, distance: 3.5 }, { peer: { id: '' }, distance: 1 }, { peer: { id: 'p' }, distance: Infinity }, { peer: {}, distance: 1 }, null])
  for (const reach of [undefined, 9])
    add('peerRayPick', [hit?.peer?.id ?? null, hit?.distance ?? null, reach ?? sp.SOCIAL_REACH], sp.peerRayPick(hit, reach));
for (const acts of [null, { whyNotInvite: 'in your party', relation: 'friend' }, { relation: 'friend' }, { relation: 'foe' }, {}])
  add('peerRelationText', [acts?.whyNotInvite ?? null, acts?.relation ?? null], sp.peerRelationText(acts));

add('scanner', [], [ms.HEAD_HIT_RADIUS_FACTOR, ms.HEAD_PROBE_RANGE, ms.IN_FRONT_REACH]);

console.log(`rulesf a_player: ${write('a_player.json')} cases`);
