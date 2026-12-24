//! GeckoLib `.geo.json` format parser and model data structures.
//!
//! AoA uses GeckoLib 4 for entity models and animations. This module parses
//! the GeckoLib geometry format into an intermediate representation that can
//! be converted to Horizon's entity renderer or used for hitbox calculation.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct GeoModel {
    pub format_version: String,
    pub identifier: String,
    pub texture_width: u32,
    pub texture_height: u32,
    pub bones: Vec<Bone>,
}

#[derive(Debug, Clone)]
pub struct Bone {
    pub name: String,
    pub parent: Option<String>,
    pub pivot: [f64; 3],
    pub rotation: [f64; 3],
    pub cubes: Vec<Cube>,
    pub locators: HashMap<String, [f64; 3]>,
}

#[derive(Debug, Clone)]
pub struct Cube {
    pub origin: [f64; 3],
    pub size: [f64; 3],
    pub uv: CubeUv,
    pub inflate: f64,
    pub mirror: bool,
}

#[derive(Debug, Clone)]
pub enum CubeUv {
    BoxUv { uv: [f64; 2] },
    PerFace(HashMap<String, FaceUv>),
}

#[derive(Debug, Clone)]
pub struct FaceUv {
    pub uv: [f64; 2],
    pub uv_size: [f64; 2],
}

#[derive(Debug, Clone)]
pub struct GeoAnimation {
    pub format_version: String,
    pub identifier: String,
    pub loop_mode: LoopMode,
    pub length: f64,
    pub bone_animations: HashMap<String, BoneAnimation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopMode {
    Once,
    Loop,
    HoldOnLastFrame,
}

#[derive(Debug, Clone)]
pub struct BoneAnimation {
    pub rotation: Vec<Keyframe>,
    pub position: Vec<Keyframe>,
    pub scale: Vec<Keyframe>,
}

#[derive(Debug, Clone)]
pub struct Keyframe {
    pub time: f64,
    pub value: [f64; 3],
    pub lerp_mode: LerpMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LerpMode {
    Linear,
    CatmullRom,
    Step,
}

pub fn parse_geo_model(json: &serde_json::Value) -> Result<GeoModel, String> {
    let format = json.get("format_version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.12.0")
        .to_string();

    let geometries = json.get("minecraft:geometry")
        .or_else(|| json.get("geometry"))
        .and_then(|v| v.as_array())
        .ok_or("missing geometry array")?;

    let geo = geometries.first().ok_or("empty geometry array")?;

    let desc = geo.get("description").ok_or("missing description")?;

    let identifier = desc.get("identifier")
        .and_then(|v| v.as_str())
        .ok_or("missing identifier")?
        .to_string();

    let tex_w = desc.get("texture_width").and_then(|v| v.as_u64()).unwrap_or(64) as u32;
    let tex_h = desc.get("texture_height").and_then(|v| v.as_u64()).unwrap_or(64) as u32;

    let bones = geo.get("bones")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(parse_bone).collect())
        .unwrap_or_default();

    Ok(GeoModel {
        format_version: format,
        identifier,
        texture_width: tex_w,
        texture_height: tex_h,
        bones,
    })
}

fn parse_bone(val: &serde_json::Value) -> Option<Bone> {
    let name = val.get("name")?.as_str()?.to_string();
    let parent = val.get("parent").and_then(|v| v.as_str()).map(|s| s.to_string());
    let pivot = parse_vec3(val.get("pivot"));
    let rotation = parse_vec3(val.get("rotation"));

    let cubes = val.get("cubes")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(parse_cube).collect())
        .unwrap_or_default();

    let mut locators = HashMap::new();
    if let Some(locs) = val.get("locators").and_then(|v| v.as_object()) {
        for (k, v) in locs {
            locators.insert(k.clone(), parse_vec3(Some(v)));
        }
    }

    Some(Bone { name, parent, pivot, rotation, cubes, locators })
}

fn parse_cube(val: &serde_json::Value) -> Option<Cube> {
    let origin = parse_vec3(val.get("origin"));
    let size = parse_vec3(val.get("size"));
    let inflate = val.get("inflate").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let mirror = val.get("mirror").and_then(|v| v.as_bool()).unwrap_or(false);

    let uv = if let Some(uv_val) = val.get("uv") {
        if uv_val.is_array() {
            CubeUv::BoxUv { uv: parse_vec2(Some(uv_val)) }
        } else if uv_val.is_object() {
            let mut faces = HashMap::new();
            if let Some(obj) = uv_val.as_object() {
                for (face, fv) in obj {
                    if let Some(face_uv) = parse_face_uv(fv) {
                        faces.insert(face.clone(), face_uv);
                    }
                }
            }
            CubeUv::PerFace(faces)
        } else {
            CubeUv::BoxUv { uv: [0.0, 0.0] }
        }
    } else {
        CubeUv::BoxUv { uv: [0.0, 0.0] }
    };

    Some(Cube { origin, size, uv, inflate, mirror })
}

