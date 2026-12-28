// @ts-check
// A Delve's pieces' blows through the game server (bossDoor.js, src/net/bossBlowLaw.js), as Dagon's Breach's crystals'
// are (gateBlows.js). Under BOSS_BLOWS `server` a blow on a Wellsprings source or a seal is rolled there on the
// striker's own record, against the crystal stand-in its page rolls on, then folded through the site's law as the
// page's number was (the hand, the purse). Under `log` the page's number lands, the server's rolled beside it.
import { createBossDoor, bossModeOf } from './bossDoor.js';
import { bodyShareOf, strikerRenown } from '../../src/net/bossBlowLaw.js';
import { blowTermsOf, logged } from './gateBlows.js';
import { delvePieceReaches, foldDelveHit } from '../../src/net/delve/delveLaw.js';
import { DELVE_PIECES_MAX } from '../../src/net/wire.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';

/** The room's door, one a dungeon room (`key`, its name). @param {any} room @param {string} key */
export function delveDoorOf(room, key) {
  const name = `dv:${key}`;
  if (room._dvDoor?.f !== name) room._dvDoor = createBossDoor({ env: room.env, room, f: name });
  return room._dvDoor;
}

/** A piece as the game server names it: its kind (0 a source, 1 a seal), one piece of the room's by its own number, so
 *  a lasting harm laid on one never ticks on another. @param {any} site @param {number} j */
export const delvePieceBody = (site, j) => ({ k: 'p', b: 'dv', m: site.kind === 'seals' ? 1 : 0, i: site.i * DELVE_PIECES_MAX + j });

/** Whether the game server rolls the blows on this room's pieces, for each site's word to say (`bb`). @param {any} room */
export const delveServed = (room) => bossModeOf(room) === 'server';

/**
 * A blow `x` on a piece of `site` under the room's mode: the events the site's law folded on the game server's roll, or
 * null to fold the page's number as before. Under `server` a blow the site would refuse is never asked (a round is: its
 * clock runs on the game server), and a blow with no character, a spell it does not name or no answer lands nothing.
 * @param {any} room @param {any} site @param {any} rec the site's record (`led` its ledger) @param {any} a the socket's
 *   attachment @param {string} acct @param {any} m the frame @param {{ party: boolean, inWard: boolean, pose: number[]|null, nowMs: number }} ctx
 */
export async function delveBlowAsked(room, site, rec, a, acct, m, ctx) {
  const mode = bossModeOf(room);
  if (mode === 'page') return null;
  const led = rec.led;
  const terms = blowTermsOf(m);
  const named = m.r !== HIT_KINDS.Spell || !!(terms.sp || terms.it || terms.rd);
  const reaches = !!led && delvePieceReaches(led, site, acct, m, ctx);
  const ok = named && typeof a.ci === 'string' && !!a.ci;
  const door = ok ? delveDoorOf(room, a.key) : null;
  const blow = { s: acct, ci: a.ci, ...strikerRenown(a.lv), r: m.r, t: delvePieceBody(site, m.j), at: ctx.nowMs, ...bodyShareOf(led?.hp?.[m.j], led?.hx), ...terms };
  if (mode === 'log') {
    if (door && reaches) void door.blow(blow).then((d) => logged(door, a.ci, m.d, d));
    return null;
  }
  // judged first: a blow the site refuses from where it stood is never rolled, so a cast lays nothing
  if (!door || (!reaches && !terms.rd)) return [];
  const d = await door.blow(blow);
  // the wait yields the room: another frame may have ended this attempt or begun another
  if (rec.led !== led || !(d > 0)) return [];
  return foldDelveHit(led, site, acct, { j: m.j, d, r: m.r, q: m.q }, { ...ctx, nowMs: Date.now() });
}
