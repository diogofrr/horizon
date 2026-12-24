//! Minimal Molang expression evaluator for Bedrock/GeckoLib animation keyframes.
//!
//! Molang is a simple expression language used in Bedrock Edition resource and behaviour packs.
//! GeckoLib uses a subset for animation keyframe values: math operators, `query.*` variables,
//! `math.*` functions, and ternary conditionals.
//!
//! This evaluator handles the subset needed for GeckoLib animations. Unknown queries resolve to
//! 0.0 and can be overridden at evaluation time through a variable callback.

use std::cell::Cell;
use std::collections::HashMap;

thread_local! {
    static MOLANG_RNG: Cell<u32> = const { Cell::new(0x5EED_CAFE) };
}

fn molang_random() -> f32 {
    MOLANG_RNG.with(|state| {
        let mut s = state.get();
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        state.set(s);
        (s as f32) / (u32::MAX as f32)
    })
}

/// A compiled Molang expression, ready for repeated evaluation.
#[derive(Clone, Debug)]
pub struct MolangExpr {
    ops: Vec<Op>,
}

#[derive(Clone, Debug)]
enum Op {
    Push(f32),
    LoadVar(String),
    Add,
    Sub,
    Mul,
    Div,
    Neg,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Not,
    Ternary,
    MathSin,
    MathCos,
    MathAbs,
    MathFloor,
    MathCeil,
    MathRound,
    MathSqrt,
    MathMin,
    MathMax,
    MathClamp,
    MathLerp,
    MathLerpRotate,
    MathPi,
    MathRandom,
    MathHermiteBlend,
    MathExp,
    MathLn,
    MathAtan,
    MathAtan2,
    MathAsin,
    MathAcos,
    MathSign,
    MathRandomInteger,
    MathDieRoll,
    MathDieRollInteger,
    StoreVar(String),
    Return,
}

/// Variable provider for Molang evaluation: maps `query.*` and `variable.*` names to values.
pub type VarProvider = HashMap<String, f32>;

impl MolangExpr {
    /// A constant expression that always evaluates to `value`.
    pub fn constant(value: f32) -> Self {
        Self {
            ops: vec![Op::Push(value)],
        }
    }

    /// Parse a Molang expression string (may contain `;`-separated statements and `return`).
    pub fn parse(input: &str) -> Result<Self, String> {
        let tokens = tokenize(input)?;
        let mut parser = Parser {
            tokens: &tokens,
            pos: 0,
        };
        let ops = parser.parse_program()?;
        Ok(Self { ops })
    }

