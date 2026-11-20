//! A Come Sail Away boat, built (src/systems/comeSailAway/comeSailAwayBoat.js `spawnBoat`, the mod's SpawnBoat,
//! ApplyBoatVariant / ReinitializeBoat / SetBoatVariant, SetupBillboardHelper / AddBillboardLight / SetupModelHelper
//! / SetLights and GetBoatTransforms, and `boatAssetNeeds`) over dfo-scene's prefab tree: the GameObjects and
//! Transforms the C# makes and walks, by the names it walks them by.
//!
//! The mod's prefabs are its extractor's `prefabs.json` and the boxes of its meshes (`meshes.json`), read by
//! [`ModPrefabs`]. A flat's scaled size and a classic model's box come from the player's ARENA2: the host hands
//! them in ([`SpawnCtx`]), loaded first ([`boat_asset_needs`]), so the spawn runs straight through as the C# does.
//! [`spawn_into`] builds a boat in a [`BoatPool`]'s tree and adds her to the pool.
//!
//! Departures: the Animators' and particle systems' runtimes (src/world/unityAnimator.js, src/world/unityParticles.js) are not
//! ported, so no runtime is attached as a prefab is instanced and the sails are not stowed (CrossFade("Stowed")): the
//! sail, wake, flag, rudder and oar objects are kept by their nodes. The audio sources are records only.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use dfo_scene::prefab::node::Node;
use dfo_scene::prefab::{NodeId, PrefabTree};
use dfo_scene::sail_away::models::{apply_runtime_materials, game_texture_from_name, Slot};
use serde_json::{json, Value};

use super::boats::{CityLight, Lantern};
use super::fit_stage::daggerfall_mesh_object;
use super::pool::{BoatId, BoatKind, BoatLight, BoatPool, PoolBoat};

/// ComeSailAway.firstHullModelID: SpawnBoat asks for 112410 + hull.
pub const FIRST_HULL_MODEL_ID: i64 = 112410;
/// The trigger prefabs Start registers (drive, board, cargo, door, variant, status, position).
pub const TRIGGER_DRIVE: i64 = 112400;
pub const TRIGGER_BOARD: i64 = 112401;
pub const TRIGGER_CARGO: i64 = 112402;
pub const TRIGGER_DOOR: i64 = 112403;
pub const TRIGGER_VARIANT: i64 = 112404;
pub const TRIGGER_STATUS: i64 = 112405;
pub const TRIGGER_POSITION: i64 = 112406;
/// The five clips Start loads; SpawnBoat's loops are the first two.
pub const AUDIO_CLIPS: [&str; 5] = ["SmallShipAmbience", "ShipExteriorAmbience2", "Oars_In", "Oars_Sweep", "Oars_Out"];
/// The helper names' separators (archiveStart, recordStart, alignmentStart).
pub const ARCHIVE_START: char = '-';
pub const RECORD_START: char = '_';
pub const ALIGNMENT_START: char = ':';
/// GetBoatTransforms' bed (classic model 41000) and fire (flat 210, 1).
pub const BED_MODEL_ID: i64 = 41000;
pub const FIRE_OBJECT_FLAT: (i64, i64) = (210, 1);
/// SetupBillboardHelper: a lantern is any archive-210 flat, and it gets a light.
pub const LIGHT_ARCHIVE: i64 = 210;
/// AddBillboardLight's colour (Color32(255, 147, 41)), intensity and range.
pub const LANTERN_COLOR: [f64; 3] = [1.0, 147.0 / 255.0, 41.0 / 255.0];
pub const LANTERN_INTENSITY: f64 = 1.0;
pub const LANTERN_RANGE: f64 = 20.0;
/// DungeonLightHandler's defaults.
pub const DUNGEON_LIGHT_BLOCK_RANGE: f64 = 2060.0;
pub const DUNGEON_LIGHT_UPDATE_S: f64 = 0.4;
/// Unity's name for `new GameObject()`.
pub const NEW_GAME_OBJECT: &str = "New Game Object";
/// InventoryContainerImages 6: the boat's cargo is a Wagon container.
pub const CARGO_CONTAINER_IMAGE: i64 = 6;

/// A local box: its centre and half size.
pub type LocalBox = ([f64; 3], [f64; 3]);

/// A box under a node's matrix (Collider.bounds, Renderer.bounds).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldBox {
    pub center: [f64; 3],
    pub extents: [f64; 3],
    pub size: [f64; 3],
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// The mod's prefabs (`prefabs.json`: `prefabs[id]` trees, their components in one shared table) and its meshes'
/// boxes (`meshes.json`'s `aabb`).
#[derive(Clone, Debug, Default)]
pub struct ModPrefabs {
    pub prefabs: HashMap<i64, Value>,
    pub components: Vec<Value>,
    pub boxes: HashMap<String, LocalBox>,
}

/// The repo's copy of the mod's extracted models (vendor/come-sail-away/Models).
pub fn default_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/come-sail-away/Models")
}

fn v3(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
}

