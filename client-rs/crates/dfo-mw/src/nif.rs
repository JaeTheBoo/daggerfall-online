//! NetImmerse NIF reader for Morrowind-era files (version 4.0.0.2 only), ported from
//! src/formats/morrowind/mwNifFile.js. A 4.0.0.2 record carries no size, so an unknown type makes the rest of the
//! stream unreadable: the reader is strict and names the type and record index.
//!
//! Records serialize to the same JSON shape as the JS reader's objects (the conformance test hashes both), so field
//! names follow the JS. Matrices are row-major 3x3.
use serde::Serialize;

pub const MW_NIF_VERSION: u32 = 0x0400_0002;
pub type Ref = i32;

/// NIF key interpolation types.
pub mod key_type {
    pub const LINEAR: u32 = 1;
    pub const QUADRATIC: u32 = 2;
    pub const TBC: u32 = 3;
    pub const XYZ: u32 = 4;
    pub const CONSTANT: u32 = 5;
}

/// Texture slot indices inside NiTexturingProperty.textures.
pub mod tex_slot {
    pub const BASE: usize = 0;
    pub const BUMP: usize = 5;
}

struct Stream<'a> {
    b: &'a [u8],
    pos: usize,
}

type R<T> = Result<T, String>;

impl Stream<'_> {
    fn take<const N: usize>(&mut self) -> R<[u8; N]> {
        let s = self
            .b
            .get(self.pos..self.pos + N)
            .ok_or_else(|| "Offset is outside the bounds of the DataView".to_string())?;
        self.pos += N;
        Ok(s.try_into().unwrap())
    }
    fn u8(&mut self) -> R<u8> {
        Ok(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> R<u16> {
        Ok(u16::from_le_bytes(self.take()?))
    }
    fn i16(&mut self) -> R<i16> {
        Ok(i16::from_le_bytes(self.take()?))
    }
    fn u32(&mut self) -> R<u32> {
        Ok(u32::from_le_bytes(self.take()?))
    }
    fn i32(&mut self) -> R<i32> {
        Ok(i32::from_le_bytes(self.take()?))
    }
    fn f32(&mut self) -> R<f32> {
        Ok(f32::from_le_bytes(self.take()?))
    }
    /// 32-bit bool as used throughout 4.0.0.2.
    fn bool(&mut self) -> R<bool> {
        Ok(self.u32()? != 0)
    }
    /// u32 length-prefixed latin1 string.
    fn string(&mut self) -> R<String> {
        let len = self.u32()? as usize;
        if len > 0xffff || self.pos + len > self.b.len() {
            return Err(format!("NIF: implausible string length {len} at {}", self.pos - 4));
        }
        let s = self.b[self.pos..self.pos + len].iter().map(|&c| c as char).collect();
        self.pos += len;
        Ok(s)
    }
    fn vec3(&mut self) -> R<[f32; 3]> {
        Ok([self.f32()?, self.f32()?, self.f32()?])
    }
    fn vec4(&mut self) -> R<[f32; 4]> {
        Ok([self.f32()?, self.f32()?, self.f32()?, self.f32()?])
    }
    fn mat33(&mut self) -> R<[f32; 9]> {
        let mut m = [0.0; 9];
        for v in &mut m {
            *v = self.f32()?;
        }
        Ok(m)
    }
    fn reference(&mut self) -> R<Ref> {
        self.i32()
    }
    fn ref_list(&mut self) -> R<Vec<Ref>> {
        let n = self.u32()?;
        (0..n).map(|_| self.reference()).collect()
    }
    fn f32s(&mut self, n: usize) -> R<Vec<f32>> {
        (0..n).map(|_| self.f32()).collect()
    }
    fn u16s(&mut self, n: usize) -> R<Vec<u16>> {
        (0..n).map(|_| self.u16()).collect()
    }
    fn u8s(&mut self, n: usize) -> R<Vec<u8>> {
        let s = self
            .b
            .get(self.pos..self.pos + n)
            .ok_or_else(|| "Offset is outside the bounds of the DataView".to_string())?;
        self.pos += n;
        Ok(s.to_vec())
    }
}

// --- shared bases ---------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(untagged)]
pub enum KeyValue {
    Scalar(f32),
    Vector(Vec<f32>),
}

impl KeyValue {
    pub fn scalar(&self) -> f32 {
        match self {
            KeyValue::Scalar(v) => *v,
            KeyValue::Vector(v) => v[0],
        }
    }
    pub fn axis(&self, i: usize) -> f32 {
        match self {
            KeyValue::Scalar(v) => *v,
            KeyValue::Vector(v) => v[i],
        }
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Key {
    pub time: f32,
    pub value: KeyValue,
    #[serde(rename = "inTan", skip_serializing_if = "Option::is_none")]
    pub in_tan: Option<KeyValue>,
    #[serde(rename = "outTan", skip_serializing_if = "Option::is_none")]
    pub out_tan: Option<KeyValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tbc: Option<[f32; 3]>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Default)]
pub struct KeyGroup {
    #[serde(rename = "type")]
    pub kind: u32,
    pub keys: Vec<Key>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TimeController {
    pub next: Ref,
    pub flags: u16,
    pub frequency: f32,
    pub phase: f32,
    #[serde(rename = "startTime")]
    pub start_time: f32,
    #[serde(rename = "stopTime")]
    pub stop_time: f32,
    pub target: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ObjectNet {
    pub name: String,
    pub extra: Ref,
    pub controller: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Bounds {
    Sphere { center: [f32; 3], radius: f32 },
    Box { center: [f32; 3], axes: [f32; 9], extents: [f32; 3] },
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AvObject {
    #[serde(flatten)]
    pub net: ObjectNet,
    pub flags: u16,
    pub translation: [f32; 3],
    pub rotation: [f32; 9],
    pub scale: f32,
    pub velocity: [f32; 3],
    pub properties: Vec<Ref>,
    pub bounds: Option<Bounds>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Node {
    #[serde(flatten)]
    pub av: AvObject,
    pub children: Vec<Ref>,
    pub effects: Vec<Ref>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct LodLevel {
    pub near: f32,
    pub far: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SwitchNode {
    #[serde(flatten)]
    pub node: Node,
    pub index: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct LodNode {
    #[serde(flatten)]
    pub node: Node,
    pub index: u32,
    #[serde(rename = "lodCenter")]
    pub lod_center: [f32; 3],
    #[serde(rename = "lodLevels")]
    pub lod_levels: Vec<LodLevel>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SortAdjustNode {
    #[serde(flatten)]
    pub node: Node,
    #[serde(rename = "sortingMode")]
    pub sorting_mode: u32,
    pub accumulator: Ref,
}

/// NiTriShape, NiTriStrips, NiLines and the three particle geometries: an AV object with its data and skin.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Shape {
    #[serde(flatten)]
    pub av: AvObject,
    pub data: Ref,
    pub skin: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct GeometryData {
    #[serde(rename = "numVertices")]
    pub num_vertices: u16,
    pub vertices: Option<Vec<f32>>,
    pub normals: Option<Vec<f32>>,
    pub center: [f32; 3],
    pub radius: f32,
    pub colors: Option<Vec<f32>>,
    #[serde(rename = "uvSets")]
    pub uv_sets: Vec<Vec<f32>>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TriShapeData {
    #[serde(flatten)]
    pub geom: GeometryData,
    #[serde(rename = "numTriangles")]
    pub num_triangles: u16,
    pub triangles: Vec<u16>,
    #[serde(rename = "matchGroups")]
    pub match_groups: Vec<Vec<u16>>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TriStripsData {
    #[serde(flatten)]
    pub geom: GeometryData,
    #[serde(rename = "numTriangles")]
    pub num_triangles: u16,
    #[serde(rename = "stripLengths")]
    pub strip_lengths: Vec<u16>,
    pub strips: Vec<Vec<u16>>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct LinesData {
    #[serde(flatten)]
    pub geom: GeometryData,
    pub lines: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ParticlesData {
    #[serde(flatten)]
    pub geom: GeometryData,
    #[serde(rename = "numParticles")]
    pub num_particles: u16,
    #[serde(rename = "particleRadius")]
    pub particle_radius: f32,
    #[serde(rename = "numActive")]
    pub num_active: u16,
    pub sizes: Option<Vec<f32>>,
    /// NiRotatingParticlesData only: absent elsewhere, null when the file has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotations: Option<Option<Vec<f32>>>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SkinInstance {
    pub data: Ref,
    #[serde(rename = "skeletonRoot")]
    pub skeleton_root: Ref,
    pub bones: Vec<Ref>,
}

/// A NIF transform: row-major rotation, translation, uniform scale.
#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct Xform {
    pub rotation: [f32; 9],
    pub translation: [f32; 3],
    pub scale: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SkinBone {
    pub transform: Xform,
    pub center: [f32; 3],
    pub radius: f32,
    pub indices: Vec<u16>,
    pub weights: Vec<f32>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SkinData {
    pub transform: Xform,
    pub partitions: Ref,
    pub bones: Vec<SkinBone>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct MaterialProperty {
    #[serde(flatten)]
    pub net: ObjectNet,
    pub flags: u16,
    pub ambient: [f32; 3],
    pub diffuse: [f32; 3],
    pub specular: [f32; 3],
    pub emissive: [f32; 3],
    pub glossiness: f32,
    pub alpha: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TexDesc {
    pub source: Ref,
    #[serde(rename = "clampMode")]
    pub clamp_mode: u32,
    #[serde(rename = "filterMode")]
    pub filter_mode: u32,
    #[serde(rename = "uvSet")]
    pub uv_set: u32,
    #[serde(rename = "ps2L")]
    pub ps2_l: i16,
    #[serde(rename = "ps2K")]
    pub ps2_k: i16,
    pub unknown: u16,
    #[serde(rename = "lumaScale", skip_serializing_if = "Option::is_none")]
    pub luma_scale: Option<f32>,
    #[serde(rename = "lumaOffset", skip_serializing_if = "Option::is_none")]
    pub luma_offset: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matrix: Option<[f32; 4]>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TexturingProperty {
    #[serde(flatten)]
    pub net: ObjectNet,
    pub flags: u16,
    #[serde(rename = "applyMode")]
    pub apply_mode: u32,
    pub textures: Vec<Option<TexDesc>>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SourceTexture {
    #[serde(flatten)]
    pub net: ObjectNet,
    pub external: bool,
    #[serde(rename = "fileName")]
    pub file_name: Option<String>,
    #[serde(rename = "pixelData")]
    pub pixel_data: Ref,
    #[serde(rename = "hasData", skip_serializing_if = "Option::is_none")]
    pub has_data: Option<bool>,
    #[serde(rename = "pixelLayout")]
    pub pixel_layout: u32,
    #[serde(rename = "useMipmaps")]
    pub use_mipmaps: u32,
    #[serde(rename = "alphaFormat")]
    pub alpha_format: u32,
    #[serde(rename = "isStatic")]
    pub is_static: u8,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AlphaProperty {
    #[serde(flatten)]
    pub net: ObjectNet,
    pub flags: u16,
    pub threshold: u8,
}

/// NiZBufferProperty, NiShadeProperty, NiDitherProperty, NiSpecularProperty, NiWireframeProperty.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct FlagsProperty {
    #[serde(flatten)]
    pub net: ObjectNet,
    pub flags: u16,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VertexColorProperty {
    #[serde(flatten)]
    pub net: ObjectNet,
    pub flags: u16,
    #[serde(rename = "vertexMode")]
    pub vertex_mode: u32,
    #[serde(rename = "lightingMode")]
    pub lighting_mode: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct StencilProperty {
    #[serde(flatten)]
    pub net: ObjectNet,
    pub flags: u16,
    pub enabled: u8,
    #[serde(rename = "compareFunc")]
    pub compare_func: u32,
    #[serde(rename = "stencilRef")]
    pub stencil_ref: u32,
    pub mask: u32,
    #[serde(rename = "failAction")]
    pub fail_action: u32,
    #[serde(rename = "zfailAction")]
    pub zfail_action: u32,
    #[serde(rename = "zpassAction")]
    pub zpass_action: u32,
    #[serde(rename = "drawMode")]
    pub draw_mode: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct FogProperty {
    #[serde(flatten)]
    pub net: ObjectNet,
    pub flags: u16,
    #[serde(rename = "fogDepth")]
    pub fog_depth: f32,
    #[serde(rename = "fogColor")]
    pub fog_color: [f32; 3],
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Frustum {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    pub near: f32,
    pub far: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Viewport {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Camera {
    #[serde(flatten)]
    pub av: AvObject,
    pub frustum: Frustum,
    pub viewport: Viewport,
    #[serde(rename = "lodAdjust")]
    pub lod_adjust: f32,
    pub scene: Ref,
    #[serde(rename = "screenPolygons")]
    pub screen_polygons: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ExtraHead {
    pub next: Ref,
    #[serde(rename = "recordSize")]
    pub record_size: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct StringExtraData {
    #[serde(flatten)]
    pub head: ExtraHead,
    pub string: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TextKey {
    pub time: f32,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TextKeyExtraData {
    #[serde(flatten)]
    pub head: ExtraHead,
    pub keys: Vec<TextKey>,
}

/// The bare NiExtraData (opaque payload), NiBinaryExtraData.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct BytesExtraData {
    #[serde(flatten)]
    pub head: ExtraHead,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VertWeightsExtraData {
    #[serde(flatten)]
    pub head: ExtraHead,
    pub weights: Vec<f32>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct BooleanExtraData {
    #[serde(flatten)]
    pub head: ExtraHead,
    #[serde(rename = "booleanData")]
    pub boolean_data: u8,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct IntegerExtraData {
    #[serde(flatten)]
    pub head: ExtraHead,
    #[serde(rename = "integerData")]
    pub integer_data: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VectorExtraData {
    #[serde(flatten)]
    pub head: ExtraHead,
    #[serde(rename = "vectorData")]
    pub vector_data: [f32; 4],
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct StringsExtraData {
    #[serde(flatten)]
    pub head: ExtraHead,
    pub strings: Vec<String>,
}

/// A controller with one data ref: keyframe, alpha, material colour, vis, roll, light colour.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DataController {
    #[serde(flatten)]
    pub ctl: TimeController,
    pub data: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct FlipController {
    #[serde(flatten)]
    pub ctl: TimeController,
    #[serde(rename = "textureSlot")]
    pub texture_slot: u32,
    #[serde(rename = "accumTime")]
    pub accum_time: f32,
    pub delta: f32,
    pub sources: Vec<Ref>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct GeomMorpherController {
    #[serde(flatten)]
    pub ctl: TimeController,
    pub data: Ref,
    #[serde(rename = "alwaysUpdate")]
    pub always_update: u8,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct UvController {
    #[serde(flatten)]
    pub ctl: TimeController,
    #[serde(rename = "textureSet")]
    pub texture_set: u16,
    pub data: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct LookAtController {
    #[serde(flatten)]
    pub ctl: TimeController,
    #[serde(rename = "lookAt")]
    pub look_at: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PathController {
    #[serde(flatten)]
    pub ctl: TimeController,
    #[serde(rename = "bankDir")]
    pub bank_dir: i32,
    #[serde(rename = "maxBankAngle")]
    pub max_bank_angle: f32,
    pub smoothing: f32,
    #[serde(rename = "followAxis")]
    pub follow_axis: i16,
    #[serde(rename = "pathData")]
    pub path_data: Ref,
    #[serde(rename = "percentData")]
    pub percent_data: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct BoneLodController {
    #[serde(flatten)]
    pub ctl: TimeController,
    pub lod: u32,
    #[serde(rename = "numNodeGroups")]
    pub num_node_groups: u32,
    #[serde(rename = "nodeGroups")]
    pub node_groups: Vec<Vec<Ref>>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Particle {
    pub velocity: [f32; 3],
    #[serde(rename = "rotationAxis")]
    pub rotation_axis: [f32; 3],
    pub age: f32,
    #[serde(rename = "lifeSpan")]
    pub life_span: f32,
    #[serde(rename = "lastUpdate")]
    pub last_update: f32,
    #[serde(rename = "spawnGeneration")]
    pub spawn_generation: u16,
    pub code: u16,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ParticleSystemController {
    #[serde(flatten)]
    pub ctl: TimeController,
    pub speed: f32,
    #[serde(rename = "speedVariation")]
    pub speed_variation: f32,
    pub declination: f32,
    #[serde(rename = "declinationVariation")]
    pub declination_variation: f32,
    #[serde(rename = "planarAngle")]
    pub planar_angle: f32,
    #[serde(rename = "planarAngleVariation")]
    pub planar_angle_variation: f32,
    #[serde(rename = "initialNormal")]
    pub initial_normal: [f32; 3],
    #[serde(rename = "initialColor")]
    pub initial_color: [f32; 4],
    #[serde(rename = "initialSize")]
    pub initial_size: f32,
    #[serde(rename = "emitStartTime")]
    pub emit_start_time: f32,
    #[serde(rename = "emitStopTime")]
    pub emit_stop_time: f32,
    #[serde(rename = "resetParticleSystem")]
    pub reset_particle_system: u8,
    #[serde(rename = "birthRate")]
    pub birth_rate: f32,
    pub lifetime: f32,
    #[serde(rename = "lifetimeVariation")]
    pub lifetime_variation: f32,
    #[serde(rename = "useBirthRate")]
    pub use_birth_rate: u8,
    #[serde(rename = "spawnOnDeath")]
    pub spawn_on_death: u8,
    #[serde(rename = "emitterDimensions")]
    pub emitter_dimensions: [f32; 3],
    pub emitter: Ref,
    #[serde(rename = "numSpawnGenerations")]
    pub num_spawn_generations: u16,
    #[serde(rename = "percentageSpawned")]
    pub percentage_spawned: f32,
    #[serde(rename = "spawnMultiplier")]
    pub spawn_multiplier: u16,
    #[serde(rename = "spawnSpeedChaos")]
    pub spawn_speed_chaos: f32,
    #[serde(rename = "spawnDirChaos")]
    pub spawn_dir_chaos: f32,
    #[serde(rename = "numValid")]
    pub num_valid: u16,
    pub particles: Vec<Particle>,
    #[serde(rename = "emitterModifier")]
    pub emitter_modifier: Ref,
    #[serde(rename = "particleModifier")]
    pub particle_modifier: Ref,
    #[serde(rename = "particleCollider")]
    pub particle_collider: Ref,
    #[serde(rename = "staticTargetBound")]
    pub static_target_bound: u8,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ModifierHead {
    pub next: Ref,
    pub controller: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Gravity {
    #[serde(flatten)]
    pub head: ModifierHead,
    pub decay: f32,
    pub force: f32,
    #[serde(rename = "fieldType")]
    pub field_type: u32,
    pub position: [f32; 3],
    pub direction: [f32; 3],
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ParticleBomb {
    #[serde(flatten)]
    pub head: ModifierHead,
    pub decay: f32,
    pub duration: f32,
    #[serde(rename = "deltaV")]
    pub delta_v: f32,
    pub start: f32,
    #[serde(rename = "decayType")]
    pub decay_type: u32,
    pub position: [f32; 3],
    pub direction: [f32; 3],
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ParticleColorModifier {
    #[serde(flatten)]
    pub head: ModifierHead,
    #[serde(rename = "colorData")]
    pub color_data: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ParticleGrowFade {
    #[serde(flatten)]
    pub head: ModifierHead,
    pub grow: f32,
    pub fade: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ParticleRotation {
    #[serde(flatten)]
    pub head: ModifierHead,
    #[serde(rename = "randomInitialAxis")]
    pub random_initial_axis: u8,
    #[serde(rename = "initialAxis")]
    pub initial_axis: [f32; 3],
    #[serde(rename = "rotationSpeed")]
    pub rotation_speed: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Plane {
    pub normal: [f32; 3],
    pub constant: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PlanarCollider {
    #[serde(flatten)]
    pub head: ModifierHead,
    pub bounce: f32,
    pub height: f32,
    pub width: f32,
    pub position: [f32; 3],
    #[serde(rename = "xVector")]
    pub x_vector: [f32; 3],
    #[serde(rename = "yVector")]
    pub y_vector: [f32; 3],
    pub plane: Plane,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SphericalCollider {
    #[serde(flatten)]
    pub head: ModifierHead,
    pub bounce: f32,
    pub radius: f32,
    pub position: [f32; 3],
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct KeyframeData {
    #[serde(rename = "rotationType")]
    pub rotation_type: u32,
    #[serde(rename = "rotationKeys")]
    pub rotation_keys: Vec<Key>,
    #[serde(rename = "xyzRotations")]
    pub xyz_rotations: Option<[KeyGroup; 3]>,
    #[serde(rename = "axisOrder", skip_serializing_if = "Option::is_none")]
    pub axis_order: Option<u32>,
    pub translations: KeyGroup,
    pub scales: KeyGroup,
}

/// NiFloatData, NiPosData, NiColorData, NiBoolData.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct KeyData {
    pub data: KeyGroup,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct UvData {
    pub groups: [KeyGroup; 4],
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VisKey {
    pub time: f32,
    pub value: u8,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VisData {
    pub keys: Vec<VisKey>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Morph {
    pub keys: KeyGroup,
    pub vectors: Vec<f32>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct MorphData {
    #[serde(rename = "numVertices")]
    pub num_vertices: u32,
    #[serde(rename = "relativeTargets")]
    pub relative_targets: u8,
    pub morphs: Vec<Morph>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Palette {
    #[serde(rename = "hasAlpha")]
    pub has_alpha: u8,
    #[serde(rename = "numEntries")]
    pub num_entries: u32,
    pub palette: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct MipmapInfo {
    pub width: u32,
    pub height: u32,
    pub offset: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PixelData {
    #[serde(rename = "pixelFormat")]
    pub pixel_format: u32,
    #[serde(rename = "redMask")]
    pub red_mask: u32,
    #[serde(rename = "greenMask")]
    pub green_mask: u32,
    #[serde(rename = "blueMask")]
    pub blue_mask: u32,
    #[serde(rename = "alphaMask")]
    pub alpha_mask: u32,
    #[serde(rename = "bitsPerPixel")]
    pub bits_per_pixel: u32,
    #[serde(rename = "oldFastCompare")]
    pub old_fast_compare: Vec<u8>,
    pub palette: Ref,
    #[serde(rename = "bytesPerPixel")]
    pub bytes_per_pixel: u32,
    pub mipmaps: Vec<MipmapInfo>,
    pub pixels: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DynamicEffect {
    #[serde(flatten)]
    pub av: AvObject,
    #[serde(rename = "affectedNodePointers")]
    pub affected_node_pointers: Vec<u32>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Light {
    #[serde(flatten)]
    pub effect: DynamicEffect,
    pub dimmer: f32,
    pub ambient: [f32; 3],
    pub diffuse: [f32; 3],
    pub specular: [f32; 3],
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PointLight {
    #[serde(flatten)]
    pub light: Light,
    #[serde(rename = "constantAttenuation")]
    pub constant_attenuation: f32,
    #[serde(rename = "linearAttenuation")]
    pub linear_attenuation: f32,
    #[serde(rename = "quadraticAttenuation")]
    pub quadratic_attenuation: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SpotLight {
    #[serde(flatten)]
    pub point: PointLight,
    #[serde(rename = "outerSpotAngle")]
    pub outer_spot_angle: f32,
    pub exponent: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TextureEffect {
    #[serde(flatten)]
    pub effect: DynamicEffect,
    #[serde(rename = "modelProjectionMatrix")]
    pub model_projection_matrix: [f32; 9],
    #[serde(rename = "modelProjectionTranslation")]
    pub model_projection_translation: [f32; 3],
    #[serde(rename = "textureFiltering")]
    pub texture_filtering: u32,
    #[serde(rename = "textureClamping")]
    pub texture_clamping: u32,
    #[serde(rename = "textureType")]
    pub texture_type: u32,
    #[serde(rename = "coordinateGenerationType")]
    pub coordinate_generation_type: u32,
    #[serde(rename = "sourceTexture")]
    pub source_texture: Ref,
    #[serde(rename = "enablePlane")]
    pub enable_plane: u8,
    pub plane: Plane,
    #[serde(rename = "ps2L")]
    pub ps2_l: i16,
    #[serde(rename = "ps2K")]
    pub ps2_k: i16,
    pub unknown: u16,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SequenceBlock {
    #[serde(rename = "targetName")]
    pub target_name: String,
    pub controller: Ref,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Sequence {
    pub name: String,
    #[serde(rename = "accumRootName")]
    pub accum_root_name: String,
    #[serde(rename = "textKeys")]
    pub text_keys: Ref,
    pub blocks: Vec<SequenceBlock>,
}

/// One record's body; the record's type name rides beside it on [`Record`].
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(untagged)]
pub enum Body {
    Node(Node),
    SwitchNode(SwitchNode),
    LodNode(LodNode),
    SortAdjustNode(SortAdjustNode),
    Shape(Shape),
    TriShapeData(TriShapeData),
    TriStripsData(TriStripsData),
    LinesData(LinesData),
    ParticlesData(ParticlesData),
    SkinInstance(SkinInstance),
    SkinData(SkinData),
    Material(MaterialProperty),
    Texturing(TexturingProperty),
    SourceTexture(SourceTexture),
    Alpha(AlphaProperty),
    Flags(FlagsProperty),
    VertexColor(VertexColorProperty),
    Stencil(StencilProperty),
    Fog(FogProperty),
    Camera(Camera),
    StringExtra(StringExtraData),
    TextKeys(TextKeyExtraData),
    BytesExtra(BytesExtraData),
    VertWeights(VertWeightsExtraData),
    BooleanExtra(BooleanExtraData),
    IntegerExtra(IntegerExtraData),
    VectorExtra(VectorExtraData),
    StringsExtra(StringsExtraData),
    SequenceStreamHelper(ObjectNet),
    Controller(TimeController),
    DataController(DataController),
    Flip(FlipController),
    GeomMorpher(GeomMorpherController),
    Uv(UvController),
    LookAt(LookAtController),
    Path(PathController),
    BoneLod(BoneLodController),
    ParticleSystem(Box<ParticleSystemController>),
    Gravity(Gravity),
    Bomb(ParticleBomb),
    ColorModifier(ParticleColorModifier),
    GrowFade(ParticleGrowFade),
    Rotation(ParticleRotation),
    PlanarCollider(PlanarCollider),
    SphericalCollider(SphericalCollider),
    KeyframeData(KeyframeData),
    KeyData(KeyData),
    UvData(UvData),
    VisData(VisData),
    MorphData(MorphData),
    Palette(Palette),
    PixelData(PixelData),
    Light(Light),
    PointLight(PointLight),
    SpotLight(SpotLight),
    TextureEffect(TextureEffect),
    Sequence(Sequence),
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Record {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(flatten)]
    pub body: Body,
}

impl Record {
    pub fn av(&self) -> Option<&AvObject> {
        match &self.body {
            Body::Node(n) => Some(&n.av),
            Body::SwitchNode(n) => Some(&n.node.av),
            Body::LodNode(n) => Some(&n.node.av),
            Body::SortAdjustNode(n) => Some(&n.node.av),
            Body::Shape(s) => Some(&s.av),
            Body::Camera(c) => Some(&c.av),
            Body::Light(l) => Some(&l.effect.av),
            Body::PointLight(l) => Some(&l.light.effect.av),
            Body::SpotLight(l) => Some(&l.point.light.effect.av),
            Body::TextureEffect(t) => Some(&t.effect.av),
            _ => None,
        }
    }
    pub fn av_mut(&mut self) -> Option<&mut AvObject> {
        match &mut self.body {
            Body::Node(n) => Some(&mut n.av),
            Body::SwitchNode(n) => Some(&mut n.node.av),
            Body::LodNode(n) => Some(&mut n.node.av),
            Body::SortAdjustNode(n) => Some(&mut n.node.av),
            Body::Shape(s) => Some(&mut s.av),
            Body::Camera(c) => Some(&mut c.av),
            _ => None,
        }
    }
    /// A node's children (any NiNode-derived record), empty for everything else.
    pub fn children(&self) -> &[Ref] {
        match &self.body {
            Body::Node(n) => &n.children,
            Body::SwitchNode(n) => &n.node.children,
            Body::LodNode(n) => &n.node.children,
            Body::SortAdjustNode(n) => &n.node.children,
            _ => &[],
        }
    }
    /// The NiObjectNET head (name, extra chain, controller chain) of records that have one.
    pub fn net(&self) -> Option<&ObjectNet> {
        if let Some(av) = self.av() {
            return Some(&av.net);
        }
        match &self.body {
            Body::Material(p) => Some(&p.net),
            Body::Texturing(p) => Some(&p.net),
            Body::SourceTexture(p) => Some(&p.net),
            Body::Alpha(p) => Some(&p.net),
            Body::Flags(p) => Some(&p.net),
            Body::VertexColor(p) => Some(&p.net),
            Body::Stencil(p) => Some(&p.net),
            Body::Fog(p) => Some(&p.net),
            Body::SequenceStreamHelper(n) => Some(n),
            _ => None,
        }
    }
    /// The record's name, "" when it has none.
    pub fn name(&self) -> &str {
        match (&self.body, self.net()) {
            (Body::Sequence(s), _) => &s.name,
            (_, Some(n)) => &n.name,
            _ => "",
        }
    }
    /// The NiTimeController head of a controller record.
    pub fn controller(&self) -> Option<&TimeController> {
        match &self.body {
            Body::Controller(c) => Some(c),
            Body::DataController(c) => Some(&c.ctl),
            Body::Flip(c) => Some(&c.ctl),
            Body::GeomMorpher(c) => Some(&c.ctl),
            Body::Uv(c) => Some(&c.ctl),
            Body::LookAt(c) => Some(&c.ctl),
            Body::Path(c) => Some(&c.ctl),
            Body::BoneLod(c) => Some(&c.ctl),
            Body::ParticleSystem(c) => Some(&c.ctl),
            _ => None,
        }
    }
    /// The `next` link of an extra-data or controller chain record.
    pub fn next(&self) -> Option<Ref> {
        if let Some(c) = self.controller() {
            return Some(c.next);
        }
        match &self.body {
            Body::StringExtra(e) => Some(e.head.next),
            Body::TextKeys(e) => Some(e.head.next),
            Body::BytesExtra(e) => Some(e.head.next),
            Body::VertWeights(e) => Some(e.head.next),
            Body::BooleanExtra(e) => Some(e.head.next),
            Body::IntegerExtra(e) => Some(e.head.next),
            Body::VectorExtra(e) => Some(e.head.next),
            Body::StringsExtra(e) => Some(e.head.next),
            Body::Gravity(m) => Some(m.head.next),
            Body::Bomb(m) => Some(m.head.next),
            Body::ColorModifier(m) => Some(m.head.next),
            Body::GrowFade(m) => Some(m.head.next),
            Body::Rotation(m) => Some(m.head.next),
            Body::PlanarCollider(m) => Some(m.head.next),
            Body::SphericalCollider(m) => Some(m.head.next),
            _ => None,
        }
    }
    /// The local transform of an AV object.
    pub fn xform(&self) -> Option<Xform> {
        self.av().map(|a| Xform { rotation: a.rotation, translation: a.translation, scale: a.scale })
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Nif {
    pub version: u32,
    pub records: Vec<Record>,
    pub roots: Vec<Ref>,
}

impl Nif {
    /// A ref's record, or None for -1 (and for a dangling ref, which the JS throws on).
    pub fn get(&self, r: Ref) -> Option<&Record> {
        if r < 0 {
            None
        } else {
            self.records.get(r as usize)
        }
    }
}

// --- readers --------------------------------------------------------------------------------------------------------

fn time_controller(s: &mut Stream) -> R<TimeController> {
    Ok(TimeController {
        next: s.reference()?,
        flags: s.u16()?,
        frequency: s.f32()?,
        phase: s.f32()?,
        start_time: s.f32()?,
        stop_time: s.f32()?,
        target: s.reference()?,
    })
}

/// KeyGroup: u32 count, then (only when count > 0) the interpolation type and the keys. Quadratic keys carry the
/// in tangent then the out tangent, TBC keys tension/continuity/bias.
fn key_group_of(s: &mut Stream, val: &dyn Fn(&mut Stream) -> R<KeyValue>) -> R<KeyGroup> {
    let count = s.u32()?;
    let mut g = KeyGroup::default();
    if count == 0 {
        return Ok(g);
    }
    g.kind = s.u32()?;
    for _ in 0..count {
        let time = s.f32()?;
        let value = val(s)?;
        let mut key = Key { time, value, in_tan: None, out_tan: None, tbc: None };
        if g.kind == key_type::QUADRATIC {
            key.in_tan = Some(val(s)?);
            key.out_tan = Some(val(s)?);
        } else if g.kind == key_type::TBC {
            key.tbc = Some([s.f32()?, s.f32()?, s.f32()?]);
        }
        g.keys.push(key);
    }
    Ok(g)
}

fn key_group(s: &mut Stream, dim: usize) -> R<KeyGroup> {
    if dim == 1 {
        key_group_of(s, &|s| Ok(KeyValue::Scalar(s.f32()?)))
    } else {
        key_group_of(s, &|s| Ok(KeyValue::Vector(s.f32s(dim)?)))
    }
}

fn object_net(s: &mut Stream) -> R<ObjectNet> {
    Ok(ObjectNet { name: s.string()?, extra: s.reference()?, controller: s.reference()? })
}

fn av_object(s: &mut Stream) -> R<AvObject> {
    let net = object_net(s)?;
    let flags = s.u16()?;
    let translation = s.vec3()?;
    let rotation = s.mat33()?;
    let scale = s.f32()?;
    let velocity = s.vec3()?;
    let properties = s.ref_list()?;
    let bounds = if s.bool()? {
        match s.u32()? {
            0 => Some(Bounds::Sphere { center: s.vec3()?, radius: s.f32()? }),
            1 => Some(Bounds::Box { center: s.vec3()?, axes: s.mat33()?, extents: s.vec3()? }),
            t => return Err(format!("NIF: unimplemented bounding volume type {t}")),
        }
    } else {
        None
    };
    Ok(AvObject { net, flags, translation, rotation, scale, velocity, properties, bounds })
}

fn node(s: &mut Stream) -> R<Node> {
    Ok(Node { av: av_object(s)?, children: s.ref_list()?, effects: s.ref_list()? })
}

fn shape(s: &mut Stream) -> R<Shape> {
    Ok(Shape { av: av_object(s)?, data: s.reference()?, skin: s.reference()? })
}

fn geometry(s: &mut Stream) -> R<GeometryData> {
    let n = s.u16()?;
    let vertices = if s.bool()? { Some(s.f32s(n as usize * 3)?) } else { None };
    let normals = if s.bool()? { Some(s.f32s(n as usize * 3)?) } else { None };
    let center = s.vec3()?;
    let radius = s.f32()?;
    let colors = if s.bool()? { Some(s.f32s(n as usize * 4)?) } else { None };
    // For 4.0.0.2 the full u16 is the UV set count, gated by a has-UV bool.
    let declared = s.u16()?;
    let num_uvs = if s.bool()? { declared } else { 0 };
    let uv_sets = (0..num_uvs).map(|_| s.f32s(n as usize * 2)).collect::<R<_>>()?;
    Ok(GeometryData { num_vertices: n, vertices, normals, center, radius, colors, uv_sets })
}

fn extra_head(s: &mut Stream) -> R<ExtraHead> {
    Ok(ExtraHead { next: s.reference()?, record_size: s.u32()? })
}

fn dynamic_effect(s: &mut Stream) -> R<DynamicEffect> {
    let av = av_object(s)?;
    let n = s.u32()?;
    Ok(DynamicEffect { av, affected_node_pointers: (0..n).map(|_| s.u32()).collect::<R<_>>()? })
}

fn light(s: &mut Stream) -> R<Light> {
    Ok(Light {
        effect: dynamic_effect(s)?,
        dimmer: s.f32()?,
        ambient: s.vec3()?,
        diffuse: s.vec3()?,
        specular: s.vec3()?,
    })
}

fn point_light(s: &mut Stream) -> R<PointLight> {
    Ok(PointLight {
        light: light(s)?,
        constant_attenuation: s.f32()?,
        linear_attenuation: s.f32()?,
        quadratic_attenuation: s.f32()?,
    })
}

fn modifier_head(s: &mut Stream) -> R<ModifierHead> {
    Ok(ModifierHead { next: s.reference()?, controller: s.reference()? })
}

fn plane(s: &mut Stream) -> R<Plane> {
    Ok(Plane { normal: s.vec3()?, constant: s.f32()? })
}

fn particles_data(s: &mut Stream, rotating: bool) -> R<ParticlesData> {
    let geom = geometry(s)?;
    let n = geom.num_vertices as usize;
    let num_particles = s.u16()?;
    let particle_radius = s.f32()?;
    let num_active = s.u16()?;
    let sizes = if s.bool()? { Some(s.f32s(n)?) } else { None };
    let rotations = if rotating { Some(if s.bool()? { Some(s.f32s(n * 4)?) } else { None }) } else { None };
    Ok(ParticlesData { geom, num_particles, particle_radius, num_active, sizes, rotations })
}

fn particle_system_controller(s: &mut Stream) -> R<ParticleSystemController> {
    let ctl = time_controller(s)?;
    let speed = s.f32()?;
    let speed_variation = s.f32()?;
    let declination = s.f32()?;
    let declination_variation = s.f32()?;
    let planar_angle = s.f32()?;
    let planar_angle_variation = s.f32()?;
    let initial_normal = s.vec3()?;
    let initial_color = s.vec4()?;
    let initial_size = s.f32()?;
    let emit_start_time = s.f32()?;
    let emit_stop_time = s.f32()?;
    let reset_particle_system = s.u8()?;
    let birth_rate = s.f32()?;
    let lifetime = s.f32()?;
    let lifetime_variation = s.f32()?;
    let use_birth_rate = s.u8()?;
    let spawn_on_death = s.u8()?;
    let emitter_dimensions = s.vec3()?;
    let emitter = s.reference()?;
    let num_spawn_generations = s.u16()?;
    let percentage_spawned = s.f32()?;
    let spawn_multiplier = s.u16()?;
    let spawn_speed_chaos = s.f32()?;
    let spawn_dir_chaos = s.f32()?;
    let num_particles = s.u16()?;
    let num_valid = s.u16()?;
    let mut particles = Vec::with_capacity(num_particles as usize);
    for _ in 0..num_particles {
        particles.push(Particle {
            velocity: s.vec3()?,
            rotation_axis: s.vec3()?,
            age: s.f32()?,
            life_span: s.f32()?,
            last_update: s.f32()?,
            spawn_generation: s.u16()?,
            code: s.u16()?,
        });
    }
    Ok(ParticleSystemController {
        ctl,
        speed,
        speed_variation,
        declination,
        declination_variation,
        planar_angle,
        planar_angle_variation,
        initial_normal,
        initial_color,
        initial_size,
        emit_start_time,
        emit_stop_time,
        reset_particle_system,
        birth_rate,
        lifetime,
        lifetime_variation,
        use_birth_rate,
        spawn_on_death,
        emitter_dimensions,
        emitter,
        num_spawn_generations,
        percentage_spawned,
        spawn_multiplier,
        spawn_speed_chaos,
        spawn_dir_chaos,
        num_valid,
        particles,
        emitter_modifier: s.reference()?,
        particle_modifier: s.reference()?,
        particle_collider: s.reference()?,
        static_target_bound: s.u8()?,
    })
}

fn bone_lod_controller(s: &mut Stream) -> R<BoneLodController> {
    let ctl = time_controller(s)?;
    let lod = s.u32()?;
    let num_lods = s.u32()?;
    let num_node_groups = s.u32()?;
    let node_groups = (0..num_lods).map(|_| s.ref_list()).collect::<R<_>>()?;
    Ok(BoneLodController { ctl, lod, num_node_groups, node_groups })
}

fn data_controller(s: &mut Stream) -> R<Body> {
    Ok(Body::DataController(DataController { ctl: time_controller(s)?, data: s.reference()? }))
}

fn tex_desc(s: &mut Stream, slot: usize) -> R<TexDesc> {
    let mut t = TexDesc {
        source: s.reference()?,
        clamp_mode: s.u32()?,
        filter_mode: s.u32()?,
        uv_set: s.u32()?,
        ps2_l: s.i16()?,
        ps2_k: s.i16()?,
        unknown: s.u16()?,
        luma_scale: None,
        luma_offset: None,
        matrix: None,
    };
    if slot == tex_slot::BUMP {
        t.luma_scale = Some(s.f32()?);
        t.luma_offset = Some(s.f32()?);
        t.matrix = Some(s.vec4()?);
    }
    Ok(t)
}

fn keyframe_data(s: &mut Stream) -> R<KeyframeData> {
    let num_rot = s.u32()?;
    let mut d = KeyframeData {
        rotation_type: 0,
        rotation_keys: vec![],
        xyz_rotations: None,
        axis_order: None,
        translations: KeyGroup::default(),
        scales: KeyGroup::default(),
    };
    if num_rot > 0 {
        d.rotation_type = s.u32()?;
        if d.rotation_type == key_type::XYZ {
            // MW-era XYZ: axis order, then one float key group per axis.
            d.axis_order = Some(s.u32()?);
            d.xyz_rotations = Some([key_group(s, 1)?, key_group(s, 1)?, key_group(s, 1)?]);
        } else {
            for _ in 0..num_rot {
                let time = s.f32()?;
                let value = KeyValue::Vector(s.f32s(4)?); // w, x, y, z
                let tbc = if d.rotation_type == key_type::TBC { Some([s.f32()?, s.f32()?, s.f32()?]) } else { None };
                d.rotation_keys.push(Key { time, value, in_tan: None, out_tan: None, tbc });
            }
        }
    }
    d.translations = key_group(s, 3)?;
    d.scales = key_group(s, 1)?;
    Ok(d)
}

fn morph_data(s: &mut Stream) -> R<MorphData> {
    let num_morphs = s.u32()?;
    let num_vertices = s.u32()?;
    let relative_targets = s.u8()?;
    let mut morphs = Vec::new();
    for _ in 0..num_morphs {
        // Unlike KeyGroup, Morph writes its interpolation type even when the key count is zero.
        let count = s.u32()?;
        let kind = s.u32()?;
        let mut keys = Vec::new();
        for _ in 0..count {
            let time = s.f32()?;
            let value = KeyValue::Scalar(s.f32()?);
            let mut key = Key { time, value, in_tan: None, out_tan: None, tbc: None };
            if kind == key_type::QUADRATIC {
                key.in_tan = Some(KeyValue::Scalar(s.f32()?));
                key.out_tan = Some(KeyValue::Scalar(s.f32()?));
            } else if kind == key_type::TBC {
                key.tbc = Some([s.f32()?, s.f32()?, s.f32()?]);
            }
            keys.push(key);
        }
        morphs.push(Morph { keys: KeyGroup { kind, keys }, vectors: s.f32s(num_vertices as usize * 3)? });
    }
    Ok(MorphData { num_vertices, relative_targets, morphs })
}

fn read_body(s: &mut Stream, ty: &str) -> R<Option<Body>> {
    Ok(Some(match ty {
        "NiNode" | "RootCollisionNode" | "NiBSAnimationNode" | "NiBSParticleNode" | "AvoidNode" | "NiBillboardNode"
        | "NiCollisionSwitch" => Body::Node(node(s)?),
        "NiSwitchNode" => Body::SwitchNode(SwitchNode { node: node(s)?, index: s.u32()? }),
        // NiLODNode inherits NiSwitchNode, so the switch index comes first.
        "NiLODNode" => {
            let node = node(s)?;
            let index = s.u32()?;
            let lod_center = s.vec3()?;
            let n = s.u32()?;
            let lod_levels = (0..n).map(|_| Ok(LodLevel { near: s.f32()?, far: s.f32()? })).collect::<R<_>>()?;
            Body::LodNode(LodNode { node, index, lod_center, lod_levels })
        }
        "NiSortAdjustNode" => {
            Body::SortAdjustNode(SortAdjustNode { node: node(s)?, sorting_mode: s.u32()?, accumulator: s.reference()? })
        }
        "NiTriShape" | "NiTriStrips" | "NiLines" | "NiParticles" | "NiAutoNormalParticles" | "NiRotatingParticles" => {
            Body::Shape(shape(s)?)
        }
        "NiTriShapeData" => {
            let geom = geometry(s)?;
            let num_triangles = s.u16()?;
            let n = s.u32()? as usize;
            let triangles = s.u16s(n)?;
            let groups = s.u16()?;
            let match_groups = (0..groups)
                .map(|_| {
                    let n = s.u16()? as usize;
                    s.u16s(n)
                })
                .collect::<R<_>>()?;
            Body::TriShapeData(TriShapeData { geom, num_triangles, triangles, match_groups })
        }
        // `Has Points` is ver1 10.0.1.3: here the point lists always follow.
        "NiTriStripsData" => {
            let geom = geometry(s)?;
            let num_triangles = s.u16()?;
            let n = s.u16()? as usize;
            let strip_lengths = s.u16s(n)?;
            let strips = strip_lengths.iter().map(|&l| s.u16s(l as usize)).collect::<R<_>>()?;
            Body::TriStripsData(TriStripsData { geom, num_triangles, strip_lengths, strips })
        }
        "NiLinesData" => {
            let geom = geometry(s)?;
            let lines = (0..geom.num_vertices).map(|_| Ok(s.bool()? as u8)).collect::<R<_>>()?;
            Body::LinesData(LinesData { geom, lines })
        }
        "NiParticlesData" | "NiAutoNormalParticlesData" => Body::ParticlesData(particles_data(s, false)?),
        "NiRotatingParticlesData" => Body::ParticlesData(particles_data(s, true)?),
        "NiSkinInstance" => Body::SkinInstance(SkinInstance {
            data: s.reference()?,
            skeleton_root: s.reference()?,
            bones: s.ref_list()?,
        }),
        "NiSkinData" => {
            let transform = Xform { rotation: s.mat33()?, translation: s.vec3()?, scale: s.f32()? };
            let num_bones = s.u32()?;
            let partitions = s.reference()?; // present at 4.0.0.2, -1 in practice
            let mut bones = Vec::new();
            for _ in 0..num_bones {
                let transform = Xform { rotation: s.mat33()?, translation: s.vec3()?, scale: s.f32()? };
                let center = s.vec3()?;
                let radius = s.f32()?;
                let n = s.u16()?;
                let (mut indices, mut weights) = (Vec::with_capacity(n as usize), Vec::with_capacity(n as usize));
                for _ in 0..n {
                    indices.push(s.u16()?);
                    weights.push(s.f32()?);
                }
                bones.push(SkinBone { transform, center, radius, indices, weights });
            }
            Body::SkinData(SkinData { transform, partitions, bones })
        }
        "NiMaterialProperty" => Body::Material(MaterialProperty {
            net: object_net(s)?,
            flags: s.u16()?,
            ambient: s.vec3()?,
            diffuse: s.vec3()?,
            specular: s.vec3()?,
            emissive: s.vec3()?,
            glossiness: s.f32()?,
            alpha: s.f32()?,
        }),
        "NiTexturingProperty" => {
            let net = object_net(s)?;
            let flags = s.u16()?;
            let apply_mode = s.u32()?;
            let count = s.u32()? as usize;
            let mut textures = Vec::new();
            for i in 0..count {
                textures.push(if s.bool()? { Some(tex_desc(s, i)?) } else { None });
            }
            Body::Texturing(TexturingProperty { net, flags, apply_mode, textures })
        }
        "NiSourceTexture" => {
            let net = object_net(s)?;
            let external = s.u8()? != 0;
            let (file_name, pixel_data, has_data) = if external {
                (Some(s.string()?), -1, None)
            } else {
                // Below 10.0.1.4 that byte IS `hasData`: the pixel-data ref follows only when it is non-zero.
                let has = s.u8()? != 0;
                (None, if has { s.reference()? } else { -1 }, Some(has))
            };
            Body::SourceTexture(SourceTexture {
                net,
                external,
                file_name,
                pixel_data,
                has_data,
                pixel_layout: s.u32()?,
                use_mipmaps: s.u32()?,
                alpha_format: s.u32()?,
                is_static: s.u8()?,
            })
        }
        "NiAlphaProperty" => Body::Alpha(AlphaProperty { net: object_net(s)?, flags: s.u16()?, threshold: s.u8()? }),
        "NiZBufferProperty" | "NiShadeProperty" | "NiDitherProperty" | "NiSpecularProperty" | "NiWireframeProperty" => {
            Body::Flags(FlagsProperty { net: object_net(s)?, flags: s.u16()? })
        }
        "NiVertexColorProperty" => Body::VertexColor(VertexColorProperty {
            net: object_net(s)?,
            flags: s.u16()?,
            vertex_mode: s.u32()?,
            lighting_mode: s.u32()?,
        }),
        "NiStencilProperty" => Body::Stencil(StencilProperty {
            net: object_net(s)?,
            flags: s.u16()?,
            enabled: s.u8()?,
            compare_func: s.u32()?,
            stencil_ref: s.u32()?,
            mask: s.u32()?,
            fail_action: s.u32()?,
            zfail_action: s.u32()?,
            zpass_action: s.u32()?,
            draw_mode: s.u32()?,
        }),
        "NiFogProperty" => {
            Body::Fog(FogProperty { net: object_net(s)?, flags: s.u16()?, fog_depth: s.f32()?, fog_color: s.vec3()? })
        }
        // First-person skeletons carry a NiCamera (the camera tracks a bone named "Camera").
        "NiCamera" => Body::Camera(Camera {
            av: av_object(s)?,
            frustum: Frustum {
                left: s.f32()?,
                right: s.f32()?,
                top: s.f32()?,
                bottom: s.f32()?,
                near: s.f32()?,
                far: s.f32()?,
            },
            viewport: Viewport { left: s.f32()?, right: s.f32()?, top: s.f32()?, bottom: s.f32()? },
            lod_adjust: s.f32()?,
            scene: s.reference()?,
            screen_polygons: s.u32()?,
        }),
        "NiStringExtraData" => Body::StringExtra(StringExtraData { head: extra_head(s)?, string: s.string()? }),
        "NiTextKeyExtraData" => {
            let head = extra_head(s)?;
            let n = s.u32()?;
            let keys = (0..n).map(|_| Ok(TextKey { time: s.f32()?, text: s.string()? })).collect::<R<_>>()?;
            Body::TextKeys(TextKeyExtraData { head, keys })
        }
        // The root of an external .kf: its extra chain holds the text keys then one bone name per controller.
        "NiSequenceStreamHelper" => Body::SequenceStreamHelper(object_net(s)?),
        "NiKeyframeController"
        | "NiAlphaController"
        | "NiMaterialColorController"
        | "NiVisController"
        | "NiRollController"
        | "NiLightColorController" => data_controller(s)?,
        "NiLightRadiusController" => Body::Controller(time_controller(s)?),
        "NiFlipController" => Body::Flip(FlipController {
            ctl: time_controller(s)?,
            texture_slot: s.u32()?,
            accum_time: s.f32()?,
            delta: s.f32()?,
            sources: s.ref_list()?,
        }),
        "NiGeomMorpherController" => Body::GeomMorpher(GeomMorpherController {
            ctl: time_controller(s)?,
            data: s.reference()?,
            always_update: s.u8()?,
        }),
        "NiUVController" => {
            Body::Uv(UvController { ctl: time_controller(s)?, texture_set: s.u16()?, data: s.reference()? })
        }
        "NiLookAtController" => Body::LookAt(LookAtController { ctl: time_controller(s)?, look_at: s.reference()? }),
        "NiPathController" => Body::Path(PathController {
            ctl: time_controller(s)?,
            bank_dir: s.i32()?,
            max_bank_angle: s.f32()?,
            smoothing: s.f32()?,
            follow_axis: s.i16()?,
            path_data: s.reference()?,
            percent_data: s.reference()?,
        }),
        "NiBoneLODController" | "NiBSBoneLODController" => Body::BoneLod(bone_lod_controller(s)?),
        "NiParticleSystemController" | "NiBSPArrayController" => {
            Body::ParticleSystem(Box::new(particle_system_controller(s)?))
        }
        "NiGravity" => Body::Gravity(Gravity {
            head: modifier_head(s)?,
            decay: s.f32()?,
            force: s.f32()?,
            field_type: s.u32()?,
            position: s.vec3()?,
            direction: s.vec3()?,
        }),
        "NiParticleBomb" => Body::Bomb(ParticleBomb {
            head: modifier_head(s)?,
            decay: s.f32()?,
            duration: s.f32()?,
            delta_v: s.f32()?,
            start: s.f32()?,
            decay_type: s.u32()?,
            position: s.vec3()?,
            direction: s.vec3()?,
        }),
        "NiParticleColorModifier" => {
            Body::ColorModifier(ParticleColorModifier { head: modifier_head(s)?, color_data: s.reference()? })
        }
        "NiParticleGrowFade" => {
            Body::GrowFade(ParticleGrowFade { head: modifier_head(s)?, grow: s.f32()?, fade: s.f32()? })
        }
        "NiParticleRotation" => Body::Rotation(ParticleRotation {
            head: modifier_head(s)?,
            random_initial_axis: s.u8()?,
            initial_axis: s.vec3()?,
            rotation_speed: s.f32()?,
        }),
        "NiPlanarCollider" => Body::PlanarCollider(PlanarCollider {
            head: modifier_head(s)?,
            bounce: s.f32()?,
            height: s.f32()?,
            width: s.f32()?,
            position: s.vec3()?,
            x_vector: s.vec3()?,
            y_vector: s.vec3()?,
            plane: plane(s)?,
        }),
        "NiSphericalCollider" => Body::SphericalCollider(SphericalCollider {
            head: modifier_head(s)?,
            bounce: s.f32()?,
            radius: s.f32()?,
            position: s.vec3()?,
        }),
        "NiKeyframeData" => Body::KeyframeData(keyframe_data(s)?),
        "NiFloatData" => Body::KeyData(KeyData { data: key_group(s, 1)? }),
        "NiPosData" => Body::KeyData(KeyData { data: key_group(s, 3)? }),
        "NiColorData" => Body::KeyData(KeyData { data: key_group(s, 4)? }),
        // A bool below 4.1.0.0 is a FOUR-byte int (unlike NiVisData's one byte).
        "NiBoolData" => {
            Body::KeyData(KeyData { data: key_group_of(s, &|s| Ok(KeyValue::Scalar(s.bool()? as u8 as f32)))? })
        }
        "NiUVData" => {
            Body::UvData(UvData { groups: [key_group(s, 1)?, key_group(s, 1)?, key_group(s, 1)?, key_group(s, 1)?] })
        }
        // Not a KeyGroup: no interpolation word, one byte per value.
        "NiVisData" => {
            let n = s.u32()?;
            Body::VisData(VisData {
                keys: (0..n).map(|_| Ok(VisKey { time: s.f32()?, value: s.u8()? })).collect::<R<_>>()?,
            })
        }
        "NiMorphData" => Body::MorphData(morph_data(s)?),
        "NiPalette" => {
            let has_alpha = s.u8()?;
            let num_entries = s.u32()?;
            Body::Palette(Palette { has_alpha, num_entries, palette: s.u8s(num_entries as usize * 4)? })
        }
        "NiPixelData" => {
            let pixel_format = s.u32()?;
            let red_mask = s.u32()?;
            let green_mask = s.u32()?;
            let blue_mask = s.u32()?;
            let alpha_mask = s.u32()?;
            let bits_per_pixel = s.u32()?;
            let old_fast_compare = s.u8s(8)?;
            let palette = s.reference()?;
            let num_mipmaps = s.u32()?;
            let bytes_per_pixel = s.u32()?;
            let mipmaps = (0..num_mipmaps)
                .map(|_| Ok(MipmapInfo { width: s.u32()?, height: s.u32()?, offset: s.u32()? }))
                .collect::<R<_>>()?;
            let n = s.u32()? as usize;
            Body::PixelData(PixelData {
                pixel_format,
                red_mask,
                green_mask,
                blue_mask,
                alpha_mask,
                bits_per_pixel,
                old_fast_compare,
                palette,
                bytes_per_pixel,
                mipmaps,
                pixels: s.u8s(n)?,
            })
        }
        "NiAmbientLight" | "NiDirectionalLight" => Body::Light(light(s)?),
        "NiPointLight" => Body::PointLight(point_light(s)?),
        "NiSpotLight" => {
            Body::SpotLight(SpotLight { point: point_light(s)?, outer_spot_angle: s.f32()?, exponent: s.f32()? })
        }
        "NiTextureEffect" => Body::TextureEffect(TextureEffect {
            effect: dynamic_effect(s)?,
            model_projection_matrix: s.mat33()?,
            model_projection_translation: s.vec3()?,
            texture_filtering: s.u32()?,
            texture_clamping: s.u32()?,
            texture_type: s.u32()?,
            coordinate_generation_type: s.u32()?,
            source_texture: s.reference()?,
            enable_plane: s.u8()?,
            plane: plane(s)?,
            ps2_l: s.i16()?,
            ps2_k: s.i16()?,
            unknown: s.u16()?,
        }),
        // The bare NiExtraData carries `recordSize` opaque bytes after the count.
        "NiExtraData" => {
            let head = extra_head(s)?;
            let data = s.u8s(head.record_size as usize)?;
            Body::BytesExtra(BytesExtraData { head, data })
        }
        "NiVertWeightsExtraData" => {
            let head = extra_head(s)?;
            let n = s.u16()? as usize;
            Body::VertWeights(VertWeightsExtraData { head, weights: s.f32s(n)? })
        }
        "NiBinaryExtraData" => {
            let head = extra_head(s)?;
            let n = s.u32()? as usize;
            Body::BytesExtra(BytesExtraData { head, data: s.u8s(n)? })
        }
        "NiBooleanExtraData" => Body::BooleanExtra(BooleanExtraData { head: extra_head(s)?, boolean_data: s.u8()? }),
        "NiIntegerExtraData" => Body::IntegerExtra(IntegerExtraData { head: extra_head(s)?, integer_data: s.u32()? }),
        "NiVectorExtraData" => Body::VectorExtra(VectorExtraData { head: extra_head(s)?, vector_data: s.vec4()? }),
        "NiStringsExtraData" => {
            let head = extra_head(s)?;
            let n = s.u32()?;
            Body::StringsExtra(StringsExtraData { head, strings: (0..n).map(|_| s.string()).collect::<R<_>>()? })
        }
        "NiSequence" => {
            let name = s.string()?;
            let accum_root_name = s.string()?;
            let text_keys = s.reference()?;
            let n = s.u32()?;
            let blocks = (0..n)
                .map(|_| Ok(SequenceBlock { target_name: s.string()?, controller: s.reference()? }))
                .collect::<R<_>>()?;
            Body::Sequence(Sequence { name, accum_root_name, text_keys, blocks })
        }
        _ => return Ok(None),
    }))
}

/// Every record type that runs NiNode::read (the root-transform rule is attached to it).
const NI_NODE_TYPES: [&str; 9] = [
    "NiNode",
    "RootCollisionNode",
    "NiBSAnimationNode",
    "NiBSParticleNode",
    "AvoidNode",
    "NiBillboardNode",
    "NiSwitchNode",
    "NiLODNode",
    "NiSortAdjustNode",
];

/// Record 0's transform is discarded when it is a NiNode not named Bip01 (OpenMW nif/node.cpp): applying it
/// mis-orients meshes whose author left one on the root, and a Bip01 skeleton root keeps its real transform.
fn discard_root_transform(records: &mut [Record]) {
    let Some(rec) = records.first_mut() else { return };
    if !NI_NODE_TYPES.contains(&rec.kind.as_str()) || rec.name().eq_ignore_ascii_case("bip01") {
        return;
    }
    if let Some(av) = rec.av_mut() {
        av.translation = [0.0; 3];
        av.rotation = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        av.scale = 1.0;
    }
}

/// Parse a Morrowind-era NIF (or .kf) file.
pub fn parse_nif(bytes: &[u8]) -> Result<Nif, String> {
    let nl = bytes[..bytes.len().min(64)].iter().position(|&b| b == 0x0a).ok_or("NIF: missing header line")?;
    let header: String = bytes[..nl].iter().map(|&b| b as char).collect();
    if !header.starts_with("NetImmerse File Format") {
        return Err(format!("NIF: bad header \"{header}\""));
    }
    let mut s = Stream { b: bytes, pos: nl + 1 };
    let version = s.u32()?;
    if version != MW_NIF_VERSION {
        return Err(format!("NIF: unsupported version 0x{version:x} (Morrowind 0x4000002 only)"));
    }
    let count = s.u32()?;
    let mut records = Vec::with_capacity(count.min(1 << 16) as usize);
    for i in 0..count {
        let kind = s.string()?;
        let at = s.pos;
        let body = read_body(&mut s, &kind)
            .map_err(|e| format!("NIF: record {i} \"{kind}\" at byte {at}: {e}"))?
            .ok_or_else(|| format!("NIF: unimplemented record type \"{kind}\" (record {i})"))?;
        records.push(Record { kind, body });
    }
    discard_root_transform(&mut records);
    let root_count = s.u32()?;
    let roots = (0..root_count).map(|_| s.reference()).collect::<R<_>>()?;
    if s.pos != bytes.len() {
        return Err(format!("NIF: {} trailing bytes after footer", bytes.len() - s.pos));
    }
    let nif = Nif { version, records, roots };
    check_node_graph(&nif)?;
    Ok(nif)
}

/// The deepest node chain a scene may have: the scene walks recurse, and the JS would throw a RangeError long before.
const MAX_NODE_DEPTH: usize = 1000;

/// Refuse a child link back to an ancestor, or a chain too deep to walk, so the recursive walks stay finite. A
/// node shared by two parents is fine.
fn check_node_graph(nif: &Nif) -> Result<(), String> {
    // 0 unseen, 1 on the current path, 2 done.
    let mut state = vec![0u8; nif.records.len()];
    for &root in nif.roots.iter().filter(|&&r| r >= 0) {
        let mut stack: Vec<(usize, usize)> = vec![];
        if (root as usize) < state.len() && state[root as usize] == 0 {
            state[root as usize] = 1;
            stack.push((root as usize, 0));
        }
        while let Some(&mut (r, ref mut next)) = stack.last_mut() {
            let kids = nif.records[r].children();
            if *next == kids.len() {
                state[r] = 2;
                stack.pop();
                continue;
            }
            let c = kids[*next];
            *next += 1;
            if c < 0 || c as usize >= state.len() {
                continue;
            }
            match state[c as usize] {
                1 => return Err(format!("NIF: record {c} is its own ancestor")),
                0 if stack.len() >= MAX_NODE_DEPTH => return Err("NIF: node chain too deep".into()),
                0 => {
                    state[c as usize] = 1;
                    stack.push((c as usize, 0));
                }
                _ => {}
            }
        }
    }
    Ok(())
}