    /// Evaluate the expression with the given variable values.
    pub fn eval(&self, vars: &VarProvider) -> f32 {
        let mut stack: Vec<f32> = Vec::with_capacity(16);
        for op in &self.ops {
            match op {
                Op::Push(v) => stack.push(*v),
                Op::LoadVar(name) => stack.push(vars.get(name).copied().unwrap_or(0.0)),
                Op::Add => binop(&mut stack, |a, b| a + b),
                Op::Sub => binop(&mut stack, |a, b| a - b),
                Op::Mul => binop(&mut stack, |a, b| a * b),
                Op::Div => binop(&mut stack, |a, b| if b != 0.0 { a / b } else { 0.0 }),
                Op::Neg => {
                    if let Some(v) = stack.last_mut() {
                        *v = -*v;
                    }
                }
                Op::Mod => binop(&mut stack, |a, b| if b != 0.0 { a % b } else { 0.0 }),
                Op::Pow => binop(&mut stack, |a, b| a.powf(b)),
                Op::Eq => binop(
                    &mut stack,
                    |a, b| if (a - b).abs() < 1e-7 { 1.0 } else { 0.0 },
                ),
                Op::Ne => binop(
                    &mut stack,
                    |a, b| if (a - b).abs() >= 1e-7 { 1.0 } else { 0.0 },
                ),
                Op::Lt => binop(&mut stack, |a, b| if a < b { 1.0 } else { 0.0 }),
                Op::Le => binop(&mut stack, |a, b| if a <= b { 1.0 } else { 0.0 }),
                Op::Gt => binop(&mut stack, |a, b| if a > b { 1.0 } else { 0.0 }),
                Op::Ge => binop(&mut stack, |a, b| if a >= b { 1.0 } else { 0.0 }),
                Op::And => binop(
                    &mut stack,
                    |a, b| if a != 0.0 && b != 0.0 { 1.0 } else { 0.0 },
                ),
                Op::Or => binop(
                    &mut stack,
                    |a, b| if a != 0.0 || b != 0.0 { 1.0 } else { 0.0 },
                ),
                Op::Not => {
                    if let Some(v) = stack.last_mut() {
                        *v = if *v == 0.0 { 1.0 } else { 0.0 };
                    }
                }
                Op::Ternary => {
                    let else_v = stack.pop().unwrap_or(0.0);
                    let then_v = stack.pop().unwrap_or(0.0);
                    let cond = stack.pop().unwrap_or(0.0);
                    stack.push(if cond != 0.0 { then_v } else { else_v });
                }
                Op::MathSin => unop(&mut stack, |v| (v * std::f32::consts::PI / 180.0).sin()),
                Op::MathCos => unop(&mut stack, |v| (v * std::f32::consts::PI / 180.0).cos()),
                Op::MathAbs => unop(&mut stack, |v| v.abs()),
                Op::MathFloor => unop(&mut stack, |v| v.floor()),
                Op::MathCeil => unop(&mut stack, |v| v.ceil()),
                Op::MathRound => unop(&mut stack, |v| v.round()),
                Op::MathSqrt => unop(&mut stack, |v| v.sqrt()),
                Op::MathMin => binop(&mut stack, |a, b| a.min(b)),
                Op::MathMax => binop(&mut stack, |a, b| a.max(b)),
                Op::MathClamp => {
                    let max = stack.pop().unwrap_or(0.0);
                    let min = stack.pop().unwrap_or(0.0);
                    let val = stack.pop().unwrap_or(0.0);
                    stack.push(val.clamp(min, max));
                }
                Op::MathLerp => {
                    let t = stack.pop().unwrap_or(0.0);
                    let b = stack.pop().unwrap_or(0.0);
                    let a = stack.pop().unwrap_or(0.0);
                    stack.push(a + (b - a) * t);
                }
                Op::MathLerpRotate => {
                    let t = stack.pop().unwrap_or(0.0);
                    let b = stack.pop().unwrap_or(0.0);
                    let a = stack.pop().unwrap_or(0.0);
                    let mut diff = (b - a) % 360.0;
                    if diff > 180.0 {
                        diff -= 360.0;
                    } else if diff < -180.0 {
                        diff += 360.0;
                    }
                    stack.push(a + diff * t);
                }
                Op::MathPi => stack.push(std::f32::consts::PI),
                Op::MathRandom => stack.push(molang_random()),
                Op::MathHermiteBlend => unop(&mut stack, |t| 3.0 * t * t - 2.0 * t * t * t),
                Op::MathExp => unop(&mut stack, |v| v.exp()),
                Op::MathLn => unop(&mut stack, |v| if v > 0.0 { v.ln() } else { 0.0 }),
                Op::MathAtan => unop(&mut stack, |v| v.atan() * 180.0 / std::f32::consts::PI),
                Op::MathAtan2 => {
                    binop(&mut stack, |a, b| a.atan2(b) * 180.0 / std::f32::consts::PI)
                }
                Op::MathAsin => unop(&mut stack, |v| {
                    v.clamp(-1.0, 1.0).asin() * 180.0 / std::f32::consts::PI
                }),
                Op::MathAcos => unop(&mut stack, |v| {
                    v.clamp(-1.0, 1.0).acos() * 180.0 / std::f32::consts::PI
                }),
                Op::MathSign => unop(&mut stack, |v| {
                    if v > 0.0 {
                        1.0
                    } else if v < 0.0 {
                        -1.0
                    } else {
                        0.0
                    }
                }),
                Op::MathRandomInteger => binop(&mut stack, |lo, hi| {
                    if lo >= hi {
                        lo
                    } else {
                        (lo + molang_random() * (hi - lo + 1.0)).floor()
                    }
                }),
                Op::MathDieRoll => {
                    if stack.len() >= 3 {
                        let hi = stack.pop().unwrap();
                        let lo = stack.pop().unwrap();
                        let count = stack.pop().unwrap();
                        let mut sum = 0.0;
                        for _ in 0..(count as i32).max(0) {
                            sum += lo + molang_random() * (hi - lo);
                        }
                        stack.push(sum);
                    }
                }
                Op::MathDieRollInteger => {
                    if stack.len() >= 3 {
                        let hi = stack.pop().unwrap();
                        let lo = stack.pop().unwrap();
                        let count = stack.pop().unwrap();
                        let mut sum = 0.0;
                        for _ in 0..(count as i32).max(0) {
                            sum += (lo + molang_random() * (hi - lo + 1.0)).floor();
                        }
                        stack.push(sum);
                    }
                }
                Op::StoreVar(_) | Op::Return => {}
            }
        }
        stack.pop().unwrap_or(0.0)
    }