impl ModPrefabs {
    pub fn from_json(prefabs: &Value, meshes: &Value) -> ModPrefabs {
        let trees = prefabs["prefabs"].as_object().into_iter().flatten();
        let boxes = meshes.as_object().into_iter().flatten();
        ModPrefabs {
            prefabs: trees.filter_map(|(k, v)| Some((k.parse().ok()?, v.clone()))).collect(),
            components: prefabs["components"].as_array().cloned().unwrap_or_default(),
            boxes: boxes
                .filter_map(|(k, m)| Some((k.clone(), (v3(&m["aabb"]["center"])?, v3(&m["aabb"]["extent"])?))))
                .collect(),
        }
    }

    /// `prefabs.json` and `meshes.json` from `dir`.
    pub fn load(dir: &Path) -> Result<ModPrefabs, String> {
        let read = |n: &str| -> Result<Value, String> {
            let p = dir.join(n);
            let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
        };
        Ok(ModPrefabs::from_json(&read("prefabs.json")?, &read("meshes.json")?))
    }
}

/// What a spawn reads from the world (src/systems/comeSailAway/comeSailAwayBoat.js `ctx`): the mod's prefabs, the player's pose (Unity
/// space: position and rotation), a flat's scaled size (Summary.Size) and a classic model's vertex box (min, max).
pub struct SpawnCtx<'a> {
    pub prefabs: &'a ModPrefabs,
    pub player: ([f64; 3], [f64; 4]),
    pub billboard_size: &'a dyn Fn(i64, i64) -> Option<[f64; 2]>,
    pub model_bounds: &'a dyn Fn(i64) -> Option<([f64; 3], [f64; 3])>,
}

/// Boat.cs's handling and audio modifiers, read off the hull's helper objects.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Modifiers {
    pub move_speed_oar: f64,
    pub move_acceleration_oar: f64,
    pub turn_speed_oar: f64,
    pub turn_acceleration_oar: f64,
    pub move_speed_sail: f64,
    pub move_acceleration_sail: f64,
    pub turn_speed_sail: f64,
    pub turn_acceleration_sail: f64,
    pub rudder: f64,
    pub animation: f64,
    pub cargo_threshold: f64,
    pub audio_volume: f64,
    pub audio_range: f64,
    pub audio_spatial_blend: f64,
}

/// Boat.cs: a built boat's nodes in her tree, by the C#'s fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Boat {
    pub hull: i64,
    pub variant: usize,
    pub packable: bool,
    pub crewed: bool,
    pub modifiers: Modifiers,
    pub game_object: Option<NodeId>,
    pub mesh_object: Option<NodeId>,
    pub mesh_object_offset: [f64; 3],
    /// The hull's MeshCollider: its node and its index on it.
    pub mesh_collider: Option<(NodeId, usize)>,
    pub fire_object: Option<NodeId>,
    pub bed_object: Option<NodeId>,
    pub board_triggers: Vec<NodeId>,
    pub drive_trigger: Option<NodeId>,
    pub drive_position: Option<NodeId>,
    pub cargo_trigger: Option<NodeId>,
    pub status_trigger: Option<NodeId>,
    pub position_trigger: Option<NodeId>,
    pub variant_trigger: Option<NodeId>,
    pub variant_object: Option<NodeId>,
    pub wake_object: Option<NodeId>,
    pub flag_object: Option<NodeId>,
    pub rudder_object: Option<NodeId>,
    /// RudderEffect and OarEffect objects (their particle systems' nodes).
    pub rudder_emitters: Vec<NodeId>,
    pub oar_particles: Vec<NodeId>,
    pub active_object: Option<NodeId>,
    pub idle_object: Option<NodeId>,
    /// Center, Fore, Aft, Starboard, Port.
    pub nodes: [Option<NodeId>; 5],
    pub node_tile_map_indices: [i64; 5],
    pub booms: Vec<NodeId>,
    pub sails: Vec<NodeId>,
    pub sails_square: Vec<NodeId>,
    pub sails_lateen: Vec<NodeId>,
    pub sails_gaff: Vec<NodeId>,
    pub sails_stay: Vec<NodeId>,
    pub sails_small: Vec<NodeId>,
    pub sails_large: Vec<NodeId>,
    pub light_on: bool,
    /// Each lantern's light object (DungeonLight(Clone)).
    pub lights: Vec<NodeId>,
    pub audio_slow: Option<NodeId>,
    pub audio_fast: Option<NodeId>,
    pub audio_one_shot: Option<NodeId>,
    pub cargo: Option<NodeId>,
}

impl Boat {
    pub fn new(hull: i64, variant: usize) -> Boat {
        Boat { hull, variant, ..Boat::default() }
    }
    /// Boat.GetVariantCount: the variant object's children (none without one).
    pub fn variant_count(&self, tree: &PrefabTree) -> usize {
        self.variant_object.map_or(0, |v| tree.node(v).children.len())
    }
}

/// GameObjectHelper.GetGoModelName / GetGoFlatName.
pub fn go_model_name(model: i64) -> String {
    format!("DaggerfallMesh [ID={model}]")
}
pub fn go_flat_name(archive: i64, record: i64) -> String {
    format!("DaggerfallBillboard [TEXTURE.{archive:03}, Index={record}]")
}

