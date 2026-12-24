//! Keyframe animations mods and packs ship (NeoForge's
//! `assets/<namespace>/neoforge/animations/entity/<path>.json`), read on every resource load into
//! the published render assets, where `RenderAssets::animation` finds them by id. The game's own
//! exported animations keep their reader (`mobs::keyframes`); both play through `mod_api`'s
//! sampling. The targets and interpolations mods register (NeoForge's
//! `RegisterJsonAnimationTypesEvent`) are kept here once at start, for files to name.
use mod_api::{
    AnimationChannel, AnimationHolder, AnimationTarget, Answered, Identifier, Interpolation,
    JsonAnimationType, Keyframe, RegisteredAnimationType,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, btree_map::Entry},
    sync::{Arc, RwLock},
};

/// The registered types of one kind, by id, each with the mod that registered it.
type Registered = RwLock<BTreeMap<String, RegisteredAnimationType>>;

static TARGETS: Registered = RwLock::new(BTreeMap::new());
static INTERPOLATIONS: Registered = RwLock::new(BTreeMap::new());

/// Keeps the animation targets and interpolations native mods registered, each with its mod,
/// before resources load. An id that is not `<namespace>:<path>` in a namespace other than
/// vanilla's, or one registered already as the same kind, is logged and left out: the first
/// registration of an id wins.
pub fn register(types: Vec<Answered<JsonAnimationType>>) {
    keep(types.into_iter().map(|entry| (entry.answer, entry.mod_id)));
}

/// [`register`]'s keeping, of each type with the `[mod] id` dispatch named for it. Returns the
/// types kept, in registration order.
fn keep<'a>(
    types: impl IntoIterator<Item = (JsonAnimationType, &'a str)>,
) -> Vec<RegisteredAnimationType> {
    let mut kept = Vec::new();
    for (kind, owner) in types {
        let (table, name, id) = match &kind {
            JsonAnimationType::Target(id) => (&TARGETS, "animation target", id.to_string()),
            JsonAnimationType::Interpolation(id) => {
                (&INTERPOLATIONS, "animation interpolation", id.to_string())
            }
        };
        if !horizon_assets::item_model::is_mod_id(&id) {
            log::warn!("{name} {id:?} is not <namespace>:<path> in a mod's namespace");
            continue;
        }
        match table.write().unwrap_or_else(|e| e.into_inner()).entry(id) {
            Entry::Occupied(first) => log::warn!(
                "{name} {} is registered twice: by {} and by {owner}",
                first.key(),
                first.get().owner
            ),
            Entry::Vacant(slot) => {
                let registered = RegisteredAnimationType {
                    kind,
                    owner: owner.to_owned(),
                };
                kept.push(slot.insert(registered).clone());
            }
        }
    }
    kept
}

/// The index in `types` of the type `table` registered as `id`, added the first time a file
/// names it; `None` when `table` has no `id`.
fn type_index(
    types: &mut Vec<RegisteredAnimationType>,
    table: &Registered,
    id: &str,
) -> Result<Option<u16>, String> {
    let table = table.read().unwrap_or_else(|e| e.into_inner());
    let Some(registered) = table.get(id) else {
        return Ok(None);
    };
    let index = match types.iter().position(|t| t == registered) {
        Some(index) => index,
        None => {
            types.push(registered.clone());
            types.len() - 1
        }
    };
    u16::try_from(index)
        .map(Some)
        .map_err(|_| "more registered types than an animation holds".to_owned())
}

/// The folder under each namespace the NeoForge animation files are read from.
const FOLDER: &str = "neoforge/animations/entity";

/// The folder under each namespace the GeckoLib/Bedrock animation files are read from.
const GEO_ANIM_FOLDER: &str = "geo/animations";

/// The folder under each namespace the GeckoLib/Bedrock geometry files are read from.
const GEO_MODEL_FOLDER: &str = "geo/models";

/// The animations of one resource load, by id (`mymod:golem/attack` for
/// `assets/mymod/neoforge/animations/entity/golem/attack.json`).
#[derive(Clone, Debug, Default)]
pub struct Animations(BTreeMap<Identifier, Arc<AnimationHolder>>);

impl Animations {
    /// Every animation file of `source`. Reads both NeoForge format
    /// (`assets/<ns>/neoforge/animations/entity/`) and Bedrock/GeckoLib format
    /// (`assets/<ns>/geo/animations/`).
    pub fn load(source: &crate::resource_source::ResourceSource) -> Self {
        let mut out = BTreeMap::new();
        // NeoForge format
        for file in source.list_under("assets", &[FOLDER]) {
            let Some((namespace, path)) = file
                .strip_prefix("assets/")
                .and_then(|rest| rest.split_once(&format!("/{FOLDER}/")))
            else {
                continue;
            };
            let Some(path) = path.strip_suffix(".json") else {
                continue;
            };
            let Ok(id) = Identifier::from_parts(namespace, path) else {
                log::warn!("Horizon: animation {file}: not a valid id; skipped");
                continue;
            };
            match source
                .read_to_string(&file)
                .map_err(|e| e.to_string())
                .and_then(|text| parse(id.clone(), &text))
            {
                Ok(holder) => {
                    out.insert(id, Arc::new(holder));
                }
                Err(error) => log::warn!("Horizon: animation {id} not loaded: {error}"),
            }
        }
        // Bedrock/GeckoLib format
        for file in source.list_under("assets", &[GEO_ANIM_FOLDER]) {
            let Some((namespace, path)) = file
                .strip_prefix("assets/")
                .and_then(|rest| rest.split_once(&format!("/{GEO_ANIM_FOLDER}/")))
            else {
                continue;
            };
            let Some(path) = path.strip_suffix(".json") else {
                continue;
            };
            let text = match source.read_to_string(&file) {
                Ok(t) => t,
                Err(e) => {
                    log::warn!("Horizon: geo animation {file}: {e}");
                    continue;
                }
            };
            match horizon_assets::geo_animation::parse(&text) {
                Ok(geo_file) => {
                    for (anim_name, anim) in &geo_file.animations {
                        let anim_path = format!("{path}/{anim_name}");
                        let Ok(id) = Identifier::from_parts(namespace, &anim_path) else {
                            log::warn!("Horizon: geo animation {anim_name}: not a valid id");
                            continue;
                        };
                        match geo_animation_to_holder(id.clone(), anim) {
                            Ok(holder) => {
                                out.insert(id, Arc::new(holder));
                            }
                            Err(e) => {
                                log::warn!("Horizon: geo animation {id}: {e}");
                            }
                        }
                    }
                }
                Err(e) => log::warn!("Horizon: geo animation file {file}: {e}"),
            }
        }
        Self(out)
    }
    /// The animation `id`, if a file gave it.
    pub fn get(&self, id: &Identifier) -> Option<&AnimationHolder> {
        self.0.get(id).map(Arc::as_ref)
    }
}

/// The loaded GeckoLib/Bedrock geometry models, by identifier.
#[derive(Clone, Debug, Default)]
pub struct GeoModels(BTreeMap<String, Arc<horizon_assets::geo::GeoModel>>);

