//! The FPS counter, ported from `src/ui/fpsCounter.js`: each second's frame rate, mean and worst frame, the hosts'
//! script time and its split, the renderer's draws, the minute's worst hitch, the pace and the GPU and size lines, drawn
//! right-aligned in a dark box at the top-right. The app feeds [`FpsCounter::tick`] once a frame (a frame the cap held
//! back is not fed) and draws it while the setting is on.

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{fill, rgb, text, text_w};

const PERIOD_MS: f64 = 1000.0;
/// A frame this long is a hitch.
pub const HITCH_MS: f64 = 50.0;
/// How long the counter keeps a second that held one.
pub const HITCH_KEEP_MS: f64 = 60_000.0;

/// `hitchCount`: the second's frames of `HITCH_MS` or more.
pub fn hitch_count(stamps: &[f64]) -> usize {
    stamps.windows(2).filter(|w| w[1] - w[0] >= HITCH_MS).count()
}

/// One frame's script time (src/systems/frameClock.js `frameSampleAt` / `frameCpu`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cpu {
    pub mean_ms: f64,
    pub worst_ms: f64,
    pub in_frame_ms: f64,
    pub before_ms: f64,
    pub stream_ms: f64,
}

/// A kept second that held a hitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeptSecond {
    pub at: f64,
    pub worst_ms: f64,
    pub hitches: usize,
    pub cpu: Option<Cpu>,
}

/// `keptHitch`'s answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hitch {
    pub ms: f64,
    pub ago_s: f64,
    pub count: usize,
    pub cpu: Option<Cpu>,
}

/// `keptHitch`: the kept seconds' worst frame.
pub fn kept_hitch(kept: &[KeptSecond], now: f64) -> Option<Hitch> {
    let mut worst: Option<&KeptSecond> = None;
    let mut count = 0;
    for s in kept {
        count += s.hitches;
        if worst.is_none_or(|w| s.worst_ms > w.worst_ms) {
            worst = Some(s);
        }
    }
    let w = worst?;
    Some(Hitch { ms: w.worst_ms, ago_s: ((now - w.at) / 1000.0).round(), count, cpu: w.cpu })
}

/// `hitchLine`.
pub fn hitch_line(h: Option<&Hitch>) -> String {
    let Some(h) = h else { return String::new() };
    let mut s = format!("\nhitch {:.0} ms  {} s ago  {} a minute", h.ms, h.ago_s, h.count);
    if let Some(c) = h.cpu {
        s += &format!(
            "\nscript {:.0}  frame {:.0}  before {:.0}  stream {:.0}",
            c.mean_ms, c.in_frame_ms, c.before_ms, c.stream_ms
        );
    }
    s
}

/// `fpsStats`: the second's fps, mean and worst frame from its stamps.
pub fn fps_stats(stamps: &[f64]) -> (f64, f64, f64) {
    let n = stamps.len();
    if n < 2 {
        return (n as f64, 0.0, 0.0);
    }
    let worst = stamps.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
    let span = stamps[n - 1] - stamps[0];
    (((n - 1) as f64 * 1000.0 / span).round(), span / (n - 1) as f64, worst)
}

/// The renderer's frame info (`frameInfo`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FrameInfo {
    pub gpu: Option<String>,
    pub world: Option<(u32, u32)>,
    pub canvas: Option<(u32, u32)>,
    pub dpr: f64,
    pub scale: f64,
    pub retro: bool,
}

/// `sizeLine`.
pub fn size_line(i: &FrameInfo) -> Option<String> {
    let (w, c) = (i.world?, i.canvas?);
    let dpr = ((if i.dpr > 0.0 { i.dpr } else { 1.0 }) * 100.0).round() / 100.0;
    let scale = if i.retro { "retro".to_string() } else { format!("{}%", (i.scale * 100.0).round()) };
    Some(format!("world {}x{}  canvas {}x{}  dpr {dpr}  scale {scale}", w.0, w.1, c.0, c.1))
}

/// `scriptSplitLine`.
pub fn script_split_line(cpu: Option<&Cpu>) -> String {
    cpu.map_or(String::new(), |c| {
        format!("\nin frame {:.1}  before {:.1}  stream {:.1}", c.in_frame_ms, c.before_ms, c.stream_ms)
    })
}

/// `paceLine`: what holds the frame rate, or "" for the defaults.
pub fn pace_line(lifted: bool, cap: f64) -> String {
    if !lifted && cap <= 0.0 {
        return String::new();
    }
    format!(
        "\n{}  {}",
        if lifted { "vsync off" } else { "vsync" },
        if cap > 0.0 { format!("cap {cap}") } else { "no cap".into() }
    )
}

/// `drawsLine`.
pub fn draws_line(draws: f64, binds: f64, view: f64, shadow: f64) -> String {
    let mut s = format!("\ndraws {}  binds {}", draws.round(), binds.round());
    if view >= 0.5 {
        s += &format!("  view {}", view.round());
    }
    if shadow >= 0.5 {
        s += &format!("  shadow {}", shadow.round());
    }
    s
}

/// One frame's renderer counts.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DrawStats {
    pub draws: f64,
    pub binds: f64,
    pub view: f64,
    pub shadow: f64,
}

/// The counter: the second's stamps and sums, the kept hitches, and the text it shows.
#[derive(Debug, Clone, Default)]
pub struct FpsCounter {
    stamps: Vec<f64>,
    sums: DrawStats,
    samples: u32,
    kept: Vec<KeptSecond>,
    gap_ms: f64,
    gap_cpu: Option<Cpu>,
    /// The text shown, refreshed each second.
    pub text: String,
}

