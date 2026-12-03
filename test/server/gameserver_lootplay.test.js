// A take played through: the page's own room loot (scenes/roomLootHost.js, scenes/gsLootHost.js) and the game
// server's loot (game-server/src/loot.js), joined by the frames each really sends, for a player who stands on the
// floor by a pile as a player does. A take the eyes can see lands in the pack. A take from behind a wall leaves the
// pack as it was, leaves the pile whole, and tells the player why in the server's own reason.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRoomLoot } from '../../src/scenes/roomLootHost.js';
import { createGsLootHost } from '../../src/scenes/gsLootHost.js';
import { stopGsLoot, GS_REFUSED_TEXT } from '../../src/net/gsLootLane.js';
import { readGsClaim, GS_FOE_OWNER } from '../../src/net/gsWire.js';
import { ROOM_TAKEN_TEXT } from '../../src/systems/roomLoot.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { midScreenText } from '../../src/ui/midScreenText.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { skip, PARITY, seatAt, roomFoes } from './gsLootSeats.mjs';

/** The page of a player in a dungeon the game server judges: the room's loot over the dungeon's piles, on a socket
 *  whose frames go to `up`. */
function page(key, piles, up) {
  const host = {
    _deepCleared: new Set(), _deepFoeCleared: new Set(), _sharedFoe: () => false, _wildDungeon: false, _wildRing: null, eliteLootOpts: () => ({}), fightN: () => 1,
    foes: [], lootKeyOf: (k) => k, lootableBody: () => false, respawnDue: () => false, rollPileItems: () => [], roomLootKey: (k) => k, searchHeard: () => {},
    searchables: [], settleLootFlat: () => {}, dfLocation: { mapTableData: { dungeonType: 0 } },
    opts: { selfId: () => 'b0b0-0002', onActions: () => {}, onLootClaimed: () => {}, partyLevels: () => [], roomHost: () => null },
    lootPiles: Array.from({ length: piles }, () => ({ items: [], pos: [0, 0, 0] })), _lootUnreadable: new Set(), _lootSeen: new Set(), _lootAt: new Map(), _lootOpenKey: null,
    _lootTooBig: new Set(), _authority: false, _foesFrom: GS_FOE_OWNER, _locationKey: key, _layoutFoes: 0, _sharedById: new Map(), _sharedStamp: 'stb',
    _roomClaimN: 0, _roomMintHold: 0, _roomNowMs: 0, _retyping: new Set(), lootKey: 'N', onlineRoom: () => true, _wallNow: () => 1_000_000,
    searchRoom: { ours: () => true, fields: () => ({}), whose: () => null },
  };
  const m = createRoomLoot(host);
  const modes = { applyDungeonActions: (from, data) => (data.l.forEach((w) => m.landRoomWord(w.k, w, from)), true) };
  const gs = createGsLootHost(modes, { send: (frame) => (up(JSON.parse(JSON.stringify(frame))), true), log: () => {} });
  gs.welcome(key, true);
  return { host, m, gs };
}

test('loot played through: a pile taken from the floor before it lands in the pack; from behind a wall the pack and the pile are as they were and the player reads why', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const collider = foes.level.collider;
  const seat = seatAt([0, 0, 0]);
  foes.loot.players = new Map([[seat.account, seat]]);
  // the server's half of the socket: a claim frame up, the tick's frames down
  let p = null;
  const tick = () => {
    seat.sent.length = 0;
    foes.loot.flush(foes.loot.players);
    for (const frame of seat.sent.splice(0)) assert.equal(p.gs.apply(frame), true, 'the page takes the server\'s frame');
  };
  const piles = [...foes.loot.boxes.values()].filter((box) => box.holder.pile);
  p = page(foes.key, piles.length, (frame) => foes.loot.claim(seat, readGsClaim(frame)));
  try {
    foes.loot.welcome(seat);
    for (let n = 0; n < 8; n++) tick();
    // a pile with a piece that is not coin, a floor spot whose eyes see it and one behind a wall
    const spotsOf = (box) => {
      const at = box.holder.pos;
      const out = { seen: null, walled: null };
      for (let dz = -3; dz <= 3; dz += 0.5) {
        for (let dx = -3; dx <= 3; dx += 0.5) {
          const far = Math.hypot(dx, dz);
          const feet = far >= 1.5 && far <= 3 ? floorLanding(collider, [at[0] + dx, at[1] + 1.8, at[2] + dz]) : null;
          if (!feet || Math.abs(feet[1] - at[1]) > 1.5) continue;
          seat.shadow.motor.pos = feet;
          const why = foes.loot.refusal(seat, box);
          if (why === null) out.seen ??= feet;
          else if (why === 'wall') out.walled ??= feet;
        }
      }
      return out;
    };
    const pick = piles.map((box) => ({ box, i: Number(box.canon.slice(5)), ...spotsOf(box) })).find(({ i, seen, walled }) => seen && walled && p.host.lootPiles[i].items.some((it) => !isGoldPieces(it)));
    assert.ok(pick, 'a pile with a piece, a spot that sees it and a spot behind a wall (guard)');
    const pile = p.host.lootPiles[pick.i].items;
    const whole = pile.length;
    assert.deepEqual(pile.slice(0, foes.loot._base(pick.box).items.length).map((it) => it.name), foes.loot._base(pick.box).items.map((it) => it.name), 'the page shows the server\'s list');
    playerEntity.items = [];
    /** The inventory window's take of the pile's first piece that is not coin: out of the list, into the pack, then said. */
    const takeOne = () => {
      const at = pile.findIndex((it) => !isGoldPieces(it));
      const [piece] = pile.splice(at, 1);
      playerEntity.items.push(piece);
      p.m.roomSettle(pick.box.canon);
      p.m.roomSayNow(pick.box.canon);
      return piece;
    };
    // from behind the wall
    seat.shadow.motor.pos = pick.walled;
    midScreenText.text = '';
    const refused = takeOne();
    assert.equal(playerEntity.items.length, 0, 'the piece is out of the pack until the server answers');
    tick();
    assert.equal(playerEntity.items.length, 0, 'refused: nothing came to the pack');
    assert.equal(p.host.lootPiles[pick.i].items.length, whole, 'and the pile is whole again');
    assert.ok(p.host.lootPiles[pick.i].items.some((it) => it.name === refused.name), 'with the piece in it');
    assert.equal(midScreenText.text, GS_REFUSED_TEXT.get('wall'), 'the player reads the server\'s reason');
    assert.notEqual(midScreenText.text, ROOM_TAKEN_TEXT);
    // from the floor before it
    seat.shadow.motor.pos = pick.seen;
    midScreenText.text = '';
    const list = p.host.lootPiles[pick.i].items;
    const at = list.findIndex((it) => !isGoldPieces(it));
    const [piece] = list.splice(at, 1);
    playerEntity.items.push(piece);
    p.m.roomSettle(pick.box.canon);
    p.m.roomSayNow(pick.box.canon);
    tick();
    assert.deepEqual(playerEntity.items.map((it) => it.name), [piece.name], 'granted: the piece is in the pack');
    assert.match(String(playerEntity.items[0].uid ?? ''), /^[0-9a-f]{16}$/, 'under the id the server granted it by');
    assert.equal(p.host.lootPiles[pick.i].items.length, whole - 1, 'and out of the pile');
    assert.equal(midScreenText.text, '', 'with nothing said');
    assert.equal(pick.box.state.taken.size + pick.box.state.counts.size, 1, 'the server holds the take');
  } finally {
    p.gs.stop();
    stopGsLoot();
    playerEntity.items = [];
  }
});
