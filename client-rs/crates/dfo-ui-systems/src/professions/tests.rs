use super::master::{MasterNeed, MasterOption};
use super::*;
use dfo_assets::fnt::{FntFile, FntGlyph, FNT_GLYPH_COUNT};
use dfo_ui::page::VISIBLE_ROWS;
use dfo_ui::TexId;

/// A font of 4-pixel glyphs: a word of n letters is 5n - 1 wide.
fn font() -> Font {
    let glyphs = (0..FNT_GLYPH_COUNT).map(|_| FntGlyph { width: 4, data: vec![0; 32] }).collect();
    Font { fnt: FntFile { fixed_width: 4, fixed_height: 7, glyphs }, tex: TexId(0) }
}

struct Book {
    gentle: bool,
}

fn row(id: &str, gathering: bool, rank: i64) -> ProfRow {
    ProfRow {
        id: id.into(),
        name: id.into(),
        gathering,
        rank,
        rank_name: "Novice".into(),
        bar: 0.5,
        ..ProfRow::default()
    }
}

impl ProfState for Book {
    fn professions(&self) -> Vec<ProfRow> {
        vec![row("mining", true, 3), row("smithing", false, 100)]
    }
    fn pane(&self, id: &str) -> ProfPane {
        let card = |i: &str| SpecCard { id: i.into(), name: i.into(), text: "t".into(), ..SpecCard::default() };
        ProfPane {
            row: row(id, id == "mining", 30),
            specs: vec![SpecRank {
                rank: 25,
                chosen: Some("a".into()),
                cost: 1000,
                days: 7,
                cards: vec![card("a"), card("b")],
                ..SpecRank::default()
            }],
            ..ProfPane::default()
        }
    }
    fn crafts(&self) -> Vec<ProfRow> {
        vec![row("smithing", false, 100)]
    }
    fn limit_rule(&self) -> String {
        String::new()
    }
    fn station_here(&self) -> bool {
        true
    }
    fn stations(&self) -> Vec<StationView> {
        vec![StationView {
            id: "forge".into(),
            here: true,
            head: "The Forge".into(),
            families: vec![("ingot".into(), "Ingots".into()), ("tools".into(), "Tools".into())],
            recipes: vec![RecipeRow {
                id: "r1".into(),
                name: "Iron Ingot".into(),
                family: "ingot".into(),
                open: true,
                can: true,
                ..RecipeRow::default()
            }],
            ..StationView::default()
        }]
    }
    fn recipe(&self, _station: &str, recipe: &str) -> Option<RecipeDetail> {
        Some(RecipeDetail {
            name: recipe.into(),
            ready: true,
            most: 5,
            master: Some(MasterView {
                options: vec![
                    MasterOption { key: "dmg".into(), words: "dmg".into(), proc_: false },
                    MasterOption { key: "fire".into(), words: "fire".into(), proc_: true },
                ],
                goods: vec![MasterNeed { words: "Iron 3 / 3".into(), short: false }],
                ready: true,
                ..MasterView::default()
            }),
            ..RecipeDetail::default()
        })
    }
    fn stores(&self) -> Vec<StoreEntry> {
        vec![StoreEntry { material: "iron".into(), name: "Iron Ore".into(), own: 300, ..StoreEntry::default() }]
    }
    fn families(&self) -> Vec<(String, String)> {
        vec![]
    }
    fn withdrawable(&self, _m: &str) -> bool {
        true
    }
    fn stores_empty(&self) -> String {
        "empty".into()
    }
    fn gentle(&self) -> bool {
        self.gentle
    }
}

/// Presses the first row whose label starts with `label` (scrolling it into view), on its label or cell `cell`.
fn press(w: &mut ProfessionsWindow, s: &dyn ProfState, label: &str, cell: Option<(usize, i32)>) -> ProfRequest {
    let f = font();
    let rows = w.build(s, &f).view.rows;
    let i = rows.iter().position(|r| r.label.starts_with(label)).unwrap_or_else(|| panic!("no row {label}"));
    press_at(w, s, i, cell)
}

