// @ts-check
// ═══════════════════════════════════════════════════════════════════
// THE VAULTS' FOES (systems/sea/seaVaults.js - a vault of the deep is the open zone's elite hall on the sea): a vault holds
// its ring's high tiers alone, every low tier of its template's tables swapped - a pure pick by the vault's id, the same
// on every client.
// ═══════════════════════════════════════════════════════════════════
import { WILD_RINGS } from './wildZone.js';
import { WATER_SPECIES } from '../../characters/dungeonEnemies.js'; // SLAUGHTER-BOX: RDBLayout's water species, one home
import { isClassEnemyId } from '../../characters/enemy/enemyBasics.js'; // DEX1: DFU's class test (DaggerfallEntity.IsClassEnemyId) - a mod's monster past 255 is no class

// ── THE HALLS' FOES (the owner: only high tier enemies, no rats, bats or other low tiers) ─────────────────────────────────
// A hall's layout draws its foes from its template's own tables (characters/dungeonEnemies.js), which are rats and bats as
// often as not. Every monster of the low tiers is swapped for one of its ring's high tier - a pure pick by the hall's id
// and the foe's index, so every client builds the same hall. A water marker keeps a water foe (the Dreugh, the Lamia). The
// human classes (Mage .. Knight, 128+) are kept: they are drawn at the player's own level, never a low tier.
/** The monsters a hall may hold, by ring (the deeper, the worse); `water` for a water marker. */
export const WILD_HALL_FOES = Object.freeze({
  1: Object.freeze([9, 14, 19, 22, 24, 35, 36, 37, 38]), // Werewolf, Wereboar, Mummy, Gargoyle, Orc Warlord, the four Atronachs
  2: Object.freeze([9, 14, 19, 22, 23, 24, 25, 26, 27, 28, 36]), // + Wraith, Frost/Fire Daedra, Daedroth, Vampire
  3: Object.freeze([22, 23, 25, 26, 27, 28, 29, 30, 32]), // + Daedra Seducer, Vampire Ancient, Lich
  4: Object.freeze([25, 26, 27, 29, 30, 31, 32, 33]), // the heart: Daedra Lord, Ancient Lich among the Daedra and the undying
  water: Object.freeze([41, 42]), // Dreugh, Lamia
});
const HIGH = new Set(Object.values(WILD_HALL_FOES).flat());
/** Is this monster one of the high tiers a hall keeps as it is? (A human class always.) */
export const wildHallKeeps = (mobileType) => isClassEnemyId(mobileType) || HIGH.has(mobileType);
const mix = (a, b) => {
  let h = (a ^ Math.imul(b + 0x7f4a7c15, 0x9e3779b1)) >>> 0;
  h = Math.imul(h ^ (h >>> 16), 0x85ebca6b) >>> 0;
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35) >>> 0;
  return (h ^ (h >>> 16)) >>> 0;
};
/**
 * A hall's foes with every low tier swapped for its ring's high tier: `enemies` the layout's records (each `{ mobileType }`),
 * `ring` the hall's tier, `seed` its id. Returns a new list (the records copied, a swapped one with `wildSwapped` set).
 */
export function wildHallFoes(enemies, ring, seed) {
  const pool = WILD_HALL_FOES[Math.max(1, Math.min(WILD_RINGS, ring | 0 || 1))];
  return (enemies ?? []).map((e, i) => {
    if (!e || wildHallKeeps(e.mobileType)) return e;
    const list = WATER_SPECIES.has(e.mobileType) ? WILD_HALL_FOES.water : pool;
    return { ...e, mobileType: list[mix(seed >>> 0, i) % list.length], gender: 'unspecified', wildSwapped: true };
  });
}
