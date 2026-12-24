//! Bedrock Edition animation format (`.animation.json`), as GeckoLib writes it.
//!
//! Parses the keyframe animation format into a structure that can be converted to
//! Horizon's [`AnimationHolder`] for playback through the existing keyframe system.
//!
//! Format reference: <https://wiki.bedrock.dev/animations/animation-controllers.html>

use std::collections::BTreeMap;

/// A parsed `.animation.json` file.
#[derive(Clone, Debug)]
pub struct GeoAnimationFile {
    pub format_version: String,
    pub animations: BTreeMap<String, GeoAnimation>,
}

/// One named animation (e.g. `animation.mob.walk`).
#[derive(Clone, Debug)]
pub struct GeoAnimation {
    pub loop_mode: LoopMode,
    pub animation_length: f32,
    /// Keyframes per bone name, per channel (position, rotation, scale).
    pub bones: BTreeMap<String, BoneAnimation>,
    pub sound_effects: Vec<SoundKeyframe>,
    pub particle_effects: Vec<ParticleKeyframe>,
}

/// How the animation loops.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoopMode {
    /// Plays once and stops.
    Once,
    /// Loops continuously.
    Loop,
    /// Holds on the last frame.
    HoldOnLastFrame,
}

/// Animation channels for one bone.
#[derive(Clone, Debug, Default)]
pub struct BoneAnimation {
    pub position: Vec<BoneKeyframe>,
    pub rotation: Vec<BoneKeyframe>,
    pub scale: Vec<BoneKeyframe>,
}

/// A keyframe on a bone channel.
///
/// Bedrock keyframes can have separate `pre` and `post` values for smooth easing:
/// `pre` is used when interpolating *into* this keyframe (from the previous one),
/// `post` is used when interpolating *away from* this keyframe (towards the next).
/// When only one value is given, both are the same.
#[derive(Clone, Debug)]
pub struct BoneKeyframe {
    pub time: f32,
    pub value: KeyframeValue,
    /// Pre-value for approaching this keyframe; `None` means same as `value`.
    pub pre_value: Option<KeyframeValue>,
    pub lerp_mode: LerpMode,
}

/// The value at a keyframe: a static vector or a Molang expression (kept as a string
/// for the runtime to evaluate).
#[derive(Clone, Debug)]
pub enum KeyframeValue {
    /// A fixed `[x, y, z]` value.
    Vector([f32; 3]),
    /// A compiled Molang expression per component, evaluated at runtime.
    Molang([crate::molang::MolangExpr; 3]),
}

impl KeyframeValue {
    /// Resolve to a concrete `[x, y, z]` using the Molang evaluator.
    pub fn eval(&self, vars: &crate::molang::VarProvider) -> [f32; 3] {
        match self {
            Self::Vector(v) => *v,
            Self::Molang(exprs) => std::array::from_fn(|i| exprs[i].eval(vars)),
        }
    }
}

/// Interpolation mode between keyframes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LerpMode {
    Linear,
    CatmullRom,
    Step,
}

/// A sound effect keyframe.
#[derive(Clone, Debug)]
pub struct SoundKeyframe {
    pub time: f32,
    pub effect: String,
}

/// A particle effect keyframe.
#[derive(Clone, Debug)]
pub struct ParticleKeyframe {
    pub time: f32,
    pub effect: String,
    pub locator: Option<String>,
}

/// Parse a `.animation.json` file.
pub fn parse(text: &str) -> Result<GeoAnimationFile, String> {
    let root: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("animation JSON: {e}"))?;
    let obj = root.as_object().ok_or("animation: expected object")?;

    let format_version = obj
        .get("format_version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.8.0")
        .to_owned();

    let anims_obj = obj
        .get("animations")
        .and_then(|v| v.as_object())
        .ok_or("animation: missing animations object")?;

    let mut animations = BTreeMap::new();
    for (name, anim_val) in anims_obj {
        animations.insert(name.clone(), parse_animation(anim_val)?);
    }

    Ok(GeoAnimationFile {
        format_version,
        animations,
    })
}