impl GeoModels {
    /// Load all `.geo.json` / `.json` geometry files from `assets/<ns>/geo/models/`.
    pub fn load(source: &crate::resource_source::ResourceSource) -> Self {
        let mut out = BTreeMap::new();
        for file in source.list_under("assets", &[GEO_MODEL_FOLDER]) {
            if !file.ends_with(".json") {
                continue;
            }
            let text = match source.read_to_string(&file) {
                Ok(t) => t,
                Err(e) => {
                    log::warn!("Horizon: geo model {file}: {e}");
                    continue;
                }
            };
            match horizon_assets::geo::parse(&text) {
                Ok(geo_file) => {
                    for model in geo_file.models {
                        out.insert(model.identifier.clone(), Arc::new(model));
                    }
                }
                Err(e) => log::warn!("Horizon: geo model {file}: {e}"),
            }
        }
        Self(out)
    }

    /// Look up a geometry by its identifier (e.g. `geometry.creeper`).
    pub fn get(&self, identifier: &str) -> Option<&horizon_assets::geo::GeoModel> {
        self.0.get(identifier).map(Arc::as_ref)
    }

    /// Convert a GeckoLib/Bedrock geometry to a [`LayerDefinition`] that the existing entity
    /// renderer pipeline can bake and draw. Bedrock models use world-space pivots (+Y up);
    /// the conversion flips to Java Edition's part-relative frame (+Y down).
    pub fn to_layer(&self, identifier: &str) -> Option<mod_api::LayerDefinition> {
        self.get(identifier).map(|m| geo_model_to_layer(m).0)
    }
}

/// Raw GeckoLib/Bedrock animations kept for runtime Molang evaluation.
/// Unlike [`Animations`] (which bakes Molang to constants), these retain the
/// original [`GeoAnimation`] data so [`GeoAnimationPlayer`] can evaluate
/// `query.*` variables per frame.
#[derive(Clone, Debug, Default)]
pub struct GeoAnimations(BTreeMap<Identifier, Arc<horizon_assets::geo_animation::GeoAnimation>>);

impl GeoAnimations {
    /// Load raw Bedrock animation files from `assets/<ns>/geo/animations/`.
    pub fn load(source: &crate::resource_source::ResourceSource) -> Self {
        let mut out = BTreeMap::new();
        for file in source.list_under("assets", &[GEO_ANIM_FOLDER]) {
            let Some((namespace, path)) = file
                .strip_prefix("assets/")
                .and_then(|rest| rest.split_once(&format!("/{GEO_ANIM_FOLDER}/")))
            else {
                continue;
            };
            let Some(path) = path.strip_suffix(".json") else {
                continue;
            };
            let text = match source.read_to_string(&file) {
                Ok(t) => t,
                Err(e) => {
                    log::warn!("Horizon: geo animation {file}: {e}");
                    continue;
                }
            };
            match horizon_assets::geo_animation::parse(&text) {
                Ok(geo_file) => {
                    for (anim_name, anim) in geo_file.animations {
                        let anim_path = format!("{path}/{anim_name}");
                        let Ok(id) = Identifier::from_parts(namespace, &anim_path) else {
                            continue;
                        };
                        out.insert(id, Arc::new(anim));
                    }
                }
                Err(e) => log::warn!("Horizon: geo animation file {file}: {e}"),
            }
        }
        Self(out)
    }

    /// Look up a raw animation by its id, for use with [`GeoAnimationPlayer`].
    pub fn get(&self, id: &Identifier) -> Option<Arc<horizon_assets::geo_animation::GeoAnimation>> {
        self.0.get(id).cloned()
    }
}

/// Per-face UV quads for a bone, pre-baked at construction time.
struct PerFaceQuads {
    bone: String,
    quads: Vec<horizon_assets::geo::BakedQuad>,
}

/// Convert a [`GeoModel`] into a [`LayerDefinition`] and extract per-face UV quads.
/// Box UV cubes go into the LayerDefinition; per-face UV cubes are returned separately
/// as pre-baked quads keyed by bone name, to be drawn via `draw.quad()`.
fn geo_model_to_layer(
    model: &horizon_assets::geo::GeoModel,
) -> (mod_api::LayerDefinition, Vec<PerFaceQuads>) {
    use horizon_assets::geo::GeoUv;
    use mod_api::{CubeDeformation, CubeListBuilder, MeshDefinition, PartId, PartPose};

    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let mut per_face_data: Vec<PerFaceQuads> = Vec::new();

    let mut bone_ids: BTreeMap<String, PartId> = BTreeMap::new();

    for bone in &model.bones {
        let parent_id = bone
            .parent
            .as_ref()
            .and_then(|p| bone_ids.get(p).copied())
            .unwrap_or(root);

        let parent_pivot = bone
            .parent
            .as_ref()
            .and_then(|p| model.bones.iter().find(|b| b.name == *p))
            .map(|b| b.pivot)
            .unwrap_or([0.0; 3]);

        let rel_x = bone.pivot[0] - parent_pivot[0];
        let rel_y = -(bone.pivot[1] - parent_pivot[1]);
        let rel_z = bone.pivot[2] - parent_pivot[2];

        let deg2rad = std::f32::consts::PI / 180.0;
        let pose = PartPose::offset_and_rotation(
            rel_x,
            rel_y,
            rel_z,
            -bone.rotation[0] * deg2rad,
            -bone.rotation[1] * deg2rad,
            bone.rotation[2] * deg2rad,
        );

        let mut cubes = CubeListBuilder::create();
        let mut bone_pf_quads: Vec<horizon_assets::geo::BakedQuad> = Vec::new();

        for cube in &bone.cubes {
            let local_origin = [
                cube.origin[0] - bone.pivot[0],
                -(cube.origin[1] + cube.size[1] - bone.pivot[1]),
                cube.origin[2] - bone.pivot[2],
            ];

            let inflate = cube.inflate + bone.inflate;
            let grow = CubeDeformation::new(inflate);

            match &cube.uv {
                GeoUv::Box(uv_offset) => {
                    cubes = cubes
                        .tex_offs(uv_offset[0] as i32, uv_offset[1] as i32)
                        .set_mirror(cube.mirror || bone.mirror)
                        .add_box_with(local_origin, cube.size, grow);
                }
                GeoUv::PerFace(_) => {
                    let mut raw_quads = Vec::new();
                    horizon_assets::geo::bake_cube(
                        cube,
                        model.texture_width,
                        model.texture_height,
                        &mut raw_quads,
                    );
                    for q in &mut raw_quads {
                        for vert in &mut q.vertices {
                            vert[0] -= bone.pivot[0];
                            vert[1] = -(vert[1] - bone.pivot[1]);
                            vert[2] -= bone.pivot[2];
                        }
                        q.normal[1] = -q.normal[1];
                    }
                    bone_pf_quads.extend(raw_quads);
                }
            }
        }

        if !bone_pf_quads.is_empty() {
            per_face_data.push(PerFaceQuads {
                bone: bone.name.clone(),
                quads: bone_pf_quads,
            });
        }

        let part_id = mesh.add_or_replace_child(parent_id, &bone.name, cubes, pose);
        bone_ids.insert(bone.name.clone(), part_id);
    }

    let layer = mod_api::LayerDefinition::create(mesh, model.texture_width, model.texture_height);
    (layer, per_face_data)
}

