//! Plays a VID offscreen on a 60 Hz clock, with its audio mixed as a host would, and writes a few frames as PNGs.
//!
//! `cargo run -p dfo-video --example vid_frames -- [NAME.VID] [OUT_DIR] [EVERY]` writes
//! `OUT_DIR/video-<NAME>-f<N>.png` for every EVERY-th frame shown (default ANIM0001.VID, the temp folder, 40). The
//! frames are game data: never write them inside the repo.
use dfo_video::{ClipMixer, VideoPlayer};

const OUT_RATE: f64 = 44100.0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = args.first().map_or("ANIM0001.VID", |s| s.as_str());
    let out = args.get(1).map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let every: u32 = args.get(2).map_or(Ok(40), |s| s.parse())?;
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (set ARENA2_PATH)")?;
    let file = std::fs::read_dir(&arena2)?
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("ARENA2 has no {name}"))?;
    let bytes = std::fs::read(file.path())?;

    let mut mixer = ClipMixer::new(0.0);
    let mut p = VideoPlayer::play(&bytes, mixer.now(), 0.5).ok_or("the video does not open")?;
    let (mut written, mut seen, mut peak) = (Vec::new(), 0, 0.0f32);
    let mut block = vec![0.0f32; (OUT_RATE / 60.0) as usize * 2];
    while !p.should_close(false, true, false) {
        if let Some(clip) = p.next(mixer.now())? {
            mixer.schedule(clip);
        }
        if p.frames_shown() != seen {
            seen = p.frames_shown();
            if (seen - 1) % every == 0 {
                let path = out.join(format!("video-{}-f{seen}.png", name.trim_end_matches(".VID")));
                save_png(&path, p.width(), p.height(), p.frame().unwrap())?;
                written.push(path);
            }
        }
        block.fill(0.0);
        mixer.mix(&mut block, OUT_RATE);
        peak = block.iter().fold(peak, |m, s| m.max(s.abs()));
    }
    println!("{name}: {seen} frames in {:.2} s of audio clock, audio peak {peak:.3}", mixer.now());
    for p in written {
        println!("wrote {}", p.display());
    }
    Ok(())
}

fn save_png(path: &std::path::Path, w: u32, h: u32, rgba: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(rgba)?;
    Ok(())
}
