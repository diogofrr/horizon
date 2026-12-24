//! Bedrock Edition animation controller format (`.animation_controllers.json`), as GeckoLib uses
//! it.
//!
//! Animation controllers are state machines that transition between animations based on Molang
//! conditions. Each controller has named states, each state lists animations to play and
//! transitions with Molang conditions that move to another state.

use std::collections::BTreeMap;

/// A parsed `.animation_controllers.json` file.
#[derive(Clone, Debug)]
pub struct GeoControllerFile {
    pub format_version: String,
    pub controllers: BTreeMap<String, GeoAnimationController>,
}

/// One named animation controller (e.g. `controller.animation.mob.move`).
#[derive(Clone, Debug)]
pub struct GeoAnimationController {
    pub initial_state: String,
    pub states: BTreeMap<String, ControllerState>,
}

/// A state in an animation controller.
#[derive(Clone, Debug)]
pub struct ControllerState {
    /// Animations to play while in this state. Each entry is `(animation_name, blend_value)`.
    /// The blend value is a Molang expression (default 1.0) controlling the blend weight.
    pub animations: Vec<StateAnimation>,
    /// Transitions to other states. Each is `(target_state, condition)`.
    /// The first transition whose Molang condition is truthy fires.
    pub transitions: Vec<StateTransition>,
    /// Molang expressions run when entering this state.
    pub on_entry: Vec<crate::molang::MolangExpr>,
    /// Molang expressions run when leaving this state.
    pub on_exit: Vec<crate::molang::MolangExpr>,
    /// Blend transition time in seconds (default 0).
    pub blend_transition: f32,
}

/// An animation entry in a controller state.
#[derive(Clone, Debug)]
pub struct StateAnimation {
    pub name: String,
    pub blend_value: crate::molang::MolangExpr,
}

/// A transition from one state to another.
#[derive(Clone, Debug)]
pub struct StateTransition {
    pub target_state: String,
    pub condition: crate::molang::MolangExpr,
}

/// Parse a `.animation_controllers.json` file.
pub fn parse(text: &str) -> Result<GeoControllerFile, String> {
    let root: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("controller JSON: {e}"))?;
    let obj = root.as_object().ok_or("controller: expected object")?;

    let format_version = obj
        .get("format_version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.10.0")
        .to_owned();

    let controllers_obj = obj
        .get("animation_controllers")
        .and_then(|v| v.as_object())
        .ok_or("controller: missing animation_controllers object")?;

    let mut controllers = BTreeMap::new();
    for (name, ctrl_val) in controllers_obj {
        controllers.insert(name.clone(), parse_controller(ctrl_val)?);
    }

    Ok(GeoControllerFile {
        format_version,
        controllers,
    })
}

fn parse_controller(value: &serde_json::Value) -> Result<GeoAnimationController, String> {
    let obj = value
        .as_object()
        .ok_or("controller entry: expected object")?;

    let initial_state = obj
        .get("initial_state")
        .and_then(|v| v.as_str())
        .unwrap_or("default")
        .to_owned();

    let mut states = BTreeMap::new();
    if let Some(states_obj) = obj.get("states").and_then(|v| v.as_object()) {
        for (state_name, state_val) in states_obj {
            states.insert(state_name.clone(), parse_state(state_val)?);
        }
    }

    Ok(GeoAnimationController {
        initial_state,
        states,
    })
}

fn parse_state(value: &serde_json::Value) -> Result<ControllerState, String> {
    let obj = value.as_object().ok_or("state: expected object")?;

    let mut animations = Vec::new();
    if let Some(anims) = obj.get("animations").and_then(|v| v.as_array()) {
        for anim_val in anims {
            if let Some(name) = anim_val.as_str() {
                animations.push(StateAnimation {
                    name: name.to_owned(),
                    blend_value: crate::molang::MolangExpr::constant(1.0),
                });
            } else if let Some(anim_obj) = anim_val.as_object() {
                for (name, blend_val) in anim_obj {
                    let blend_value = if let Some(s) = blend_val.as_str() {
                        crate::molang::MolangExpr::parse(s)
                            .unwrap_or_else(|_| crate::molang::MolangExpr::constant(1.0))
                    } else if let Some(n) = blend_val.as_f64() {
                        crate::molang::MolangExpr::constant(n as f32)
                    } else {
                        crate::molang::MolangExpr::constant(1.0)
                    };
                    animations.push(StateAnimation {
                        name: name.clone(),
                        blend_value,
                    });
                }
            }
        }
    }

    let mut transitions = Vec::new();
    if let Some(trans) = obj.get("transitions").and_then(|v| v.as_array()) {
        for t in trans {
            if let Some(t_obj) = t.as_object() {
                for (target, cond_val) in t_obj {
                    let condition = if let Some(s) = cond_val.as_str() {
                        crate::molang::MolangExpr::parse(s)
                            .unwrap_or_else(|_| crate::molang::MolangExpr::constant(0.0))
                    } else if let Some(n) = cond_val.as_f64() {
                        crate::molang::MolangExpr::constant(n as f32)
                    } else {
                        crate::molang::MolangExpr::constant(0.0)
                    };
                    transitions.push(StateTransition {
                        target_state: target.clone(),
                        condition,
                    });
                }
            }
        }
    }

    let on_entry = parse_script_list(obj.get("on_entry"))?;
    let on_exit = parse_script_list(obj.get("on_exit"))?;

    let blend_transition = obj
        .get("blend_transition")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as f32;

    Ok(ControllerState {
        animations,
        transitions,
        on_entry,
        on_exit,
        blend_transition,
    })
}

