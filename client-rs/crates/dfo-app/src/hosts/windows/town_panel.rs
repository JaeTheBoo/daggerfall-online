//! The town panel's host (src/scenes/townPanelHost.js): the town the player stands in, read once a second and shown on
//! dfo-ui-hud's `town_panel` (its name, its lines, the unread notices); its two buttons open the Notice and the Bounty
//! boards. A capital's district shows the capital's name and the district on its first line.

use dfo_ui_hud::town_panel::{TownPress, TownView};

use super::feed::{TownHere, WindowRows};
use super::{WinFrame, WinOut};
use crate::panels::PanelId;

/// The panel's lines are read this often, ms; the board's town stamp this often.
pub const TOWN_PANEL_READ_MS: f64 = 1000.0;
const STAMP_MS: f64 = 1000.0;
/// TownCity, TownHamlet, TownVillage (MapsFile's location types).
pub const PANEL_TOWN_TYPES: [i64; 3] = [0, 1, 2];

pub const UNPORTED: &[(&str, &str)] = &[];

// pkg-worldhosts-passes
/// The fallback box's screen: DFU's rumour box over the town's board (PlayerActivate.cs:706-739).
pub const NOTICE_BOX: &str = "townNotice";

/// `bulletinBoardRows(town.shown, news, tokenRows)`: the board's rows, the town's name centred over its message (`news`
/// the rumour mill's rows, each a line of the message).
pub fn notice_rows(shown: &str, news: Option<&[String]>) -> Vec<String> {
    let news: Option<Vec<serde_json::Value>> = news.filter(|n| !n.is_empty()).map(|rows| {
        let line = |f: i64, t: &str| serde_json::json!({ "formatting": f, "text": t, "x": 0, "y": 0 });
        rows.iter()
            .flat_map(|r| {
                [line(dfo_sysa::bulletin_board::TOKEN_TEXT, r), line(dfo_sysa::bulletin_board::RSC_NEW_LINE, "")]
            })
            .collect()
    });
    let news = news.as_deref();
    let rows = |t: &[serde_json::Value]| {
        let toks: Vec<_> = t
            .iter()
            .map(|v| dfo_assets::text_rsc::Token {
                formatting: v.get("formatting").and_then(serde_json::Value::as_i64).unwrap_or(0) as i32,
                text: v.get("text").and_then(serde_json::Value::as_str).unwrap_or("").to_string(),
                x: 0,
                y: 0,
            })
            .collect();
        crate::panels::rumour_open::token_rows(&toks).into_iter().map(|r| serde_json::json!({ "text": r })).collect()
    };
    let out = dfo_sysa::bulletin_board::bulletin_board_rows(Some(shown), news, rows);
    out.iter().filter_map(|r| r.get("text").and_then(serde_json::Value::as_str).map(str::to_string)).collect()
}
// pkg-worldhosts-passes end

/// The town as the panel reads it (`panelTownOf`).
#[derive(Clone, Debug, PartialEq)]
pub struct PanelTown {
    pub map_id: f64,
    pub px: i32,
    pub py: i32,
    pub name: String,
    pub shown: String,
    /// A capital's district: its own shown name.
    pub district: Option<String>,
}

/// `panelTownOf(loc, at, shownOf)`: a settlement's panel town, a capital's slice as the capital (its centre pixel and
/// its centre slice's id), None for any other place.
pub fn panel_town_of(t: &TownHere, shown_of: &dyn Fn(f64, &str) -> String) -> Option<PanelTown> {
    if !t.map_id.is_finite() || !PANEL_TOWN_TYPES.contains(&t.location_type) {
        return None;
    }
    let own = f64::from(t.map_id as i64 as u32);
    if let Some((k, name, px, py)) = &t.capital {
        let id = f64::from(dfo_rulesg::past_bay_rows::capital_place_id(*k as f64, 0.0));
        let district = (id != own).then(|| shown_of(t.map_id, &t.name));
        return Some(PanelTown {
            map_id: id,
            px: *px,
            py: *py,
            name: name.clone(),
            shown: shown_of(id, name),
            district,
        });
    }
    Some(PanelTown {
        map_id: own,
        px: t.px,
        py: t.py,
        name: t.name.clone(),
        shown: shown_of(t.map_id, &t.name),
        district: None,
    })
}