fn slot_json(s: &Slot) -> Value {
    match s {
        Slot::Empty => Value::Null,
        Slot::Bundle(b) => json!({ "bundle": b }),
        Slot::Df { archive, record } => json!({ "archive": archive, "record": record }),
    }
}

/// applyRuntimeMaterials on a tree node: the renderer's slots (its own, else the bundle's) with every
/// RuntimeMaterials entry written in.
fn runtime_materials(tree: &mut PrefabTree, n: NodeId) {
    let node = tree.node_mut(n);
    let Some(r) = node.component_index("MeshRenderer") else { return };
    let own = node.components[r].get("materials").and_then(Value::as_array).map(|m| {
        m.iter()
            .map(|s| match (s.get("archive").and_then(Value::as_i64), s.get("record").and_then(Value::as_i64)) {
                (Some(archive), Some(record)) => Slot::Df { archive, record },
                _ => s.get("bundle").and_then(Value::as_str).map_or(Slot::Empty, |b| Slot::Bundle(b.to_string())),
            })
            .collect()
    });
    let mut v = json!({ "components": std::mem::take(&mut node.components) });
    let (_, slots) = apply_runtime_materials(&mut v, own);
    let Value::Array(mut comps) = v["components"].take() else { unreachable!("put in as an array") };
    if let Some(slots) = slots {
        comps[r]["materials"] = Value::Array(slots.iter().map(slot_json).collect());
    }
    tree.node_mut(n).components = comps;
}

/// MeshReplacement.ImportCustomGameobject(id, parent, the player's matrix): the mod's prefab instanced, its
/// renderers' RuntimeMaterials applied, hung under `parent` (world kept) and moved to the player's pose. None when
/// the mod carries no such prefab.
// shortcut: no Animator or ParticleSystem runtime is attached (not ported); attach them here when they are.
pub fn import_custom_gameobject(tree: &mut PrefabTree, ctx: &SpawnCtx, model: i64, parent: NodeId) -> Option<NodeId> {
    let prefab = ctx.prefabs.prefabs.get(&model)?;
    let go = tree.instantiate(prefab, &ctx.prefabs.components);
    for n in tree.walk(go) {
        runtime_materials(tree, n);
    }
    tree.node_mut(go).name = format!("{} [Replacement]", go_model_name(model));
    tree.set_parent_keep_world(go, Some(parent)).ok()?;
    tree.set_position(go, ctx.player.0);
    tree.set_rotation(go, ctx.player.1);
    Some(go)
}

/// `new GameObject(name)` under `parent`, world kept.
fn new_child(tree: &mut PrefabTree, name: &str, parent: NodeId) -> NodeId {
    let go = tree.add(Node::new(name));
    tree.set_parent_keep_world(go, Some(parent)).expect("a new node hangs anywhere");
    go
}

/// GameObjectHelper.CreateDaggerfallBillboardGameObject(archive, record, parent).
pub fn billboard_object(tree: &mut PrefabTree, ctx: &SpawnCtx, archive: i64, record: i64, parent: NodeId) -> NodeId {
    let go = new_child(tree, &go_flat_name(archive, record), parent);
    let size = (ctx.billboard_size)(archive, record).unwrap_or([0.0, 0.0]);
    tree.add_component(
        go,
        json!({ "type": "DaggerfallBillboard", "Summary": { "Archive": archive, "Record": record, "Size": size } }),
    );
    tree.add_component(
        go,
        json!({
            "type": "MeshRenderer", "m_Enabled": true,
            "materials": [{ "archive": archive, "record": record, "billboard": true }], "emissionColor": null,
        }),
    );
    go
}

/// Unity's built-in primitives' boxes (Plane, Cube, Sphere).
fn builtin_box(name: &str) -> Option<LocalBox> {
    match name {
        "Plane" => Some(([0.0; 3], [5.0, 0.0, 5.0])),
        "Cube" | "Sphere" => Some(([0.0; 3], [0.5; 3])),
        _ => None,
    }
}

/// meshLocalBounds: the box a mesh pointer names.
pub fn mesh_local_bounds(prefabs: &ModPrefabs, mesh_ref: &Value) -> Option<LocalBox> {
    if let Some(b) = mesh_ref.get("builtin").and_then(Value::as_str) {
        return builtin_box(b);
    }
    prefabs.boxes.get(mesh_ref.get("mesh")?.as_str()?).copied()
}

fn classic_local_bounds(ctx: &SpawnCtx, model: i64) -> Option<LocalBox> {
    let (min, max) = (ctx.model_bounds)(model)?;
    Some((std::array::from_fn(|d| (min[d] + max[d]) * 0.5), std::array::from_fn(|d| (max[d] - min[d]) * 0.5)))
}

/// worldBounds: the box's eight corners under the node's matrix, their axis-aligned box.
pub fn world_bounds(tree: &PrefabTree, node: NodeId, (c, e): LocalBox) -> WorldBox {
    let m = tree.world_matrix(node).map(f64::from);
    let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for i in 0..8 {
        let l: [f64; 3] = std::array::from_fn(|d| c[d] + if (i >> d) & 1 == 1 { e[d] } else { -e[d] });
        for d in 0..3 {
            let w = m[d] * l[0] + m[4 + d] * l[1] + m[8 + d] * l[2] + m[12 + d];
            min[d] = min[d].min(w);
            max[d] = max[d].max(w);
        }
    }
    let size: [f64; 3] = std::array::from_fn(|d| max[d] - min[d]);
    WorldBox {
        center: std::array::from_fn(|d| (min[d] + max[d]) * 0.5),
        extents: size.map(|s| s * 0.5),
        size,
        min,
        max,
    }
}

