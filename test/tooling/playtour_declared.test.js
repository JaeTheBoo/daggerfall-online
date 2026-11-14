// The play tour, a page's own number on a foe the server holds in a cell (game-server/src/ledFoes.js ledDeclared). The
// server rolls the seat's own shafts and spells itself, so under GS_DECLARED=refuse a number the page tells for one
// is refused; a number that names a reason the server cannot roll yet (a fall, a round) stands in both modes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { staged, skip, honest, heldFoe, NAMES } from '../../tools/lib/playTour.mjs';
import { GS_TOLD_WHY } from '../../src/net/gsWire.js';

const ORC = 7;

/** The page tells `dmg` on its held foe `h`, with `why` where it names one: the health the server's foe lost. */
async function tells(stage, bot, h, dmg, why = null) {
  const theirs = stage.serverFoe(CELL, `x${h.i}`);
  const was = theirs.entity.health;
  bot._say({ t: 'hit', i: h.i, xs: 1, kind: 'spell', dmg, ...(why ? { wy: GS_TOLD_WHY.indexOf(why) } : {}) }, stage.clock.now);
  await stage.tick(6);
  return was - theirs.entity.health;
}

for (const declared of ['log', 'refuse']) {
  test(`play tour: under GS_DECLARED=${declared} a page’s own spell number on a held orc ${declared === 'refuse' ? 'is refused' : 'stands, logged'}, and a fall’s stands`, { skip, timeout: 120_000 }, async (t) => {
    const stage = await staged(t, { declared });
    const mage = await stage.enter({ name: NAMES.mage, room: CELL, character: { kind: 'mage', health: 2000 }, home: CELL_HOME });
    const at = mage.at();
    const orc = await heldFoe(stage, mage, { m: ORC, at: [at[0] + 6, at[1], at[2]], leads: 'stay', asks: false });
    stage.serverFoe(CELL, `x${orc.i}`).entity.maxHealth = stage.serverFoe(CELL, `x${orc.i}`).entity.health = 10_000;
    await stage.tick(10);
    const own = await tells(stage, mage, orc, 25);
    const fall = await tells(stage, mage, orc, 7, 'world');
    t.diagnostic(`its own number took ${own}, a fall's ${fall}`);
    assert.equal(own, declared === 'refuse' ? 0 : 25);
    assert.equal(fall, 7);
    const said = stage.lines.map((l) => l.line).filter((l) => l.startsWith('declared: '));
    assert.deepEqual(said, [`declared: ${NAMES.mage} in ${CELL} told 25 on led foe ${orc.i} as its own spell: ${declared === 'refuse' ? 'refused' : 'stands'}`, `declared: ${NAMES.mage} in ${CELL} told 7 on led foe ${orc.i} as spell (world): stands`]);
    honest(t, stage, { allow: [/^declared: /, /refused \(in /, /damage on led foes as its page said/] });
  });
}
