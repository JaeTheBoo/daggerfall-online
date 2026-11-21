//! The dragon's health bar, ported from `src/ui/dragonBar.js`: the gate boss bar (`dfo_ui_world::gate`) in brass, with
//! the dragon's phase marks at 66% and 33%, its wound-up blow called out in its element's colour, the countdown to its
//! climb away, and whether it is aloft or grounded. [`dragon_bar_model`] builds the bar; `draw_boss_bar` draws it.

use dfo_ui_world::gate::{boss_bar_alpha, countdown_text, BarTheme, BossBar, Callout, LOW_HEALTH};

/// Its phases' marks.
pub const DRAGON_PHASE_AT: [f64; 2] = [2.0 / 3.0, 1.0 / 3.0];
/// Its climb away is counted down this close to it (ms), and urgent this close.
pub const DRAGON_LEAVE_WARN_MS: f64 = 5.0 * 60.0 * 1000.0;
pub const DRAGON_LEAVE_NEAR_MS: f64 = 60.0 * 1000.0;

/// `DRAGON_BAR_CSS`: a blow's colour by element (shock, fire, weight), and the ring's.
pub fn element_color(el: &str) -> [f64; 3] {
    let c: u32 = match el {
        "shock" => 0x9cc8ff,
        "fire" => 0xff8a4c,
        "ring" => 0xe8c060,
        _ => 0xffcf70,
    };
    [f64::from((c >> 16) & 255) / 255.0, f64::from((c >> 8) & 255) / 255.0, f64::from(c & 255) / 255.0]
}

/// `DRAGON_BAR_WORDS`.
pub mod words {
    pub const ALOFT: &str = "Aloft";
    pub fn grounded(s: i64) -> String {
        format!("Grounded {s}s")
    }
    pub fn climbs(left: &str) -> String {
        format!("It climbs away in {left}")
    }
    pub fn fighters(n: i64) -> String {
        if n == 1 {
            "1 fighting it".into()
        } else {
            format!("{n} fighting it")
        }
    }
}

/// The blow being wound up.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DragonAttack {
    pub name: String,
    pub el: Option<String>,
    pub t: Option<f64>,
    pub aimed: bool,
}

/// What dragonHost's `bar()` reports.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DragonIn {
    pub name: String,
    pub title: String,
    pub hp: f64,
    pub max: f64,
    pub phase: u32,
    pub warded: bool,
    /// When it fell, on the relay's clock.
    pub fell_at: Option<f64>,
    pub gone: bool,
    pub atk: Option<DragonAttack>,
    /// Until it climbs away (ms), `None` for not counted.
    pub leave_in: Option<f64>,
    pub fighters: i64,
    pub grounded: bool,
    pub ground_left_ms: f64,
}

/// `dragonBarModel`: the gate bar's model for the dragon at `now` (the relay's clock). The bar's fighters line is the
/// gate's own wording; [`words::fighters`] is the dragon's, for the app to show where the bar takes a line.
pub fn dragon_bar_model(b: &DragonIn, now: f64) -> BossBar {
    let fell = b.fell_at.is_some();
    let frac = if fell {
        0.0
    } else if b.max > 0.0 {
        (b.hp / b.max).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let callout = b.atk.as_ref().filter(|_| !fell && !b.gone).map(|a| Callout {
        text: a.name.clone(),
        color: element_color(a.el.as_deref().unwrap_or("weight")),
        t: a.t,
        dagon: false,
        aimed: a.aimed,
    });
    let alpha = if b.gone { 0.0 } else { boss_bar_alpha(b.fell_at.map(|at| (now - at).max(0.0))) };
    let leave_in = b.leave_in.filter(|v| v.is_finite()).unwrap_or(f64::INFINITY);
    BossBar {
        name: b.name.clone(),
        title: b.title.clone(),
        frac,
        marks: DRAGON_PHASE_AT.to_vec(),
        spent: (0..DRAGON_PHASE_AT.len()).map(|i| b.phase > i as u32 + 1).collect(),
        warded: !fell && b.warded,
        fallen: fell,
        callout,
        wrath: (!fell && leave_in <= DRAGON_LEAVE_WARN_MS).then(|| words::climbs(&countdown_text(leave_in))),
        wrath_near: !fell && leave_in <= DRAGON_LEAVE_NEAR_MS,
        fighters: b.fighters,
        host: (!fell).then(|| {
            if b.grounded {
                words::grounded((b.ground_left_ms / 1000.0).ceil().max(0.0) as i64)
            } else {
                words::ALOFT.to_string()
            }
        }),
        alpha,
        low: !fell && frac > 0.0 && frac < LOW_HEALTH,
        theme: BarTheme::Brass,
        ..BossBar::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dragon_bar_counts_its_climb_and_fades_when_it_falls() {
        let b = DragonIn {
            name: "Odahviing".into(),
            hp: 50.0,
            max: 100.0,
            phase: 2,
            leave_in: Some(90_000.0),
            grounded: true,
            ground_left_ms: 4200.0,
            ..DragonIn::default()
        };
        let m = dragon_bar_model(&b, 0.0);
        assert_eq!(m.frac, 0.5);
        assert_eq!(m.spent, vec![true, false]);
        assert_eq!(m.wrath.as_deref(), Some("It climbs away in 1:30"));
        assert!(!m.wrath_near);
        assert_eq!(m.host.as_deref(), Some("Grounded 5s"));
        let f = dragon_bar_model(&DragonIn { fell_at: Some(0.0), ..b }, 1450.0);
        assert_eq!((f.frac, f.alpha, f.host), (0.0, 0.5, None));
    }
}
