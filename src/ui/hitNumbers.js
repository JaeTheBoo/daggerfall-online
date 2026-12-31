// Combat numbers: what each blow did, said over the world. The enhanced HUD mounts them; the classic skin never does.
//
// The numbers are a readout of the combat formula, not a second opinion. Every player attack that runs
// CalculateAttackDamage reports its resolution through setPlayerAttackHook, and this module says exactly what it was
// told: the damage, whether it was a critical strike or a backstab, or why there was none. A critical is the skill's
// roll landing on the chance to hit; it never multiplied damage. Where a number stands and how it looks is
// combatNumbers/.
import { setPlayerAttackHook, registerAttackResolutionListener } from '../combat/formulas.js';
import { dodgingWord, isFoeBlowAtPlayer } from '../combat/dodgeRoll.js';
import { scaleBlowDamage } from '../combat/technique/techniqueBlow.js';
import { armourStopped, beforeArmourTimes } from '../combat/hitBeforeArmour.js';
import { healthArmourSaved } from '../combat/armourSaved.js';
import { t } from '../systems/textManager.js';
import { createNumberField } from './combatNumbers/numberField.js';

/** The numbers over the world, once the page has a layer for them. @type {ReturnType<typeof createNumberField> | null} */
let field = null;

/** What a resolution report becomes on screen. Pure; pinned. */
export function numberFor(r) {
  if (!r) return null;
  if (r.ineffective) return { kind: 'ineffective', text: 'Ineffective', tag: null };
  if (!r.hit) return { kind: 'miss', text: 'Miss', tag: null };
  // WB13d: a blow into the gate boss's ward lands nothing (the relay refuses it) - it says so, never a number. FIELD BUGS
  // 2026-10-18f TURNED-BLOW: in the Spire the ground can turn it too (a blow from traversal ground strikes nothing), and the
  // stand-in says which (scenes/eliteGates/egFight.js turnStandIn, `wardText` - "No footing")
  if (r.target?.warded) return { kind: 'warded', text: r.target.wardText || 'Warded', tag: null };
  // FIELD BUGS 2026-10-20f LANDED-WORD: a body whose room says what a blow LANDED (an Elite Breach's - scenes/eliteGates/egFight.js
  // `landsByWord`) shows no claim: its number is the room's word (`eland`), a moment later, as a duel's is the referee's. The
  // claim was the number - a Redoubt 16 lord "took a literal million" on the screen and 31k by the room's count
  if (r.target?.landsByWord) return null;
  const dmg = Math.max(0, scaleBlowDamage(Math.round(r.damage || 0), r.times ?? 1)); // a technique's share of the roll
  if (dmg === 0) return { kind: 'absorbed', text: '0', tag: null };
  if (r.backstab) return { kind: 'backstab', text: String(dmg), tag: 'Backstab' };
  if (r.critical) return { kind: 'crit', text: String(dmg), tag: null };
  return { kind: 'hit', text: String(dmg), tag: null };
}

/** PARTY-BUFFS (Tabitha: "I'd also like floating Heal numbers"): a heal I TOOK - my health between two frames the
 *  HUD drew, as "+N" in green on this same layer, a little under the reticle where the blows rise. Only a RISE, and
 *  only from a frame the HUD saw (`prev` null is the first frame back from a window - a night's rest, a level-up, a
 *  load or a death - so what those windows restored is never floated as a heal). Pure; pinned. */
export function healNumberFor(prev, now) {
  const a = Number(prev),
    b = Number(now);
  if (prev == null || !Number.isFinite(a) || !Number.isFinite(b)) return null;
  const n = Math.round(b - a);
  return n > 0 ? { kind: 'heal', text: `+${n}`, tag: null } : null;
}

/** The numbers' layer, created once, on the enhanced overlay plane. */
function numberField() {
  if (field?.host.isConnected) return field;
  if (typeof document === 'undefined') return null;
  let layer = document.getElementById('enhanced-hitnums');
  if (!layer) {
    layer = document.createElement('div');
    layer.id = 'enhanced-hitnums';
    layer.setAttribute('aria-hidden', 'true');
    document.body.append(layer);
  }
  field = createNumberField(layer);
  return field;
}

/** Show one number, unless the player has its kind turned off; answers its node. `scatter01` is injectable so where a
 *  lone number starts is the same every time under test. */
export function showNumber(number, options) {
  return number ? (numberField()?.show(number, options) ?? null) : null;
}

// ── TELL9: THE WORDS ON THE HIT (bible/12-Enhanced-AI/Feud-Arc.md 11.2) ──
/** What a telegraphed blow's fight adds to a number: my blow on a wind-up that broke into a STAGGER, one that HOLDS, one
 *  on an overreached foe it could not stagger (OPEN); a PERFECT dodge, a word alone; a revenant's WEAKNESS (RVN3's). */
export const HIT_TAGS = Object.freeze({
  stagger: 'Stagger',
  hold: 'Holds',
  open: 'Open',
  perfect: 'Perfect',
  weakness: 'Weakness',
});
/** A door's word joins the number my blow raised this long before it (the same frame: the formula reports, then the
 *  door decides). */
export const TAG_JOIN_MS = 250;
/** The number my last blow that HIT raised: `{ target, node, at }`. */
let _lastHit = null;

/** A word alone on the layer - `kind` its class (`word`, `perfect`): only while the enhanced HUD has mounted the numbers. */
export function showWord(text, kind = 'word') {
  if (!registered || !text) return null;
  return showNumber({ kind, text: String(text), tag: null });
}

/** A word on the number my blow on `target` just raised (a hit, inside TAG_JOIN_MS); none such - a spell's landing
 *  raises no number, another foe's is not this one's - and the word rises alone. Nothing without the enhanced HUD. */