/// What a tick reads from the frame: the frame the gap opened at (its script), the frame's counts, the clock, the
/// pace, the info.
#[derive(Debug, Clone, Default)]
pub struct FrameIn {
    pub prev_cpu: Option<Cpu>,
    pub stats: Option<DrawStats>,
    pub cpu: Option<Cpu>,
    pub lifted: bool,
    pub cap: f64,
    pub info: Option<FrameInfo>,
}

impl FpsCounter {
    /// The page was hidden: a second starts at the first frame shown.
    pub fn hidden(&mut self) {
        let text = std::mem::take(&mut self.text);
        let kept = std::mem::take(&mut self.kept);
        *self = FpsCounter { text, kept, ..FpsCounter::default() };
    }

    /// `tick`: one frame at `now` ms.
    pub fn tick(&mut self, now: f64, f: &FrameIn) {
        if let Some(&prev) = self.stamps.last() {
            if now - prev >= HITCH_MS && now - prev > self.gap_ms {
                self.gap_ms = now - prev;
                self.gap_cpu = f.prev_cpu;
            }
        }
        self.stamps.push(now);
        if let Some(st) = f.stats {
            self.sums.draws += st.draws;
            self.sums.binds += st.binds;
            self.sums.view += st.view;
            self.sums.shadow += st.shadow;
            self.samples += 1;
        }
        if now - self.stamps[0] < PERIOD_MS {
            return;
        }
        let (fps, mean, worst) = fps_stats(&self.stamps);
        let n = f64::from(self.samples);
        let gpu = if self.samples > 0 {
            draws_line(self.sums.draws / n, self.sums.binds / n, self.sums.view / n, self.sums.shadow / n)
        } else {
            String::new()
        };
        let hitches = hitch_count(&self.stamps);
        if hitches > 0 {
            self.kept.push(KeptSecond { at: now, worst_ms: worst, hitches, cpu: self.gap_cpu });
        }
        self.kept.retain(|s| now - s.at <= HITCH_KEEP_MS);
        let hitch = kept_hitch(&self.kept, now);
        let mut t = format!("{fps} fps\n{mean:.1} ms  worst {worst:.0}");
        if let Some(c) = &f.cpu {
            t += &format!("\nscript {:.1} ms  worst {:.0}", c.mean_ms, c.worst_ms);
        }
        t += &script_split_line(f.cpu.as_ref());
        t += &gpu;
        t += &hitch_line(hitch.as_ref());
        t += &pace_line(f.lifted, f.cap);
        if let Some(i) = &f.info {
            t += &format!("\ngpu {}", i.gpu.as_deref().unwrap_or("unknown"));
            if let Some(s) = size_line(i) {
                t += &format!("\n{s}");
            }
        }
        self.text = t;
        self.stamps = vec![now];
        self.gap_ms = 0.0;
        self.gap_cpu = None;
        self.sums = DrawStats::default();
        self.samples = 0;
    }

    /// Draws the box at the top-right of `view` (8 px in), right-aligned, 13 px lines. Answers its box.
    pub fn draw(&self, out: &mut Quads, font: &Font, view: (f64, f64)) -> Option<[f64; 4]> {
        if self.text.is_empty() {
            return None;
        }
        let lines: Vec<&str> = self.text.lines().collect();
        let w = lines.iter().map(|l| text_w(font, l, 13.0)).fold(0.0, f64::max) + 16.0;
        let h = lines.len() as f64 * 17.0 + 8.0;
        let r = [view.0 - 8.0 - w, 8.0, w, h];
        fill(out, r, rgb(0x0e1013, 0.65));
        for (i, l) in lines.iter().enumerate() {
            let lw = text_w(font, l, 13.0);
            text(out, font, l, r[0] + w - 8.0 - lw, r[1] + 4.0 + i as f64 * 17.0 + 2.0, 13.0, rgb(0xe9e4d9, 1.0));
        }
        Some(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_with_one_hitch() {
        let mut c = FpsCounter::default();
        let mut t = 0.0;
        for _ in 0..30 {
            c.tick(t, &FrameIn::default());
            t += 16.0;
        }
        t += 84.0;
        for _ in 0..30 {
            c.tick(t, &FrameIn::default());
            t += 16.0;
        }
        assert!(c.text.starts_with("57 fps\n17.4 ms  worst 100\n"), "{}", c.text);
        assert!(c.text.contains("\nhitch 100 ms  0 s ago  1 a minute"), "{}", c.text);
    }

    #[test]
    fn lines() {
        assert_eq!(fps_stats(&[0.0, 10.0, 30.0]), (67.0, 15.0, 20.0));
        assert_eq!(pace_line(false, 0.0), "");
        assert_eq!(pace_line(true, 60.0), "\nvsync off  cap 60");
        assert_eq!(draws_line(10.4, 3.0, 0.2, 7.0), "\ndraws 10  binds 3  shadow 7");
        let i = FrameInfo {
            world: Some((800, 450)),
            canvas: Some((1600, 900)),
            dpr: 2.0,
            scale: 0.5,
            ..FrameInfo::default()
        };
        assert_eq!(size_line(&i).unwrap(), "world 800x450  canvas 1600x900  dpr 2  scale 50%");
    }
}
