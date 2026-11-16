// @ts-check
// The game server's door for a page's build (src/net/pageBuild.js): a hello from a page of another build than the
// one this server was deployed with is refused before its token is read. Each tag refused is logged once, so a
// page that knocks again every few seconds until it reloads fills no log.
import { samePageBuild, buildTagOk } from '../../src/net/pageBuild.js';
import { tell } from './measure.js';

/** The most tags the log remembers having named. */
export const PAGE_TAGS_TOLD_MAX = 64;

/**
 * The door: answers whether a hello may go on. `build` is the server's, null for none.
 * @param {string | null} build @param {(line: string) => void} log
 */
export function pageGate(build, log) {
  const told = new Set();
  return (/** @type {{ bt?: unknown }} */ hello) => {
    if (samePageBuild(build, hello?.bt)) return true;
    // counted with no room, so every old page that knocks after a deploy is one event with its count
    tell('cheat', 'page-build');
    const tag = buildTagOk(hello?.bt) ? String(hello.bt) : 'none';
    if (!told.has(tag) && told.size < PAGE_TAGS_TOLD_MAX) {
      told.add(tag);
      log(`page: a page of build ${tag} was refused: this server plays build ${build}`);
    }
    return false;
  };
}
