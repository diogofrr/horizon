//! GeckoLib entity renderers for AoA mobs.
//!
//! Converts parsed `GeoModel` data into Horizon's `LayerDefinition` / `ModelPart`
//! tree and implements `EntityRenderer` so the game draws each mob using
//! `draw.model_part()`.

use mod_api::{
    BlockEntityDrawContext, CubeDeformation, CubeListBuilder, EntityRenderState, EntityRenderer,
    LayerDefinition, MeshDefinition, ModelPart, PartPose,
};
use std::sync::Arc;

use crate::geckolib::{self, GeoAnimation, GeoModel, Keyframe, LerpMode};

/// One AoA mob renderer: holds the baked `LayerDefinition` and animations.
pub struct AoaEntityRenderer {
    layer: LayerDefinition,
    animations: Vec<GeoAnimation>,
    sprite: String,
}

impl AoaEntityRenderer {
    pub fn new(model: &GeoModel, animations: Vec<GeoAnimation>, sprite: String) -> Self {
        let layer = geo_to_layer(model);
        Self {
            layer,
            animations,
            sprite,
        }
    }
}

impl EntityRenderer for AoaEntityRenderer {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let mut root = self.layer.bake_root();

        if let Some(living) = &entity.living {
            root.reset_all_poses();
            apply_animations(&mut root, &self.animations, entity.age, living.walk_animation_speed);
        }

        draw.model_part(&root, &self.sprite, 0xFF_FFFF);
        Ok(())
    }
}

fn apply_animations(
    root: &mut ModelPart,
    animations: &[GeoAnimation],
    age: f32,
    walk_speed: f32,
) {
    for anim in animations {
        let is_walk = anim.identifier.contains("walk") || anim.identifier.contains("move");
        let speed_factor = if is_walk { walk_speed.min(1.0) } else { 1.0 };
        if speed_factor < 0.001 && is_walk {
            continue;
        }

        let length = anim.length as f32;
        let t = if length > 0.0 {
            match anim.loop_mode {
                geckolib::LoopMode::Loop => age % length,
                geckolib::LoopMode::Once => age.min(length),
                geckolib::LoopMode::HoldOnLastFrame => age.min(length),
            }
        } else {
            0.0
        };

        let paths: Vec<(String, Vec<String>)> = anim
            .bone_animations
            .keys()
            .filter_map(|name| {
                find_part_path(root, name).map(|path| (name.clone(), path))
            })
            .collect();

        for (bone_name, path) in &paths {
            let bone_anim = &anim.bone_animations[bone_name];
            if let Some(part) = get_part_by_path(root, path) {
                let rot = sample_channel(&bone_anim.rotation, t);
                let pos = sample_channel(&bone_anim.position, t);
                let scale = sample_channel(&bone_anim.scale, t);

                let deg2rad = std::f32::consts::PI / 180.0;
                part.offset_rotation([
                    rot[0] * deg2rad * speed_factor,
                    rot[1] * deg2rad * speed_factor,
                    rot[2] * deg2rad * speed_factor,
                ]);
                part.offset_pos([
                    pos[0] * speed_factor,
                    pos[1] * speed_factor,
                    pos[2] * speed_factor,
                ]);
                if scale != [0.0; 3] {
                    part.offset_scale([
                        scale[0] * speed_factor,
                        scale[1] * speed_factor,
                        scale[2] * speed_factor,
                    ]);
                }
            }
        }
    }
}

fn find_part_path(root: &ModelPart, name: &str) -> Option<Vec<String>> {
    for (child_name, child) in root.children() {
        if child_name == name {
            return Some(vec![child_name.to_string()]);
        }
        if let Some(mut path) = find_part_path(child, name) {
            path.insert(0, child_name.to_string());
            return Some(path);
        }
    }
    None
}

fn get_part_by_path<'a>(root: &'a mut ModelPart, path: &[String]) -> Option<&'a mut ModelPart> {
    let mut current = root;
    for segment in path {
        current = current.get_child_mut(segment)?;
    }
    Some(current)
}