    /// Evaluate the expression with mutable variables (supports `v.foo = expr` assignments).
    pub fn eval_mut(&self, vars: &mut VarProvider) -> f32 {
        let mut stack: Vec<f32> = Vec::with_capacity(16);
        for op in &self.ops {
            match op {
                Op::Push(v) => stack.push(*v),
                Op::LoadVar(name) => stack.push(vars.get(name).copied().unwrap_or(0.0)),
                Op::StoreVar(name) => {
                    let val = stack.last().copied().unwrap_or(0.0);
                    vars.insert(name.clone(), val);
                }
                Op::Return => {
                    return stack.pop().unwrap_or(0.0);
                }
                Op::Add => binop(&mut stack, |a, b| a + b),
                Op::Sub => binop(&mut stack, |a, b| a - b),
                Op::Mul => binop(&mut stack, |a, b| a * b),
                Op::Div => binop(&mut stack, |a, b| if b != 0.0 { a / b } else { 0.0 }),
                Op::Neg => {
                    if let Some(v) = stack.last_mut() {
                        *v = -*v;
                    }
                }
                Op::Mod => binop(&mut stack, |a, b| if b != 0.0 { a % b } else { 0.0 }),
                Op::Pow => binop(&mut stack, |a, b| a.powf(b)),
                Op::Eq => binop(
                    &mut stack,
                    |a, b| if (a - b).abs() < 1e-7 { 1.0 } else { 0.0 },
                ),
                Op::Ne => binop(
                    &mut stack,
                    |a, b| if (a - b).abs() >= 1e-7 { 1.0 } else { 0.0 },
                ),
                Op::Lt => binop(&mut stack, |a, b| if a < b { 1.0 } else { 0.0 }),
                Op::Le => binop(&mut stack, |a, b| if a <= b { 1.0 } else { 0.0 }),
                Op::Gt => binop(&mut stack, |a, b| if a > b { 1.0 } else { 0.0 }),
                Op::Ge => binop(&mut stack, |a, b| if a >= b { 1.0 } else { 0.0 }),
                Op::And => binop(
                    &mut stack,
                    |a, b| if a != 0.0 && b != 0.0 { 1.0 } else { 0.0 },
                ),
                Op::Or => binop(
                    &mut stack,
                    |a, b| if a != 0.0 || b != 0.0 { 1.0 } else { 0.0 },
                ),
                Op::Not => {
                    if let Some(v) = stack.last_mut() {
                        *v = if *v == 0.0 { 1.0 } else { 0.0 };
                    }
                }
                Op::Ternary => {
                    let else_v = stack.pop().unwrap_or(0.0);
                    let then_v = stack.pop().unwrap_or(0.0);
                    let cond = stack.pop().unwrap_or(0.0);
                    stack.push(if cond != 0.0 { then_v } else { else_v });
                }
                Op::MathSin => unop(&mut stack, |v| (v * std::f32::consts::PI / 180.0).sin()),
                Op::MathCos => unop(&mut stack, |v| (v * std::f32::consts::PI / 180.0).cos()),
                Op::MathAbs => unop(&mut stack, |v| v.abs()),
                Op::MathFloor => unop(&mut stack, |v| v.floor()),
                Op::MathCeil => unop(&mut stack, |v| v.ceil()),
                Op::MathRound => unop(&mut stack, |v| v.round()),
                Op::MathSqrt => unop(&mut stack, |v| v.sqrt()),
                Op::MathMin => binop(&mut stack, |a, b| a.min(b)),
                Op::MathMax => binop(&mut stack, |a, b| a.max(b)),
                Op::MathClamp => {
                    let max = stack.pop().unwrap_or(0.0);
                    let min = stack.pop().unwrap_or(0.0);
                    let val = stack.pop().unwrap_or(0.0);
                    stack.push(val.clamp(min, max));
                }
                Op::MathLerp => {
                    let t = stack.pop().unwrap_or(0.0);
                    let b = stack.pop().unwrap_or(0.0);
                    let a = stack.pop().unwrap_or(0.0);
                    stack.push(a + (b - a) * t);
                }
                Op::MathLerpRotate => {
                    let t = stack.pop().unwrap_or(0.0);
                    let b = stack.pop().unwrap_or(0.0);
                    let a = stack.pop().unwrap_or(0.0);
                    let mut diff = (b - a) % 360.0;
                    if diff > 180.0 {
                        diff -= 360.0;
                    } else if diff < -180.0 {
                        diff += 360.0;
                    }
                    stack.push(a + diff * t);
                }
                Op::MathPi => stack.push(std::f32::consts::PI),
                Op::MathRandom => stack.push(molang_random()),
                Op::MathHermiteBlend => unop(&mut stack, |t| 3.0 * t * t - 2.0 * t * t * t),
                Op::MathExp => unop(&mut stack, |v| v.exp()),
                Op::MathLn => unop(&mut stack, |v| if v > 0.0 { v.ln() } else { 0.0 }),
                Op::MathAtan => unop(&mut stack, |v| v.atan() * 180.0 / std::f32::consts::PI),
                Op::MathAtan2 => {
                    binop(&mut stack, |a, b| a.atan2(b) * 180.0 / std::f32::consts::PI)
                }
                Op::MathAsin => unop(&mut stack, |v| {
                    v.clamp(-1.0, 1.0).asin() * 180.0 / std::f32::consts::PI
                }),
                Op::MathAcos => unop(&mut stack, |v| {
                    v.clamp(-1.0, 1.0).acos() * 180.0 / std::f32::consts::PI
                }),
                Op::MathSign => unop(&mut stack, |v| {
                    if v > 0.0 {
                        1.0
                    } else if v < 0.0 {
                        -1.0
                    } else {
                        0.0
                    }
                }),
                Op::MathRandomInteger => binop(&mut stack, |lo, hi| {
                    if lo >= hi {
                        lo
                    } else {
                        (lo + molang_random() * (hi - lo + 1.0)).floor()
                    }
                }),
                Op::MathDieRoll => {
                    if stack.len() >= 3 {
                        let hi = stack.pop().unwrap();
                        let lo = stack.pop().unwrap();
                        let count = stack.pop().unwrap();
                        let mut sum = 0.0;
                        for _ in 0..(count as i32).max(0) {
                            sum += lo + molang_random() * (hi - lo);
                        }
                        stack.push(sum);
                    }
                }
                Op::MathDieRollInteger => {
                    if stack.len() >= 3 {
                        let hi = stack.pop().unwrap();
                        let lo = stack.pop().unwrap();
                        let count = stack.pop().unwrap();
                        let mut sum = 0.0;
                        for _ in 0..(count as i32).max(0) {
                            sum += (lo + molang_random() * (hi - lo + 1.0)).floor();
                        }
                        stack.push(sum);
                    }
                }
            }
        }
        stack.pop().unwrap_or(0.0)
    }

    /// Evaluate with no variables (all queries return 0).
    pub fn eval_default(&self) -> f32 {
        static EMPTY: std::sync::LazyLock<VarProvider> = std::sync::LazyLock::new(HashMap::new);
        self.eval(&EMPTY)
    }
}