fn parse_animation(value: &serde_json::Value) -> Result<GeoAnimation, String> {
    let obj = value
        .as_object()
        .ok_or("animation entry: expected object")?;

    let loop_mode = match obj.get("loop").and_then(|v| v.as_str()).or_else(|| {
        obj.get("loop")
            .and_then(|v| v.as_bool())
            .map(|b| if b { "true" } else { "false" })
    }) {
        Some("true") | Some("loop") => LoopMode::Loop,
        Some("hold_on_last_frame") => LoopMode::HoldOnLastFrame,
        _ => {
            if obj.get("loop").and_then(|v| v.as_bool()).unwrap_or(false) {
                LoopMode::Loop
            } else {
                LoopMode::Once
            }
        }
    };

    let animation_length = obj
        .get("animation_length")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as f32;

    let mut bones = BTreeMap::new();
    if let Some(bones_obj) = obj.get("bones").and_then(|v| v.as_object()) {
        for (bone_name, bone_val) in bones_obj {
            bones.insert(bone_name.clone(), parse_bone_animation(bone_val)?);
        }
    }

    let mut sound_effects = Vec::new();
    if let Some(sounds_obj) = obj.get("sound_effects").and_then(|v| v.as_object()) {
        for (time_str, sound_val) in sounds_obj {
            let time = time_str
                .parse::<f32>()
                .map_err(|_| format!("bad sound time: {time_str}"))?;
            let effect = sound_val
                .get("effect")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_owned();
            sound_effects.push(SoundKeyframe { time, effect });
        }
    }
    sound_effects.sort_by(|a, b| {
        a.time
            .partial_cmp(&b.time)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut particle_effects = Vec::new();
    if let Some(parts_obj) = obj.get("particle_effects").and_then(|v| v.as_object()) {
        for (time_str, part_val) in parts_obj {
            let time = time_str
                .parse::<f32>()
                .map_err(|_| format!("bad particle time: {time_str}"))?;
            let effect = part_val
                .get("effect")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_owned();
            let locator = part_val
                .get("locator")
                .and_then(|v| v.as_str())
                .map(str::to_owned);
            particle_effects.push(ParticleKeyframe {
                time,
                effect,
                locator,
            });
        }
    }
    particle_effects.sort_by(|a, b| {
        a.time
            .partial_cmp(&b.time)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    Ok(GeoAnimation {
        loop_mode,
        animation_length,
        bones,
        sound_effects,
        particle_effects,
    })
}

fn parse_bone_animation(value: &serde_json::Value) -> Result<BoneAnimation, String> {
    let obj = value.as_object().ok_or("bone animation: expected object")?;

    let position = parse_channel(obj.get("position"))?;
    let rotation = parse_channel(obj.get("rotation"))?;
    let scale = parse_channel(obj.get("scale"))?;

    Ok(BoneAnimation {
        position,
        rotation,
        scale,
    })
}

/// Parse a channel value: either a static value, a keyframe timeline object, or a Molang
/// expression.
fn parse_channel(value: Option<&serde_json::Value>) -> Result<Vec<BoneKeyframe>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };

    // Static value: `"position": [0, 1, 0]` or `"scale": 1.5` -- single keyframe at t=0
    if value.is_array() || value.is_number() {
        let v = parse_keyframe_value(value);
        return Ok(vec![BoneKeyframe {
            time: 0.0,
            value: v,
            pre_value: None,
            lerp_mode: LerpMode::Linear,
        }]);
    }

    // Static Molang: `"rotation": "query.anim_time * 100"`
    if value.is_string() {
        let expr_str = value.as_str().unwrap().to_owned();
        return Ok(vec![BoneKeyframe {
            time: 0.0,
            value: compile_molang_value(&[expr_str.clone(), expr_str.clone(), expr_str]),
            pre_value: None,
            lerp_mode: LerpMode::Linear,
        }]);
    }

    // Timeline object: `{ "0.0": [...], "0.5": [...], ... }`
    let obj = value
        .as_object()
        .ok_or("channel: expected array, string, or object")?;

    let mut keyframes = Vec::new();
    for (time_str, kf_val) in obj {
        let time = time_str
            .parse::<f32>()
            .map_err(|_| format!("bad keyframe time: {time_str}"))?;

        // The value can be:
        // - `[x, y, z]` -- simple value
        // - `{"vector": [x, y, z], "easing": "..."}` -- GeckoLib extended
        // - `{"pre": [x, y, z], "post": [x, y, z]}` -- Bedrock pre/post
        // - a Molang string
        if kf_val.is_array() || kf_val.is_string() || kf_val.is_number() {
            keyframes.push(BoneKeyframe {
                time,
                value: parse_keyframe_value(kf_val),
                pre_value: None,
                lerp_mode: LerpMode::Linear,
            });
        } else if let Some(kf_obj) = kf_val.as_object() {
            let lerp_mode = kf_obj
                .get("lerp_mode")
                .or_else(|| kf_obj.get("easing"))
                .and_then(|v| v.as_str())
                .map(|s| match s {
                    "catmullrom" | "catmull_rom" => LerpMode::CatmullRom,
                    "step" => LerpMode::Step,
                    _ => LerpMode::Linear,
                })
                .unwrap_or(LerpMode::Linear);

            // Try "vector" (GeckoLib), then "post" (Bedrock), then direct array fields
            let val = if let Some(vec_val) = kf_obj.get("vector") {
                parse_keyframe_value(vec_val)
            } else if let Some(post_val) = kf_obj.get("post") {
                parse_keyframe_value(post_val)
            } else {
                // Could be `{"0": x, "1": y, "2": z}` format
                let x = kf_obj.get("0").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let y = kf_obj.get("1").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let z = kf_obj.get("2").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                KeyframeValue::Vector([x, y, z])
            };

            // Read "pre" value if present (Bedrock pre/post easing)
            let pre_value = kf_obj.get("pre").map(parse_keyframe_value);

            keyframes.push(BoneKeyframe {
                time,
                value: val,
                pre_value,
                lerp_mode,
            });
        }
    }

    keyframes.sort_by(|a, b| {
        a.time
            .partial_cmp(&b.time)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(keyframes)
}

fn parse_keyframe_value(value: &serde_json::Value) -> KeyframeValue {
    if let Some(arr) = value.as_array() {
        let mut has_molang = false;
        let mut nums = [0.0f32; 3];
        let mut exprs_str: [String; 3] = Default::default();

        for (i, elem) in arr.iter().take(3).enumerate() {
            if let Some(n) = elem.as_f64() {
                nums[i] = n as f32;
                exprs_str[i] = n.to_string();
            } else if let Some(s) = elem.as_str() {
                has_molang = true;
                exprs_str[i] = s.to_owned();
            }
        }

        if has_molang {
            compile_molang_value(&exprs_str)
        } else {
            KeyframeValue::Vector(nums)
        }
    } else if let Some(n) = value.as_f64() {
        KeyframeValue::Vector([n as f32; 3])
    } else if let Some(s) = value.as_str() {
        compile_molang_value(&[s.to_owned(), s.to_owned(), s.to_owned()])
    } else {
        KeyframeValue::Vector([0.0; 3])
    }
}

fn compile_molang_value(exprs: &[String; 3]) -> KeyframeValue {
    let compiled: [crate::molang::MolangExpr; 3] = std::array::from_fn(|i| {
        crate::molang::MolangExpr::parse(&exprs[i])
            .unwrap_or_else(|_| crate::molang::MolangExpr::constant(0.0))
    });
    KeyframeValue::Molang(compiled)
}

/// Convert a parsed [`GeoAnimation`] to Horizon's keyframe format, evaluating Molang
/// expressions with no variables (all queries return 0). Pass a [`VarProvider`] through
/// [`KeyframeValue::eval`] at runtime for query-dependent animations.
pub fn to_keyframe_channels(
    anim: &GeoAnimation,
    bone_name: &str,
) -> Vec<(Channel, Vec<SimpleKeyframe>)> {
    let Some(bone_anim) = anim.bones.get(bone_name) else {
        return Vec::new();
    };

    let mut channels = Vec::new();

    if !bone_anim.position.is_empty() {
        channels.push((
            Channel::Position,
            bone_anim.position.iter().map(to_simple_keyframe).collect(),
        ));
    }
    if !bone_anim.rotation.is_empty() {
        channels.push((
            Channel::Rotation,
            bone_anim.rotation.iter().map(to_simple_keyframe).collect(),
        ));
    }
    if !bone_anim.scale.is_empty() {
        channels.push((
            Channel::Scale,
            bone_anim.scale.iter().map(to_simple_keyframe).collect(),
        ));
    }

    channels
}

/// Which transform a channel animates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Position,
    Rotation,
    Scale,
}

/// A simplified keyframe with the Molang resolved to a constant.
#[derive(Clone, Debug)]
pub struct SimpleKeyframe {
    pub time: f32,
    pub value: [f32; 3],
    pub lerp_mode: LerpMode,
}

fn to_simple_keyframe(kf: &BoneKeyframe) -> SimpleKeyframe {
    let empty = crate::molang::VarProvider::new();
    let value = kf.value.eval(&empty);
    SimpleKeyframe {
        time: kf.time,
        value,
        lerp_mode: kf.lerp_mode.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basic_animation() {
        let json = r#"{
            "format_version": "1.8.0",
            "animations": {
                "animation.mob.walk": {
                    "loop": true,
                    "animation_length": 1.0,
                    "bones": {
                        "left_leg": {
                            "rotation": {
                                "0.0": [0, 0, 0],
                                "0.5": [30, 0, 0],
                                "1.0": [0, 0, 0]
                            }
                        },
                        "right_leg": {
                            "rotation": {
                                "0.0": [0, 0, 0],
                                "0.5": [-30, 0, 0],
                                "1.0": [0, 0, 0]
                            }
                        }
                    }
                }
            }
        }"#;
        let file = parse(json).unwrap();
        assert_eq!(file.animations.len(), 1);
        let anim = &file.animations["animation.mob.walk"];
        assert_eq!(anim.loop_mode, LoopMode::Loop);
        assert_eq!(anim.animation_length, 1.0);
        assert_eq!(anim.bones.len(), 2);
        assert_eq!(anim.bones["left_leg"].rotation.len(), 3);
    }

    #[test]
    fn parse_static_value() {
        let json = r#"{
            "format_version": "1.8.0",
            "animations": {
                "animation.mob.idle": {
                    "bones": {
                        "head": {
                            "position": [0, 1, 0],
                            "scale": 1.5
                        }
                    }
                }
            }
        }"#;
        let file = parse(json).unwrap();
        let anim = &file.animations["animation.mob.idle"];
        let head = &anim.bones["head"];
        assert_eq!(head.position.len(), 1);
        match &head.position[0].value {
            KeyframeValue::Vector(v) => assert_eq!(*v, [0.0, 1.0, 0.0]),
            _ => panic!("expected vector"),
        }
        assert_eq!(head.scale.len(), 1);
        match &head.scale[0].value {
            KeyframeValue::Vector(v) => assert_eq!(*v, [1.5, 1.5, 1.5]),
            _ => panic!("expected vector"),
        }
    }

    #[test]
    fn parse_molang_expression() {
        let json = r#"{
            "format_version": "1.8.0",
            "animations": {
                "animation.mob.look": {
                    "bones": {
                        "head": {
                            "rotation": ["query.target_x_rotation", "query.target_y_rotation", 0]
                        }
                    }
                }
            }
        }"#;
        let file = parse(json).unwrap();
        let head = &file.animations["animation.mob.look"].bones["head"];
        match &head.rotation[0].value {
            KeyframeValue::Molang(_) => {
                let mut vars = crate::molang::VarProvider::new();
                vars.insert("query.target_x_rotation".into(), 15.0);
                vars.insert("query.target_y_rotation".into(), -30.0);
                let result = head.rotation[0].value.eval(&vars);
                assert_eq!(result[0], 15.0);
                assert_eq!(result[1], -30.0);
                assert_eq!(result[2], 0.0);
            }
            _ => panic!("expected molang"),
        }
    }

    #[test]
    fn parse_sound_and_particle_effects() {
        let json = r#"{
            "format_version": "1.8.0",
            "animations": {
                "animation.mob.attack": {
                    "animation_length": 0.5,
                    "sound_effects": {
                        "0.0": {"effect": "mob.attack"},
                        "0.25": {"effect": "mob.hit"}
                    },
                    "particle_effects": {
                        "0.1": {"effect": "slash", "locator": "hand"}
                    }
                }
            }
        }"#;
        let file = parse(json).unwrap();
        let anim = &file.animations["animation.mob.attack"];
        assert_eq!(anim.sound_effects.len(), 2);
        assert_eq!(anim.sound_effects[0].effect, "mob.attack");
        assert_eq!(anim.particle_effects.len(), 1);
        assert_eq!(anim.particle_effects[0].locator.as_deref(), Some("hand"));
    }

    #[test]
    fn to_keyframe_channels_works() {
        let json = r#"{
            "format_version": "1.8.0",
            "animations": {
                "animation.test": {
                    "animation_length": 1.0,
                    "bones": {
                        "arm": {
                            "rotation": {
                                "0.0": [0, 0, 0],
                                "1.0": [90, 0, 0]
                            }
                        }
                    }
                }
            }
        }"#;
        let file = parse(json).unwrap();
        let anim = &file.animations["animation.test"];
        let channels = to_keyframe_channels(anim, "arm");
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0].0, Channel::Rotation);
        assert_eq!(channels[0].1.len(), 2);
        assert_eq!(channels[0].1[1].value, [90.0, 0.0, 0.0]);
    }

    #[test]
    fn parse_pre_post_keyframe() {
        let json = r#"{
            "format_version": "1.8.0",
            "animations": {
                "animation.test.prepost": {
                    "animation_length": 1.0,
                    "bones": {
                        "arm": {
                            "rotation": {
                                "0.0": [0, 0, 0],
                                "0.5": {
                                    "pre": [10, 0, 0],
                                    "post": [20, 0, 0]
                                },
                                "1.0": [30, 0, 0]
                            }
                        }
                    }
                }
            }
        }"#;
        let file = parse(json).unwrap();
        let anim = &file.animations["animation.test.prepost"];
        let arm = &anim.bones["arm"];
        assert_eq!(arm.rotation.len(), 3);
        let mid = &arm.rotation[1];
        assert_eq!(mid.time, 0.5);
        match &mid.value {
            KeyframeValue::Vector(v) => assert_eq!(*v, [20.0, 0.0, 0.0]),
            _ => panic!("post value should be Vector"),
        }
        assert!(mid.pre_value.is_some());
        match mid.pre_value.as_ref().unwrap() {
            KeyframeValue::Vector(v) => assert_eq!(*v, [10.0, 0.0, 0.0]),
            _ => panic!("pre value should be Vector"),
        }
    }
}