fn sample_channel(keyframes: &[Keyframe], t: f32) -> [f32; 3] {
    if keyframes.is_empty() {
        return [0.0; 3];
    }
    if keyframes.len() == 1 {
        return keyframes[0].value.map(|v| v as f32);
    }

    let t64 = t as f64;
    if t64 <= keyframes[0].time {
        return keyframes[0].value.map(|v| v as f32);
    }
    if t64 >= keyframes.last().unwrap().time {
        return keyframes.last().unwrap().value.map(|v| v as f32);
    }

    for i in 0..keyframes.len() - 1 {
        let a = &keyframes[i];
        let b = &keyframes[i + 1];
        if t64 >= a.time && t64 < b.time {
            let dt = (b.time - a.time) as f32;
            if dt <= 0.0 {
                return a.value.map(|v| v as f32);
            }
            let frac = ((t64 - a.time) / (b.time - a.time)) as f32;
            return match a.lerp_mode {
                LerpMode::Step => a.value.map(|v| v as f32),
                LerpMode::Linear => {
                    std::array::from_fn(|j| {
                        let va = a.value[j] as f32;
                        let vb = b.value[j] as f32;
                        va + (vb - va) * frac
                    })
                }
                LerpMode::CatmullRom => {
                    let p0 = if i > 0 { &keyframes[i - 1] } else { a };
                    let p3 = if i + 2 < keyframes.len() {
                        &keyframes[i + 2]
                    } else {
                        b
                    };
                    std::array::from_fn(|j| {
                        catmull_rom(
                            p0.value[j] as f32,
                            a.value[j] as f32,
                            b.value[j] as f32,
                            p3.value[j] as f32,
                            frac,
                        )
                    })
                }
            };
        }
    }
    keyframes.last().unwrap().value.map(|v| v as f32)
}

fn catmull_rom(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

/// Convert a parsed GeckoLib `GeoModel` into Horizon's `LayerDefinition`.
fn geo_to_layer(model: &GeoModel) -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root_id = mesh.root();

    let root_bones: Vec<usize> = model
        .bones
        .iter()
        .enumerate()
        .filter(|(_, b)| b.parent.is_none())
        .map(|(i, _)| i)
        .collect();

    for &idx in &root_bones {
        add_bone_to_mesh(&mut mesh, root_id, &model.bones, idx);
    }

    LayerDefinition::create(mesh, model.texture_width, model.texture_height)
}

fn add_bone_to_mesh(
    mesh: &mut MeshDefinition,
    parent_id: mod_api::PartId,
    bones: &[geckolib::Bone],
    bone_idx: usize,
) {
    let bone = &bones[bone_idx];

    let pivot = bone.pivot.map(|v| v as f32);
    let rotation = bone.rotation.map(|v| (v as f32) * std::f32::consts::PI / 180.0);

    let parent_pivot = bones
        .iter()
        .find(|b| Some(&b.name) == bone.parent.as_ref().map(|p| p))
        .map(|b| b.pivot.map(|v| v as f32))
        .unwrap_or([0.0; 3]);

    let pose = PartPose::offset_and_rotation(
        pivot[0] - parent_pivot[0],
        -(pivot[1] - parent_pivot[1]),
        pivot[2] - parent_pivot[2],
        -rotation[0],
        -rotation[1],
        rotation[2],
    );

    let mut cubes = CubeListBuilder::create();
    for cube in &bone.cubes {
        let origin = [
            (cube.origin[0] as f32) - pivot[0],
            -(cube.origin[1] as f32 + cube.size[1] as f32) + pivot[1],
            (cube.origin[2] as f32) - pivot[2],
        ];
        let size = cube.size.map(|v| v as f32);
        let inflate = cube.inflate as f32;

        let uv_offset = match &cube.uv {
            geckolib::CubeUv::BoxUv { uv } => [uv[0] as i32, uv[1] as i32],
            geckolib::CubeUv::PerFace(_) => [0, 0],
        };

        cubes = cubes.tex_offs(uv_offset[0], uv_offset[1]);
        if cube.mirror {
            cubes = cubes.mirror();
        }
        if inflate.abs() > 0.001 {
            cubes = cubes.add_box_with(origin, size, CubeDeformation::new(inflate));
        } else {
            cubes = cubes.add_box(origin, size);
        }
        if cube.mirror {
            cubes = cubes.set_mirror(false);
        }
    }

    let part_id = mesh.add_or_replace_child(parent_id, &bone.name, cubes, pose);

    let children: Vec<usize> = bones
        .iter()
        .enumerate()
        .filter(|(_, b)| b.parent.as_deref() == Some(&bone.name))
        .map(|(i, _)| i)
        .collect();

    for child_idx in children {
        add_bone_to_mesh(mesh, part_id, bones, child_idx);
    }
}