export function tagHit(target, word, { now = Date.now() } = {}) {
  if (!word) return null; // unmounted: no number joined (`_lastHit` is the mounted hook's), and showWord draws none
  const l = _lastHit;
  if (l && target != null && l.target === target && now - l.at <= TAG_JOIN_MS && l.node?.isConnected) {
    field?.tag(l.node, String(word));
    return l.node;
  }
  return showWord(word);
}

/** AUDIT WORLD-EVENTS L2-13: my last hit's number on `target` told again (inside TAG_JOIN_MS) - a foe's trait resisted it
 *  after the formula reported (systems/bossTraits.js, its striker's door): the number that landed, and `word` on it.
 *  None such, and nothing (the numbers are the enhanced HUD's). */
export function retellHit(target, n, word, { now = Date.now() } = {}) {
  const l = _lastHit;
  if (!l || target == null || l.target !== target || now - l.at > TAG_JOIN_MS || !l.node?.isConnected) return null;
  field?.retell(l.node, String(Math.max(0, Math.round(n))));
  if (word) field?.tag(l.node, String(word));
  return l.node;
}

/** FIELD BUGS 2026-10-15e ROSE-SEEN: a FOLLOW-UP BLOW of mine (Open Hand's second, Many Endings' echo -
 *  systems/loot/lootPowers.js again) runs no formula, so the seam below never hears it and only the first blow rose: its own
 *  number, the power's name its tag. Only while the enhanced HUD has mounted the numbers. FIELD BUGS 2026-10-20f LANDED-WORD:
 *  on `target`, a body whose room says what a blow LANDED, none - its follow-up rides its blow's claim (playerDoor.js oweFoe),
 *  and the room's word for that blow is its number. */
export function showFollowUp(damage, word, target = null) {
  const n = Math.max(0, Math.round(damage || 0));
  if (!registered || !(n > 0) || target?.landsByWord) return null;
  return showNumber({ kind: 'bonus', text: String(n), tag: word ? String(word) : null });
}

/** The words a player's Dodging earns on a foe's blow (combat/dodgeRoll.js dodgingWord), as the HUD says them. */
const DODGING_WORDS = Object.freeze({
  dodge: () => t('combat.dodge', 'Dodge'),
  graze: () => t('combat.graze', 'Graze'),
});

/** What a word my Dodging earned (`dodge`, `graze`) says in the player's language. @param {'dodge' | 'graze'} word */
export const dodgingWordText = (word) => DODGING_WORDS[word]();

/** The word my Dodging earned on a foe's blow at me (`dodge`, `graze`), alone under the reticle; nothing for null or
 *  without the enhanced HUD. A blow the game server rolled says it from its frame (scenes/gsFoesHost.js servedRoll). */
export function showDodgingWord(word) {
  const say = word ? DODGING_WORDS[word] : null;
  return say ? showWord(say(), word) : null;
}

/** Blows on me that land this close together say what my armour stopped as one sum, or a crowd's would cover each other. */
export const ARMOUR_JOIN_MS = 600;
/** What my armour stopped, as it last rose: its node, its sum and when it began. @type {{ node: any, points: number, at: number } | null} */
let _armourShown = null;

/** What my armour stopped of a blow on me, `points` of the health the blow could take (combat/armourSaved.js), under the
 *  reticle: nothing under a point or without the enhanced HUD. A blow the game server rolled says it from its frame, a
 *  world boss's from its own landing. */
export function showArmourStopped(points, { now = Date.now() } = {}) {
  if (!registered || !(points >= 1)) return null;
  const joins = _armourShown?.node.isConnected && now - _armourShown.at <= ARMOUR_JOIN_MS ? _armourShown : null;
  const sum = Math.round(points) + (joins?.points ?? 0);
  const text = t('combat.armourStopped', 'Armor stopped {points}', { points: sum });
  if (joins) {
    field?.retell(joins.node, text);
    joins.points = sum;
    return joins.node;
  }
  const node = showNumber({ kind: 'armour', text, tag: null });
  _armourShown = node ? { node, points: sum, at: now } : null;
  return node;
}

/** The name the numbers hear every blow's resolution under, for a foe's blow at me that my page rolled. */
const FOE_BLOW_HEARD = 'hitNumbers:foeBlow';

let registered = false;
/** Register with the formula seam - the enhanced HUD calls this once. */
export function mountHitNumbers() {
  if (registered) return;
  registered = true;
  numberField(); // up before the first blow, so the HUD's scale reaches it as it reaches the HUD
  setPlayerAttackHook((r) => {
    const node = showNumber(numberFor(r));
    _lastHit = node && r?.hit && !r.ineffective ? { target: r.target ?? null, node, at: Date.now() } : null; // TELL9: the door's word joins it
  });
  registerAttackResolutionListener(FOE_BLOW_HEARD, (resolution) => {
    if (!isFoeBlowAtPlayer(resolution.attacker, resolution.target) || resolution.target.peer) return;
    showDodgingWord(dodgingWord(resolution, resolution.damage));
    const stopped = armourStopped(resolution.damage, beforeArmourTimes(resolution));
    showArmourStopped(healthArmourSaved(resolution.target, resolution.damage, stopped));
  });
}
/** For tests and the classic skin's guarantee: nothing registered. */
export function unmountHitNumbers() {
  if (!registered) return;
  registered = false;
  _lastHit = null;
  setPlayerAttackHook(null);
  registerAttackResolutionListener(FOE_BLOW_HEARD, null);
  _armourShown = null;
  field?.host.remove();
  field = null;
}
