// The client's half of the server's dungeon foes (game-server/src/foes.js). A game server whose welcome says it runs
// the foes streams them as a room host streams its own, so this client stands every layout foe as a puppet. While it
// does, the dungeon takes no foes frame from the relay and never steps its own foes, and a blow on a layout foe goes
// to the game server, not to the relay's host. A foe's blow at this player is rolled there too: its `harm` frame lands
// here, and the dungeon rolls none of its own. A rest's ask goes up as a `rest` frame, and a blow on the encounter it
// stands goes to the server too. So do a shot (`shot`, gsShots.js) and a cast (`cast`, gsMagicHost.js): the server
// lands both, so the blow a shaft or a spell lands here is dropped. A companion's swing goes up as an `ally` frame,
// which the server rolls from the companion's species.
import { GS_FOE_OWNER, GS_HIT_KINDS, GS_HIT_DMG_MAX, readGsHarm, readGsBlow } from '../net/gsWire.js';
import { sendServedSwing, sendServedShot, landServedBlow, servedShaftHit } from './gsBlowHost.js';
import { setShaftMetDoor } from '../combat/arrowFlight.js';
import { ledHeld } from '../systems/ledDoor.js';
import { applyingOwnerTm } from '../net/ownerClock.js';
import { foeDamageScaled, tellPlayerStruck } from '../combat/formulas.js';
import { armourStopped } from '../combat/hitBeforeArmour.js';
import { healthArmourSaved } from '../combat/armourSaved.js';
import { lootBlocked } from '../systems/loot/lootPowers.js';
import { servedPlayerBlow } from '../systems/sigil/sigilSetPowers.js';
import { noteSkillChallenge } from '../systems/skillSoftcap.js';
import { showArmourStopped, showDodgingWord } from '../ui/hitNumbers.js';
import { setShotDoor, gsShotOf, carriedShaft } from './gsShots.js';
import { gsLootLane } from '../net/gsLootLane.js';
import { adoptGsMarks } from './gsFoeMarks.js';
import { calmLine } from './gsCalm.js';
import { allyFrame } from './gsAllyFrame.js';
import { showGemHolds } from './gsGemHolds.js';
import { createGsRoomStand } from './gsRoomStand.js';
import { readGsCalm } from '../net/gsWire.js';
import { hudText } from '../systems/notify.js';
import { setPracticeServed } from '../systems/practiceDoor.js';
import { setDeedLayout } from '../systems/deedDoor.js';

/** The fates a page gives a foe it runs (systems/revenant/revenantFate.js): a foe in one takes no blow of this player's. */
const FATE_STATES = Object.freeze(['yielded', 'executing', 'sparing', 'leaving', 'roaring']);

/**
 * A layout foe the server's stream names is the server's: it wears no Unquiet mark of this page's own draw, so it
 * makes no revenant here, and it is in no fate this page gave it while the page ran it, so its blows go up.
 */
export function serverOwnsFoe(foe) {
  if (!foe || foe._ownFrom != null || foe.companion != null) return;
  if (foe.entity?.unquiet) foe.entity.unquiet = false;
  for (const state of FATE_STATES) if (foe[state]) foe[state] = null;
}

/** A blow by this player's own hand on a foe the room shares: not an owned foe's, a ship's or a companion's. */
const ownBlow = (blow) =>
  !!blow && typeof blow === 'object' && Number.isInteger(blow.i) && blow.own !== 1 && blow.nv == null && blow.al == null && blow.fb == null && blow.cs == null;

/** A blow on a layout foe by its index. */
export const layoutBlow = (blow) => ownBlow(blow) && blow.i >= 0 && blow.xs !== 1;

/** A blow on a rest's encounter by the room's number for it, which counts from 1. */
export const encounterBlow = (blow) => ownBlow(blow) && blow.i >= 1 && blow.xs === 1;

/** A blow on a layout foe or a rest's encounter that the room names by its own number, not an owned foe's. */
const roomBlow = (blow) =>
  !!blow && typeof blow === 'object' && Number.isInteger(blow.i) && blow.own !== 1 && (blow.xs === 1 ? blow.i >= 1 : blow.i >= 0 && blow.xs == null);

/** A companion's blow on a foe the room shares, naming the companion by its number on this player's own lane. */
export const allyBlow = (blow) => roomBlow(blow) && blow.al === 1 && Number.isInteger(blow.ac);

/** A spell at a dead foe's body for its corpse prefab: the server runs none, so it has nothing to land on. */
export const corpseSpell = (blow) => roomBlow(blow) && blow.cs === 1;

/**
 * The server's `ally` frame for a companion's blow in a dungeon (gsAllyFrame.js), whose own frame is the room's. An
 * arrow goes up as a shaft, which the server judges by its flight and not by a swing's reach. Null when this client
 * stands no such companion.
 */