fn parse_face_uv(val: &serde_json::Value) -> Option<FaceUv> {
    let uv = parse_vec2(val.get("uv"));
    let uv_size = parse_vec2(val.get("uv_size"));
    Some(FaceUv { uv, uv_size })
}

fn parse_vec3(val: Option<&serde_json::Value>) -> [f64; 3] {
    val.and_then(|v| v.as_array())
        .map(|a| {
            [
                a.first().and_then(|x| x.as_f64()).unwrap_or(0.0),
                a.get(1).and_then(|x| x.as_f64()).unwrap_or(0.0),
                a.get(2).and_then(|x| x.as_f64()).unwrap_or(0.0),
            ]
        })
        .unwrap_or([0.0, 0.0, 0.0])
}

fn parse_vec2(val: Option<&serde_json::Value>) -> [f64; 2] {
    val.and_then(|v| v.as_array())
        .map(|a| {
            [
                a.first().and_then(|x| x.as_f64()).unwrap_or(0.0),
                a.get(1).and_then(|x| x.as_f64()).unwrap_or(0.0),
            ]
        })
        .unwrap_or([0.0, 0.0])
}

pub fn parse_animation(json: &serde_json::Value) -> Result<Vec<GeoAnimation>, String> {
    let format = json.get("format_version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.8.0")
        .to_string();

    let anims = json.get("animations")
        .and_then(|v| v.as_object())
        .ok_or("missing animations object")?;

    let mut result = Vec::new();
    for (name, anim) in anims {
        let loop_mode = match anim.get("loop").and_then(|v| v.as_str()).unwrap_or("false") {
            "true" => LoopMode::Loop,
            "hold_on_last_frame" => LoopMode::HoldOnLastFrame,
            _ => LoopMode::Once,
        };
        let length = anim.get("animation_length").and_then(|v| v.as_f64()).unwrap_or(1.0);

        let mut bone_animations = HashMap::new();
        if let Some(bones) = anim.get("bones").and_then(|v| v.as_object()) {
            for (bone_name, bone_data) in bones {
                let ba = BoneAnimation {
                    rotation: parse_keyframes(bone_data.get("rotation")),
                    position: parse_keyframes(bone_data.get("position")),
                    scale: parse_keyframes(bone_data.get("scale")),
                };
                bone_animations.insert(bone_name.clone(), ba);
            }
        }

        result.push(GeoAnimation {
            format_version: format.clone(),
            identifier: name.clone(),
            loop_mode,
            length,
            bone_animations,
        });
    }

    Ok(result)
}

fn parse_keyframes(val: Option<&serde_json::Value>) -> Vec<Keyframe> {
    let Some(v) = val else { return Vec::new() };

    if v.is_array() {
        return vec![Keyframe { time: 0.0, value: parse_vec3(Some(v)), lerp_mode: LerpMode::Linear }];
    }

    if let Some(obj) = v.as_object() {
        let mut frames: Vec<Keyframe> = Vec::new();
        for (time_str, frame_val) in obj {
            let time: f64 = time_str.parse().unwrap_or(0.0);
            if frame_val.is_array() {
                frames.push(Keyframe { time, value: parse_vec3(Some(frame_val)), lerp_mode: LerpMode::Linear });
            } else if let Some(obj) = frame_val.as_object() {
                let value = parse_vec3(obj.get("vector").or_else(|| obj.get("post")));
                let lerp_mode = match obj.get("lerp_mode").and_then(|v| v.as_str()) {
                    Some("catmullrom") => LerpMode::CatmullRom,
                    Some("step") => LerpMode::Step,
                    _ => LerpMode::Linear,
                };
                frames.push(Keyframe { time, value, lerp_mode });
            }
        }
        frames.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap_or(std::cmp::Ordering::Equal));
        return frames;
    }

    Vec::new()
}

pub fn model_bounding_box(model: &GeoModel) -> ([f64; 3], [f64; 3]) {
    let mut min = [f64::MAX; 3];
    let mut max = [f64::MIN; 3];
    let mut has_cubes = false;

    for bone in &model.bones {
        for cube in &bone.cubes {
            has_cubes = true;
            for i in 0..3 {
                let lo = cube.origin[i] + bone.pivot[i];
                let hi = lo + cube.size[i];
                min[i] = min[i].min(lo);
                max[i] = max[i].max(hi);
            }
        }
    }

    if !has_cubes {
        return ([0.0; 3], [0.0; 3]);
    }

    (min, max)
}

