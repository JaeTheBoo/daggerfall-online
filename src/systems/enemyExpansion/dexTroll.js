// DEX5 (2026-10-20, bible/04-Characters/Enemy-Expansion.md section 11; Mac, 2026-10-19: "I want to implement this as our
// next mod 1:1") - THE TROLL THAT GETS BACK UP. Daggerfall Enemy Expansion ships a prefab for the Troll's corpse picture
// (`1618_20`, its components in vendor/daggerfall-enemy-expansion/Prefabs/), which DFU stands in the corpse's place
// (scenes/corpseMarker.js registerCorpsePrefab, the port's door for it). What the prefab is, read off its own scripts:
//   - NO LOOT (BestiaryTrollCorpseBillboard.PostParentedSetup, :252-292): the loot container's DaggerfallLoot and its
//     colliders destroyed - the body is never searched, and what it carried goes with it.
//   - AN ENTITY OF ITS OWN (BestiaryTrollCorpseEntity, :38-52): health 1 of 1, the troll's career, and nothing else a
//     DaggerfallEntity does not start with (every stat 50, level 0). Its behaviour is EntityType None (the prefab's own
//     DaggerfallEntityBehaviour, Prefabs/1618_20.components.json), so DFU's WeaponDamage passes it by - a blade or an
//     arrow harms nothing - and its EntityEffectManager takes a spell's bundle: only a missile reaches it, through the
//     prefab's trigger sphere (radius 1 - touch and an explosion's overlap ignore triggers). A bundle that brings its
//     health to 0 (SetHealth, :54-73) says the death ("%s just died.", DisableEnemyDeathAlert its gate), stands the ASH
//     (1618/21, its CENTRE 0.1 over the body's foot - CreateDaggerfallBillboardGameObject aligns nothing) and destroys
//     the body: the troll is gone for good.
//   - THE RISE (Update, :76-106): RespawnTime (10 s, the prefab's) counts down in game time, frozen while
//     Cheat.DisableTrollRespawn is on; at 0 a NEW troll of the dead one's kind stands where the body lay (CreateEnemy -
//     hostile, no quest's, no save's: its LoadID is 0), the body is destroyed and the HUD says "The {name} has recovered
//     from its injuries." (the mod's own English, a C# literal - here a port string)
//   - THE SAVE (BestiaryTrollCorpseSerializer, BestiarySaveInterface): every body still down, with its time left; a load
//     sets each again (one with no time left is skipped, :63-64 - DFU re-creates nothing for it).
// ONLINE (DEX5b): the foe's runner counts, rises and burns; a copy's missile sends its bundle to the runner (`send`), and
// the runner's record says the body is gone (`bg` - `gone(kind)`), so every machine loses it as the runner did.
// A LEAF over the door: the hosts' reach (`host` - runs, body, rise, vanish, toAsh, send, say, key; corpseMarker.js,
// scenes/corpsePrefabHost.js) does the standing. AUDIT DEX D8: the rise ASKS - the new troll stands, and only then does the
// body go and the HUD say so; while it is asked the body is gone to the world (DFU destroys it at once), and a stand
// refused leaves it lying, to try again after its time.

import { TROLL_CORPSE, TROLL_TRIGGER_RADIUS, trollCorpseEntity, spellOnBody, roundsOnBody } from './trollBody.js';
import { registerCorpsePrefab, sayEnemyDied } from '../../scenes/corpseMarker.js';
import { ledHeld } from '../ledDoor.js';
import { servedCasts } from '../servedCasts.js';
import { modSetting } from '../modSettings.js';
import { registerModSaveData } from '../modSaveData.js';
import { t, getLocalizedEnemyName } from '../textManager.js';
import { enemyDisplayName } from '../../characters/enemy/enemyBasics.js';

// A Troll that falls is not killed yet: its kill pays once the body burns, and never for a body that rose
// (scenes/foeKill.js). A body the game server holds is burnt by the server's roll: this page tells it the spell that met
// the body and holds the rise a moment for its word (`burnt`). The body's own numbers and rolls are trollBody.js's.