export function gsAllyOf(blow, companion) {
  if (!companion || companion.dead) return null;
  return allyFrame(companion, {
    foe: blow.i,
    encounter: blow.xs === 1,
    number: blow.ac,
    feet: companion.ai?.feet,
    part: blow.kind === 'arrow' ? { sh: 1 } : {},
  });
}

/** The server's `hit` frame for a client's blow, or null for a kind the server takes none of. */
export function gsHitOf(blow) {
  const kind = blow.kind ?? 'melee';
  if (!GS_HIT_KINDS.includes(kind)) return null;
  const encounter = blow.xs === 1 ? { xs: 1 } : {};
  if (kind === 'melee') return { t: 'hit', i: blow.i, kind, ...encounter };
  return { t: 'hit', i: blow.i, kind, dmg: Number.isFinite(blow.dmg) && blow.dmg > 0 ? Math.min(GS_HIT_DMG_MAX, blow.dmg) : 0, ...encounter };
}

/**
 * The server's roll of a foe's blow at this player, in the shape of the formula it stands in for. The player notes
 * the foe it traded the blow with, as the formula notes it, so Dodging past 100 weighs it. The dungeon hands it the
 * riders it hands the formula, and it sets off the ones the server's roll set off: each monster hit's, then the
 * blade's dose. The damage the server landed, already weighed there, takes this client's scale of the foe where the
 * formula takes it, and the blow is told to what listens for a foe's blow, as the formula's tail tells it.
 * @param {import('../net/gsWire.js').GsHarm} harm
 */
export const servedRoll = (harm) => ({
  calculateAttackDamage(attacker, target, { onMonsterHit = null, onInflictPoison = null } = {}) {
    if (target?.isPlayer && !target.peer) noteSkillChallenge(target, attacker);
    for (const hit of harm.mh) onMonsterHit?.(attacker, target, hit);
    if (harm.pt != null) onInflictPoison?.(attacker, target, harm.pt);
    const damage = foeDamageScaled(attacker, harm.dmg);
    tellPlayerStruck(attacker, target, damage, harm.bp);
    // the word the server's roll gave this player's Dodging, and what this player's armour stopped, said as this page's
    // own roll would say them
    showDodgingWord(harm.dodging ?? null);
    showArmourStopped(healthArmourSaved(target, damage, armourStopped(damage, harm.armourTimes ?? 1)));
    if (harm.blocked) lootBlocked(target);
    // the server pays back what answers a blow it rolled, from the same powers
    servedPlayerBlow(attacker);
    return damage;
  },
});

/**
 * `session` is the online session, read each call; `modes` the world's mode machine, whose dungeon
 * authority and foes door are wrapped here. `send` puts a frame on the game server's socket and
 * answers whether it went.
 * @param {() => any} session @param {any} modes
 * @param {{ send: (frame: object) => boolean, log?: (line: string) => void }} io
 */
