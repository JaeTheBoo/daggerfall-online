// What the game server says of a held foe beside its health (scenes/gsLedHost.js): whose blow felled it, and how its
// traits stand. The server rolls every blow on a held foe, so the page's copy starts no wrath and spends no ward of
// its own for those blows: it shows the server's. A kill the server credits to this player on another page's foe is
// counted here, since that foe's own page counts none of it.
import { foeSlainByMe } from './foeKill.js';
import { corpseRises } from './corpseMarker.js';
import { playerWeaponKillReported } from '../systems/worldTick.js';
import { markBossWrath, bossClockS, bossWrathLine, bossWardBrokeLine } from '../systems/bossTraits.js';
import { foeTitle } from '../systems/foeTitle.js';
import { enemyDisplayName } from '../characters/enemy/enemyBasics.js';
import { hudText } from '../systems/notify.js';

/**
 * This player's blow felled `f`, a puppet of another page's foe that the server holds: the kill is told to what
 * listens for this player's kills, once a foe, or owed until a body that may get up burns (foeKill.js). Answers whether
 * it was counted now.
 * @param {any} f @param {any} player
 */
export function countServedKill(f, player) {
  if (!f?.entity || f._gsSlain) return false;
  f._gsSlain = true;
  playerWeaponKillReported(player, { mobileType: f.mobileType ?? null });
  foeSlainByMe(f, { kind: 'remote' }, corpseRises(f) && !f.corpseDestroyed);
  return true;
}

/**
 * The server's word of my own held foe's traits, from its record: a wrath it turned (`bw`) turns the copy, and its
 * ward's share (`bv`, in hundredths) is the copy's ward. Each change is said as the pool says its own.
 * @param {any} f @param {{ bw?: number, bv?: number }} r @param {(line: string) => unknown} [say]
 */
export function servedTraits(f, r, say = hudText) {
  const e = f?.entity;
  if (!e || !Array.isArray(e.bossTraits) || !e.bossTraits.length) return;
  const name = () => foeTitle(e, enemyDisplayName(f.mobileType)) ?? '';
  if (r.bw === 1 && markBossWrath(e)) say(bossWrathLine(name()));
  if (!Number.isFinite(r.bv) || !e.bossWard) return;
  const share = Math.max(0, Math.min(1, r.bv / 100));
  if (e.bossWard.f > 0 && share <= 0) say(bossWardBrokeLine(name()));
  if (share !== e.bossWard.f) Object.assign(e.bossWard, { f: share, at: bossClockS() });
}
