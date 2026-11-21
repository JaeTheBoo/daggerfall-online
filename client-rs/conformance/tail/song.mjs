// songFiles.js: the defined names and each name's archive record, on every member and on hand-made odd names.
import { src } from './enc.mjs';

export async function run() {
  const m = await import(src('systems/song/songFiles.js'));
  const odd = ['', 'song_', 'Song_Tavern', 'song_TAVERN', 'gday___d', 'song_straße', 'song_ǆ', 'song_song_x', ' song_x', null];
  const names = [...m.SONG_FILES, ...odd];
  return {
    files: m.SONG_FILES,
    cases: names.map((n) => ({ name: n, defined: m.isSongFileDefined(n), record: m.songFileToRecordName(n) })),
  };
}
