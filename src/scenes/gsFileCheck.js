// The page's half of the game files' check (game-server/src/levels.js fileMarksOf). The game server builds a
// dungeon's walls, foes and loot from its own copy of the game's files, and a page builds what it shows from its
// player's. Where the two copies differ, what the page shows is not what the server judges. The server's `files`
// frame marks its copy of each file that decides a dungeon; this page marks its own, says in its log which differ,
// and tells the server, whose log then names the seat. Nothing is refused: the check finds, and does not decide.
import { readGsFiles } from '../net/gsWire.js';
import { getBytes, heldBytes, forgetBytes } from './dataSource.js';

/** This page's own mark of each file, read once a session: the bytes do not change under a page. */
const own = new Map();

/** The mark of `bytes`: the first sixteen hex digits of their SHA-256, as the server marks its copy. */
export async function fileMark(bytes, subtle = globalThis.crypto?.subtle) {
  const digest = new Uint8Array(await subtle.digest('SHA-256', bytes));
  let hex = '';
  for (let i = 0; i < 8; i++) hex += digest[i].toString(16).padStart(2, '0');
  return hex;
}

/** The mark of this page's copy of `name`. A file read only for this is let go again, so the check keeps none. */
async function markOfOwn(name) {
  const held = heldBytes(name);
  const mark = await fileMark(held ?? (await getBytes(name)));
  if (!held) forgetBytes(name);
  return mark;
}

/**
 * `send` puts a frame on the game server's socket; `read` answers this page's mark of a file by its name.
 * @param {{ send: (frame: object) => boolean, log?: (line: string) => void, read?: (name: string) => Promise<string> }} io
 */
export function createGsFileCheck({ send, log = console.info, read = markOfOwn }) {
  let told = '';
  return {
    /**
     * One `files` frame: each file's mark beside this page's own. The files that differ are logged once a set and
     * told to the server in a `gfx` frame. A file this page cannot read is not counted. Answers the names that differ.
     */
    async check(frame) {
      const marks = readGsFiles(frame);
      if (!marks) return [];
      const differ = [];
      for (const [name, mark] of marks) {
        if (!own.has(name)) own.set(name, Promise.resolve().then(() => read(name)).catch(() => null));
        const mine = await own.get(name);
        if (mine && mine !== mark) differ.push(name);
      }
      if (!differ.length) return differ;
      if (differ.join(',') !== told) log(`[gs] this page's game files are not the server's (${differ.join(', ')}): what this dungeon shows may not be what the server judges`);
      told = differ.join(',');
      send({ t: 'gfx', f: differ });
      return differ;
    },
  };
}

/** Tests: no mark is kept. */
export function _resetFileMarks() {
  own.clear();
}