/// Entity state snapshot for populating Molang `query.*` variables at render time.
///
/// GeckoLib animations use queries like `query.anim_time`, `query.life_time`,
/// `query.head_x_rot`, `query.body_y_rot`, `query.is_baby`, etc.
/// Build one from entity render state each frame and call [`entity_vars`] to get a
/// [`VarProvider`] the Molang evaluator can use.
#[derive(Clone, Debug, Default)]
pub struct EntityMolangState {
    pub anim_time: f32,
    pub life_time: f32,
    pub head_x_rot: f32,
    pub head_y_rot: f32,
    pub body_x_rot: f32,
    pub body_y_rot: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub walk_position: f32,
    pub walk_speed: f32,
    pub scale: f32,
    pub age_scale: f32,
    pub health: f32,
    pub max_health: f32,
    pub is_baby: bool,
    pub is_in_water: bool,
    pub is_on_ground: bool,
    pub death_time: f32,
    pub partial_tick: f32,
    pub is_sneaking: bool,
    pub is_swimming: bool,
    pub is_sleeping: bool,
    pub is_sprinting: bool,
    pub ground_speed: f32,
    pub modified_move_speed: f32,
    pub distance_from_camera: f32,
}

/// Build a [`VarProvider`] from entity state for Molang evaluation.
pub fn entity_vars(state: &EntityMolangState) -> VarProvider {
    let mut vars = VarProvider::new();
    vars.insert("query.anim_time".into(), state.anim_time);
    vars.insert("query.life_time".into(), state.life_time);
    vars.insert("query.head_x_rot".into(), state.head_x_rot);
    vars.insert("query.head_y_rot".into(), state.head_y_rot);
    vars.insert("query.body_x_rot".into(), state.body_x_rot);
    vars.insert("query.body_y_rot".into(), state.body_y_rot);
    vars.insert("query.yaw".into(), state.yaw);
    vars.insert("query.pitch".into(), state.pitch);
    vars.insert("query.walk_position".into(), state.walk_position);
    vars.insert("query.walk_speed".into(), state.walk_speed);
    vars.insert("query.scale".into(), state.scale);
    vars.insert("query.age_scale".into(), state.age_scale);
    vars.insert("query.health".into(), state.health);
    vars.insert("query.max_health".into(), state.max_health);
    vars.insert(
        "query.is_baby".into(),
        if state.is_baby { 1.0 } else { 0.0 },
    );
    vars.insert(
        "query.is_in_water".into(),
        if state.is_in_water { 1.0 } else { 0.0 },
    );
    vars.insert(
        "query.is_on_ground".into(),
        if state.is_on_ground { 1.0 } else { 0.0 },
    );
    vars.insert("query.death_time".into(), state.death_time);
    vars.insert("query.partial_tick".into(), state.partial_tick);
    vars.insert(
        "query.is_sneaking".into(),
        if state.is_sneaking { 1.0 } else { 0.0 },
    );
    vars.insert(
        "query.is_swimming".into(),
        if state.is_swimming { 1.0 } else { 0.0 },
    );
    vars.insert(
        "query.is_sleeping".into(),
        if state.is_sleeping { 1.0 } else { 0.0 },
    );
    vars.insert(
        "query.is_sprinting".into(),
        if state.is_sprinting { 1.0 } else { 0.0 },
    );
    vars.insert("query.ground_speed".into(), state.ground_speed);
    vars.insert(
        "query.modified_move_speed".into(),
        state.modified_move_speed,
    );
    vars.insert(
        "query.distance_from_camera".into(),
        state.distance_from_camera,
    );
    vars.insert(
        "query.is_moving".into(),
        if state.walk_speed > 0.01 { 1.0 } else { 0.0 },
    );
    vars.insert("query.target_x_rotation".into(), state.head_x_rot);
    vars.insert("query.target_y_rotation".into(), state.head_y_rot);
    vars
}

fn binop(stack: &mut Vec<f32>, f: impl FnOnce(f32, f32) -> f32) {
    let b = stack.pop().unwrap_or(0.0);
    let a = stack.pop().unwrap_or(0.0);
    stack.push(f(a, b));
}

fn unop(stack: &mut [f32], f: impl FnOnce(f32) -> f32) {
    if let Some(v) = stack.last_mut() {
        *v = f(*v);
    }
}

// --- Tokenizer ---

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Num(f32),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
    Comma,
    Question,
    Colon,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Not,
    Dot,
    Semicolon,
    Assign,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        match chars[i] {
            ' ' | '\t' | '\n' | '\r' => i += 1,
            ';' => {
                tokens.push(Token::Semicolon);
                i += 1;
            }
            '+' => {
                tokens.push(Token::Plus);
                i += 1;
            }
            '-' => {
                tokens.push(Token::Minus);
                i += 1;
            }
            '*' => {
                if i + 1 < chars.len() && chars[i + 1] == '*' {
                    tokens.push(Token::Caret);
                    i += 2;
                } else {
                    tokens.push(Token::Star);
                    i += 1;
                }
            }
            '/' => {
                tokens.push(Token::Slash);
                i += 1;
            }
            '%' => {
                tokens.push(Token::Percent);
                i += 1;
            }
            '^' => {
                tokens.push(Token::Caret);
                i += 1;
            }
            '(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            ',' => {
                tokens.push(Token::Comma);
                i += 1;
            }
            '?' => {
                if i + 1 < chars.len() && chars[i + 1] == '?' {
                    tokens.push(Token::Or);
                    i += 2;
                } else {
                    tokens.push(Token::Question);
                    i += 1;
                }
            }
            ':' => {
                tokens.push(Token::Colon);
                i += 1;
            }
            '.' => {
                tokens.push(Token::Dot);
                i += 1;
            }
            '=' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    tokens.push(Token::Eq);
                    i += 2;
                } else {
                    tokens.push(Token::Assign);
                    i += 1;
                }
            }
            '!' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    tokens.push(Token::Ne);
                    i += 2;
                } else {
                    tokens.push(Token::Not);
                    i += 1;
                }
            }
            '<' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    tokens.push(Token::Le);
                    i += 2;
                } else {
                    tokens.push(Token::Lt);
                    i += 1;
                }
            }
            '>' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    tokens.push(Token::Ge);
                    i += 2;
                } else {
                    tokens.push(Token::Gt);
                    i += 1;
                }
            }
            '&' => {
                if i + 1 < chars.len() && chars[i + 1] == '&' {
                    tokens.push(Token::And);
                    i += 2;
                } else {
                    tokens.push(Token::And);
                    i += 1;
                }
            }
            '|' => {
                if i + 1 < chars.len() && chars[i + 1] == '|' {
                    tokens.push(Token::Or);
                    i += 2;
                } else {
                    tokens.push(Token::Or);
                    i += 1;
                }
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                tokens.push(Token::Num(
                    s.parse().map_err(|_| format!("bad number: {s}"))?,
                ));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                tokens.push(Token::Ident(s));
            }
            '\'' => {
                // String literal — skip until closing quote, treat as 0
                i += 1;
                while i < chars.len() && chars[i] != '\'' {
                    i += 1;
                }
                if i < chars.len() {
                    i += 1;
                }
                tokens.push(Token::Num(0.0));
            }
            c => return Err(format!("unexpected char: {c}")),
        }
    }
    Ok(tokens)
}

