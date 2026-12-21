// A MusicService on fake players and a manual clock, for the tests that watch what it plays and how it fades.

/** A MusicService on fake players (SongPlayer's play/stop/playing/song contract, fades logged) and a manual clock. */
export async function fadingService() {
  const { MusicService } = await import('../src/systems/music.js');
  const log = [];
  const songs = ['DAY', 'NIGHT', 'RAIN', 'TAVERN'].map((name) => ({ name, events: [1] }));
  const player = (tag) => ({
    playing: false, song: null,
    play(song) { if (this.playing && this.song === song) return true; this.stop(); this.song = song; this.playing = true; log.push(`${tag} play ${song.name}`); return true; },
    stop() { if (this.song) log.push(`${tag} stop`); this.playing = false; this.song = null; },   // a stop that silences something
    fadeTo(level, s) { log.push(`${tag} fade ${level} ${s}`); },
  });
  const svc = new MusicService();
  svc._unsubscribe();
  svc.enabled = true;
  svc.archive = { getSongIndex: (n) => songs.findIndex((s) => s.name === n), getSong: (i) => songs[i] };
  svc.player = player('midi');
  const timers = [];
  svc._later = (fn, ms) => timers.push({ fn, ms, off: false });
  svc._cancelLater = (id) => { timers[id - 1].off = true; };
  const flush = () => { for (const t of timers.splice(0)) if (!t.off) t.fn(); };
  /** The service's player of song files (a pack's or the player's own): a play logs the decoded buffer's name. */
  const filePlayer = () => Object.assign(player('pack'), {
    play(buffer) { this.stop(); this.song = buffer; this.playing = true; log.push(`pack play ${buffer.name}`); return true; },
  });
  return { svc, log, timers, flush, player, filePlayer };
}