/// Build all AoA entity renderers and return `(entity_type_id, renderer)` pairs.
pub fn build_renderers() -> Vec<(String, Arc<dyn EntityRenderer>)> {
    let mut renderers = Vec::new();

    let model_json = serde_json::json!({
        "format_version": "1.12.0",
        "minecraft:geometry": [{
            "description": {
                "identifier": "geometry.aoa_mob",
                "texture_width": 64,
                "texture_height": 64
            },
            "bones": [
                {
                    "name": "body",
                    "pivot": [0.0, 24.0, 0.0],
                    "cubes": [{
                        "origin": [-4.0, 12.0, -2.0],
                        "size": [8.0, 12.0, 4.0],
                        "uv": [16.0, 16.0]
                    }]
                },
                {
                    "name": "head",
                    "parent": "body",
                    "pivot": [0.0, 24.0, 0.0],
                    "cubes": [{
                        "origin": [-4.0, 24.0, -4.0],
                        "size": [8.0, 8.0, 8.0],
                        "uv": [0.0, 0.0]
                    }]
                },
                {
                    "name": "right_arm",
                    "parent": "body",
                    "pivot": [-5.0, 22.0, 0.0],
                    "cubes": [{
                        "origin": [-8.0, 12.0, -2.0],
                        "size": [4.0, 12.0, 4.0],
                        "uv": [40.0, 16.0]
                    }]
                },
                {
                    "name": "left_arm",
                    "parent": "body",
                    "pivot": [5.0, 22.0, 0.0],
                    "cubes": [{
                        "origin": [4.0, 12.0, -2.0],
                        "size": [4.0, 12.0, 4.0],
                        "uv": [40.0, 16.0],
                        "mirror": true
                    }]
                },
                {
                    "name": "right_leg",
                    "parent": "body",
                    "pivot": [-1.9, 12.0, 0.0],
                    "cubes": [{
                        "origin": [-3.9, 0.0, -2.0],
                        "size": [4.0, 12.0, 4.0],
                        "uv": [0.0, 16.0]
                    }]
                },
                {
                    "name": "left_leg",
                    "parent": "body",
                    "pivot": [1.9, 12.0, 0.0],
                    "cubes": [{
                        "origin": [-0.1, 0.0, -2.0],
                        "size": [4.0, 12.0, 4.0],
                        "uv": [0.0, 16.0],
                        "mirror": true
                    }]
                }
            ]
        }]
    });

    let walk_anim_json = serde_json::json!({
        "format_version": "1.8.0",
        "animations": {
            "animation.aoa_mob.walk": {
                "loop": "true",
                "animation_length": 1.0,
                "bones": {
                    "right_arm": {
                        "rotation": {
                            "0.0": [30.0, 0.0, 0.0],
                            "0.5": [-30.0, 0.0, 0.0],
                            "1.0": [30.0, 0.0, 0.0]
                        }
                    },
                    "left_arm": {
                        "rotation": {
                            "0.0": [-30.0, 0.0, 0.0],
                            "0.5": [30.0, 0.0, 0.0],
                            "1.0": [-30.0, 0.0, 0.0]
                        }
                    },
                    "right_leg": {
                        "rotation": {
                            "0.0": [-30.0, 0.0, 0.0],
                            "0.5": [30.0, 0.0, 0.0],
                            "1.0": [-30.0, 0.0, 0.0]
                        }
                    },
                    "left_leg": {
                        "rotation": {
                            "0.0": [30.0, 0.0, 0.0],
                            "0.5": [-30.0, 0.0, 0.0],
                            "1.0": [30.0, 0.0, 0.0]
                        }
                    }
                }
            }
        }
    });

    let model = geckolib::parse_geo_model(&model_json).unwrap();
    let animations = geckolib::parse_animation(&walk_anim_json).unwrap_or_default();

    let mob_brains = crate::mob_ai::mob_brains();
    for brain in &mob_brains {
        let entity_type = format!("aoa3:{}", brain.mob_id);
        let sprite = format!("aoa3:entity/{}", brain.mob_id);
        let renderer = Arc::new(AoaEntityRenderer::new(&model, animations.clone(), sprite));
        renderers.push((entity_type, renderer as Arc<dyn EntityRenderer>));
    }

    renderers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_model() -> GeoModel {
        let json = serde_json::json!({
            "format_version": "1.12.0",
            "minecraft:geometry": [{
                "description": {
                    "identifier": "geometry.test",
                    "texture_width": 64,
                    "texture_height": 32
                },
                "bones": [{
                    "name": "body",
                    "pivot": [0.0, 24.0, 0.0],
                    "cubes": [{
                        "origin": [-4.0, 12.0, -2.0],
                        "size": [8.0, 12.0, 4.0],
                        "uv": [16.0, 16.0]
                    }]
                }, {
                    "name": "head",
                    "parent": "body",
                    "pivot": [0.0, 24.0, 0.0],
                    "cubes": [{
                        "origin": [-4.0, 24.0, -4.0],
                        "size": [8.0, 8.0, 8.0],
                        "uv": [0.0, 0.0]
                    }]
                }]
            }]
        });
        geckolib::parse_geo_model(&json).unwrap()
    }

    #[test]
    fn geo_to_layer_creates_valid_layer() {
        let model = test_model();
        let layer = geo_to_layer(&model);
        assert_eq!(layer.texture_width, 64);
        assert_eq!(layer.texture_height, 32);
        let root = layer.bake_root();
        assert!(root.get_child("body").is_some());
    }

    #[test]
    fn baked_model_has_child_bones() {
        let model = test_model();
        let layer = geo_to_layer(&model);
        let root = layer.bake_root();
        let body = root.get_child("body").unwrap();
        assert!(body.get_child("head").is_some());
    }

    #[test]
    fn baked_body_has_polygons() {
        let model = test_model();
        let layer = geo_to_layer(&model);
        let root = layer.bake_root();
        let body = root.get_child("body").unwrap();
        assert!(!body.polygons.is_empty());
    }

    #[test]
    fn sample_channel_linear() {
        let frames = vec![
            Keyframe {
                time: 0.0,
                value: [0.0, 0.0, 0.0],
                lerp_mode: LerpMode::Linear,
            },
            Keyframe {
                time: 1.0,
                value: [10.0, 20.0, 30.0],
                lerp_mode: LerpMode::Linear,
            },
        ];
        let mid = sample_channel(&frames, 0.5);
        assert!((mid[0] - 5.0).abs() < 0.01);
        assert!((mid[1] - 10.0).abs() < 0.01);
    }

    #[test]
    fn sample_channel_step() {
        let frames = vec![
            Keyframe {
                time: 0.0,
                value: [1.0, 2.0, 3.0],
                lerp_mode: LerpMode::Step,
            },
            Keyframe {
                time: 1.0,
                value: [10.0, 20.0, 30.0],
                lerp_mode: LerpMode::Linear,
            },
        ];
        let mid = sample_channel(&frames, 0.5);
        assert_eq!(mid, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn sample_channel_empty_returns_zero() {
        let result = sample_channel(&[], 0.5);
        assert_eq!(result, [0.0; 3]);
    }

    #[test]
    fn build_renderers_returns_entries() {
        let renderers = build_renderers();
        assert!(!renderers.is_empty());
        assert!(renderers.iter().any(|(id, _)| id.starts_with("aoa3:")));
    }

    #[test]
    fn renderer_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<AoaEntityRenderer>();
    }
}
