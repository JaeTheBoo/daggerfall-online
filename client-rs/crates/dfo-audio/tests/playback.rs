//! Playback with no sound card: the engine renders real DAGGER.SND clips and MIDI.BSA songs to samples, and the
//! music service's switch law (fade out, then in; the latest request wins; the song asked back turns round) holds.
use dfo_assets::snd::SndFile;
use dfo_audio::engine::{AudioEngine, Play3d, SoundBank};
use dfo_audio::mix::LIMIT_CEILING;
use dfo_audio::music::{MusicService, MUSIC_FADE_OUT_S};

const RATE: f64 = 22050.0;

fn arena2_file(name: &str) -> Option<Vec<u8>> {
    let dir = dfo_assets::arena2_path()?;
    let hit = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
    std::fs::read(hit.path()).ok()
}

fn engine() -> Option<AudioEngine> {
    let snd = arena2_file("DAGGER.SND")?;
    let bank = SoundBank::from_snd(&SndFile::new(&snd).unwrap());
    Some(AudioEngine::new(
        RATE,
        Some(bank),
        MusicService::new(RATE, arena2_file("MIDI.BSA")),
    ))
}

/// Render `seconds` and answer (left energy, right energy, peak).
fn run(e: &mut AudioEngine, seconds: f64) -> (f64, f64, f32) {
    let mut buf = vec![0f32; (seconds * RATE) as usize * 2];
    let (mut l, mut r, mut peak) = (0.0, 0.0, 0f32);
    for block in buf.chunks_mut(512) {
        e.render(block);
        for fr in block.chunks_exact(2) {
            assert!(fr[0].is_finite() && fr[1].is_finite());
            l += (fr[0] as f64).powi(2);
            r += (fr[1] as f64).powi(2);
            peak = peak.max(fr[0].abs()).max(fr[1].abs());
        }
    }
    (l, r, peak)
}

macro_rules! engine_or_skip {
    () => {
        match engine() {
            Some(e) => e,
            None => {
                eprintln!("skipped: no ARENA2");
                return;
            }
        }
    };
}

#[test]
fn a_song_sounds_under_the_ceiling_and_loops() {
    let mut e = engine_or_skip!();
    e.set_sound_volume(1.0);
    e.set_music_volume(1.0, false);
    assert!(e.music.play_song("DUNGEON.HMI"));
    let (l, r, peak) = run(&mut e, 3.0);
    assert!(l > 1.0 && r > 1.0, "silent: {l} {r}");
    assert!(peak as f64 <= LIMIT_CEILING + 1e-6, "{peak}");
    // a short song runs past its end and its second of tail, and plays again
    assert!(e.music.play_song("FOLK1.HMI") && e.music.playing());
    let len = e.music.player.song().unwrap().duration_seconds();
    run(&mut e, MUSIC_FADE_OUT_S + 0.1);
    assert_eq!(e.music.player.song().unwrap().name, "FOLK1.HMI");
    run(&mut e, len + 1.5);
    let (l, ..) = run(&mut e, 1.0);
    assert!(e.music.playing() && l > 0.1, "{l}");
    // muted, the song goes on in silence
    e.set_music_volume(1.0, true);
    run(&mut e, 0.1);
    assert_eq!(run(&mut e, 0.5).0, 0.0);
    assert!(e.music.playing());
}

#[test]
fn a_switch_fades_out_then_in_and_the_latest_request_wins() {
    let mut e = engine_or_skip!();
    let m = &mut e.music;
    assert!(!m.play_song("NO SUCH.HMI"));
    assert!(m.play_song("DUNGEON.HMI"));
    run(&mut e, 0.5);
    assert!(e.music.play_song("FOLK1.HMI"));
    assert!(e.music.play_song("FOLK2.HMI"));
    assert_eq!(e.music.current(), Some("FOLK2.HMI"));
    run(&mut e, 0.5);
    assert_eq!(
        e.music.player.song().unwrap().name,
        "DUNGEON.HMI",
        "the old song sounds through its fade"
    );
    run(&mut e, 1.1);
    assert_eq!(e.music.player.song().unwrap().name, "FOLK2.HMI");
    // asked back mid-fade, the fading song turns round and no switch follows
    run(&mut e, 0.5);
    e.music.play_song("DUNGEON.HMI");
    run(&mut e, 0.5);
    e.music.play_song("FOLK2.HMI");
    run(&mut e, 2.0);
    assert_eq!(e.music.player.song().unwrap().name, "FOLK2.HMI");
    // a fade to silence ends the song and claims none
    e.music.fade_out(0.5);
    assert_eq!(e.music.current(), None);
    assert!(e.music.playing());
    run(&mut e, 0.6);
    assert!(!e.music.playing());
}

#[test]
fn effects_sit_where_they_are_and_the_voice_cap_holds() {
    let mut e = engine_or_skip!();
    e.set_sound_volume(1.0);
    e.set_listener([0.0; 3], [0.0, 0.0, 1.0]);
    let clip = (0..e.bank.as_ref().unwrap().clip_count())
        .find(|&i| {
            e.bank
                .as_ref()
                .unwrap()
                .clip(i)
                .is_some_and(|c| (11025..22050).contains(&c.len()))
        })
        .unwrap();
    // facing north, east is the right hand
    assert!(e
        .play_3d(clip, [4.0, 0.0, 0.0], 1.0, Play3d::default())
        .is_some());
    let (l, r, _) = run(&mut e, 0.3);
    assert!(r > 10.0 * l, "{l} {r}");
    run(&mut e, 5.0);
    // a flat shot is the same in both ears
    assert!(e.play_one_shot(clip, 1.0, 1.0).is_some());
    let (l, r, _) = run(&mut e, 0.3);
    assert!(l > 0.0 && (l - r).abs() < 1e-9 * l);
    run(&mut e, 5.0);
    // thirty-two near shots fill the voices; a farther (quieter) one is refused, a flat one always plays
    for _ in 0..32 {
        assert!(e
            .play_3d(clip, [1.0, 0.0, 0.0], 1.0, Play3d::default())
            .is_some());
    }
    assert!(e
        .play_3d(clip, [50.0, 0.0, 0.0], 1.0, Play3d::default())
        .is_none());
    assert!(e.play_one_shot(clip, 0.1, 1.0).is_some());
    // inside a scope at 0, a shot makes no sound
    run(&mut e, 6.0);
    e.scaled(0.0, |e| e.play_one_shot(clip, 1.0, 1.0));
    assert_eq!(run(&mut e, 0.3).0, 0.0);
}