/// Convert a Bedrock/GeckoLib animation to Horizon's [`AnimationHolder`].
fn geo_animation_to_holder(
    id: Identifier,
    anim: &horizon_assets::geo_animation::GeoAnimation,
) -> Result<AnimationHolder, String> {
    use horizon_assets::geo_animation::LerpMode;

    let length = if anim.animation_length > 0.0 {
        anim.animation_length
    } else {
        let mut max = 0.0f32;
        for bone_anim in anim.bones.values() {
            for kf in bone_anim
                .position
                .iter()
                .chain(&bone_anim.rotation)
                .chain(&bone_anim.scale)
            {
                max = max.max(kf.time);
            }
        }
        if max <= 0.0 {
            return Err("animation has no length and no keyframes".into());
        }
        max
    };

    let looping = anim.loop_mode == horizon_assets::geo_animation::LoopMode::Loop;

    let mut bones: Vec<(String, Vec<AnimationChannel>)> = Vec::new();

    for (bone_name, bone_anim) in &anim.bones {
        let mut channels = Vec::new();

        let channel_data = [
            (&bone_anim.position, AnimationTarget::Position),
            (&bone_anim.rotation, AnimationTarget::Rotation),
            (&bone_anim.scale, AnimationTarget::Scale),
        ];

        for (kfs, target) in channel_data {
            if kfs.is_empty() {
                continue;
            }
            let empty_vars = horizon_assets::molang::VarProvider::new();
            let keyframes: Vec<Keyframe> = kfs
                .iter()
                .map(|kf| {
                    let v = kf.value.eval(&empty_vars);
                    let value = match target {
                        AnimationTarget::Position => [v[0], -v[1], v[2]],
                        AnimationTarget::Rotation => v.map(|d| d * 0.017_453_292),
                        AnimationTarget::Scale => v.map(|d| d - 1.0),
                        AnimationTarget::Registered(_) => v,
                    };
                    let interpolation = match &kf.lerp_mode {
                        LerpMode::CatmullRom => Interpolation::CatmullRom,
                        _ => Interpolation::Linear,
                    };
                    Keyframe {
                        time: kf.time,
                        pre: value,
                        post: value,
                        interpolation,
                    }
                })
                .collect();
            channels.push(AnimationChannel { target, keyframes });
        }

        if !channels.is_empty() {
            bones.push((bone_name.clone(), channels));
        }
    }

    Ok(AnimationHolder {
        id,
        length,
        looping,
        bones,
        types: Vec::new(),
    })
}

