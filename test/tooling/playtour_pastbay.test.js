// The play tour, a building past the Bay (game-server/src/interiors.js openBuilding), on a real game server in this
// process (tools/lib/playStage.mjs). A town past the Bay has no MAPS.BSA row to lay its blocks out from, so the
// server holds its buildings as it holds an open cell: no walls, the body where its page says at the open world's
// pace, and every foe one its page asked for, held by the server. A fighter there fights a held foe and takes every
// piece of its body, rolled by the server, where it once found every body empty.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, heldFoe, untilFell, lootsHeld, claimLine, NAMES } from '../../tools/lib/playTour.mjs';
import { isMadePlaceId } from '../../src/world/placeIds.js';

const ORC = 7;
/** A shop of a town the port made past the Bay: its map id past the Bay's pixels, block 1,1, record 0. */
const PAST_BAY_SHOP = 'interior:m600001.65792';

test('play tour: a fighter in a building past the Bay fights a held foe and takes every piece of its body, rolled by the server', { skip, timeout: 240_000 }, async (t) => {
  assert.ok(isMadePlaceId(600001), 'the town is one the port made past the Bay');
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: NAMES.fighter, room: PAST_BAY_SHOP, character: { kind: 'fighter' } });
  assert.deepEqual([bot.served, bot.counted, bot.enforce], [true, true, true], `the building is served\n${story(stage, bot)}`);
  assert.equal(stage.room(PAST_BAY_SHOP).level.field, true, 'the server holds it as a room with no walls');
  await stage.tick(10);
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 2.5, here[1], here[2]] });
  const did = {};
  bot.brain = PLAYS.fighter(() => orc.key, did, { ward: false });
  assert.ok(await untilFell(stage, orc), `the orc fell to the fighter: ${JSON.stringify(did)}\n${story(stage, bot)}`);
  bot.brain = null;
  bot.goal = null;
  assert.ok(orc.pieces > 0, `its body holds what the server rolled (${orc.pieces} pieces)`);
  const claims = await lootsHeld(stage, bot, orc);
  assert.ok(claims, 'the bot stood by the body');
  assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece was granted\n${story(stage, bot)}`);
  assert.ok(stage.grants.length > 0, 'and the server granted them');
  assert.ok(bot.letGo(orc, stage.clock.now));
  await stage.tick(10);
  honest(t, stage);
});