fn press_at(w: &mut ProfessionsWindow, s: &dyn ProfState, i: usize, cell: Option<(usize, i32)>) -> ProfRequest {
    let f = font();
    let b = w.build(s, &f);
    w.page.scroll = i.saturating_sub(2).min(b.view.rows.len().saturating_sub(VISIBLE_ROWS));
    let y = CONTENT[1] + (i - w.page.scroll) as f64 * ROW_H + 4.0;
    let x = match cell {
        None => CONTENT[0] + 6.0,
        Some((c, dir)) => {
            let n = b.view.rows[i].cells.len();
            let right = CONTENT[0] + CONTENT[2] - 2.0;
            let x0 = right - (n - c) as f64 * 58.0 + 2.0;
            if dir < 0 {
                x0 + 2.0
            } else {
                x0 + 54.0
            }
        }
    };
    w.click(s, &f, x, y)
}

#[test]
fn a_change_of_specialisation_is_pressed_twice() {
    let s = Book { gentle: false };
    let mut w = ProfessionsWindow::open(ProfTab::Professions, Some("smithing"));
    let f = font();
    assert!(w.build(&s, &f).view.rows.iter().any(|r| r.label == "Change: 1,000 silver"));
    assert_eq!(press(&mut w, &s, "b", None), ProfRequest::None);
    let b = w.build(&s, &f);
    let said: String =
        b.view.rows.iter().filter(|r| r.tone == Tone::Title).map(|r| r.label.clone()).collect::<Vec<_>>().join(" ");
    assert!(said.contains("Press again: 1,000 silver, in effect at once."), "{said}");
    assert_eq!(
        press(&mut w, &s, "b", None),
        ProfRequest::Choose { profession: "smithing".into(), rank: 25, spec: "b".into(), trial: false }
    );
    // the chosen card answers nothing
    assert_eq!(press(&mut w, &s, "a", None), ProfRequest::None);
    assert_eq!(press(&mut w, &s, "Gentle work", Some((0, 0))), ProfRequest::SetGentle(true));
    assert_eq!(press(&mut w, &s, "mining", None), ProfRequest::None);
    assert_eq!(w.sel.as_deref(), Some("mining"));
}

#[test]
fn stations_craft_and_master() {
    let s = Book { gentle: false };
    let mut w = ProfessionsWindow::open(ProfTab::Crafting, None);
    assert_eq!(press(&mut w, &s, "Iron Ingot", None), ProfRequest::None);
    assert!(w.build(&s, &font()).view.rows.iter().any(|r| r.label == "r1 - rank 0"));
    let f = font();
    let rows = w.build(&s, &f).view.rows;
    let go = rows
        .iter()
        .position(|r| r.cells.first() == Some(&Cell::Button { label: "Craft".into(), enabled: true }))
        .unwrap();
    assert!(go > 0);
    // Craft x N steps 2..5 and crafts that many
    let times = rows.iter().find(|r| matches!(r.cells.get(1), Some(Cell::Button { label, .. }) if label == "Craft x2"));
    assert!(times.is_some());
    // the Master's lines: the first steps to the bonus, the second skips it
    assert_eq!(press(&mut w, &s, "Line 1", Some((0, 1))), ProfRequest::None);
    assert_eq!(press(&mut w, &s, "Line 2", Some((0, 1))), ProfRequest::None);
    assert_eq!(
        press(&mut w, &s, "Make the Master's work", None),
        ProfRequest::MasterGo {
            station: "forge".into(),
            recipe: "r1".into(),
            lines: vec!["dmg".into(), "fire".into(), "".into()]
        }
    );
    // the family step moves to Tools, where no recipe stands
    let fam = w.build(&s, &f).view.rows.iter().position(|r| r.cells == [Cell::Step("Ingots".into())]).unwrap();
    assert_eq!(press_at(&mut w, &s, fam, Some((0, 1))), ProfRequest::None);
    assert!(!w.build(&s, &f).view.rows.iter().any(|r| r.label == "Iron Ingot"));
}

#[test]
fn stores_withdraw_caps_the_count() {
    let s = Book { gentle: true };
    let mut w = ProfessionsWindow::open(ProfTab::Stores, None);
    assert_eq!(press(&mut w, &s, "Search", None), ProfRequest::EditSearch);
    assert_eq!(press(&mut w, &s, "Iron Ore", None), ProfRequest::None);
    for _ in 0..3 {
        press(&mut w, &s, "Withdraw to pack", Some((0, 1)));
    }
    assert_eq!(press(&mut w, &s, "Withdraw to pack", None), ProfRequest::Withdraw { material: "iron".into(), qty: 4 });
    w.set_query("zzz");
    let f = font();
    assert!(w.build(&s, &f).view.rows.iter().any(|r| r.label == "Nothing in the Stores matches."));
}
