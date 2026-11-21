// The player's damage door (src/characters/playerEntity.js hurtPlayer and its registries), driven with stub hooks a
// case's config sets: the veto, the staff's god and freeze, the evasions, the modifiers, the shield pool and its soaks,
// the duel's spare, a foe's blow at full health, the death saves, the guild's mercy and the trace.
import { rulessCases, mulberry32 } from './cases.mjs';

const P = await import('../../../src/characters/playerEntity.js');

const { add, write } = rulessCases();
const r = mulberry32(53);
const chance = (p) => r() < p;
const MODS = { halve: (_e, d) => d / 2, minus3: (_e, d) => d - 3, floor: (_e, d) => Math.floor(d), nan: () => NaN, wipe: () => -4 };
const MOD_NAMES = Object.keys(MODS);

let log = [];
P.registerPlayerDoorOpen('f', () => log.push('open'));
P.registerPlayerHurtListener('f', (_e, h) => log.push(['hurt', h]));
P.setDeathListener('f', () => log.push('death'));
P.setDeathPresenter(() => log.push('present'));

for (let i = 0; i < 240; i++) {
  const cfg = {
    veto: chance(0.08), god: chance(0.05), frozen: chance(0.06) ? 4_000_000_000 : chance(0.3) ? 1 : 0,
    foe: chance(0.6), evade: chance(0.15) ? (chance(0.5) ? 'first' : 'second') : null,
    mods: MOD_NAMES.filter(() => chance(0.3)).sort(() => r() - 0.5), saves: chance(0.3) ? (chance(0.5) ? 'first' : 'second') : null,
    soak: chance(0.3) ? [1, 0.5, 1.5, 2.25][Math.floor(r() * 4)] : null, mercy: chance(0.2),
    trace: chance(0.6),
  };
  P.registerPlayerDamageVeto(() => cfg.veto);
  P.setStaffPowers({ god: cfg.god });
  P.setStaffFrozen(cfg.frozen);
  P.setFoeBlowProbe(() => cfg.foe);
  P.registerPlayerBlowEvasion('first', () => cfg.evade === 'first');
  P.registerPlayerBlowEvasion('second', () => cfg.evade === 'second');
  // the registry is a Map: emptied, then filled in the case's order (a name set again keeps its place)
  for (const n of MOD_NAMES) P.registerPlayerDamageMod(n, null);
  for (const n of [...cfg.mods, ...cfg.mods]) P.registerPlayerDamageMod(n, MODS[n]);
  P.registerPlayerDeathSave('first', () => cfg.saves === 'first');
  P.registerPlayerDeathSave('second', () => cfg.saves === 'second');
  P.registerShieldSoakMod('soak', cfg.soak === null ? null : () => cfg.soak);
  P.setAvoidDeathHook(() => cfg.mercy);

  const maxHealth = 10 + Math.floor(r() * 60);
  const entity = {
    health: chance(0.5) ? maxHealth : Math.floor(r() * maxHealth) + (chance(0.1) ? 0.5 : 0), maxHealth,
    activeEffects: Array.from({ length: Math.floor(r() * 3) }, () => ({
      kind: chance(0.8) ? 'shield' : 'ward', ended: chance(0.15), shieldRemaining: Math.floor(r() * 30) - 3, roundsRemaining: 5,
    })),
  };
  const start = JSON.parse(JSON.stringify(entity));
  const ops = Array.from({ length: 1 + Math.floor(r() * 5) }, () => {
    const x = r();
    if (x < 0.05) return ['force'];
    if (x < 0.08) return ['heard'];
    if (x < 0.11) return ['present'];
    const dmg = chance(0.05) ? 0 : Math.floor(r() * 40) + (chance(0.2) ? 0.5 : 0);
    return ['hurt', dmg, chance(0.12), chance(0.12), chance(0.2)];
  });
  if (cfg.trace) P.openDoorTrace();
  const out = ops.map((op) => {
    log = [];
    let ret;
    if (op[0] === 'force') ret = P.forcePlayerDeath(entity);
    else if (op[0] === 'heard') ret = P.presentHeardDeath(entity);
    else if (op[0] === 'present') ret = P.presentPlayerDeath(entity);
    else {
      const [, dmg, bypassShield, duel, served] = op;
      const hurt = () => P.hurtPlayer(entity, dmg, { bypassShield, spare: duel ? () => log.push('spare') : null });
      ret = served ? P.withServedHurt(hurt) : hurt();
    }
    return [ret, log, JSON.parse(JSON.stringify(entity))];
  });
  add('door', [cfg, start, ops], [out, cfg.trace ? P.closeDoorTrace() : null]);
}
console.log(`dfo-ruless f_door: ${write('f_door.json')} cases`);
process.exit(0);