/// Collider.bounds of a MeshCollider (its mesh, or the classic model it covers).
pub fn collider_bounds(tree: &PrefabTree, ctx: &SpawnCtx, node: NodeId, collider: &Value) -> Option<WorldBox> {
    let local = match collider.get("classicModel").and_then(Value::as_i64) {
        Some(m) => classic_local_bounds(ctx, m),
        None => mesh_local_bounds(ctx.prefabs, &collider["m_Mesh"]),
    }?;
    Some(world_bounds(tree, node, local))
}

/// The helper name's numbers: `Convert.ToInt32(name.Substring(name.IndexOf(c) + 1, n))`; an Err where the C# throws.
pub fn helper_field(name: &str, sep: char, length: usize) -> Result<i64, String> {
    let chars: Vec<char> = name.chars().collect();
    let i = chars.iter().position(|&c| c == sep).map_or(0, |p| p + 1);
    if i + length > chars.len() {
        return Err(format!("ArgumentOutOfRangeException: \"{name}\".Substring({i}, {length})"));
    }
    let s: String = chars[i..i + length].iter().collect();
    let t = s.trim();
    let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("FormatException: Convert.ToInt32(\"{s}\")"));
    }
    t.parse().map_err(|e| format!("{e}"))
}

/// SetupBillboardHelper's parse: `BillboardHelper-AAA_RRR:L` as (archive, record, alignment).
pub fn billboard_helper_fields(name: &str) -> Result<(i64, i64, i64), String> {
    Ok((
        helper_field(name, ARCHIVE_START, 3)?,
        helper_field(name, RECORD_START, 3)?,
        helper_field(name, ALIGNMENT_START, 1)?,
    ))
}
/// SetupModelHelper's parse: `ModelHelper-NNNNN:L` as (model, alignment).
pub fn model_helper_fields(name: &str) -> Result<(i64, i64), String> {
    Ok((helper_field(name, ARCHIVE_START, 5)?, helper_field(name, ALIGNMENT_START, 1)?))
}

fn fround(v: f64) -> f64 {
    v as f32 as f64
}
fn up(p: [f64; 3], dy: f64) -> [f64; 3] {
    [p[0], p[1] + dy, p[2]]
}
fn flat_height(tree: &PrefabTree, n: NodeId) -> f64 {
    tree.node(n).component("DaggerfallBillboard").and_then(|b| b["Summary"]["Size"][1].as_f64()).unwrap_or(0.0)
}

/// SetupBillboardHelper.
fn setup_billboard_helper(
    tree: &mut PrefabTree,
    boat: &mut Boat,
    parent: NodeId,
    ctx: &SpawnCtx,
) -> Result<(), String> {
    let (archive, record, align) = billboard_helper_fields(&tree.node(parent).name.clone())?;
    let val = billboard_object(tree, ctx, archive, record, parent);
    tree.node_mut(val).local_position = [0.0; 3];
    tree.node_mut(val).local_scale = [1.0; 3];
    let h = fround(flat_height(tree, val) / 2.0);
    match align {
        1 => tree.node_mut(val).local_position = up([0.0; 3], h),
        2 => tree.node_mut(val).local_position = up([0.0; 3], -h),
        _ => {}
    }
    if archive == LIGHT_ARCHIVE {
        boat.lights.push(add_billboard_light(tree, val));
    }
    Ok(())
}

/// AddBillboardLight: DFU's dungeon light under the lantern, the mod's settings on it (alignment always 0 here).
fn add_billboard_light(tree: &mut PrefabTree, billboard: NodeId) -> NodeId {
    let val = new_child(tree, "DungeonLight(Clone)", billboard);
    let at = tree.position(billboard);
    tree.set_position(val, at);
    let [r, g, b] = LANTERN_COLOR;
    tree.add_component(
        val,
        json!({
            "type": "Light", "enabled": true, "color": [r, g, b, 1.0], "intensity": LANTERN_INTENSITY,
            "range": LANTERN_RANGE, "lightType": "Point", "shadows": "Hard", "shadowStrength": 1, "spotAngle": 140,
        }),
    );
    tree.add_component(
        val,
        json!({ "type": "DaggerfallLight", "enabled": true, "Animate": false, "InteriorLight": false, "lastCityLightsFlag": null }),
    );
    tree.add_component(
        val,
        json!({
            "type": "DungeonLightHandler", "enabled": true, "UnscaledBlockRange": DUNGEON_LIGHT_BLOCK_RANGE,
            "UpdateInSeconds": DUNGEON_LIGHT_UPDATE_S, "timer": 0,
        }),
    );
    val
}

