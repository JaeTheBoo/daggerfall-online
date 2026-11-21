//! The POI editor's panel, ported from `src/ui/poi/poiEditorPanel.js`: the bar (tools, space, snap, undo and redo,
//! the eye's speed, a new POI, import, library, approvals, map and the way out), the outliner (the POIs open, each
//! with its parts and lights, and every POI the store holds), the inspector (the selection's fields), what is wrong
//! with it, and the store's acts.
//!
//! Departure: the JS lays bar, outliner and inspector side by side over the world; here they are the page's tabs.

use dfo_ui::page::{Cell, PageHit, Row, Tone};

use super::{fill, Built};

/// `stepText`: what an undo step undoes, in the builder's words.
pub fn step_text(label: &str) -> String {
    match label {
        "create" => "new POI",
        "remove" => "remove POI",
        "move" => "move",
        "turn" => "turn",
        "size" => "size",
        "add part" | "add parts" => "add part",
        "remove part" => "remove part",
        "duplicate" => "duplicate",
        "revert" => "put back as saved",
        "light" => "light",
        "material" => "material",
        "uv" => "UVs",
        _ => "edit",
    }
    .to_string()
}

/// A POI's state in the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PoiStatus {
    New,
    Draft,
    Submitted,
    Live,
    Rejected,
    Other(String),
}

/// `stateText`: the state, "changed" when it has unsaved edits (a new POI is all unsaved).
pub fn state_text(state: &PoiStatus, dirty: bool) -> String {
    let base = match state {
        PoiStatus::New => "new".to_string(),
        PoiStatus::Draft => "draft".into(),
        PoiStatus::Submitted => "sent for approval".into(),
        PoiStatus::Live => "live".into(),
        PoiStatus::Rejected => "sent back".into(),
        PoiStatus::Other(s) => s.clone(),
    };
    if dirty && *state != PoiStatus::New {
        fill("{state}, changed", &[("state", &base)])
    } else {
        base
    }
}

/// The four tools (Q W E R).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Select,
    Move,
    Turn,
    Size,
}

pub const TOOLS: [(Tool, &str); 4] =
    [(Tool::Select, "Select"), (Tool::Move, "Move"), (Tool::Turn, "Turn"), (Tool::Size, "Size")];

/// The bar's state.
#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    pub tool: Tool,
    /// World axes (else the thing's own).
    pub world_space: bool,
    pub snap: bool,
    /// Move (m), turn (degrees) and size steps.
    pub snap_steps: [f64; 3],
    /// The undo and redo steps' labels.
    pub undo: Option<String>,
    pub redo: Option<String>,
    /// The eye's speed, m/s.
    pub speed: f64,
}

/// A POI open in the editor.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenPoi {
    pub id: String,
    pub name: String,
    pub state: PoiStatus,
    pub dirty: bool,
    /// Each part's key and name.
    pub parts: Vec<(String, String)>,
    pub lights: usize,
}

/// A POI the store holds.
#[derive(Debug, Clone, PartialEq)]
pub struct StorePoi {
    pub id: String,
    pub name: String,
    pub live: bool,
}

/// What the inspector shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    None,
    Poi(String),
    Part(String, String),
    Light(String, usize),
}

/// A POI's fields.
#[derive(Debug, Clone, PartialEq)]
pub struct PoiFields {
    pub name: String,
    pub about: String,
    pub tags: String,
    pub map_pixel: (i32, i32),
    pub spot: [f64; 3],
    pub on_ground: bool,
    pub lift: f64,
    pub turn: [f64; 3],
    pub size: f64,
    pub mark_show: bool,
    pub mark_label: String,
}

/// A part's fields, with its materials' summaries.
#[derive(Debug, Clone, PartialEq)]
pub struct PartFields {
    pub name: String,
    pub key: String,
    pub offset: [f64; 3],
    pub turn: [f64; 3],
    pub scale: [f64; 3],
    pub solid: bool,
    pub shadow: bool,
    pub materials: Vec<MaterialFields>,
}

/// How a material's edges draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alpha {
    Opaque,
    Cutout,
    Blend,
}

impl Alpha {
    pub fn text(self) -> &'static str {
        match self {
            Alpha::Opaque => "opaque",
            Alpha::Cutout => "cutout",
            Alpha::Blend => "see-through",
        }
    }
}