/** How long the rise waits for the game server's word on a spell that met the body, in seconds of the foes' clock. */
export const BURN_ANSWER_S = 2;
/** How often the line that tells how to end a Troll is said again, in milliseconds. */
export const BURN_HINT_EVERY_MS = 60_000;

/** Each body still down that a save keeps: `key` (the host's) -> its prefab. */
const _down = new Map();
/** The times a load handed back for bodies not stood yet (a quickload restores the mod's record before the foes). */
const _pending = new Map();
let _vendor = null;
/** When the player was last told how to end a Troll. */
let _hintedAt = -Infinity;

/** Tells the player how to end a Troll that fell, once a while. @param {(line: string) => void} say */
function hint(say) {
  const now = Date.now();
  if (now - _hintedAt < BURN_HINT_EVERY_MS) return;
  _hintedAt = now;
  say(t('dex.troll.burnIt', 'The Troll will rise again. Destroy its body with a ranged damage spell to kill it.'));
}

const cheat = () => _vendor != null && modSetting(_vendor, 'Cheat.DisableTrollRespawn') === true;

function makeTrollCorpse(f, host) {
  f.corpseDisabled = true; // PostParentedSetup: no loot - every host's loot readers refuse a disabled body
  let entity = null,
    ended = false,
    rising = false,
    metByMe = false, // the player's own spell met the body: the burn is theirs too
    answerDue = 0; // the seconds left for the server's word on a spell told to it
  const key = host.key(f);
  const c = {
    respawnBuffer: TROLL_CORPSE.respawnTime,
    get entity() {
      return entity;
    },
    /** The kind of the player's own blow whose kill waits on the body, for a save; null where none does. */
    get owed() {
      return f._killOwed?.mine?.kind ?? null;
    },
    /** Still down: its foe still dead and lying in a live host (OnDestroy - a host frees a body by other roads too). */
    get down() {
      return !ended && f.corpsePrefab === c && !!f.dead && !!f.corpse && host.alive();
    },
    /** Update: the countdown, where this machine runs the foe. */
    frame(dt) {
      if (ended || rising || !host.runs(f) || cheat()) return;
      c.respawnBuffer -= dt;
      answerDue = Math.max(0, answerDue - dt);
      if (c.respawnBuffer > 0 || answerDue > 0) return;
      rising = true;
      Promise.resolve(host.rise(f)).then((stood) => {
        rising = false;
        if (ended) return; // let go meanwhile (the host gone, a load)
        if (!stood) {
          c.respawnBuffer = TROLL_CORPSE.respawnTime;
          return;
        }
        end();
        host.say(
          t('dex.troll.recovered', 'The {name} has recovered from its injuries.', {
            name: getLocalizedEnemyName(f.mobileType, enemyDisplayName(f.mobileType)),
          }),
        );
      });
    },
    /** The trigger a missile meets: about the body's centre (its flat's, once it stands - its foot until then). */
    sphere() {
      if (ended || rising) return null;
      const b = host.body(f);
      if (!b?.pos) return null;
      return { center: [b.pos[0], b.pos[1] + (b.size?.h ?? 0) / 2, b.pos[2]], radius: TROLL_TRIGGER_RADIUS };
    },
    /** A missile's bundle, assigned to the body's entity (EntityEffectManager.AssignBundle - its saves against the troll's
     *  career, its first round now). */
    struck(spell, casterLevel, caster) {
      if (ended || rising) return null;
      if (caster) metByMe = true; // a copy's page hands no caster
      if (caster && ledHeld(f) && servedCasts()?.body?.(spell, f, caster.cast ?? null)) {
        answerDue = BURN_ANSWER_S;
        return null;
      }
      if (!host.runs(f)) {
        host.send(f, spell, casterLevel);
        return null;
      } // DEX5b: a copy's - the bundle goes to the body its runner holds
      entity ??= trollCorpseEntity(f.entity?.career);
      const r = spellOnBody(entity, spell, casterLevel, caster);
      if (entity.health <= 0) burn();
      return r;
    },
    /** The magic rounds the host's broker raised (OnNewMagicRound - every EntityEffectManager): a lasting effect's later
     *  rounds on the body. */
    rounds(from, to) {
      if (ended || rising || !entity || !host.runs(f)) return;
      roundsOnBody(entity, from, to);
      if (entity.health <= 0) burn();
    },
    /** The game server's word that a spell burnt the body it holds. */
    burnt() {
      if (host.runs(f)) burn();
      else c.gone(2);
    },
    /** DEX5b: the runner's record says the body is gone - a copy loses it as the runner did (1 risen, 2 burnt). */
    gone(kind) {
      if (ended) return;
      end();
      if (kind === 2) host.toAsh(f, TROLL_CORPSE.ash, metByMe);
      else host.vanish(f);
    },
    /** AUDIT DEX D2/D12: freed by another road (a load, the foe standing up again, its host gone) - no rise, no ash. */
    release() {
      end();
    },
  };
  function end() {
    ended = true;
    if (key != null && _down.get(key) === c) _down.delete(key);
    if (f.corpsePrefab === c) f.corpsePrefab = null;
  }
  function burn() {
    if (ended) return;
    end();
    sayEnemyDied(host.say, f.mobileType); // the corpse's entity knows its MobileID alone (GetLocalizedEnemyName(MobileID)) - no champion's name
    host.toAsh(f, TROLL_CORPSE.ash, metByMe);
  }
  if (key != null) {
    _down.set(key, c);
    if (_pending.has(key)) {
      const { respawnBuffer, owed } = _pending.get(key);
      c.respawnBuffer = respawnBuffer;
      if (owed) f._killOwed = { mine: { kind: owed }, at: Date.now() };
      _pending.delete(key);
    }
  }
  if (host.runs(f) && f._killOwed && !cheat()) hint(host.say);
  return c;
}