/// SetupModelHelper: the classic model centred on the helper by its renderer's box, then aligned.
fn setup_model_helper(tree: &mut PrefabTree, parent: NodeId, ctx: &SpawnCtx) -> Result<(), String> {
    let (model, align) = model_helper_fields(&tree.node(parent).name.clone())?;
    let val = daggerfall_mesh_object(tree, model as u32, parent);
    tree.node_mut(val).local_position = [0.0; 3];
    tree.node_mut(val).local_scale = [1.0; 3];
    let position = tree.position(val);
    let Some(local) = classic_local_bounds(ctx, model) else { return Ok(()) };
    let b = world_bounds(tree, val, local);
    let lp = tree.node(val).local_position;
    tree.node_mut(val).local_position = std::array::from_fn(|d| lp[d] + position[d] - b.center[d]);
    if align == 1 || align == 2 {
        let e = world_bounds(tree, val, local).extents[1];
        let lp = tree.node(val).local_position;
        tree.node_mut(val).local_position = up(lp, if align == 1 { e } else { -e });
    }
    Ok(())
}

/// SetLights: each lantern's light and its two DFU behaviours on or off, its flat's emission white or black.
pub fn set_lights(tree: &mut PrefabTree, boat: &mut Boat, on: bool) {
    if boat.lights.is_empty() {
        return;
    }
    boat.light_on = on;
    for &l in &boat.lights {
        for ty in ["Light", "DaggerfallLight", "DungeonLightHandler"] {
            if let Some(c) = tree.node_mut(l).component_mut(ty) {
                c["enabled"] = Value::Bool(on);
            }
        }
        let Some(p) = tree.node(l).parent else { continue };
        if let Some(r) = tree.node_mut(p).component_mut("MeshRenderer") {
            r["emissionColor"] = if on { json!([1, 1, 1, 1]) } else { json!([0, 0, 0, 1]) };
        }
    }
}

/// An imported trigger at its holder's origin, its rotation (`rot`) or scale (`scale`) reset as the C# does.
fn trigger(
    tree: &mut PrefabTree,
    ctx: &SpawnCtx,
    model: i64,
    at: NodeId,
    rot: bool,
    scale: bool,
) -> Result<NodeId, String> {
    let t = import_custom_gameobject(tree, ctx, model, at).ok_or_else(|| format!("no trigger prefab {model}"))?;
    let n = tree.node_mut(t);
    n.local_position = [0.0; 3];
    if rot {
        n.local_rotation = [0.0, 0.0, 0.0, 1.0];
    }
    if scale {
        n.local_scale = [1.0; 3];
    }
    Ok(t)
}