/// One animation file: `length` (seconds), optional `loop`, and `animations`, entries of a
/// `bone`, a `target` and its `keyframes` (`timestamp`, `target` values, `interpolation`). Values
/// go through vanilla's builder helpers (`KeyframeAnimations`): a position's y is negated
/// (`posVec`), a rotation is in degrees (`degreeVec`), a scale is a factor (`scaleVec` keeps its
/// offset from 1). A registered target's values are kept as written: its mod converts them at
/// bake. A target or interpolation neither built in nor registered fails the file, naming it.
pub fn parse(animation: Identifier, text: &str) -> Result<AnimationHolder, String> {
    let json: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let length = finite(&json["length"]).ok_or("no finite `length`")? as f32;
    if length <= 0.0 {
        return Err(format!("`length` {length} is not positive"));
    }
    let looping = match json.get("loop") {
        None => false,
        Some(value) => value.as_bool().ok_or("`loop` is not a boolean")?,
    };
    let entries = json["animations"]
        .as_array()
        .ok_or("no `animations` list")?;
    let mut bones: Vec<(String, Vec<AnimationChannel>)> = Vec::new();
    let mut types = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let bone = entry["bone"]
            .as_str()
            .ok_or_else(|| format!("animations[{index}]: no `bone`"))?;
        let target_id = id(&entry["target"]);
        let target = match target_id.as_deref() {
            Some("minecraft:position") => AnimationTarget::Position,
            Some("minecraft:rotation") => AnimationTarget::Rotation,
            Some("minecraft:scale") => AnimationTarget::Scale,
            other => match other
                .map(|id| type_index(&mut types, &TARGETS, id))
                .transpose()
                .map_err(|e| format!("animations[{index}]: {e}"))?
            {
                Some(Some(registered)) => AnimationTarget::Registered(registered),
                _ => {
                    return Err(format!(
                        "animations[{index}]: unknown target {}",
                        other.unwrap_or("(none)")
                    ));
                }
            },
        };
        let keyframes = entry["keyframes"]
            .as_array()
            .ok_or_else(|| format!("animations[{index}]: no `keyframes` list"))?
            .iter()
            .enumerate()
            .map(|(at, keyframe)| {
                keyframe_of(keyframe, target, &mut types)
                    .map_err(|e| format!("animations[{index}].keyframes[{at}]: {e}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let channel = AnimationChannel { target, keyframes };
        match bones.iter_mut().find(|(name, _)| name == bone) {
            Some((_, channels)) => channels.push(channel),
            None => bones.push((bone.to_owned(), vec![channel])),
        }
    }
    Ok(AnimationHolder {
        id: animation,
        length,
        looping,
        bones,
        types,
    })
}

/// A number that stays finite as an `f32`: 1e40 doesn't, it would become infinity.
fn finite(value: &Value) -> Option<f64> {
    let value = value.as_f64()?;
    (value as f32).is_finite().then_some(value)
}

/// A namespaced id, `minecraft:` when it names none (`Identifier.parse`).
fn id(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    Some(if text.contains(':') {
        text.to_owned()
    } else {
        format!("minecraft:{text}")
    })
}

fn keyframe_of(
    keyframe: &Value,
    target: AnimationTarget,
    types: &mut Vec<RegisteredAnimationType>,
) -> Result<Keyframe, String> {
    let time = finite(&keyframe["timestamp"]).ok_or("no finite `timestamp`")? as f32;
    let values = keyframe["target"]
        .as_array()
        .filter(|values| values.len() == 3)
        .ok_or("`target` is not three numbers")?;
    let mut v = [0.0f64; 3];
    for (slot, value) in v.iter_mut().zip(values) {
        *slot = finite(value).ok_or("`target` is not three finite numbers")?;
    }
    let value = match target {
        // KeyframeAnimations.posVec
        AnimationTarget::Position => [v[0] as f32, -(v[1] as f32), v[2] as f32],
        // KeyframeAnimations.degreeVec
        AnimationTarget::Rotation => v.map(|d| d as f32 * 0.017_453_292),
        // KeyframeAnimations.scaleVec
        AnimationTarget::Scale => v.map(|d| (d - 1.0) as f32),
        AnimationTarget::Registered(_) => v.map(|d| d as f32),
    };
    let interpolation_id = id(&keyframe["interpolation"]);
    let interpolation = match interpolation_id.as_deref() {
        Some("minecraft:linear") => Interpolation::Linear,
        Some("minecraft:catmullrom") => Interpolation::CatmullRom,
        other => match other
            .map(|id| type_index(types, &INTERPOLATIONS, id))
            .transpose()?
        {
            Some(Some(registered)) => Interpolation::Registered(registered),
            _ => {
                return Err(format!(
                    "unknown interpolation {}",
                    other.unwrap_or("(none)")
                ));
            }
        },
    };
    Ok(Keyframe {
        time,
        pre: value,
        post: value,
        interpolation,
    })
}

/// Runtime animation player for GeckoLib/Bedrock animations that evaluates Molang
/// expressions per-frame with entity state. Unlike the static `AnimationHolder` path
/// (which bakes Molang to constants at load time), this player keeps the raw
/// [`GeoAnimation`] and resolves `query.*` variables from an [`EntityMolangState`]
/// each frame.
pub struct GeoAnimationPlayer {
    animation: Arc<horizon_assets::geo_animation::GeoAnimation>,
    time: f32,
    playing: bool,
}

impl GeoAnimationPlayer {
    pub fn new(animation: Arc<horizon_assets::geo_animation::GeoAnimation>) -> Self {
        Self {
            animation,
            time: 0.0,
            playing: true,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if !self.playing {
            return;
        }
        self.time += dt;
        let len = self.animation.animation_length;
        if len > 0.0 {
            match self.animation.loop_mode {
                horizon_assets::geo_animation::LoopMode::Loop => self.time %= len,
                horizon_assets::geo_animation::LoopMode::Once if self.time >= len => {
                    self.time = len;
                    self.playing = false;
                }
                horizon_assets::geo_animation::LoopMode::HoldOnLastFrame if self.time >= len => {
                    self.time = len;
                }
                _ => {}
            }
        }
    }

    /// Return sound effects that should fire at the current animation time.
    pub fn pending_sounds(
        &self,
    ) -> impl Iterator<Item = &horizon_assets::geo_animation::SoundKeyframe> {
        let t = self.time;
        self.animation
            .sound_effects
            .iter()
            .filter(move |s| (s.time - t).abs() < 0.05)
    }

    /// Return particle effects that should fire at the current animation time.
    pub fn pending_particles(
        &self,
    ) -> impl Iterator<Item = &horizon_assets::geo_animation::ParticleKeyframe> {
        let t = self.time;
        self.animation
            .particle_effects
            .iter()
            .filter(move |p| (p.time - t).abs() < 0.05)
    }

    /// Apply the animation's current bone transforms to a `ModelPart` tree.
    /// Each bone's position, rotation, and scale keyframes are sampled at the
    /// current time, with Molang expressions evaluated using the given entity state.
    pub fn apply(
        &self,
        root: &mut mod_api::ModelPart,
        entity_state: &horizon_assets::molang::EntityMolangState,
    ) {
        let vars = horizon_assets::molang::entity_vars(entity_state);
        for (bone_name, bone_anim) in &self.animation.bones {
            let Some(part) = find_part_mut(root, bone_name) else {
                continue;
            };
            if !bone_anim.position.is_empty() {
                let pos = sample_channel(&bone_anim.position, self.time, &vars);
                part.offset_pos([pos[0], -pos[1], pos[2]]);
            }
            if !bone_anim.rotation.is_empty() {
                let rot = sample_channel(&bone_anim.rotation, self.time, &vars);
                part.offset_rotation(rot.map(|d| d * 0.017_453_292));
            }
            if !bone_anim.scale.is_empty() {
                let sc = sample_channel(&bone_anim.scale, self.time, &vars);
                part.offset_scale(sc.map(|d| d - 1.0));
            }
        }
    }
}

/// Recursively find a named part in a `ModelPart` tree.
fn find_part_mut<'a>(
    root: &'a mut mod_api::ModelPart,
    name: &str,
) -> Option<&'a mut mod_api::ModelPart> {
    if root.get_child(name).is_some() {
        return root.get_child_mut(name);
    }
    for (_, child) in root.children_mut() {
        if let Some(found) = find_part_mut(child, name) {
            return Some(found);
        }
    }
    None
}

/// Sample a GeckoLib bone channel at time `t`, respecting the keyframe's interpolation mode.
fn sample_channel(
    keyframes: &[horizon_assets::geo_animation::BoneKeyframe],
    time: f32,
    vars: &horizon_assets::molang::VarProvider,
) -> [f32; 3] {
    use horizon_assets::geo_animation::LerpMode;

    if keyframes.is_empty() {
        return [0.0; 3];
    }
    if keyframes.len() == 1 || time <= keyframes[0].time {
        return keyframes[0].value.eval(vars);
    }
    let last = keyframes.len() - 1;
    if time >= keyframes[last].time {
        return keyframes[last].value.eval(vars);
    }
    let next_idx = keyframes
        .iter()
        .position(|kf| kf.time > time)
        .unwrap_or(last);
    let prev_idx = next_idx.saturating_sub(1);
    let prev = &keyframes[prev_idx];
    let next = &keyframes[next_idx];
    let alpha = if next.time > prev.time {
        (time - prev.time) / (next.time - prev.time)
    } else {
        0.0
    };

    // When interpolating between prev→next:
    // - Use prev's post value (`.value`) as the outgoing value
    // - Use next's pre value (`.pre_value`) as the incoming value
    let next_incoming = next.pre_value.as_ref().unwrap_or(&next.value).eval(vars);

    match prev.lerp_mode {
        LerpMode::Step => prev.value.eval(vars),
        LerpMode::CatmullRom => {
            let p0 = if prev_idx > 0 {
                keyframes[prev_idx - 1].value.eval(vars)
            } else {
                prev.value.eval(vars)
            };
            let p1 = prev.value.eval(vars);
            let p2 = next_incoming;
            let p3 = if next_idx < last {
                keyframes[next_idx + 1].value.eval(vars)
            } else {
                next_incoming
            };
            std::array::from_fn(|i| catmull_rom(p0[i], p1[i], p2[i], p3[i], alpha))
        }
        LerpMode::Linear => {
            let a = prev.value.eval(vars);
            std::array::from_fn(|i| a[i] + (next_incoming[i] - a[i]) * alpha)
        }
    }
}

fn catmull_rom(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

fn tag_as_f32(tag: Option<&horizon_core::nbt::Tag>) -> Option<f32> {
    match tag? {
        horizon_core::nbt::Tag::Float(bits) => Some(f32::from_bits(*bits)),
        horizon_core::nbt::Tag::Double(bits) => Some(f64::from_bits(*bits) as f32),
        horizon_core::nbt::Tag::Int(v) => Some(*v as f32),
        horizon_core::nbt::Tag::Short(v) => Some(*v as f32),
        horizon_core::nbt::Tag::Byte(v) => Some(*v as f32),
        _ => None,
    }
}

fn tag_as_bool(tag: Option<&horizon_core::nbt::Tag>) -> Option<bool> {
    match tag? {
        horizon_core::nbt::Tag::Byte(v) => Some(*v != 0),
        _ => None,
    }
}

/// Build an [`EntityMolangState`] from an [`EntityRenderState`], mapping the entity's
/// render frame to Molang `query.*` variables for GeckoLib animation evaluation.
pub fn entity_state_to_molang(
    entity: &mod_api::EntityRenderState,
) -> horizon_assets::molang::EntityMolangState {
    let living = entity.living;
    horizon_assets::molang::EntityMolangState {
        anim_time: entity.age / 20.0,
        life_time: entity.age / 20.0,
        head_x_rot: living.map_or(0.0, |l| l.x_rot),
        head_y_rot: living.map_or(0.0, |l| l.y_rot),
        body_x_rot: entity.pitch,
        body_y_rot: living.map_or(entity.yaw, |l| l.body_rot),
        yaw: entity.yaw,
        pitch: entity.pitch,
        walk_position: living.map_or(0.0, |l| l.walk_animation_pos),
        walk_speed: living.map_or(0.0, |l| l.walk_animation_speed),
        scale: living.map_or(1.0, |l| l.scale),
        age_scale: living.map_or(1.0, |l| l.age_scale),
        health: tag_as_f32(entity.values.get("geckolib:health")).unwrap_or(20.0),
        max_health: tag_as_f32(entity.values.get("geckolib:max_health")).unwrap_or(20.0),
        is_baby: living.is_some_and(|l| l.is_baby),
        is_in_water: living.is_some_and(|l| l.is_in_water),
        is_on_ground: tag_as_bool(entity.values.get("geckolib:on_ground")).unwrap_or(true),
        death_time: living.map_or(0.0, |l| l.death_time),
        partial_tick: entity.partial,
        is_sneaking: living.is_some_and(|l| l.pose == mod_api::Pose::Crouching),
        is_swimming: living.is_some_and(|l| l.pose == mod_api::Pose::Swimming),
        is_sleeping: living.is_some_and(|l| l.pose == mod_api::Pose::Sleeping),
        is_sprinting: tag_as_bool(entity.values.get("geckolib:sprinting")).unwrap_or(false),
        ground_speed: living.map_or(0.0, |l| l.walk_animation_speed),
        modified_move_speed: living.map_or(0.0, |l| l.walk_animation_speed),
        distance_from_camera: tag_as_f32(entity.values.get("geckolib:distance_from_camera"))
            .unwrap_or(0.0),
    }
}

/// Evaluate a GeckoLib animation controller (state machine) statelessly.
///
/// Since `EntityRenderer` is shared and stateless, we can't track per-entity state across
/// frames. Instead, we evaluate the controller's state machine from the initial state and
/// follow transitions until we find a stable state (one whose transitions don't fire).
/// This covers the common case of condition-based state selection (idle vs walk vs attack).
fn evaluate_controller_state<'a>(
    controller: &'a horizon_assets::geo_controller::GeoAnimationController,
    vars: &horizon_assets::molang::VarProvider,
) -> &'a str {
    let mut current = controller.initial_state.as_str();
    let mut visited = Vec::with_capacity(controller.states.len());

    for _ in 0..controller.states.len() {
        let Some(state) = controller.states.get(current) else {
            break;
        };
        let mut transitioned = false;
        for transition in &state.transitions {
            if transition.condition.eval(vars) != 0.0 {
                if visited.contains(&transition.target_state.as_str()) {
                    return transition.target_state.as_str();
                }
                visited.push(current);
                current = &transition.target_state;
                transitioned = true;
                break;
            }
        }
        if !transitioned {
            break;
        }
    }
    current
}

/// A reusable [`EntityRenderer`] for entities that use GeckoLib/Bedrock geometry and
/// animations. It holds the baked `LayerDefinition` (from a `GeoModel`), one or more
/// `GeoAnimation`s, and the texture sprite path. Each frame it:
///
/// 1. Bakes a fresh `ModelPart` tree from the layer definition
/// 2. Ticks and applies all active animations via [`GeoAnimationPlayer`]
/// 3. Draws the animated tree with `draw.model_part()`
///
/// Because `EntityRenderer` is `Send + Sync` and shared across entities of the same type,
/// this renderer bakes a fresh `ModelPart` from the stored `LayerDefinition` per frame.
pub struct GeckoLibEntityRenderer {
    layer: mod_api::LayerDefinition,
    per_face_quads: Vec<PerFaceQuads>,
    animations: Vec<Arc<horizon_assets::geo_animation::GeoAnimation>>,
    animations_by_name: BTreeMap<String, Arc<horizon_assets::geo_animation::GeoAnimation>>,
    controllers: Vec<Arc<horizon_assets::geo_controller::GeoAnimationController>>,
    sprite: String,
}

impl GeckoLibEntityRenderer {
    /// Create a renderer from a parsed `GeoModel` and optional animations.
    pub fn new(
        model: &horizon_assets::geo::GeoModel,
        animations: Vec<Arc<horizon_assets::geo_animation::GeoAnimation>>,
        sprite: String,
    ) -> Self {
        let (layer, per_face_quads) = geo_model_to_layer(model);
        Self {
            layer,
            per_face_quads,
            animations_by_name: BTreeMap::new(),
            animations,
            controllers: Vec::new(),
            sprite,
        }
    }

    /// Create a renderer from an already-built `LayerDefinition`.
    pub fn from_layer(
        layer: mod_api::LayerDefinition,
        animations: Vec<Arc<horizon_assets::geo_animation::GeoAnimation>>,
        sprite: String,
    ) -> Self {
        Self {
            layer,
            per_face_quads: Vec::new(),
            animations_by_name: BTreeMap::new(),
            animations,
            controllers: Vec::new(),
            sprite,
        }
    }

    /// Add named animations that controllers can reference.
    pub fn with_named_animations(
        mut self,
        named: BTreeMap<String, Arc<horizon_assets::geo_animation::GeoAnimation>>,
    ) -> Self {
        self.animations_by_name = named;
        self
    }

    /// Add animation controllers (state machines).
    pub fn with_controllers(
        mut self,
        controllers: Vec<Arc<horizon_assets::geo_controller::GeoAnimationController>>,
    ) -> Self {
        self.controllers = controllers;
        self
    }
}

fn draw_per_face_quads(
    root: &mod_api::ModelPart,
    pf_data: &[PerFaceQuads],
    sprite: &str,
    draw: &mut dyn mod_api::BlockEntityDrawContext,
) {
    for entry in pf_data {
        let mut path = Vec::new();
        if !find_bone_path(root, &entry.bone, &mut path) {
            continue;
        }
        if path.iter().any(|p| !p.visible) {
            continue;
        }
        draw.push();
        for bone in &path {
            apply_bone_transform(bone, draw);
        }
        for q in &entry.quads {
            let corners = [
                [q.vertices[0][0], q.vertices[0][1], q.vertices[0][2]],
                [q.vertices[1][0], q.vertices[1][1], q.vertices[1][2]],
                [q.vertices[2][0], q.vertices[2][1], q.vertices[2][2]],
                [q.vertices[3][0], q.vertices[3][1], q.vertices[3][2]],
            ];
            let uv = [
                q.vertices[0][3],
                q.vertices[0][4],
                q.vertices[2][3],
                q.vertices[2][4],
            ];
            draw.quad(sprite, corners, uv, 0xFF_FFFF);
        }
        draw.pop();
    }
}

fn find_bone_path<'a>(
    part: &'a mod_api::ModelPart,
    name: &str,
    path: &mut Vec<&'a mod_api::ModelPart>,
) -> bool {
    for (child_name, child) in part.children() {
        path.push(child);
        if child_name == name {
            return true;
        }
        if find_bone_path(child, name, path) {
            return true;
        }
        path.pop();
    }
    false
}