pub fn bone_tree_depth(model: &GeoModel) -> usize {
    let parent_map: HashMap<&str, &str> = model.bones.iter()
        .filter_map(|b| b.parent.as_deref().map(|p| (b.name.as_str(), p)))
        .collect();

    let mut max_depth = 0;
    for bone in &model.bones {
        let mut depth = 0;
        let mut current = bone.name.as_str();
        while let Some(&parent) = parent_map.get(current) {
            depth += 1;
            current = parent;
            if depth > 100 { break; }
        }
        max_depth = max_depth.max(depth);
    }
    max_depth
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_geo() -> serde_json::Value {
        serde_json::json!({
            "format_version": "1.12.0",
            "minecraft:geometry": [{
                "description": {
                    "identifier": "geometry.test_mob",
                    "texture_width": 64,
                    "texture_height": 32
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
                        "name": "left_arm",
                        "parent": "body",
                        "pivot": [5.0, 22.0, 0.0],
                        "cubes": [{
                            "origin": [4.0, 12.0, -2.0],
                            "size": [4.0, 12.0, 4.0],
                            "uv": [40.0, 16.0]
                        }]
                    }
                ]
            }]
        })
    }

    fn sample_animation() -> serde_json::Value {
        serde_json::json!({
            "format_version": "1.8.0",
            "animations": {
                "animation.test_mob.walk": {
                    "loop": "true",
                    "animation_length": 1.0,
                    "bones": {
                        "left_arm": {
                            "rotation": {
                                "0.0": [30.0, 0.0, 0.0],
                                "0.5": [-30.0, 0.0, 0.0],
                                "1.0": [30.0, 0.0, 0.0]
                            }
                        }
                    }
                },
                "animation.test_mob.idle": {
                    "loop": "hold_on_last_frame",
                    "animation_length": 2.0,
                    "bones": {}
                }
            }
        })
    }

    #[test]
    fn test_parse_model() {
        let model = parse_geo_model(&sample_geo()).unwrap();
        assert_eq!(model.identifier, "geometry.test_mob");
        assert_eq!(model.texture_width, 64);
        assert_eq!(model.texture_height, 32);
        assert_eq!(model.bones.len(), 3);
    }

    #[test]
    fn test_bone_names() {
        let model = parse_geo_model(&sample_geo()).unwrap();
        let names: Vec<&str> = model.bones.iter().map(|b| b.name.as_str()).collect();
        assert!(names.contains(&"body"));
        assert!(names.contains(&"head"));
        assert!(names.contains(&"left_arm"));
    }

    #[test]
    fn test_bone_parent() {
        let model = parse_geo_model(&sample_geo()).unwrap();
        let head = model.bones.iter().find(|b| b.name == "head").unwrap();
        assert_eq!(head.parent.as_deref(), Some("body"));
    }

    #[test]
    fn test_cube_data() {
        let model = parse_geo_model(&sample_geo()).unwrap();
        let body = model.bones.iter().find(|b| b.name == "body").unwrap();
        assert_eq!(body.cubes.len(), 1);
        assert_eq!(body.cubes[0].size, [8.0, 12.0, 4.0]);
    }

    #[test]
    fn test_bounding_box() {
        let model = parse_geo_model(&sample_geo()).unwrap();
        let (min, max) = model_bounding_box(&model);
        assert!(min[0] < max[0]);
        assert!(min[1] < max[1]);
    }

    #[test]
    fn test_bone_tree() {
        let model = parse_geo_model(&sample_geo()).unwrap();
        assert_eq!(bone_tree_depth(&model), 1);
    }

    #[test]
    fn test_parse_animation() {
        let anims = parse_animation(&sample_animation()).unwrap();
        assert_eq!(anims.len(), 2);
    }

    #[test]
    fn test_animation_loop_mode() {
        let anims = parse_animation(&sample_animation()).unwrap();
        let walk = anims.iter().find(|a| a.identifier.contains("walk")).unwrap();
        assert_eq!(walk.loop_mode, LoopMode::Loop);
        let idle = anims.iter().find(|a| a.identifier.contains("idle")).unwrap();
        assert_eq!(idle.loop_mode, LoopMode::HoldOnLastFrame);
    }

    #[test]
    fn test_keyframes() {
        let anims = parse_animation(&sample_animation()).unwrap();
        let walk = anims.iter().find(|a| a.identifier.contains("walk")).unwrap();
        let arm = walk.bone_animations.get("left_arm").unwrap();
        assert_eq!(arm.rotation.len(), 3);
        assert!((arm.rotation[0].time - 0.0).abs() < 0.001);
        assert!((arm.rotation[1].time - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_empty_model() {
        let json = serde_json::json!({
            "minecraft:geometry": [{
                "description": {
                    "identifier": "geometry.empty"
                },
                "bones": []
            }]
        });
        let model = parse_geo_model(&json).unwrap();
        assert_eq!(model.bones.len(), 0);
        let (min, max) = model_bounding_box(&model);
        assert_eq!(min, [0.0; 3]);
        assert_eq!(max, [0.0; 3]);
    }
}