/// GetBoatTransforms: every active child, in order, by name, and then into it. The child count is read afresh each
/// step, so what the walk adds under `parent` itself is visited too.
pub fn get_boat_transforms(
    tree: &mut PrefabTree,
    boat: &mut Boat,
    parent: NodeId,
    ctx: &SpawnCtx,
    reinitialize: bool,
) -> Result<(), String> {
    let mut i = 0;
    while i < tree.node(parent).children.len() {
        let child = tree.node(parent).children[i];
        i += 1;
        if !tree.node(child).active_self {
            continue;
        }
        let name = tree.node(child).name.clone();
        let has = |s: &str| name.contains(s);
        if boat.variant_object.is_none() && name == "Variants" {
            boat.variant_object = Some(child);
            let v = tree.node(child).children.get(boat.variant).copied().ok_or_else(|| {
                let n = tree.node(child).children.len();
                format!("Come Sail Away: Transform child out of bounds (variant {} of {n})", boat.variant)
            })?;
            tree.set_active(v, true);
        }
        if has("BillboardHelper") && !reinitialize {
            setup_billboard_helper(tree, boat, child, ctx)?;
        }
        if has("ModelHelper") && !reinitialize {
            setup_model_helper(tree, child, ctx)?;
        }
        if name == "Crewed" {
            boat.crewed = true;
            boat.packable = true;
        }
        if name == "Packable" {
            boat.packable = true;
        }
        let (lp, ls) = (tree.node(child).local_position, tree.node(child).local_scale);
        let m = &mut boat.modifiers;
        if has("Handling") {
            if has("Oar") {
                (m.move_speed_oar, m.move_acceleration_oar) = (lp[0], lp[1]);
                (m.turn_speed_oar, m.turn_acceleration_oar) = (ls[0], ls[1]);
            }
            if has("Sail") {
                (m.move_speed_sail, m.move_acceleration_sail) = (lp[0], lp[1]);
                (m.turn_speed_sail, m.turn_acceleration_sail) = (ls[0], ls[1]);
            }
            if has("Rudder") {
                m.rudder = lp[0];
            }
            if has("Animation") {
                m.animation = lp[0];
            }
        }
        if name == "Cargo" {
            m.cargo_threshold = lp[0];
        }
        if has("Audio") {
            m.audio_volume = 1.0;
            m.audio_range = lp[1];
            m.audio_spatial_blend = lp[2];
        }
        if boat.flag_object.is_none() && name == "FlagObject" {
            boat.flag_object = Some(child);
        }
        if boat.wake_object.is_none() && name == "WakeObject" {
            boat.wake_object = Some(child);
        }
        if boat.drive_trigger.is_none() && name == "DriveTrigger" {
            boat.drive_trigger = Some(trigger(tree, ctx, TRIGGER_DRIVE, child, true, false)?);
        }
        if boat.cargo_trigger.is_none() && name == "CargoTrigger" {
            boat.cargo_trigger = Some(trigger(tree, ctx, TRIGGER_CARGO, child, true, false)?);
        }
        if name == "BoardTrigger" && !reinitialize {
            let t = trigger(tree, ctx, TRIGGER_BOARD, child, true, true)?;
            boat.board_triggers.push(t);
        }
        if name == "DoorTrigger" && !reinitialize {
            let door = tree.node(child).parent.ok_or("a door trigger with no parent")?;
            let t = trigger(tree, ctx, TRIGGER_DOOR, door, true, false)?;
            let collider = tree.node(door).component("MeshCollider").cloned().unwrap_or(Value::Null);
            let b = collider_bounds(tree, ctx, door, &collider).ok_or("a door with no collider box")?;
            let c = tree.inverse_transform_point(t, b.center);
            if let Some(bc) = tree.node_mut(t).component_mut("BoxCollider") {
                bc["m_Center"] = json!({ "x": c[0], "y": c[1], "z": c[2] });
                let s = b.size.map(|v| fround(v + 0.01));
                bc["m_Size"] = json!({ "x": s[0], "y": s[1], "z": s[2] });
            }
            // the C# adds the door's trigger to BoardTriggers; DoorTriggers stays empty (kept)
            boat.board_triggers.push(t);
        }
        if boat.bed_object.is_none() && has("BedObject") {
            let bed = daggerfall_mesh_object(tree, BED_MODEL_ID as u32, child);
            let n = tree.node_mut(bed);
            n.local_position = [0.0; 3];
            n.local_rotation = [0.0, 0.0, 0.0, 1.0];
            if has("0") {
                if let Some(r) = n.component_mut("MeshRenderer") {
                    r["m_Enabled"] = Value::Bool(false);
                }
                if let Some(c) = n.component_mut("MeshCollider") {
                    c["m_Convex"] = Value::Bool(true);
                    c["m_IsTrigger"] = Value::Bool(true);
                }
            }
            boat.bed_object = Some(bed);
        }
        if boat.fire_object.is_none() && name == "FireObject" {
            let fire = billboard_object(tree, ctx, FIRE_OBJECT_FLAT.0, FIRE_OBJECT_FLAT.1, child);
            let h = fround(flat_height(tree, fire) / 4.0);
            let n = tree.node_mut(fire);
            n.local_scale = [0.5; 3];
            n.local_position = up([0.0; 3], h);
            if let Some(r) = n.component_mut("MeshRenderer") {
                r["m_Enabled"] = Value::Bool(false);
            }
            boat.fire_object = Some(fire);
        }
        if boat.variant_trigger.is_none() && name == "VariantTrigger" {
            boat.variant_trigger = Some(trigger(tree, ctx, TRIGGER_VARIANT, child, false, true)?);
        }
        if boat.status_trigger.is_none() && name == "StatusTrigger" {
            boat.status_trigger = Some(trigger(tree, ctx, TRIGGER_STATUS, child, false, true)?);
        }
        if boat.position_trigger.is_none() && name == "PositionTrigger" {
            boat.position_trigger = Some(trigger(tree, ctx, TRIGGER_POSITION, child, false, true)?);
        }
        if boat.drive_position.is_none() && name == "DrivePosition" {
            boat.drive_position = Some(child);
        }
        if boat.rudder_object.is_none() && name == "RudderObject" {
            boat.rudder_object = Some(child);
            tree.add_component(child, json!({ "type": "RudderAnimationEventListener" }));
        }
        if name == "RudderEffect" && !reinitialize {
            boat.rudder_emitters.push(child);
        }
        if name == "OarEffect" && !reinitialize {
            boat.oar_particles.push(child);
        }
        if boat.idle_object.is_none() && name == "IdleObject" {
            boat.idle_object = Some(child);
        }
        if boat.active_object.is_none() && name == "ActiveObject" {
            boat.active_object = Some(child);
        }
        if has("Boom") {
            boat.booms.push(child);
        }
        if has("Sail") && !has("Skelly") && !has("Mesh") && !has("Bones") && !has("Handling") {
            boat.sails.push(child);
            if has("Small") {
                boat.sails_small.push(child);
            } else if has("Large") {
                boat.sails_large.push(child);
            }
            if has("Square") {
                boat.sails_square.push(child);
            } else if has("Lateen") {
                boat.sails_lateen.push(child);
            } else if has("Gaff") {
                boat.sails_gaff.push(child);
            } else if has("Stay") {
                boat.sails_stay.push(child);
            }
        }
        let node = tree.node(child);
        if node.component("SkinnedMeshRenderer").is_some() && node.component("ApplyGameTextures").is_none() {
            skinned_holder(tree, child);
        }
        get_boat_transforms(tree, boat, child, ctx, reinitialize)?;
    }
    Ok(())
}