fn apply_bone_transform(bone: &mod_api::ModelPart, draw: &mut dyn mod_api::BlockEntityDrawContext) {
    let rad2deg = 180.0 / std::f32::consts::PI;
    draw.translate([bone.x / 16.0, bone.y / 16.0, bone.z / 16.0]);
    if bone.z_rot != 0.0 {
        draw.rotate_about([0.0, 0.0, 1.0], bone.z_rot * rad2deg, [0.0; 3]);
    }
    if bone.y_rot != 0.0 {
        draw.rotate_about([0.0, 1.0, 0.0], bone.y_rot * rad2deg, [0.0; 3]);
    }
    if bone.x_rot != 0.0 {
        draw.rotate_about([1.0, 0.0, 0.0], bone.x_rot * rad2deg, [0.0; 3]);
    }
    if bone.x_scale != 1.0 || bone.y_scale != 1.0 || bone.z_scale != 1.0 {
        draw.scale([bone.x_scale, bone.y_scale, bone.z_scale]);
    }
}

impl mod_api::EntityRenderer for GeckoLibEntityRenderer {
    fn submit(
        &self,
        entity: &mod_api::EntityRenderState,
        draw: &mut dyn mod_api::BlockEntityDrawContext,
    ) -> Result<(), String> {
        let mut root = self.layer.bake_root();

        let molang_state = entity_state_to_molang(entity);
        let mut vars = horizon_assets::molang::entity_vars(&molang_state);
        let elapsed = entity.age / 20.0;

        // Apply animations from controllers (state machines)
        for controller in &self.controllers {
            let state_name = evaluate_controller_state(controller, &vars);
            if let Some(state) = controller.states.get(state_name) {
                // Run on_entry scripts (they can set variables used by animations)
                for expr in &state.on_entry {
                    expr.eval_mut(&mut vars);
                }
                for state_anim in &state.animations {
                    if let Some(anim) = self.animations_by_name.get(&state_anim.name) {
                        let blend = state_anim.blend_value.eval(&vars);
                        if blend > 0.001 {
                            let mut player = GeoAnimationPlayer::new(anim.clone());
                            player.tick(elapsed);
                            player.apply(&mut root, &molang_state);
                        }
                    }
                }
            }
        }

        // Apply standalone animations (play simultaneously)
        for anim_arc in &self.animations {
            let mut player = GeoAnimationPlayer::new(anim_arc.clone());
            player.tick(elapsed);
            player.apply(&mut root, &molang_state);
        }

        if entity.living.is_some() {
            draw.push();
            draw.scale([1.0, -1.0, -1.0]);
            draw.translate([0.0, -1.501, 0.0]);
        }

        draw.model_part(&root, &self.sprite, 0xFF_FFFF);

        // Draw per-face UV quads that couldn't go through CubeListBuilder
        if !self.per_face_quads.is_empty() {
            draw_per_face_quads(&root, &self.per_face_quads, &self.sprite, draw);
        }

        if entity.living.is_some() {
            draw.pop();
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource_source::{Resource, ResourceSource};
    use mod_api::{AnimationState, ModelPart, PartPose};
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

    const SWING: &str = r#"{"length": 2.0, "loop": true, "animations": [
        {"bone": "arm", "target": "minecraft:rotation", "keyframes": [
            {"timestamp": 0.0, "target": [0, 0, 0], "interpolation": "minecraft:linear"},
            {"timestamp": 1.0, "target": [90, 0, -45], "interpolation": "linear"}]},
        {"bone": "arm", "target": "minecraft:position", "keyframes": [
            {"timestamp": 0.0, "target": [1, 2, 3], "interpolation": "minecraft:catmullrom"}]},
        {"bone": "body", "target": "minecraft:scale", "keyframes": [
            {"timestamp": 0.0, "target": [2, 1, 0.5], "interpolation": "minecraft:linear"}]}
    ]}"#;