/// `wrapModeText`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrap {
    Repeat,
    Clamp,
    Mirror,
}

impl Wrap {
    pub fn text(self) -> &'static str {
        match self {
            Wrap::Repeat => "repeat",
            Wrap::Clamp => "clamp",
            Wrap::Mirror => "mirror",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialFields {
    /// `#rrggbb`.
    pub colour: String,
    pub alpha: Alpha,
    pub cutoff: f64,
    pub two_sided: bool,
    pub wrap: Wrap,
    pub smooth: bool,
    /// The picture's name, if any.
    pub picture: Option<String>,
    pub glow_picture: Option<String>,
    pub glow: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightFields {
    pub offset: [f64; 3],
    pub colour: String,
    pub reach: f64,
    pub strength: f64,
    pub flicker: bool,
}

/// What the editor reads.
pub trait PoiEditorState {
    fn bar(&self) -> Bar;
    fn open(&self) -> Vec<OpenPoi>;
    /// The store's POIs matching the search.
    fn store(&self) -> Vec<StorePoi>;
    fn search(&self) -> String;
    fn selection(&self) -> Selection;
    fn poi_fields(&self, id: &str) -> Option<PoiFields>;
    fn part_fields(&self, id: &str, key: &str) -> Option<PartFields>;
    fn light_fields(&self, id: &str, index: usize) -> Option<LightFields>;
    /// The law's problems with a POI in the builder's words; `None` while its models are still checked.
    fn problems(&self, id: &str) -> Option<Vec<String>>;
    /// The last word from the store (saved, a refusal ...), for the foot.
    fn message(&self) -> String;
}

/// A field the builder types into or flips.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Field {
    Name,
    About,
    Tags,
    Spot,
    Lift,
    Turn,
    Size,
    MarkLabel,
    SnapMove,
    SnapTurn,
    SnapSize,
    Search,
    PartName,
    PartOffset,
    PartTurn,
    PartScale,
    Material(usize, MaterialField),
    LightOffset,
    LightColour,
    LightReach,
    LightStrength,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialField {
    Colour,
    Cutoff,
    Glow,
    Picture,
    GlowPicture,
    ClearPicture,
}

/// What a press asks.
#[derive(Debug, Clone, PartialEq)]
pub enum PoiRequest {
    Tool(Tool),
    ToggleSpace,
    ToggleSnap,
    Undo,
    Redo,
    NewPoi,
    ImportModel,
    Library,
    Approvals,
    ExportPack,
    ImportPack,
    Map,
    ExitBack,
    ExitHere,
    Refresh,
    /// Open a store POI.
    Open(String),
    Select(Selection),
    Edit(Field),
    /// Flip a yes/no field: stands on the ground, the map mark, solid, shadow, both sides, flicker.
    Toggle(&'static str),
    /// Step a choice: the material's edges, wrap or picture filter.
    Cycle(usize, &'static str),
    AddLight,
    RemovePart,
    RemoveLight,
    KeepInLibrary,
    History,
    ExportGlb,
    EditUvs(usize),
    SaveDraft,
    Submit,
    Withdraw,
    Retire,
    Revert,
    /// The eye's speed set (m/s).
    EyeSpeed(f64),
    Close,
}

pub const TABS: [&str; 4] = ["Tools", "Editing", "All POIs", "Inspector"];

fn v3(v: [f64; 3]) -> String {
    format!("{} {} {}", v[0], v[1], v[2])
}

/// The editor's panel.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PoiEditor {
    pub tab: usize,
}

impl PoiEditor {
    /// The page for this frame, each press's request inside.
    pub fn build(&self, s: &dyn PoiEditorState) -> Built<PoiRequest> {
        let mut b = Built::new("POI editor", TABS.iter().map(|t| t.to_string()).collect(), self.tab);
        type B = Built<PoiRequest>;
        match self.tab {
            0 => {
                let bar = s.bar();
                b.title("Tools");
                for (t, word) in TOOLS {
                    b.row(
                        Row { label: word.into(), selected: bar.tool == t, ..Row::default() },
                        Some(PoiRequest::Tool(t)),
                        vec![],
                    );
                }
                let space = if bar.world_space { "World axes (X)" } else { "Own axes (X)" };
                b.row(Row::plain(space, vec![]), Some(PoiRequest::ToggleSpace), vec![]);
                b.row(
                    Row::plain("Snap", vec![]),
                    Some(PoiRequest::ToggleSnap),
                    vec![(Cell::Toggle(bar.snap), Some(PoiRequest::ToggleSnap))],
                );
                for (i, (word, f)) in [
                    ("Move step (m)", Field::SnapMove),
                    ("Turn step (degrees)", Field::SnapTurn),
                    ("Size step", Field::SnapSize),
                ]
                .into_iter()
                .enumerate()
                {
                    b.row(
                        Row::plain(word, vec![]),
                        None,
                        vec![B::text(bar.snap_steps[i].to_string()), B::button("Edit", PoiRequest::Edit(f))],
                    );
                }
                let undo = match &bar.undo {
                    Some(w) => B::button(fill("Undo {what} (Ctrl+Z)", &[("what", &step_text(w))]), PoiRequest::Undo),
                    None => B::off("Undo"),
                };
                let redo = match &bar.redo {
                    Some(w) => B::button(fill("Redo {what} (Ctrl+Y)", &[("what", &step_text(w))]), PoiRequest::Redo),
                    None => B::off("Redo"),
                };
                b.row(Row::plain("", vec![]), None, vec![undo, redo]);
                // ui/poi/poiEditorPanel.js speed field (setEyeSpeed): halved or doubled, the host clamps it
                b.row(
                    Row::plain(format!("Eye {} m/s", bar.speed), vec![]),
                    None,
                    vec![
                        B::button("Slower", PoiRequest::EyeSpeed(bar.speed / 2.0)),
                        B::button("Faster", PoiRequest::EyeSpeed(bar.speed * 2.0)),
                    ],
                );
                b.title("");
                b.row(
                    Row::plain("", vec![]),
                    None,
                    vec![B::button("New POI", PoiRequest::NewPoi), B::button("Import model", PoiRequest::ImportModel)],
                );
                b.row(
                    Row::plain("", vec![]),
                    None,
                    vec![B::button("Library", PoiRequest::Library), B::button("Approvals", PoiRequest::Approvals)],
                );
                b.row(
                    Row::plain("", vec![]),
                    None,
                    vec![
                        B::button("Export pack", PoiRequest::ExportPack),
                        B::button("Import pack...", PoiRequest::ImportPack),
                    ],
                );
                b.row(Row::plain("", vec![]), None, vec![B::button("Map", PoiRequest::Map)]);
                b.row(Row::plain("Exit to where I stood", vec![]), Some(PoiRequest::ExitBack), vec![]);
                b.row(Row::plain("Exit here", vec![]), Some(PoiRequest::ExitHere), vec![]);
            }
            1 => {
                b.title("Editing");
                let open = s.open();
                if open.is_empty() {
                    b.note("Nothing open. Open a POI below, or make a new one.");
                }
                let sel = s.selection();
                for p in open {
                    let me = Selection::Poi(p.id.clone());
                    b.row(
                        Row { label: p.name.clone(), selected: sel == me, ..Row::default() },
                        Some(PoiRequest::Select(me)),
                        vec![B::text(state_text(&p.state, p.dirty))],
                    );
                    for (key, name) in &p.parts {
                        let me = Selection::Part(p.id.clone(), key.clone());
                        b.row(
                            Row { label: format!("  {name}"), selected: sel == me, ..Row::default() },
                            Some(PoiRequest::Select(me)),
                            vec![],
                        );
                    }
                    for i in 0..p.lights {
                        let me = Selection::Light(p.id.clone(), i);
                        let label = fill("  Light {n}", &[("n", &(i + 1).to_string())]);
                        b.row(
                            Row { label, selected: sel == me, ..Row::default() },
                            Some(PoiRequest::Select(me)),
                            vec![],
                        );
                    }
                }
            }
            2 => {
                b.title("All POIs");
                let search = s.search();
                let shown = if search.is_empty() { "Search by name".to_string() } else { search };
                b.row(
                    Row::plain(shown, vec![]),
                    Some(PoiRequest::Edit(Field::Search)),
                    vec![B::button("Refresh the list", PoiRequest::Refresh)],
                );
                let store = s.store();
                if store.is_empty() {
                    b.note("No POI matches.");
                }
                for p in store {
                    let state = if p.live { "live" } else { "not yet approved" };
                    b.row(Row::plain(p.name, vec![]), Some(PoiRequest::Open(p.id)), vec![B::text(state)]);
                }
            }
            _ => self.inspector(&mut b, s),
        }
        b.view.foot = s.message();
        b
    }

    fn inspector(&self, b: &mut Built<PoiRequest>, s: &dyn PoiEditorState) {
        type B = Built<PoiRequest>;
        let edit = |label: &str, value: String, f: Field| {
            (Row::plain(label, vec![]), None, vec![B::text(value), B::button("Edit", PoiRequest::Edit(f))])
        };
        let toggle = |label: &str, on: bool, what: &'static str| {
            (Row::plain(label, vec![]), None, vec![(Cell::Toggle(on), Some(PoiRequest::Toggle(what)))])
        };
        type Line = (Row, Option<PoiRequest>, Vec<(Cell, Option<PoiRequest>)>);
        let push = |b: &mut B, r: Line| b.row(r.0, r.1, r.2);
        match s.selection() {
            Selection::None => b.note("Nothing selected"),
            Selection::Poi(id) => {
                let Some(f) = s.poi_fields(&id) else { return b.note("Nothing selected") };
                b.title("POI");
                push(b, edit("Name", f.name, Field::Name));
                push(b, edit("Description", f.about, Field::About));
                push(b, edit("Tags", f.tags, Field::Tags));
                b.title("Place");
                b.row(
                    Row::plain("Map square", vec![]),
                    None,
                    vec![B::text(format!("{}, {}", f.map_pixel.0, f.map_pixel.1))],
                );
                push(b, edit("Spot (m)", v3(f.spot), Field::Spot));
                let stands = if f.on_ground { "on the ground" } else { "at a fixed height" };
                b.row(
                    Row::plain("Stands", vec![]),
                    None,
                    vec![(Cell::Step(stands.into()), Some(PoiRequest::Toggle("ground")))],
                );
                let lift = if f.on_ground { "Above ground (m)" } else { "Height (m)" };
                push(b, edit(lift, f.lift.to_string(), Field::Lift));
                push(b, edit("Turn (degrees)", v3(f.turn), Field::Turn));
                push(b, edit("Size", f.size.to_string(), Field::Size));
                b.title("On the map");
                push(b, toggle("Show a mark", f.mark_show, "mark"));
                push(b, edit("Label", f.mark_label, Field::MarkLabel));
                b.title("Lights");
                b.row(Row::plain("", vec![]), None, vec![B::button("Add a light", PoiRequest::AddLight)]);
                b.title("");
                b.row(
                    Row::plain("", vec![]),
                    None,
                    vec![B::button("Keep it in the library...", PoiRequest::KeepInLibrary)],
                );
                b.row(
                    Row::plain("", vec![]),
                    None,
                    vec![
                        B::button("History...", PoiRequest::History),
                        B::button("Export model (.glb)", PoiRequest::ExportGlb),
                    ],
                );
                self.problems_and_acts(b, s, &id);
            }
            Selection::Part(id, key) => {
                let Some(f) = s.part_fields(&id, &key) else { return b.note("Nothing selected") };
                b.title("Part");
                push(b, edit("Name", f.name, Field::PartName));
                b.row(Row::plain("Key", vec![]), None, vec![B::text(f.key)]);
                push(b, edit("Offset (m)", v3(f.offset), Field::PartOffset));
                push(b, edit("Turn (degrees)", v3(f.turn), Field::PartTurn));
                push(b, edit("Scale", v3(f.scale), Field::PartScale));
                push(b, toggle("Solid", f.solid, "solid"));
                push(b, toggle("Casts a shadow", f.shadow, "shadow"));
                b.title("Materials");
                for (i, m) in f.materials.iter().enumerate() {
                    let mf = |x| Field::Material(i, x);
                    b.row(Row::title(fill("material {n}", &[("n", &(i + 1).to_string())])), None, vec![]);
                    push(b, edit("Colour", m.colour.clone(), mf(MaterialField::Colour)));
                    b.row(
                        Row::plain("Edges", vec![]),
                        None,
                        vec![(Cell::Step(m.alpha.text().into()), Some(PoiRequest::Cycle(i, "alpha")))],
                    );
                    if m.alpha == Alpha::Cutout {
                        push(b, edit("Cut at", m.cutoff.to_string(), mf(MaterialField::Cutoff)));
                    }
                    b.row(
                        Row::plain("Both sides", vec![]),
                        None,
                        vec![(Cell::Toggle(m.two_sided), Some(PoiRequest::Cycle(i, "twoSided")))],
                    );
                    b.row(
                        Row::plain("Repeat", vec![]),
                        None,
                        vec![(Cell::Step(m.wrap.text().into()), Some(PoiRequest::Cycle(i, "wrap")))],
                    );
                    let filter = if m.smooth { "smooth" } else { "pixelated" };
                    b.row(
                        Row::plain("Picture", vec![]),
                        None,
                        vec![(Cell::Step(filter.into()), Some(PoiRequest::Cycle(i, "filter")))],
                    );
                    let pic = m.picture.clone().unwrap_or_else(|| "none".into());
                    b.row(
                        Row::plain("Its picture", vec![]),
                        None,
                        vec![
                            B::text(pic),
                            B::button("Choose...", PoiRequest::Edit(mf(MaterialField::Picture))),
                            if m.picture.is_some() {
                                B::button("Take off", PoiRequest::Edit(mf(MaterialField::ClearPicture)))
                            } else {
                                B::off("Take off")
                            },
                        ],
                    );
                    let glow = m.glow_picture.clone().unwrap_or_else(|| "none".into());
                    b.row(
                        Row::plain("Glow picture", vec![]),
                        None,
                        vec![B::text(glow), B::button("Choose...", PoiRequest::Edit(mf(MaterialField::GlowPicture)))],
                    );
                    push(b, edit("Glow", m.glow.clone(), mf(MaterialField::Glow)));
                    b.row(Row::plain("", vec![]), None, vec![B::button("Edit UVs...", PoiRequest::EditUvs(i))]);
                }
                b.title("");
                b.row(
                    Row::plain("", vec![]),
                    None,
                    vec![B::button("Keep this part in the library...", PoiRequest::KeepInLibrary)],
                );
                b.row(Row::plain("", vec![]), None, vec![B::button("Remove this part", PoiRequest::RemovePart)]);
                self.problems_and_acts(b, s, &id);
            }
            Selection::Light(id, i) => {
                let Some(f) = s.light_fields(&id, i) else { return b.note("Nothing selected") };
                b.title(fill("Light {n}", &[("n", &(i + 1).to_string())]));
                push(b, edit("Offset (m)", v3(f.offset), Field::LightOffset));
                push(b, edit("Colour", f.colour, Field::LightColour));
                push(b, edit("Reach (m)", f.reach.to_string(), Field::LightReach));
                push(b, edit("Strength", f.strength.to_string(), Field::LightStrength));
                push(b, toggle("Flickers", f.flicker, "flicker"));
                b.row(Row::plain("", vec![]), None, vec![B::button("Remove this light", PoiRequest::RemoveLight)]);
                self.problems_and_acts(b, s, &id);
            }
        }
    }

    /// "What is wrong" and the store's acts for the selection's POI.
    fn problems_and_acts(&self, b: &mut Built<PoiRequest>, s: &dyn PoiEditorState, id: &str) {
        type B = Built<PoiRequest>;
        b.title("What is wrong");
        match s.problems(id) {
            None => b.note("Checking its models and pictures..."),
            Some(p) if p.is_empty() => b.row(
                Row { label: "Nothing. It can be saved.".into(), tone: Tone::Good, ..Row::default() },
                None,
                vec![],
            ),
            Some(p) => {
                for line in p {
                    b.row(Row { label: line, tone: Tone::Bad, ..Row::default() }, None, vec![]);
                }
            }
        }
        let state = s.open().into_iter().find(|p| p.id == id).map(|p| p.state);
        b.title("Draft");
        b.row(
            Row::plain("", vec![]),
            None,
            vec![
                B::button("Save draft (Ctrl+S)", PoiRequest::SaveDraft),
                B::button("Send for approval", PoiRequest::Submit),
            ],
        );
        let mut acts = vec![];
        if state == Some(PoiStatus::Submitted) {
            acts.push(B::button("Take back to draft", PoiRequest::Withdraw));
        }
        if state == Some(PoiStatus::Live) {
            acts.push(B::button("Ask to retire it", PoiRequest::Retire));
        }
        acts.push(B::button("Put back as saved", PoiRequest::Revert));
        acts.push(B::button("Close", PoiRequest::Close));
        b.row(Row::plain("", vec![]), None, acts);
    }

    /// A press: a tab switches here, the close leaves; everything else is the built page's request.
    pub fn hit(&mut self, b: &Built<PoiRequest>, hit: PageHit) -> Option<PoiRequest> {
        match hit {
            PageHit::Tab(t) => {
                self.tab = t;
                None
            }
            PageHit::Close => Some(PoiRequest::ExitBack),
            _ => b.act(hit),
        }
    }

    /// The bar's keys: Q W E R the tools, X the space.
    pub fn key(code: &str) -> Option<PoiRequest> {
        Some(match code {
            "KeyQ" => PoiRequest::Tool(Tool::Select),
            "KeyW" => PoiRequest::Tool(Tool::Move),
            "KeyE" => PoiRequest::Tool(Tool::Turn),
            "KeyR" => PoiRequest::Tool(Tool::Size),
            "KeyX" => PoiRequest::ToggleSpace,
            _ => return None,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) struct Ed;
    impl PoiEditorState for Ed {
        fn bar(&self) -> Bar {
            Bar {
                tool: Tool::Move,
                world_space: true,
                snap: true,
                snap_steps: [0.5, 15.0, 0.1],
                undo: Some("move".into()),
                redo: None,
                speed: 12.0,
            }
        }
        fn open(&self) -> Vec<OpenPoi> {
            vec![OpenPoi {
                id: "p1".into(),
                name: "Old tower".into(),
                state: PoiStatus::Live,
                dirty: true,
                parts: vec![("k1".into(), "Tower".into())],
                lights: 1,
            }]
        }
        fn store(&self) -> Vec<StorePoi> {
            vec![StorePoi { id: "p2".into(), name: "Shrine".into(), live: false }]
        }
        fn search(&self) -> String {
            String::new()
        }
        fn selection(&self) -> Selection {
            Selection::Poi("p1".into())
        }
        fn poi_fields(&self, _: &str) -> Option<PoiFields> {
            Some(PoiFields {
                name: "Old tower".into(),
                about: "A ruin.".into(),
                tags: "ruin".into(),
                map_pixel: (-2400, 310),
                spot: [10.0, 0.0, 20.0],
                on_ground: true,
                lift: 0.0,
                turn: [0.0, 90.0, 0.0],
                size: 1.0,
                mark_show: true,
                mark_label: String::new(),
            })
        }
        fn part_fields(&self, _: &str, _: &str) -> Option<PartFields> {
            None
        }
        fn light_fields(&self, _: &str, _: usize) -> Option<LightFields> {
            None
        }
        fn problems(&self, _: &str) -> Option<Vec<String>> {
            Some(vec!["The tower has no name.".into()])
        }
        fn message(&self) -> String {
            "Saved: draft 3.".into()
        }
    }

    #[test]
    fn the_bar_and_the_outliner_answer_with_requests() {
        let mut ed = PoiEditor::default();
        let b = ed.build(&Ed);
        let undo_row = b
            .view
            .rows
            .iter()
            .position(|r| matches!(r.cells.first(), Some(Cell::Button { label, .. }) if label == "Undo move (Ctrl+Z)"))
            .unwrap();
        assert_eq!(ed.hit(&b, PageHit::Cell { row: undo_row, cell: 0, dir: 0 }), Some(PoiRequest::Undo));
        assert_eq!(ed.hit(&b, PageHit::Tab(1)), None);
        let b = ed.build(&Ed);
        assert_eq!(b.view.rows[1].cells, vec![Cell::Text("live, changed".into())]);
        assert_eq!(ed.hit(&b, PageHit::Row(2)), Some(PoiRequest::Select(Selection::Part("p1".into(), "k1".into()))));
        ed.tab = 3;
        let b = ed.build(&Ed);
        assert!(b.view.rows.iter().any(|r| r.label == "The tower has no name." && r.tone == Tone::Bad));
        assert!(b
            .view
            .rows
            .iter()
            .any(|r| r.cells.iter().any(|c| matches!(c, Cell::Button { label, .. } if label == "Ask to retire it"))));
        assert_eq!(b.view.foot, "Saved: draft 3.");
    }
}
