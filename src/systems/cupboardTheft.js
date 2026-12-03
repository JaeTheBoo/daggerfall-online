// @ts-check
// A stranger's cupboard shut on pieces of theirs (theft.js privatePropertyTheft). Where the server judges the theft
// (stockTheft.js), it rolls whether the character was seen, and the effects follow its answer: the Thieves Guild's
// tally first, then the crime and the guards when seen. The Pickpocket an unseen theft earns is the server's to give.
// Elsewhere the window's host rolls and acts it out as it always did.
import { privatePropertyTheft } from './theft.js';
import { theftServed, askTheft } from './stockTheft.js';
import { tallyCrimeGuildRequirements } from './crimeGuilds.js';
import { setCrimeCommitted, CRIMES } from './court.js';

/**
 * The cupboard's theft as the host reads it (`args` as privatePropertyTheft takes them), or null when there is none
 * for the host to act out: no basket, or the server's to answer, and its effects then acted out here.
 * @param {any} player @param {{ spawnCityGuards?: (now: boolean) => void }} host
 * @param {{ basket: any[], pickpocketSkill?: number, shopQuality?: number }} args
 */
export function cupboardTheft(player, host, args) {
  if (!theftServed(args.basket)) return privatePropertyTheft(args);
  void askTheft([...args.basket], 'house').then((told) => {
    if (!told) return;
    tallyCrimeGuildRequirements(player, true, 1);
    if (!told.caught) return;
    setCrimeCommitted(player, CRIMES.Theft);
    host.spawnCityGuards?.(true);
  });
  return null;
}