// --- Parser (recursive descent) ---

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<&Token> {
        let tok = self.tokens.get(self.pos);
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expected: &Token) -> Result<(), String> {
        match self.advance() {
            Some(tok) if tok == expected => Ok(()),
            other => Err(format!("expected {expected:?}, got {other:?}")),
        }
    }

    fn parse_program(&mut self) -> Result<Vec<Op>, String> {
        let mut all_ops = Vec::new();
        loop {
            // Skip leading semicolons
            while self.peek() == Some(&Token::Semicolon) {
                self.advance();
            }
            if self.peek().is_none() {
                break;
            }
            // Check for `return`
            if matches!(self.peek(), Some(Token::Ident(s)) if s == "return") {
                self.advance();
                let expr_ops = self.parse_expr()?;
                all_ops.extend(expr_ops);
                all_ops.push(Op::Return);
                // Skip trailing semicolons
                while self.peek() == Some(&Token::Semicolon) {
                    self.advance();
                }
                continue;
            }
            let stmt_ops = self.parse_statement()?;
            all_ops.extend(stmt_ops);
            // Skip semicolons between statements
            while self.peek() == Some(&Token::Semicolon) {
                self.advance();
            }
        }
        Ok(all_ops)
    }

    fn parse_statement(&mut self) -> Result<Vec<Op>, String> {
        // Check for assignment: `v.name = expr` or `variable.name = expr` or `t.name = expr`
        // or `temp.name = expr`
        let save = self.pos;
        if let Some(Token::Ident(name)) = self.peek().cloned() {
            let lower = name.to_ascii_lowercase();
            if lower == "v" || lower == "variable" || lower == "t" || lower == "temp" {
                self.advance();
                if self.peek() == Some(&Token::Dot) {
                    self.advance();
                    if let Some(Token::Ident(field)) = self.peek().cloned() {
                        self.advance();
                        if self.peek() == Some(&Token::Assign) {
                            self.advance();
                            let var_name = format!("{lower}.{field}").to_ascii_lowercase();
                            let mut ops = self.parse_expr()?;
                            ops.push(Op::StoreVar(var_name));
                            return Ok(ops);
                        }
                    }
                }
            }
            // Not an assignment, backtrack
            self.pos = save;
        }
        self.parse_expr()
    }

    fn parse_expr(&mut self) -> Result<Vec<Op>, String> {
        self.parse_ternary()
    }

    fn parse_ternary(&mut self) -> Result<Vec<Op>, String> {
        let mut ops = self.parse_or()?;
        if self.peek() == Some(&Token::Question) {
            self.advance();
            let then_ops = self.parse_or()?;
            self.expect(&Token::Colon)?;
            let else_ops = self.parse_or()?;
            ops.extend(then_ops);
            ops.extend(else_ops);
            ops.push(Op::Ternary);
        }
        Ok(ops)
    }

    fn parse_or(&mut self) -> Result<Vec<Op>, String> {
        let mut ops = self.parse_and()?;
        while self.peek() == Some(&Token::Or) {
            self.advance();
            let right = self.parse_and()?;
            ops.extend(right);
            ops.push(Op::Or);
        }
        Ok(ops)
    }

    fn parse_and(&mut self) -> Result<Vec<Op>, String> {
        let mut ops = self.parse_comparison()?;
        while self.peek() == Some(&Token::And) {
            self.advance();
            let right = self.parse_comparison()?;
            ops.extend(right);
            ops.push(Op::And);
        }
        Ok(ops)
    }

    fn parse_comparison(&mut self) -> Result<Vec<Op>, String> {
        let mut ops = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Some(Token::Eq) => Op::Eq,
                Some(Token::Ne) => Op::Ne,
                Some(Token::Lt) => Op::Lt,
                Some(Token::Le) => Op::Le,
                Some(Token::Gt) => Op::Gt,
                Some(Token::Ge) => Op::Ge,
                _ => break,
            };
            self.advance();
            let right = self.parse_add()?;
            ops.extend(right);
            ops.push(op);
        }
        Ok(ops)
    }

    fn parse_add(&mut self) -> Result<Vec<Op>, String> {
        let mut ops = self.parse_mul()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.advance();
                    let right = self.parse_mul()?;
                    ops.extend(right);
                    ops.push(Op::Add);
                }
                Some(Token::Minus) => {
                    self.advance();
                    let right = self.parse_mul()?;
                    ops.extend(right);
                    ops.push(Op::Sub);
                }
                _ => break,
            }
        }
        Ok(ops)
    }

    fn parse_mul(&mut self) -> Result<Vec<Op>, String> {
        let mut ops = self.parse_pow()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.advance();
                    let right = self.parse_pow()?;
                    ops.extend(right);
                    ops.push(Op::Mul);
                }
                Some(Token::Slash) => {
                    self.advance();
                    let right = self.parse_pow()?;
                    ops.extend(right);
                    ops.push(Op::Div);
                }
                Some(Token::Percent) => {
                    self.advance();
                    let right = self.parse_pow()?;
                    ops.extend(right);
                    ops.push(Op::Mod);
                }
                _ => break,
            }
        }
        Ok(ops)
    }

    fn parse_pow(&mut self) -> Result<Vec<Op>, String> {
        let mut ops = self.parse_unary()?;
        if self.peek() == Some(&Token::Caret) {
            self.advance();
            let right = self.parse_unary()?;
            ops.extend(right);
            ops.push(Op::Pow);
        }
        Ok(ops)
    }

    fn parse_unary(&mut self) -> Result<Vec<Op>, String> {
        match self.peek() {
            Some(Token::Minus) => {
                self.advance();
                let mut ops = self.parse_primary()?;
                ops.push(Op::Neg);
                Ok(ops)
            }
            Some(Token::Not) => {
                self.advance();
                let mut ops = self.parse_primary()?;
                ops.push(Op::Not);
                Ok(ops)
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Vec<Op>, String> {
        match self.peek().cloned() {
            Some(Token::Num(n)) => {
                self.advance();
                Ok(vec![Op::Push(n)])
            }
            Some(Token::LParen) => {
                self.advance();
                let ops = self.parse_expr()?;
                self.expect(&Token::RParen)?;
                Ok(ops)
            }
            Some(Token::Ident(name)) => {
                self.advance();
                self.parse_ident(name)
            }
            other => Err(format!("unexpected token: {other:?}")),
        }
    }

    fn parse_ident(&mut self, name: String) -> Result<Vec<Op>, String> {
        // Collect dotted path: `query.anim_time`, `math.sin`, `variable.foo`
        let mut full = name;
        while self.peek() == Some(&Token::Dot) {
            self.advance();
            match self.advance() {
                Some(Token::Ident(part)) => {
                    full.push('.');
                    full.push_str(part);
                }
                other => return Err(format!("expected identifier after dot, got {other:?}")),
            }
        }

        let lower = full.to_ascii_lowercase();

        // math.* functions
        if lower.starts_with("math.") {
            return self.parse_math_call(&lower);
        }

        // Check if it's a function call (has parens)
        if self.peek() == Some(&Token::LParen) {
            // Unknown function call; evaluate args, discard, return 0
            self.advance();
            while self.peek() != Some(&Token::RParen) && self.peek().is_some() {
                self.parse_expr()?;
                if self.peek() == Some(&Token::Comma) {
                    self.advance();
                }
            }
            if self.peek() == Some(&Token::RParen) {
                self.advance();
            }
            return Ok(vec![Op::Push(0.0)]);
        }

        // Variable reference: query.*, variable.*, temp.*, etc.
        Ok(vec![Op::LoadVar(lower)])
    }

    fn parse_math_call(&mut self, name: &str) -> Result<Vec<Op>, String> {
        match name {
            "math.pi" => return Ok(vec![Op::MathPi]),
            "math.random" => {
                // math.random(min, max) or math.random()
                if self.peek() == Some(&Token::LParen) {
                    self.advance();
                    if self.peek() != Some(&Token::RParen) {
                        self.parse_expr()?;
                        if self.peek() == Some(&Token::Comma) {
                            self.advance();
                            self.parse_expr()?;
                        }
                    }
                    self.expect(&Token::RParen)?;
                }
                return Ok(vec![Op::MathRandom]);
            }
            _ => {}
        }

        // All other math.* functions require parens
        self.expect(&Token::LParen)?;

        match name {
            "math.sin" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathSin);
                Ok(result)
            }
            "math.cos" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathCos);
                Ok(result)
            }
            "math.abs" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathAbs);
                Ok(result)
            }
            "math.floor" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathFloor);
                Ok(result)
            }
            "math.ceil" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathCeil);
                Ok(result)
            }
            "math.round" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathRound);
                Ok(result)
            }
            "math.sqrt" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathSqrt);
                Ok(result)
            }
            "math.hermite_blend" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathHermiteBlend);
                Ok(result)
            }
            "math.min" => {
                let (a, b) = self.parse_2_args()?;
                let mut result = a;
                result.extend(b);
                result.push(Op::MathMin);
                Ok(result)
            }
            "math.max" => {
                let (a, b) = self.parse_2_args()?;
                let mut result = a;
                result.extend(b);
                result.push(Op::MathMax);
                Ok(result)
            }
            "math.clamp" => {
                let (a, b, c) = self.parse_3_args()?;
                let mut result = a;
                result.extend(b);
                result.extend(c);
                result.push(Op::MathClamp);
                Ok(result)
            }
            "math.lerp" => {
                let (a, b, c) = self.parse_3_args()?;
                let mut result = a;
                result.extend(b);
                result.extend(c);
                result.push(Op::MathLerp);
                Ok(result)
            }
            "math.lerprotate" => {
                let (a, b, c) = self.parse_3_args()?;
                let mut result = a;
                result.extend(b);
                result.extend(c);
                result.push(Op::MathLerpRotate);
                Ok(result)
            }
            "math.mod" => {
                let (a, b) = self.parse_2_args()?;
                let mut result = a;
                result.extend(b);
                result.push(Op::Mod);
                Ok(result)
            }
            "math.pow" => {
                let (a, b) = self.parse_2_args()?;
                let mut result = a;
                result.extend(b);
                result.push(Op::Pow);
                Ok(result)
            }
            "math.exp" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathExp);
                Ok(result)
            }
            "math.ln" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathLn);
                Ok(result)
            }
            "math.atan" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathAtan);
                Ok(result)
            }
            "math.atan2" => {
                let (a, b) = self.parse_2_args()?;
                let mut result = a;
                result.extend(b);
                result.push(Op::MathAtan2);
                Ok(result)
            }
            "math.asin" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathAsin);
                Ok(result)
            }
            "math.acos" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathAcos);
                Ok(result)
            }
            "math.sign" => {
                let ops = self.parse_1_arg()?;
                let mut result = ops;
                result.push(Op::MathSign);
                Ok(result)
            }
            "math.random_integer" => {
                let (a, b) = self.parse_2_args()?;
                let mut result = a;
                result.extend(b);
                result.push(Op::MathRandomInteger);
                Ok(result)
            }
            "math.die_roll" => {
                let (a, b, c) = self.parse_3_args()?;
                let mut result = a;
                result.extend(b);
                result.extend(c);
                result.push(Op::MathDieRoll);
                Ok(result)
            }
            "math.die_roll_integer" => {
                let (a, b, c) = self.parse_3_args()?;
                let mut result = a;
                result.extend(b);
                result.extend(c);
                result.push(Op::MathDieRollInteger);
                Ok(result)
            }
            _ => {
                // Unknown math function: skip args, return 0
                while self.peek() != Some(&Token::RParen) && self.peek().is_some() {
                    self.parse_expr()?;
                    if self.peek() == Some(&Token::Comma) {
                        self.advance();
                    }
                }
                self.expect(&Token::RParen)?;
                Ok(vec![Op::Push(0.0)])
            }
        }
    }

    fn parse_1_arg(&mut self) -> Result<Vec<Op>, String> {
        let ops = self.parse_expr()?;
        self.expect(&Token::RParen)?;
        Ok(ops)
    }

    fn parse_2_args(&mut self) -> Result<(Vec<Op>, Vec<Op>), String> {
        let a = self.parse_expr()?;
        self.expect(&Token::Comma)?;
        let b = self.parse_expr()?;
        self.expect(&Token::RParen)?;
        Ok((a, b))
    }

    fn parse_3_args(&mut self) -> Result<(Vec<Op>, Vec<Op>, Vec<Op>), String> {
        let a = self.parse_expr()?;
        self.expect(&Token::Comma)?;
        let b = self.parse_expr()?;
        self.expect(&Token::Comma)?;
        let c = self.parse_expr()?;
        self.expect(&Token::RParen)?;
        Ok((a, b, c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(input: &str) -> f32 {
        MolangExpr::parse(input).unwrap().eval_default()
    }

    fn eval_with(input: &str, vars: &[(&str, f32)]) -> f32 {
        let provider: VarProvider = vars.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        MolangExpr::parse(input).unwrap().eval(&provider)
    }

    #[test]
    fn arithmetic() {
        assert_eq!(eval("1 + 2"), 3.0);
        assert_eq!(eval("10 - 3"), 7.0);
        assert_eq!(eval("4 * 5"), 20.0);
        assert_eq!(eval("15 / 3"), 5.0);
        assert_eq!(eval("7 % 3"), 1.0);
        assert_eq!(eval("2 ** 3"), 8.0);
    }

    #[test]
    fn unary_neg() {
        assert_eq!(eval("-5"), -5.0);
        assert_eq!(eval("-(-3)"), 3.0);
    }

    #[test]
    fn parens() {
        assert_eq!(eval("(2 + 3) * 4"), 20.0);
    }

    #[test]
    fn comparison() {
        assert_eq!(eval("1 < 2"), 1.0);
        assert_eq!(eval("2 < 1"), 0.0);
        assert_eq!(eval("1 == 1"), 1.0);
        assert_eq!(eval("1 != 2"), 1.0);
    }

    #[test]
    fn ternary() {
        assert_eq!(eval("1 ? 10 : 20"), 10.0);
        assert_eq!(eval("0 ? 10 : 20"), 20.0);
    }

    #[test]
    fn math_functions() {
        assert!((eval("math.sin(90)") - 1.0).abs() < 0.001);
        assert!((eval("math.cos(0)") - 1.0).abs() < 0.001);
        assert_eq!(eval("math.abs(-5)"), 5.0);
        assert_eq!(eval("math.floor(2.7)"), 2.0);
        assert_eq!(eval("math.ceil(2.3)"), 3.0);
        assert_eq!(eval("math.min(3, 5)"), 3.0);
        assert_eq!(eval("math.max(3, 5)"), 5.0);
        assert_eq!(eval("math.clamp(10, 0, 5)"), 5.0);
        assert!((eval("math.lerp(0, 10, 0.5)") - 5.0).abs() < 0.001);
    }

    #[test]
    fn math_pi() {
        assert!((eval("math.pi") - std::f32::consts::PI).abs() < 0.001);
    }

    #[test]
    fn query_variables() {
        assert_eq!(
            eval_with("query.anim_time * 100", &[("query.anim_time", 1.5)]),
            150.0
        );
        assert_eq!(eval_with("query.anim_time", &[]), 0.0);
    }

    #[test]
    fn logical_operators() {
        assert_eq!(eval("1 && 1"), 1.0);
        assert_eq!(eval("1 && 0"), 0.0);
        assert_eq!(eval("0 || 1"), 1.0);
        assert_eq!(eval("!0"), 1.0);
        assert_eq!(eval("!1"), 0.0);
    }

    #[test]
    fn complex_expression() {
        let expr = "query.anim_time > 0.5 ? math.sin(query.anim_time * 180) : 0";
        assert_eq!(eval_with(expr, &[("query.anim_time", 0.3)]), 0.0);
        let result = eval_with(expr, &[("query.anim_time", 1.0)]);
        assert!((result - (180.0f32 * std::f32::consts::PI / 180.0).sin()).abs() < 0.001);
    }

    #[test]
    fn entity_vars_populates_queries() {
        let state = EntityMolangState {
            anim_time: 2.5,
            life_time: 100.0,
            head_x_rot: -15.0,
            is_baby: true,
            scale: 0.5,
            ..Default::default()
        };
        let vars = entity_vars(&state);
        assert_eq!(vars["query.anim_time"], 2.5);
        assert_eq!(vars["query.life_time"], 100.0);
        assert_eq!(vars["query.head_x_rot"], -15.0);
        assert_eq!(vars["query.is_baby"], 1.0);
        assert_eq!(vars["query.scale"], 0.5);
        assert_eq!(vars["query.is_in_water"], 0.0);

        let expr = MolangExpr::parse("query.is_baby ? query.scale * 2 : query.scale").unwrap();
        assert_eq!(expr.eval(&vars), 1.0);
    }

    #[test]
    fn lerprotate_wraps_angles() {
        assert!((eval("math.lerprotate(350, 10, 0.5)") - 360.0).abs() < 0.001);
        assert!((eval("math.lerprotate(10, 350, 0.5)") % 360.0).abs() < 0.001);
        assert!((eval("math.lerprotate(0, 90, 0.5)") - 45.0).abs() < 0.001);
    }

    #[test]
    fn constant_expr() {
        let expr = MolangExpr::constant(42.0);
        assert_eq!(expr.eval_default(), 42.0);
    }

    #[test]
    fn extended_math_functions() {
        assert!((eval("math.exp(0)") - 1.0).abs() < 0.001);
        assert!((eval("math.exp(1)") - std::f32::consts::E).abs() < 0.01);
        assert!((eval("math.ln(1)") - 0.0).abs() < 0.001);
        assert!((eval("math.ln(math.exp(2))") - 2.0).abs() < 0.01);
        assert_eq!(eval("math.ln(-1)"), 0.0);
        assert!((eval("math.atan(1)") - 45.0).abs() < 0.01);
        assert!((eval("math.atan2(1, 1)") - 45.0).abs() < 0.01);
        assert!((eval("math.asin(1)") - 90.0).abs() < 0.01);
        assert!((eval("math.acos(1)") - 0.0).abs() < 0.01);
        assert_eq!(eval("math.sign(5)"), 1.0);
        assert_eq!(eval("math.sign(-3)"), -1.0);
        assert_eq!(eval("math.sign(0)"), 0.0);
    }

    #[test]
    fn entity_vars_includes_pose_queries() {
        let state = EntityMolangState {
            is_sneaking: true,
            is_swimming: false,
            walk_speed: 0.5,
            ..Default::default()
        };
        let vars = entity_vars(&state);
        assert_eq!(vars["query.is_sneaking"], 1.0);
        assert_eq!(vars["query.is_swimming"], 0.0);
        assert_eq!(vars["query.is_moving"], 1.0);
    }

    #[test]
    fn variable_assignment_and_multi_statement() {
        let expr = MolangExpr::parse("v.foo = 5; v.bar = v.foo + 3; return v.bar * 2").unwrap();
        let mut vars: VarProvider = HashMap::new();
        let result = expr.eval_mut(&mut vars);
        assert_eq!(result, 16.0);
        assert_eq!(vars["v.foo"], 5.0);
        assert_eq!(vars["v.bar"], 8.0);
    }

    #[test]
    fn assignment_last_statement_is_return_value() {
        let expr = MolangExpr::parse("v.x = 42").unwrap();
        let mut vars: VarProvider = HashMap::new();
        let result = expr.eval_mut(&mut vars);
        assert_eq!(result, 42.0);
        assert_eq!(vars["v.x"], 42.0);
    }

    #[test]
    fn return_short_circuits() {
        let expr = MolangExpr::parse("return 10; v.x = 999").unwrap();
        let mut vars: VarProvider = HashMap::new();
        let result = expr.eval_mut(&mut vars);
        assert_eq!(result, 10.0);
        assert!(!vars.contains_key("v.x"));
    }

    #[test]
    fn temp_variables() {
        let expr = MolangExpr::parse("t.a = 3; temp.b = t.a * 2; return temp.b").unwrap();
        let mut vars: VarProvider = HashMap::new();
        let result = expr.eval_mut(&mut vars);
        assert_eq!(result, 6.0);
        assert_eq!(vars["t.a"], 3.0);
        assert_eq!(vars["temp.b"], 6.0);
    }

    #[test]
    fn math_random_returns_varying_values() {
        let r1 = eval("math.random");
        let r2 = eval("math.random");
        assert!((0.0..1.0).contains(&r1));
        assert!((0.0..1.0).contains(&r2));
        assert_ne!(r1, r2);
    }
}