/** The mod's save record: every body down with its time left (BestiarySaveData_v1.ActiveCorpses, by the port's key). */
export function trollSaveData() {
  const activeCorpses = [];
  for (const [key, c] of _down) {
    if (c.down) activeCorpses.push({ key, respawnBuffer: c.respawnBuffer, ...(c.owed ? { owed: c.owed } : {}) });
    else _down.delete(key);
  }
  return { activeCorpses };
}
/** BestiarySaveInterface.RestoreSaveData: each body's time set again - now, where it lies already; when it is stood,
 *  where it does not yet. A body with no time left is skipped. */
export function restoreTrollSaveData(rec) {
  _pending.clear();
  for (const { key, respawnBuffer, owed } of Array.isArray(rec?.activeCorpses) ? rec.activeCorpses : []) {
    if (typeof key !== 'string' || !Number.isFinite(respawnBuffer) || respawnBuffer <= 0) continue;
    const c = _down.get(key);
    if (c?.down) c.respawnBuffer = respawnBuffer;
    else _pending.set(key, { respawnBuffer, owed: typeof owed === 'string' ? owed : null });
  }
}

let _installed = false;
/** While the mod is loaded, once: the prefab on the door and the record on DFU's mod save slot. */
export function installDexTroll(vendor) {
  if (_installed) return false;
  _installed = true;
  _vendor = vendor;
  registerCorpsePrefab(TROLL_CORPSE.archive, TROLL_CORPSE.record, makeTrollCorpse, () => !cheat());
  registerModSaveData(vendor, {
    newSaveData: () => ({ activeCorpses: [] }),
    getSaveData: trollSaveData,
    restoreSaveData: restoreTrollSaveData,
  });
  return true;
}
/** The test seam. */
export function _resetDexTroll() {
  _down.clear();
  _pending.clear();
  _vendor = null;
  _hintedAt = -Infinity;
  _installed = false;
}
