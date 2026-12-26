// ═══════════════════════════════════════════════════════════════════
// HN1: DAMAGE NUMBERS (Mac: a new feature that folds into the enhanced
// UI - damage numbers on attacking, colour-coded non-crit vs crit,
// missed text, etc.)
//
// THE NUMBERS ARE A READOUT OF THE FORMULA, NOT A SECOND OPINION. Every
// player attack that runs FormulaHelper's CalculateAttackDamage (melee,
// arrows, the whole ladder) reports its resolution through ONE seam,
// setPlayerAttackHook, and this module draws exactly what it was told:
//   hit           the damage, in the bone the HUD writes everything in
//   critical      the same damage, gold and larger - Daggerfall's own
//                 "critical strike", which is the skill's roll landing
//                 on the chance to hit (classic parity: it never
//                 multiplied damage, and these numbers do not pretend)
//   backstab      gold, larger, tagged - a hit on a foe's back, with its bonus
//   miss          "Miss", dim - the hit roll failed
//   ineffective   "Ineffective", dim - the material could not bite
//   0             a hit that armour and the floor took to nothing
//
// ENHANCED ONLY. The hook is registered by the enhanced HUD's mount and
// never by the classic skin, and the node lives in the enhanced overlay
// layer. The numbers rise from just above the reticle - the point the
// player is looking at is the point they struck - with a little
// sideways scatter so a flurry does not stack into one glyph.
//
// ONE NODE PER NUMBER, REMOVED WHEN ITS ANIMATION ENDS. A pool would be
// an optimisation for a rate this feature never reaches; a leak would
// be a node per swing for the session, so the removal is the law and
// is pinned.
// ═══════════════════════════════════════════════════════════════════
import { setPlayerAttackHook, registerAttackResolutionListener } from '../combat/formulas.js';
import { dodgingWord, isFoeBlowAtPlayer } from '../combat/dodgeRoll.js';
import { armourStopped, beforeArmourTimes } from '../combat/hitBeforeArmour.js';
import { t } from '../systems/textManager.js';

const RISE_MS = 950;
let layer = null;
let seq = 0;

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
  const dmg = Math.max(0, Math.round(r.damage || 0));
  if (dmg === 0) return { kind: 'absorbed', text: '0', tag: null };
  if (r.backstab) return { kind: 'crit', text: String(dmg), tag: 'Backstab' };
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

/** The layer, created once, on the enhanced overlay plane. */
function ensureLayer() {
  if (layer && layer.isConnected) return layer;
  if (typeof document === 'undefined') return null;
  layer = document.getElementById('enhanced-hitnums');
  if (!layer) {
    layer = document.createElement('div');
    layer.id = 'enhanced-hitnums';
    layer.setAttribute('aria-hidden', 'true');
    document.body.append(layer);
  }
  return layer;
}

/** Show one number. `scatter01` is injectable so the spawn point is
 *  deterministic under test. */
export function showNumber(n, { scatter01 = Math.random } = {}) {
  const host = ensureLayer();
  if (!host || !n) return null;
  const node = document.createElement('span');
  node.className = `hitnum hitnum-${n.kind}`;
  node.textContent = n.text;
  if (n.tag) {
    const tag = document.createElement('small');
    tag.className = 'hitnum-tag';
    tag.textContent = n.tag;
    node.append(tag);
  }
  // scatter: up to 36px either side of the reticle, so a flurry fans out
  const dx = Math.round((scatter01() * 2 - 1) * 36);
  node.style.setProperty('--dx', `${dx}px`);
  node.style.setProperty('--rise', `${RISE_MS}ms`);
  node.dataset.seq = String(++seq);
  host.append(node);
  const gone = () => {
    if (node.isConnected) node.remove();
  };
  node.addEventListener('animationend', gone, { once: true });
  // a tab in the background does not run animations; the timer is the floor
  setTimeout(gone, RISE_MS + 250);
  return node;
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
    const tag = document.createElement('small');
    tag.className = 'hitnum-tag';
    tag.textContent = String(word);
    l.node.append(tag);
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
  const first = l.node.firstChild,
    text = String(Math.max(0, Math.round(n)));
  if (first && first.nodeType === 3)
    first.textContent = text; // the number's own text, its tags kept after it
  else if (!first) l.node.textContent = text;
  if (word) {
    const tag = document.createElement('small');
    tag.className = 'hitnum-tag';
    tag.textContent = String(word);
    l.node.append(tag);
  }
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
  return showNumber({ kind: 'hit', text: String(n), tag: word ? String(word) : null });
}

/** The words a player's Dodging earns on a foe's blow (combat/dodgeRoll.js dodgingWord), as the HUD says them. */
const DODGING_WORDS = Object.freeze({
  dodge: () => t('combat.dodge', 'Dodge'),
  graze: () => t('combat.graze', 'Graze'),
});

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

/** What my armour stopped of a blow on me, `points` of damage, under the reticle: nothing under a point or without the
 *  enhanced HUD. A blow the game server rolled says it from its frame, a breach's from its own landing. */
export function showArmourStopped(points, { now = Date.now() } = {}) {
  if (!registered || !(points >= 1)) return null;
  const joins = _armourShown?.node.isConnected && now - _armourShown.at <= ARMOUR_JOIN_MS ? _armourShown : null;
  const sum = Math.round(points) + (joins?.points ?? 0);
  const text = t('combat.armourStopped', 'Armor stopped {points}', { points: sum });
  if (joins) {
    joins.node.textContent = text;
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
  setPlayerAttackHook((r) => {
    const node = showNumber(numberFor(r));
    _lastHit = node && r?.hit && !r.ineffective ? { target: r.target ?? null, node, at: Date.now() } : null; // TELL9: the door's word joins it
  });
  registerAttackResolutionListener(FOE_BLOW_HEARD, (resolution) => {
    if (!isFoeBlowAtPlayer(resolution.attacker, resolution.target) || resolution.target.peer) return;
    showDodgingWord(dodgingWord(resolution, resolution.damage));
    showArmourStopped(armourStopped(resolution.damage, beforeArmourTimes(resolution)));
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
  if (layer) {
    layer.remove();
    layer = null;
  }
}