#[derive(Default)]
pub struct TownPanelHost {
    /// What the panel shows now, None while hidden.
    pub view: Option<TownView>,
    shown_for: Option<PanelTown>,
    read_at: f64,
    stamp: Option<(Option<f64>, f64)>,
    /// The panel folded to its name (the `townPanelFolded` pref).
    pub folded: bool,
    /// `openNotice`'s rows for the Notice window: the board's lines, the town's name row left out.
    pub notice_lines: Vec<String>,
}

/// ui/messageBox.js `tokenRows`: a row closes at each line break or justify token; a row is `{ text }`.
fn token_rows(tokens: &[serde_json::Value]) -> Vec<serde_json::Value> {
    use dfo_sysa::bulletin_board::{RSC_JUSTIFY_CENTER, RSC_NEW_LINE, TOKEN_TEXT};
    const RSC_JUSTIFY_LEFT: i64 = 0xfc;
    let mut rows = Vec::new();
    let mut cur = String::new();
    for t in tokens {
        let f = t.get("formatting").and_then(serde_json::Value::as_i64);
        if let Some(f) = f.filter(|f| [RSC_NEW_LINE, RSC_JUSTIFY_CENTER, RSC_JUSTIFY_LEFT].contains(f)) {
            let center = f == RSC_JUSTIFY_CENTER;
            rows.push(serde_json::json!({ "text": std::mem::take(&mut cur), "center": center }));
        } else if f == Some(TOKEN_TEXT) {
            cur.push_str(t.get("text").and_then(serde_json::Value::as_str).unwrap_or(""));
        }
    }
    if !cur.is_empty() {
        rows.push(serde_json::json!({ "text": cur, "center": false }));
    }
    rows
}

/// townPanelHost.js openNotice: bulletinBoard.js `bulletinBoardRows(town.shown, news, tokenRows)`, each row's text, the
/// first dropped when it is the town's shown name.
pub fn notice_lines(shown: &str, news: Option<&[serde_json::Value]>) -> Vec<String> {
    let rows = dfo_sysa::bulletin_board::bulletin_board_rows(Some(shown), news, token_rows);
    rows.iter()
        .map(|r| r.get("text").and_then(serde_json::Value::as_str).unwrap_or("").to_string())
        .enumerate()
        .filter(|(i, t)| !(*i == 0 && t == shown))
        .map(|(_, t)| t)
        .collect()
}

impl TownPanelHost {
    fn here(rows: &dyn WindowRows) -> Option<PanelTown> {
        let shown = |id: f64, name: &str| rows.town_name(id).unwrap_or_else(|| name.to_string());
        rows.town_here().and_then(|t| panel_town_of(&t, &shown))
    }

    /// `boardTown(liveMs)`: the town stood in within the last `live_ms`.
    pub fn board_town(&self, now: f64, live_ms: f64) -> Option<f64> {
        self.stamp.filter(|(_, at)| now - at < live_ms).and_then(|(id, _)| id)
    }

    pub fn frame(&mut self, f: &WinFrame, rows: &dyn WindowRows) -> WinOut {
        let t = f.now_ms;
        let town = Self::here(rows);
        if self.stamp.is_none_or(|(_, at)| t - at >= STAMP_MS) {
            self.stamp = Some((town.as_ref().map(|x| x.map_id), t));
        }
        let Some(town) = town.filter(|_| !f.covered) else {
            if rows.town_here().is_none() {
                self.shown_for = None;
            }
            self.view = None;
            return WinOut::default();
        };
        let same = self.shown_for.as_ref().is_some_and(|s| s.map_id == town.map_id && s.district == town.district);
        if same && self.view.is_some() && t - self.read_at < TOWN_PANEL_READ_MS {
            return WinOut::default();
        }
        self.read_at = t;
        let mut lines = rows.panel_lines(town.map_id);
        if let Some(d) = &town.district {
            lines.insert(0, d.clone());
        }
        let name = if town.shown.is_empty() { town.name.clone() } else { town.shown.clone() };
        self.view = Some(TownView { name, lines, unseen: rows.unseen(town.map_id), bounty: false });
        self.shown_for = Some(town);
        WinOut::default()
    }