/// ApplyGameTextures.Awake on a skinned renderer's node, then FixDeformations.Awake on a new child that holds its bake.
fn skinned_holder(tree: &mut PrefabTree, child: NodeId) {
    let script = tree.add_component(child, json!({ "type": "ApplyGameTextures", "hasAppliedMaterials": false }));
    let names: Vec<String> = tree.node(child).children.iter().map(|&c| tree.node(c).name.clone()).collect();
    let n = tree.node_mut(child);
    let smr = n.component_index("SkinnedMeshRenderer").expect("checked by the caller");
    let shared: Vec<Value> = match n.components[smr].get("materials").and_then(Value::as_array) {
        Some(m) => m.clone(),
        None => dfo_scene::sail_away::models::bundle_slots(&n.components[smr]).iter().map(slot_json).collect(),
    };
    // a name that will not parse, or a child that is not there, is the C#'s exception: the slots stay as they were
    let mut applied: Option<Vec<Value>> = Some(shared.clone());
    if !names.is_empty() {
        applied = (0..shared.len())
            .map(|i| names.get(i).and_then(|s| game_texture_from_name(s)).map(|s| slot_json(&s)))
            .collect();
    }
    if let Some(m) = applied {
        n.components[smr]["materials"] = Value::Array(m);
        n.components[script]["hasAppliedMaterials"] = Value::Bool(true);
    }
    let holder = tree.add(Node::new(NEW_GAME_OBJECT));
    tree.set_parent_keep_world(holder, Some(child)).expect("a new node hangs anywhere");
    let h = tree.node_mut(holder);
    h.local_position = [0.0; 3];
    h.local_rotation = [0.0, 0.0, 0.0, 1.0];
    let cadence = tree.node(child).component("BakeCadence").cloned();
    let mut fix = json!({ "type": "FixDeformations", "interval": 0.1, "timer": cadence.as_ref().and_then(|c| c["timer"].as_f64()).unwrap_or(0.0) });
    if cadence.as_ref().is_some_and(|c| c["everyFrame"] == true) {
        fix["everyFrame"] = Value::Bool(true);
    }
    tree.add_component(holder, fix);
    let skinned = tree.node_mut(child).component_mut("SkinnedMeshRenderer").expect("checked by the caller");
    skinned["m_Enabled"] = Value::Bool(false);
    let materials = match skinned.get("materials").and_then(Value::as_array) {
        Some(m) => m.clone(),
        None => dfo_scene::sail_away::models::bundle_slots(skinned).iter().map(slot_json).collect(),
    };
    tree.add_component(holder, json!({ "type": "MeshFilter", "m_Mesh": null, "baked": true }));
    tree.add_component(holder, json!({ "type": "MeshRenderer", "m_Enabled": true, "materials": materials }));
}

/// SpawnBoat: the boat's root at the origin, the hull's prefab under it, the five nodes off the hull collider's box,
/// the walk, the idle object shown, the lights set, the three audio sources and the cargo.
pub fn spawn_boat(tree: &mut PrefabTree, boat: &mut Boat, ctx: &SpawnCtx) -> Result<NodeId, String> {
    let root = tree.add(Node::new("Boat"));
    boat.game_object = Some(root);
    let id = FIRST_HULL_MODEL_ID + boat.hull;
    let val = import_custom_gameobject(tree, ctx, id, root).ok_or(format!("Come Sail Away: no hull prefab {id}"))?;
    tree.node_mut(val).local_position = [0.0; 3];
    tree.node_mut(val).local_rotation = [0.0, 0.0, 0.0, 1.0];
    let (mn, mc) = tree.component_in_children(val, "MeshCollider").ok_or("a hull with no mesh collider")?;
    boat.mesh_collider = Some((mn, mc));
    boat.mesh_object = Some(mn);
    boat.mesh_object_offset = tree.node(mn).local_position;
    let collider = tree.node(mn).components[mc].clone();
    let b = collider_bounds(tree, ctx, mn, &collider).ok_or("a hull collider with no box")?;
    let (c, e) = (b.center, b.extents);
    let at = [
        ("Center", c),
        ("Fore", [c[0], c[1], c[2] + e[2]]),
        ("Aft", [c[0], c[1], c[2] - e[2]]),
        ("Starboard", [c[0] + e[0], c[1], c[2]]),
        ("Port", [c[0] - e[0], c[1], c[2]]),
    ];
    for (i, (name, p)) in at.into_iter().enumerate() {
        let n = new_child(tree, name, root);
        tree.node_mut(n).local_position = p;
        boat.nodes[i] = Some(n);
        boat.node_tile_map_indices[i] = -1;
    }
    get_boat_transforms(tree, boat, root, ctx, false)?;
    // shortcut: the sails are not stowed (CrossFade("Stowed")): no Animator runtime yet; stow them when one is.
    let (idle, active) = (boat.idle_object.ok_or("no IdleObject")?, boat.active_object.ok_or("no ActiveObject")?);
    tree.set_active(idle, true);
    tree.set_active(active, false);
    let on = boat.light_on;
    set_lights(tree, boat, on);
    let reach = mesh_local_bounds(ctx.prefabs, &collider["m_Mesh"]).ok_or("the hull's mesh has no box")?.1[2];
    let min = fround(reach * 0.5);
    for (name, clip, slot) in
        [("BoatSFXSlow", AUDIO_CLIPS[0], &mut boat.audio_slow), ("BoatSFXFast", AUDIO_CLIPS[1], &mut boat.audio_fast)]
    {
        let go = new_child(tree, name, root);
        tree.node_mut(go).local_position = [0.0; 3];
        tree.add_component(
            go,
            json!({
                "type": "AudioSource", "clip": clip, "loop": true, "spatialBlend": 1, "minDistance": min,
                "maxDistance": fround(min * 2.0), "volume": 1, "isPlaying": false,
            }),
        );
        *slot = Some(go);
    }
    let one = new_child(tree, "BoatSFXOneShot", root);
    tree.node_mut(one).local_position = [0.0; 3];
    tree.add_component(one, json!({ "type": "AudioSource" }));
    tree.add_component(one, json!({ "type": "DaggerfallAudioSource" }));
    boat.audio_one_shot = Some(one);
    let cargo = new_child(tree, "BoatCargo", root);
    tree.node_mut(cargo).local_position = [0.0; 3];
    tree.add_component(
        cargo,
        json!({ "type": "DaggerfallLoot", "ContainerImage": CARGO_CONTAINER_IMAGE, "playerOwned": true, "Items": [] }),
    );
    boat.cargo = Some(cargo);
    Ok(root)
}