fn parse_script_list(
    value: Option<&serde_json::Value>,
) -> Result<Vec<crate::molang::MolangExpr>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let strings: Vec<&str> = if let Some(arr) = value.as_array() {
        arr.iter().filter_map(|v| v.as_str()).collect()
    } else if let Some(s) = value.as_str() {
        vec![s]
    } else {
        return Ok(Vec::new());
    };
    strings
        .into_iter()
        .map(crate::molang::MolangExpr::parse)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basic_controller() {
        let json = r#"{
            "format_version": "1.10.0",
            "animation_controllers": {
                "controller.animation.mob.move": {
                    "initial_state": "default",
                    "states": {
                        "default": {
                            "animations": ["animation.mob.idle"],
                            "transitions": [{"walking": "query.is_moving"}]
                        },
                        "walking": {
                            "animations": ["animation.mob.walk"],
                            "transitions": [{"default": "!query.is_moving"}]
                        }
                    }
                }
            }
        }"#;
        let file = parse(json).unwrap();
        assert_eq!(file.controllers.len(), 1);
        let ctrl = &file.controllers["controller.animation.mob.move"];
        assert_eq!(ctrl.initial_state, "default");
        assert_eq!(ctrl.states.len(), 2);

        let default = &ctrl.states["default"];
        assert_eq!(default.animations.len(), 1);
        assert_eq!(default.animations[0].name, "animation.mob.idle");
        assert_eq!(default.transitions.len(), 1);
        assert_eq!(default.transitions[0].target_state, "walking");

        let walking = &ctrl.states["walking"];
        assert_eq!(walking.animations.len(), 1);
        assert_eq!(walking.animations[0].name, "animation.mob.walk");
    }

    #[test]
    fn parse_blend_animations() {
        let json = r#"{
            "format_version": "1.10.0",
            "animation_controllers": {
                "controller.animation.mob.look": {
                    "states": {
                        "default": {
                            "animations": [
                                {"animation.mob.idle": "1.0 - query.walk_speed"},
                                {"animation.mob.walk": "query.walk_speed"}
                            ],
                            "blend_transition": 0.2
                        }
                    }
                }
            }
        }"#;
        let file = parse(json).unwrap();
        let ctrl = &file.controllers["controller.animation.mob.look"];
        let default = &ctrl.states["default"];
        assert_eq!(default.animations.len(), 2);
        assert_eq!(default.animations[0].name, "animation.mob.idle");
        assert_eq!(default.animations[1].name, "animation.mob.walk");
        assert!((default.blend_transition - 0.2).abs() < 0.001);
    }

    #[test]
    fn parse_on_entry_exit() {
        let json = r#"{
            "format_version": "1.10.0",
            "animation_controllers": {
                "controller.test": {
                    "states": {
                        "default": {
                            "on_entry": ["v.attack_time = 0"],
                            "on_exit": ["v.attack_time = 0"]
                        }
                    }
                }
            }
        }"#;
        let file = parse(json).unwrap();
        let state = &file.controllers["controller.test"].states["default"];
        assert_eq!(state.on_entry.len(), 1);
        assert_eq!(state.on_exit.len(), 1);
        let mut vars = std::collections::HashMap::new();
        vars.insert("v.attack_time".to_string(), 5.0f32);
        state.on_entry[0].eval_mut(&mut vars);
        assert_eq!(vars["v.attack_time"], 0.0);
    }
}