    /// A press on the panel: a fold kept, a board opened for the town shown. The Notice Board opens where the service
    /// serves it (`served`); otherwise the town's board box shows its rows (`news` the town's message, if any).
    pub fn press(&mut self, p: TownPress, served: bool, news: Option<&[String]>) -> WinOut {
        match p {
            TownPress::Fold(folded) => {
                self.folded = folded;
                WinOut::default()
            }
            _ if self.shown_for.is_none() => WinOut::default(),
            TownPress::Notice if served => WinOut { opens: vec![PanelId::Notice], ..Default::default() },
            // pkg-worldhosts-passes: the fallback box (townPanelHost.js openNotice's ChoiceWindow)
            TownPress::Notice => {
                let shown = self.shown_for.as_ref().map_or("", |s| s.shown.as_str());
                let lines = notice_rows(shown, news);
                WinOut {
                    boxes: vec![super::HostBox { screen: NOTICE_BOX, lines, options: vec![] }],
                    ..Default::default()
                }
            }
            TownPress::Bounty => WinOut { opens: vec![PanelId::Bounty], ..Default::default() },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rows(TownHere);
    impl WindowRows for Rows {
        fn town_here(&self) -> Option<TownHere> {
            Some(self.0.clone())
        }
        fn panel_lines(&self, _m: f64) -> Vec<String> {
            vec!["Prosperous".into()]
        }
        fn town_name(&self, m: f64) -> Option<String> {
            (m == 9.0).then(|| "New Wayrest".into())
        }
    }

    #[test]
    fn a_town_shows_its_shown_name_and_a_capital_its_district() {
        let view = dfo_intent::WorldView::default();
        let f = WinFrame { now_ms: 0.0, wall_ms: 0.0, view: &view, player: None, covered: false };
        let mut h = TownPanelHost::default();
        let town = TownHere { map_id: 9.0, location_type: 0, name: "Wayrest".into(), px: -900, py: 10, capital: None };
        h.frame(&f, &Rows(town.clone()));
        let v = h.view.clone().expect("shown");
        assert_eq!((v.name.as_str(), v.lines.len()), ("New Wayrest", 1));
        assert_eq!(h.press(TownPress::Notice, true, None).opens, vec![PanelId::Notice]);
        assert_eq!(h.board_town(500.0, 1000.0), Some(9.0));
        let cap = TownHere { capital: Some((1, "Solitude".into(), -2000, -900)), ..town };
        let mut h = TownPanelHost::default();
        h.frame(&f, &Rows(cap));
        let v = h.view.expect("shown");
        assert_eq!(v.name, "Solitude");
        assert_eq!(v.lines[0], "New Wayrest", "the district first");
        let hamlet = TownHere { location_type: 7, ..Default::default() };
        assert!(panel_town_of(&hamlet, &|_, n| n.into()).is_none(), "no settlement");
    }

    // pkg-worldhosts-passes
    #[test]
    fn the_notice_press_opens_the_served_board_else_the_towns_box() {
        let mut h = TownPanelHost::default();
        let town = TownHere { map_id: 9.0, location_type: 0, name: "Wayrest".into(), px: -900, py: 10, capital: None };
        let view = dfo_intent::WorldView::default();
        let f = WinFrame { now_ms: 0.0, wall_ms: 0.0, view: &view, player: None, covered: false };
        h.frame(&f, &Rows(town));
        assert_eq!(h.press(TownPress::Notice, true, None).opens, [PanelId::Notice]);
        let o = h.press(TownPress::Notice, false, None);
        assert!(o.opens.is_empty());
        assert_eq!(o.boxes[0].screen, NOTICE_BOX);
        assert_eq!(o.boxes[0].lines, ["New Wayrest"], "the town's shown name, the leading blank dropped");
        assert_eq!(h.press(TownPress::Bounty, false, None).opens, [PanelId::Bounty]);
        let news = ["The harvest was poor.".to_string()];
        let o = h.press(TownPress::Notice, false, Some(&news));
        assert_eq!(
            o.boxes[0].lines.last().map(String::as_str),
            Some("The harvest was poor."),
            "the message under the name"
        );
        assert_eq!(o.boxes[0].lines[0], "New Wayrest");
    }
    // pkg-worldhosts-passes end
}