export function createGsFoesHost(session, modes, { send, log = console.info }) {
  let live = false;
  let shots = 0;
  /** The layout's count as the server's last full frame said it: a record under it names a layout foe. */
  let layout = 0;
  const routed = new WeakSet();
  const roomStand = createGsRoomStand();
  const inDungeon = () => modes?.mode === 'dungeon';
  setShotDoor((shaft, drawMs, offHand) => live && inDungeon() && (carriedShaft(shaft) || sendServedShot(shaft, gsShotOf(shaft, drawMs, ++shots, offHand), send)));
  // In a cell and a building the page flies its own shaft, since only the page has the ground it stops on. Where
  // the shaft meets a foe the server holds, the server is told which and rolls the blow: each shaft of a Volley too.
  setShaftMetDoor((shaft, foe, o) => {
    const led = live && (modes?.mode === 'interior' || modes?.mode === 'exterior');
    if (!led || !ledHeld(foe) || !Number.isInteger(foe._gs)) return null;
    const frame = gsShotOf(shaft, o.playerWeapon?.lastDrawMs ?? 0, ++shots, !!o.playerWeapon?.isOffHandItem?.(shaft.weapon), foe._gs);
    return sendServedShot(shaft, frame, send) ? servedShaftHit(shaft, foe, o) : null;
  });
  // the server counts the motion and Stealth of a room it runs, so the page counts none of them there; a Stealth
  // check by a foe the page runs, as a quest's, goes up for the server to count
  setPracticeServed(() => live && inDungeon(), () => send({ t: 'sneak' }));
  // a pocket picked off a layout foe the server runs is the server's to roll, by the foe's place (deedDoor.js)
  setDeedLayout((foe) => {
    const all = modes?.dungeonCtx?.foes;
    if (!live || !inDungeon() || !Array.isArray(all) || foe?._ownFrom != null || foe?.companion != null) return null;
    if (Number.isInteger(foe?._surI)) return foe._surI;
    const i = all.indexOf(foe);
    return i >= 0 && i < Math.min(layout, modes.dungeonCtx?._layoutFoes ?? layout) ? i : null;
  });

  if (typeof modes?.setDungeonAuthority === 'function') {
    const own = modes.setDungeonAuthority.bind(modes);
    modes.setDungeonAuthority = (on) => own(live ? false : on);
  }
  if (typeof modes?.applyDungeonFoes === 'function') {
    const own = modes.applyDungeonFoes.bind(modes);
    modes.applyDungeonFoes = (id, data) => (live && id !== GS_FOE_OWNER ? false : own(id, data));
  }

  /**
   * A blow the session would send the relay's host goes to the game server while it runs the foes, and so does a
   * rest's ask: an act frame that carries `rs` carries nothing else, so it goes up whole as a `rest` frame. It is
   * true when the socket took it, and the rest then breaks once, as it does for an ask the relay took. An arrow's
   * blow is taken and dropped: its `shot` went up when it was loosed. A companion's blow goes up as an `ally` frame,
   * and one from a companion this client no longer stands is dropped. A corpse spell is dropped.
   */
  const companionOf = (number) =>
    modes?.dungeonCtx?.foes?.find((foe) => foe?._ownSeq === number && foe.companion != null && foe._ownFrom == null) ?? null;
  const route = (relay) => {
    if (!relay || routed.has(relay) || typeof relay.sendHit !== 'function') return;
    routed.add(relay);
    const own = relay.sendHit.bind(relay);
    relay.sendHit = (data) => {
      if (!live || !inDungeon()) return own(data);
      if (allyBlow(data)) {
        const frame = gsAllyOf(data, companionOf(data.ac));
        return frame ? send(frame) : true;
      }
      if (corpseSpell(data)) return true;
      if (!(layoutBlow(data) || encounterBlow(data))) return own(data);
      if (data.kind === 'arrow' || data.kind === 'spell') return true;
      const hit = gsHitOf(data);
      return hit ? sendServedSwing(hit, send) : false;
    };
    if (typeof relay.sendAct !== 'function') return;
    const ownAct = relay.sendAct.bind(relay);
    relay.sendAct = (data) => (live && inDungeon() && data?.rs != null ? send({ t: 'rest', rs: data.rs }) : ownAct(data));
  };

  return {
    route,
    /** The welcome's word: the server runs this room's foes, or it does not. */
    welcome(on) {
      live = on === true;
      if (live) {
        modes?.setDungeonAuthority?.(false);
        log('[gs] the server runs this dungeon\'s foes');
      }
    },
    /** One `foes` frame from the server, stood as a room host's stream is, the room's marks taken first: the bodies
     *  whose marks changed have their loot rolled again. */
    apply(data) {
      if (!live || !inDungeon() || !data || typeof data !== 'object') return false;
      if (Number.isInteger(data.lc)) layout = data.lc;
      // Under the server's count and this page's own run: past its run the page's slot is a quest's foe or a summon.
      const run = Math.min(layout, modes.dungeonCtx?._layoutFoes ?? layout);
      for (const r of Array.isArray(data.f) ? data.f : []) if (r?.i < run) serverOwnsFoe(modes.dungeonCtx?.foes?.[r.i]);
      const land = (record) => modes.applyDungeonFoes(GS_FOE_OWNER, { k: data.k, f: [record] });
      for (const i of adoptGsMarks(modes.dungeonCtx, data, land)) gsLootLane(data.k)?.fresh.add(`corpse:${i}`);
      const landed = applyingOwnerTm(data, () => !!modes.applyDungeonFoes(GS_FOE_OWNER, data));
      if (landed) {
        roomStand.hear(modes.dungeonCtx, data);
        showGemHolds(modes.dungeonCtx, data);
      }
      return landed;
    },
    /** One `calm` frame: this player's language check talked a server foe down, so the HUD says so. */
    calm(frame) {
      const calm = readGsCalm(frame);
      if (!live || !inDungeon() || !calm) return false;
      return hudText(calmLine(calm.m, calm.s)) === true;
    },
    /**
     * One `harm` frame: a foe's blow or shaft at this player, rolled on the server, landed once in the dungeon. A
     * spell's harm lands by `landing(harm)` (gsMagicHost.js), and one this client cannot land is dropped.
     */
    harm(frame, landing = null) {
      const harm = readGsHarm(frame);
      if (!live || !inDungeon() || !harm) return false;
      if (harm.sp == null && harm.bk == null) return modes.dungeonCtx?.servedFoeBlow?.(harm) === true;
      const land = landing?.(harm);
      return !!land && modes.dungeonCtx?.servedFoeBlow?.(harm, land) === true;
    },
    /** One `blow` frame: the server's verdict on a swing of this player's, played as its hit or its miss (gsBlowHost.js). */
    blow(frame) {
      const blow = readGsBlow(frame);
      return !!blow && live && inDungeon() && landServedBlow(blow, modes.dungeonCtx?.foes ?? [], undefined, modes.dungeonCtx?._layoutFoes);
    },
    /** The socket closed or left the room: the dungeon steps its own foes again from where they stand. */
    stop() {
      live = false;
    },
    get live() {
      return live;
    },
  };
}