    /// A file of the test animation `test:animation`.
    fn read(text: &str) -> Result<AnimationHolder, String> {
        parse(Identifier::parse("test:animation").unwrap(), text)
    }

    fn key(holder: &AnimationHolder, bone: usize, channel: usize, at: usize) -> Keyframe {
        holder.bones[bone].1[channel].keyframes[at]
    }

    /// Values go through vanilla's builder helpers: degrees to radians, y negated, scale as an
    /// offset from 1. 90 and -45 degrees times `degreeVec`'s factor round to the f32 quarter and
    /// eighth turns exactly (worked out apart from this code).
    #[test]
    fn a_file_parses_with_vanillas_units_and_groups_its_bones() {
        let holder = read(SWING).unwrap();
        assert_eq!((holder.length, holder.looping), (2.0, true));
        let bones: Vec<&str> = holder.bones.iter().map(|(b, _)| b.as_str()).collect();
        assert_eq!(
            bones,
            ["arm", "body"],
            "two entries of `arm` share its bone"
        );
        let swing = key(&holder, 0, 0, 1);
        assert_eq!(swing.post, [FRAC_PI_2, 0.0, -FRAC_PI_4]);
        assert_eq!(swing.pre, swing.post);
        assert_eq!(
            swing.interpolation,
            Interpolation::Linear,
            "an unnamespaced id is minecraft's"
        );
        let at = key(&holder, 0, 1, 0);
        assert_eq!(at.post, [1.0, -2.0, 3.0]);
        assert_eq!(at.interpolation, Interpolation::CatmullRom);
        assert_eq!(key(&holder, 1, 0, 0).post, [1.0, 0.0, -0.5]);
        assert!(
            !read(r#"{"length":1,"animations":[]}"#).unwrap().looping,
            "loop defaults to false"
        );
    }

    #[test]
    fn an_unknown_target_or_interpolation_fails_the_file_by_name() {
        let bad_target =
            r#"{"length":1,"animations":[{"bone":"a","target":"mymod:glow","keyframes":[]}]}"#;
        assert_eq!(
            read(bad_target).unwrap_err(),
            "animations[0]: unknown target mymod:glow"
        );
        let bad_interpolation = r#"{"length":1,"animations":[{"bone":"a","target":"minecraft:scale",
            "keyframes":[{"timestamp":0,"target":[1,1,1],"interpolation":"mymod:bounce"}]}]}"#;
        assert_eq!(
            read(bad_interpolation).unwrap_err(),
            "animations[0].keyframes[0]: unknown interpolation mymod:bounce"
        );
        assert!(read(r#"{"animations":[]}"#).is_err(), "no length");
        assert_eq!(
            read(r#"{"length":0,"loop":true,"animations":[]}"#).unwrap_err(),
            "`length` 0 is not positive"
        );
        assert_eq!(
            read(r#"{"length":1e40,"animations":[]}"#).unwrap_err(),
            "no finite `length`"
        );
        let huge = r#"{"length":1,"animations":[{"bone":"a","target":"minecraft:scale",
            "keyframes":[{"timestamp":0,"target":[1,1e40,1],"interpolation":"minecraft:linear"}]}]}"#;
        assert_eq!(
            read(huge).unwrap_err(),
            "animations[0].keyframes[0]: `target` is not three finite numbers"
        );
        let late = r#"{"length":1,"animations":[{"bone":"a","target":"minecraft:scale",
            "keyframes":[{"timestamp":1e40,"target":[1,1,1],"interpolation":"minecraft:linear"}]}]}"#;
        assert_eq!(
            read(late).unwrap_err(),
            "animations[0].keyframes[0]: no finite `timestamp`"
        );
        let short = r#"{"length":1,"animations":[{"bone":"a","target":"minecraft:scale",
            "keyframes":[{"timestamp":0,"target":[1,1],"interpolation":"minecraft:linear"}]}]}"#;
        assert!(read(short).is_err(), "two values");
    }

    #[test]
    fn registration_keeps_each_kind_once_with_its_mod() {
        let target = |id: &str| JsonAnimationType::Target(Identifier::parse(id).unwrap());
        let interpolation =
            |id: &str| JsonAnimationType::Interpolation(Identifier::parse(id).unwrap());
        let kept = keep([
            (target("animreg:glow"), "one"),
            (target("animreg:glow"), "two"),
            (interpolation("animreg:glow"), "two"),
            (target("minecraft:glow"), "one"),
        ]);
        let kept: Vec<_> = kept
            .iter()
            .map(|t| (t.kind.clone(), t.owner.as_str()))
            .collect();
        assert_eq!(
            kept,
            [
                (target("animreg:glow"), "one"),
                (interpolation("animreg:glow"), "two")
            ],
            "a second target of an id is refused, an interpolation of it is its own kind"
        );
    }

    /// A registered target keeps the file's values as written, its keyframes may use a
    /// registered interpolation, and each type is listed once with the mod that registered it.
    #[test]
    fn a_file_names_registered_types_by_index() {
        keep([
            (
                JsonAnimationType::Target(Identifier::parse("animfile:pulse").unwrap()),
                "pulser",
            ),
            (
                JsonAnimationType::Interpolation(Identifier::parse("animfile:step").unwrap()),
                "stepper",
            ),
        ]);
        let holder = read(
            r#"{"length": 1, "animations": [
            {"bone": "a", "target": "animfile:pulse", "keyframes": [
                {"timestamp": 0, "target": [90, 2, 1], "interpolation": "animfile:step"},
                {"timestamp": 1, "target": [0, 0, 0], "interpolation": "linear"}]},
            {"bone": "a", "target": "minecraft:position", "keyframes": [
                {"timestamp": 0, "target": [0, 2, 0], "interpolation": "animfile:step"}]}
        ]}"#,
        )
        .unwrap();
        let owners: Vec<_> = holder
            .types
            .iter()
            .map(|t| (t.id().to_string(), t.owner.as_str()))
            .collect();
        assert_eq!(
            owners,
            [
                ("animfile:pulse".to_owned(), "pulser"),
                ("animfile:step".to_owned(), "stepper")
            ]
        );
        let channels = &holder.bones[0].1;
        assert_eq!(channels[0].target, AnimationTarget::Registered(0));
        let first = key(&holder, 0, 0, 0);
        assert_eq!(first.post, [90.0, 2.0, 1.0], "not converted to radians");
        assert_eq!(first.interpolation, Interpolation::Registered(1));
        let built_in = key(&holder, 0, 1, 0);
        assert_eq!(built_in.post, [0.0, -2.0, 0.0], "posVec still applies");
        assert_eq!(
            built_in.interpolation,
            Interpolation::Registered(1),
            "the second use shares the first's index"
        );
        let huge = r#"{"length":1,"animations":[{"bone":"a","target":"animfile:pulse",
            "keyframes":[{"timestamp":0,"target":[1e40,0,0],"interpolation":"linear"}]}]}"#;
        assert_eq!(
            read(huge).unwrap_err(),
            "animations[0].keyframes[0]: `target` is not three finite numbers",
            "a registered target's raw values are checked as the built-in ones are"
        );
        let still = r#"{"length":0,"loop":true,"animations":[{"bone":"a","target":"animfile:pulse",
            "keyframes":[{"timestamp":0,"target":[1,1,1],"interpolation":"animfile:step"}]}]}"#;
        assert_eq!(read(still).unwrap_err(), "`length` 0 is not positive");
    }

    /// A target and an interpolation are separate kinds: an id registered only as a target fails
    /// a file that names it as an interpolation, by name.
    #[test]
    fn a_registered_target_is_not_an_interpolation() {
        keep([(
            JsonAnimationType::Target(Identifier::parse("animkind:pulse").unwrap()),
            "pulser",
        )]);
        let as_interpolation = r#"{"length":1,"animations":[{"bone":"a","target":"animkind:pulse",
            "keyframes":[{"timestamp":0,"target":[1,1,1],"interpolation":"animkind:pulse"}]}]}"#;
        assert_eq!(
            read(as_interpolation).unwrap_err(),
            "animations[0].keyframes[0]: unknown interpolation animkind:pulse"
        );
    }

    /// Every load reads the files again: a nested path is part of the id, a broken file is left
    /// out while the others load, and an edited file plays its new pose on a mod's own model.
    #[test]
    fn a_mod_animation_loads_by_id_and_a_reload_reads_the_edited_file() {
        let source = |swing: &str| {
            ResourceSource::indexed(
                [
                    (
                        "assets/golems/neoforge/animations/entity/golem/swing.json",
                        swing.to_owned(),
                    ),
                    (
                        "assets/golems/neoforge/animations/entity/broken.json",
                        "{".to_owned(),
                    ),
                    ("assets/golems/other/swing.json", SWING.to_owned()),
                ]
                .into_iter()
                .map(|(name, text)| (name.to_owned(), Resource::bytes(text.into_bytes())))
                .collect(),
            )
        };
        let id = Identifier::parse("golems:golem/swing").unwrap();
        let model = ModelPart::new(
            Vec::new(),
            vec![(
                "arm".to_owned(),
                ModelPart::new(Vec::new(), Vec::new(), PartPose::ZERO),
            )],
            PartPose::ZERO,
        );
        let arm_x_rot = |animations: &Animations| {
            let holder = animations.get(&id).expect("the file loads by its id");
            let mut posed = model.clone();
            let mut state = AnimationState::new();
            state.start(0);
            // 10 ticks: 500 ms, halfway to the second keyframe.
            holder.bake(&model).unwrap().apply(&mut posed, &state, 10.0);
            posed.get_child("arm").unwrap().x_rot
        };
        let first = Animations::load(&source(SWING));
        assert_eq!(first.0.len(), 1, "only the good file under the folder");
        assert_eq!(arm_x_rot(&first), FRAC_PI_4);
        let edited = SWING.replace("[90, 0, -45]", "[180, 0, 0]");
        assert_eq!(arm_x_rot(&Animations::load(&source(&edited))), FRAC_PI_2);
    }

    /// A minimal draw context that records what was drawn, for testing
    /// [`GeckoLibEntityRenderer`].
    struct RecordingDraw {
        model_parts_drawn: Vec<(String, u32)>,
        transforms: Vec<String>,
    }

    impl RecordingDraw {
        fn new() -> Self {
            Self {
                model_parts_drawn: Vec::new(),
                transforms: Vec::new(),
            }
        }
    }

    impl mod_api::BlockEntityDrawContext for RecordingDraw {
        fn push(&mut self) {
            self.transforms.push("push".into());
        }
        fn pop(&mut self) {
            self.transforms.push("pop".into());
        }
        fn translate(&mut self, by: [f32; 3]) {
            self.transforms
                .push(format!("translate({},{},{})", by[0], by[1], by[2]));
        }
        fn scale(&mut self, by: [f32; 3]) {
            self.transforms
                .push(format!("scale({},{},{})", by[0], by[1], by[2]));
        }
        fn model_part(&mut self, _part: &mod_api::ModelPart, sprite: &str, tint: u32) -> bool {
            self.model_parts_drawn.push((sprite.to_owned(), tint));
            true
        }
        fn partial(&self) -> f32 {
            0.5
        }
        fn game_time(&self) -> i64 {
            100
        }
        fn animation_time(&self) -> f64 {
            5.0
        }
        fn light(&self) -> u32 {
            0xF000F0
        }
    }

    /// A simple cube geometry for testing.
    const TEST_GEO: &str = r#"{
        "format_version": "1.14.0",
        "minecraft:geometry": [{
            "description": {
                "identifier": "geometry.test_mob",
                "texture_width": 64,
                "texture_height": 64
            },
            "bones": [
                {
                    "name": "body",
                    "pivot": [0, 12, 0],
                    "cubes": [{"origin": [-4, 8, -2], "size": [8, 8, 4], "uv": [0, 16]}]
                },
                {
                    "name": "head",
                    "parent": "body",
                    "pivot": [0, 24, 0],
                    "cubes": [{"origin": [-4, 24, -4], "size": [8, 8, 8], "uv": [0, 0]}]
                }
            ]
        }]
    }"#;

    /// A simple head-nod animation for testing.
    const TEST_ANIM: &str = r#"{
        "format_version": "1.8.0",
        "animations": {
            "animation.test_mob.idle": {
                "animation_length": 2.0,
                "loop": true,
                "bones": {
                    "head": {
                        "rotation": {
                            "0.0": [0, 0, 0],
                            "1.0": [15, 0, 0],
                            "2.0": [0, 0, 0]
                        }
                    }
                }
            }
        }
    }"#;

    use mod_api::__private::built;

    fn test_entity(age: f32) -> mod_api::EntityRenderState {
        built::EntityRenderState {
            id: 1,
            partial: 0.5,
            age,
            yaw: 0.0,
            pitch: 0.0,
            living: None,
            item: None,
            values: Default::default(),
        }
        .into()
    }

    fn test_living_entity(age: f32) -> mod_api::EntityRenderState {
        let living: mod_api::LivingRenderState = built::LivingRenderState {
            body_rot: 90.0,
            y_rot: 0.0,
            x_rot: 0.0,
            death_time: 0.0,
            walk_animation_pos: 0.0,
            walk_animation_speed: 0.0,
            scale: 1.0,
            age_scale: 1.0,
            is_upside_down: false,
            is_baby: false,
            is_in_water: false,
            has_red_overlay: false,
            pose: mod_api::Pose::Standing,
            bed_orientation: None,
        }
        .into();
        built::EntityRenderState {
            id: 1,
            partial: 0.5,
            age,
            yaw: 90.0,
            pitch: 0.0,
            living: Some(living),
            item: None,
            values: Default::default(),
        }
        .into()
    }

    #[test]
    fn geckolib_renderer_submits_model_part_with_sprite_and_tint() {
        use mod_api::EntityRenderer;

        let geo_file = horizon_assets::geo::parse(TEST_GEO).unwrap();
        let model = &geo_file.models[0];
        let renderer = GeckoLibEntityRenderer::new(model, vec![], "test:entity/mob".into());
        let entity = test_entity(100.0);
        let mut draw = RecordingDraw::new();
        renderer.submit(&entity, &mut draw).unwrap();
        assert_eq!(draw.model_parts_drawn.len(), 1);
        assert_eq!(draw.model_parts_drawn[0].0, "test:entity/mob");
        assert_eq!(draw.model_parts_drawn[0].1, 0xFF_FFFF);
        assert!(
            draw.transforms.is_empty(),
            "non-living entity: no model frame transform"
        );
    }

    #[test]
    fn geckolib_renderer_applies_living_entity_transforms() {
        use mod_api::EntityRenderer;

        let geo_file = horizon_assets::geo::parse(TEST_GEO).unwrap();
        let model = &geo_file.models[0];
        let renderer = GeckoLibEntityRenderer::new(model, vec![], "test:entity/mob".into());
        let entity = test_living_entity(100.0);
        let mut draw = RecordingDraw::new();
        renderer.submit(&entity, &mut draw).unwrap();
        assert_eq!(draw.model_parts_drawn.len(), 1);
        assert!(
            draw.transforms.contains(&"push".to_string()),
            "living entity push/pop"
        );
        assert!(
            draw.transforms.contains(&"pop".to_string()),
            "living entity push/pop"
        );
        assert!(
            draw.transforms.contains(&"scale(1,-1,-1)".to_string()),
            "y-flip for living entity"
        );
    }

    #[test]
    fn geckolib_renderer_with_animation_does_not_error() {
        use mod_api::EntityRenderer;

        let geo_file = horizon_assets::geo::parse(TEST_GEO).unwrap();
        let model = &geo_file.models[0];
        let anim_file = horizon_assets::geo_animation::parse(TEST_ANIM).unwrap();
        let anim = anim_file.animations.into_values().next().unwrap();
        let renderer =
            GeckoLibEntityRenderer::new(model, vec![Arc::new(anim)], "test:entity/mob".into());
        let entity = test_entity(20.0);
        let mut draw = RecordingDraw::new();
        let result = renderer.submit(&entity, &mut draw);
        assert!(result.is_ok());
        assert_eq!(draw.model_parts_drawn.len(), 1);
    }

    #[test]
    fn entity_state_to_molang_maps_living_fields() {
        let living: mod_api::LivingRenderState = built::LivingRenderState {
            body_rot: 30.0,
            y_rot: 15.0,
            x_rot: -5.0,
            death_time: 0.0,
            walk_animation_pos: 3.5,
            walk_animation_speed: 0.8,
            scale: 1.5,
            age_scale: 0.5,
            is_upside_down: false,
            is_baby: true,
            is_in_water: true,
            has_red_overlay: false,
            pose: mod_api::Pose::Standing,
            bed_orientation: None,
        }
        .into();
        let entity: mod_api::EntityRenderState = built::EntityRenderState {
            id: 1,
            partial: 0.75,
            age: 200.0,
            yaw: 45.0,
            pitch: -10.0,
            living: Some(living),
            item: None,
            values: Default::default(),
        }
        .into();
        let state = entity_state_to_molang(&entity);
        assert_eq!(state.anim_time, 200.0 / 20.0);
        assert_eq!(state.head_x_rot, -5.0);
        assert_eq!(state.head_y_rot, 15.0);
        assert_eq!(state.body_y_rot, 30.0);
        assert_eq!(state.walk_position, 3.5);
        assert_eq!(state.walk_speed, 0.8);
        assert_eq!(state.scale, 1.5);
        assert_eq!(state.age_scale, 0.5);
        assert!(state.is_baby);
        assert!(state.is_in_water);
        assert_eq!(state.partial_tick, 0.75);
    }

    #[test]
    fn controller_selects_animation_by_state() {
        use mod_api::EntityRenderer;

        let geo_file = horizon_assets::geo::parse(TEST_GEO).unwrap();
        let model = &geo_file.models[0];
        let anim_file = horizon_assets::geo_animation::parse(TEST_ANIM).unwrap();
        let anim = Arc::new(anim_file.animations.into_values().next().unwrap());

        let controller_json = r#"{
            "format_version": "1.10.0",
            "animation_controllers": {
                "controller.animation.mob.move": {
                    "initial_state": "idle",
                    "states": {
                        "idle": {
                            "animations": [],
                            "transitions": [{"walking": "query.is_moving"}]
                        },
                        "walking": {
                            "animations": ["animation.mob.walk"],
                            "transitions": [{"idle": "!query.is_moving"}]
                        }
                    }
                }
            }
        }"#;
        let ctrl_file = horizon_assets::geo_controller::parse(controller_json).unwrap();
        let controller = Arc::new(ctrl_file.controllers.into_values().next().unwrap());

        let mut named = BTreeMap::new();
        named.insert("animation.mob.walk".to_string(), anim);
        let renderer = GeckoLibEntityRenderer::new(model, vec![], "test:entity/mob".into())
            .with_named_animations(named)
            .with_controllers(vec![controller]);

        // Entity not moving: should select "idle" state (no animations)
        let entity = test_entity(100.0);
        let mut draw = RecordingDraw::new();
        renderer.submit(&entity, &mut draw).unwrap();
        assert_eq!(draw.model_parts_drawn.len(), 1);
    }
}