/// SetBoatVariant: ApplyBoatVariant (each variant object on only at the variant) and ReinitializeBoat (the sails,
/// booms and flag found again).
pub fn set_boat_variant(tree: &mut PrefabTree, boat: &mut Boat, variant: usize, ctx: &SpawnCtx) -> Result<(), String> {
    boat.variant = variant;
    let Some(v) = boat.variant_object else { return Ok(()) };
    for (i, c) in tree.node(v).children.clone().into_iter().enumerate() {
        tree.set_active(c, i == variant);
    }
    for list in [
        &mut boat.sails,
        &mut boat.sails_gaff,
        &mut boat.sails_large,
        &mut boat.sails_lateen,
        &mut boat.sails_small,
        &mut boat.sails_square,
        &mut boat.sails_stay,
        &mut boat.booms,
    ] {
        list.clear();
    }
    boat.flag_object = None;
    let root = boat.game_object.ok_or("a boat not spawned")?;
    get_boat_transforms(tree, boat, root, ctx, true)
}

/// boatAssetNeeds: the flats (archive, record) and classic models a hull's spawn reads from ARENA2, in first-seen
/// order, so the host loads them first.
pub fn boat_asset_needs(prefabs: &ModPrefabs, hull: i64) -> (Vec<(i64, i64)>, Vec<i64>) {
    let (mut flats, mut models) = (Vec::new(), Vec::new());
    fn push<T: PartialEq>(v: &mut Vec<T>, x: T) {
        if !v.contains(&x) {
            v.push(x);
        }
    }
    fn visit(n: &Value, flats: &mut Vec<(i64, i64)>, models: &mut Vec<i64>) {
        let name = n["name"].as_str().unwrap_or("");
        // a name SpawnBoat will throw on needs nothing loaded
        if name.contains("BillboardHelper") {
            if let Ok((a, r, _)) = billboard_helper_fields(name) {
                push(flats, (a, r));
            }
        }
        if name.contains("ModelHelper") {
            if let Ok((m, _)) = model_helper_fields(name) {
                push(models, m);
            }
        }
        if name.contains("BedObject") {
            push(models, BED_MODEL_ID);
        }
        if name == "FireObject" {
            push(flats, FIRE_OBJECT_FLAT);
        }
        for c in n["children"].as_array().into_iter().flatten() {
            visit(c, flats, models);
        }
    }
    if let Some(t) = prefabs.prefabs.get(&(FIRST_HULL_MODEL_ID + hull)) {
        visit(t, &mut flats, &mut models);
    }
    (flats, models)
}

/// A boat built in the pool's tree and added to it: her root, her hull's mesh node and her lanterns as the pool reads
/// them. Answers her pool handle and her Boat (the helm's, the triggers', the sails' nodes).
pub fn spawn_into(
    pool: &mut BoatPool,
    kind: BoatKind,
    hull: i64,
    variant: usize,
    uid: Option<String>,
    ctx: &SpawnCtx,
) -> Result<(BoatId, Boat), String> {
    let mut boat = Boat::new(hull, variant);
    let root = spawn_boat(&mut pool.tree, &mut boat, ctx)?;
    let lights = (boat.lights.iter())
        .map(|&node| BoatLight {
            node,
            lantern: Lantern {
                enabled: boat.light_on,
                active: pool.tree.active_in_hierarchy(node),
                city_light: Some(CityLight { interior: false, last_flag: None }),
                handler_timer: Some(0.0),
                position: pool.tree.position(node),
            },
            range: LANTERN_RANGE,
            color: LANTERN_COLOR,
            intensity: LANTERN_INTENSITY,
        })
        .collect();
    let pb = PoolBoat { root, mesh_object: boat.mesh_object, lights, fade: 1.0, hull, uid, conceal: None };
    Ok((pool.add(kind, pb), boat))
}
