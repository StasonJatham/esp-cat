use crate::duration;
use crate::json::{self, Json};
use crate::pet;
use crate::pet::art::*;
use std::path::Path;

const REQUIRED_EMOTIONS: &[&str] = &[
    "neutral",
    "happy",
    "excited",
    "curious",
    "loved",
    "surprised",
    "sad",
    "sleepy",
    "hungry",
    "cold",
    "angry",
    "scared",
];
const REQUIRED_ACTIONS: &[&str] = &[
    "auto", "idle", "wave", "dance", "eat", "drink", "jump", "sleep", "look", "purr", "shiver",
];
const BASE_TOKENS: &[&str] = &["bob", "sitting", "dance", "bounce", "shiver", "catalog"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Expr {
    pub eyes: Eyes,
    pub mouth: Mouth,
    pub arms: Arms,
    pub ears: Ears,
    pub head: HeadShape,
    pub outline: Outline,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub hat: Hat,
    pub glasses: Glasses,
    pub item: Item,
    pub fur: Fur,
    pub build: Build,
    pub tail: TailStyle,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Base {
    Catalog,
    Bob,
    Sitting,
    Dance,
    Bounce,
    Shiver,
}

#[derive(Clone, Debug)]
pub struct EmotionDef {
    pub token: String,
    pub clip: pet::Id,
    pub duration: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct ActionDef {
    pub token: String,
    pub clip: Option<pet::Id>,
    pub duration: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct Preset {
    pub name: String,
    pub look: Look,
    pub clip: Option<pet::Id>,
    pub duration: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct ReactionClip {
    pub id: pet::Id,
    pub base: Base,
    pub expr: Expr,
    pub look: Look,
    pub duration: Option<u32>,
}

pub struct Model {
    pub default_emotion: String,
    pub default_action: String,
    pub default_intensity: u8,
    pub default_duration: u32,
    pub default_look: Look,
    pub emotions: Vec<EmotionDef>,
    pub actions: Vec<ActionDef>,
    pub expressions: Vec<(String, Expr)>,
    pub presets: Vec<Preset>,
    pub reaction_clips: Vec<ReactionClip>,
}

fn obj<'a>(v: &'a Json, ctx: &str) -> Result<&'a [(String, Json)], String> {
    match v {
        Json::Obj(o) => Ok(o),
        _ => Err(format!("{ctx}: expected object")),
    }
}

fn arr<'a>(v: &'a Json, ctx: &str) -> Result<&'a [Json], String> {
    match v {
        Json::Arr(a) => Ok(a),
        _ => Err(format!("{ctx}: expected array")),
    }
}

fn text<'a>(v: &'a Json, ctx: &str) -> Result<&'a str, String> {
    match v {
        Json::Str(s) => Ok(s),
        _ => Err(format!("{ctx}: expected string")),
    }
}

fn uint(v: &Json, ctx: &str) -> Result<u64, String> {
    match v {
        Json::Num(n) if n.is_finite() && *n >= 0.0 && n.fract() == 0.0 && *n <= u64::MAX as f64 => {
            Ok(*n as u64)
        }
        _ => Err(format!("{ctx}: expected non-negative integer")),
    }
}

fn field<'a>(o: &'a [(String, Json)], key: &str, ctx: &str) -> Result<&'a Json, String> {
    o.iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or_else(|| format!("{ctx}: missing '{key}'"))
}

fn opt<'a>(o: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    o.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn only(o: &[(String, Json)], allowed: &[&str], ctx: &str) -> Result<(), String> {
    for (k, _) in o {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("{ctx}: unknown key '{k}'"));
        }
    }
    Ok(())
}

fn duration_ms(v: &Json, ctx: &str) -> Result<u32, String> {
    let n = uint(v, ctx)?;
    duration::validate_duration(n).map_err(|e| format!("{ctx}: {e}"))
}

fn optional_duration(o: &[(String, Json)], ctx: &str) -> Result<Option<u32>, String> {
    match opt(o, "duration_ms") {
        Some(v) => duration_ms(v, &format!("{ctx}.duration_ms")).map(Some),
        None => Ok(None),
    }
}

fn ident(s: &str, ctx: &str) -> Result<(), String> {
    if s.is_empty()
        || !s
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        || s.as_bytes()[0] == b'_'
    {
        return Err(format!("{ctx}: invalid token '{s}'"));
    }
    Ok(())
}

fn camel(s: &str) -> String {
    let mut out = String::new();
    for part in s.split('_') {
        let mut chars = part.chars();
        if let Some(c) = chars.next() {
            out.extend(c.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn base_id(name: &str, ctx: &str) -> Result<pet::Id, String> {
    let want = camel(name);
    pet::ALL
        .iter()
        .copied()
        .find(|id| id.name() == want)
        .ok_or_else(|| format!("{ctx}: unknown clip '{name}'"))
}

fn check_clip(name: &str, ctx: &str) -> Result<pet::Id, String> {
    let id = base_id(name, ctx)?;
    if id.spec().mode != pet::Mode::React {
        return Err(format!("{ctx}: clip '{name}' is not a React clip"));
    }
    Ok(id)
}

fn parse_look(o: &[(String, Json)], ctx: &str) -> Result<Look, String> {
    only(o, &["hat", "glasses", "item", "fur", "build", "tail"], ctx)?;
    let hat = Hat::parse(text(field(o, "hat", ctx)?, &format!("{ctx}.hat"))?)
        .ok_or_else(|| format!("{ctx}.hat: unknown hat token"))?;
    let glasses = Glasses::parse(text(field(o, "glasses", ctx)?, &format!("{ctx}.glasses"))?)
        .ok_or_else(|| format!("{ctx}.glasses: unknown glasses token"))?;
    let item = Item::parse(text(field(o, "item", ctx)?, &format!("{ctx}.item"))?)
        .ok_or_else(|| format!("{ctx}.item: unknown item token"))?;
    let fur = Fur::parse(text(field(o, "fur", ctx)?, &format!("{ctx}.fur"))?)
        .ok_or_else(|| format!("{ctx}.fur: unknown fur token"))?;
    let build = Build::parse(text(field(o, "build", ctx)?, &format!("{ctx}.build"))?)
        .ok_or_else(|| format!("{ctx}.build: unknown build token"))?;
    let tail = TailStyle::parse(text(field(o, "tail", ctx)?, &format!("{ctx}.tail"))?)
        .ok_or_else(|| format!("{ctx}.tail: unknown tail token"))?;
    Ok(Look {
        hat,
        glasses,
        item,
        fur,
        build,
        tail,
    })
}

fn parse_expr(v: &Json, ctx: &str) -> Result<Expr, String> {
    let o = obj(v, ctx)?;
    only(
        o,
        &["eyes", "mouth", "arms", "ears", "head", "outline"],
        ctx,
    )?;
    let eyes = Eyes::parse(text(field(o, "eyes", ctx)?, &format!("{ctx}.eyes"))?)
        .ok_or_else(|| format!("{ctx}.eyes: unknown expression token"))?;
    let mouth = Mouth::parse(text(field(o, "mouth", ctx)?, &format!("{ctx}.mouth"))?)
        .ok_or_else(|| format!("{ctx}.mouth: unknown mouth token"))?;
    let arms = Arms::parse(text(field(o, "arms", ctx)?, &format!("{ctx}.arms"))?)
        .ok_or_else(|| format!("{ctx}.arms: unknown arms token"))?;
    let ears = Ears::parse(text(field(o, "ears", ctx)?, &format!("{ctx}.ears"))?)
        .ok_or_else(|| format!("{ctx}.ears: unknown ears token"))?;
    let head = HeadShape::parse(text(field(o, "head", ctx)?, &format!("{ctx}.head"))?)
        .ok_or_else(|| format!("{ctx}.head: unknown head token"))?;
    let outline = Outline::parse(text(field(o, "outline", ctx)?, &format!("{ctx}.outline"))?)
        .ok_or_else(|| format!("{ctx}.outline: unknown outline token"))?;
    Ok(Expr {
        eyes,
        mouth,
        arms,
        ears,
        head,
        outline,
    })
}

fn token_set(v: &Json, expected: &[&str], ctx: &str) -> Result<(), String> {
    let list = arr(v, ctx)?;
    let mut seen = Vec::new();
    for item in list {
        let t = text(item, ctx)?;
        if seen.contains(&t) {
            return Err(format!("{ctx}: duplicate token '{t}'"));
        }
        if !expected.contains(&t) {
            return Err(format!("{ctx}: unknown token '{t}'"));
        }
        seen.push(t);
    }
    for t in expected {
        if !seen.contains(t) {
            return Err(format!("{ctx}: missing token '{t}'"));
        }
    }
    Ok(())
}

pub fn load(path: &str) -> Model {
    match load_result(path) {
        Ok(m) => m,
        Err(e) => panic!("{path}: {e}"),
    }
}

fn load_result(path: &str) -> Result<Model, String> {
    let src = std::fs::read_to_string(path).map_err(|e| format!("read failed: {e}"))?;
    let root = json::parse(&src).map_err(|e| format!("invalid JSON: {e}"))?;
    let top = obj(&root, "root")?;
    only(
        top,
        &[
            "schema_version",
            "defaults",
            "look_tokens",
            "look_defaults",
            "expressions",
            "look_presets",
            "reaction_clips",
            "emotions",
            "actions",
        ],
        "root",
    )?;
    if uint(field(top, "schema_version", "root")?, "schema_version")? != 1 {
        return Err("schema_version must be 1".into());
    }
    let tokens = obj(field(top, "look_tokens", "root")?, "look_tokens")?;
    only(
        tokens,
        &["hat", "glasses", "item", "fur", "build", "tail"],
        "look_tokens",
    )?;
    token_set(
        field(tokens, "hat", "look_tokens")?,
        HAT_TOKENS,
        "look_tokens.hat",
    )?;
    token_set(
        field(tokens, "glasses", "look_tokens")?,
        GLASSES_TOKENS,
        "look_tokens.glasses",
    )?;
    token_set(
        field(tokens, "item", "look_tokens")?,
        ITEM_TOKENS,
        "look_tokens.item",
    )?;
    token_set(
        field(tokens, "fur", "look_tokens")?,
        FUR_TOKENS,
        "look_tokens.fur",
    )?;
    token_set(
        field(tokens, "build", "look_tokens")?,
        BUILD_TOKENS,
        "look_tokens.build",
    )?;
    token_set(
        field(tokens, "tail", "look_tokens")?,
        TAIL_TOKENS,
        "look_tokens.tail",
    )?;
    let default_look = parse_look(
        obj(field(top, "look_defaults", "root")?, "look_defaults")?,
        "look_defaults",
    )?;

    let expr_obj = obj(field(top, "expressions", "root")?, "expressions")?;
    let mut expressions = Vec::new();
    for (name, v) in expr_obj {
        ident(name, "expressions")?;
        expressions.push((name.clone(), parse_expr(v, &format!("expressions.{name}"))?));
    }
    if expressions.is_empty() {
        return Err("expressions: at least one expression required".into());
    }

    let preset_obj = obj(field(top, "look_presets", "root")?, "look_presets")?;
    let mut presets = Vec::new();
    for (name, v) in preset_obj {
        ident(name, &format!("look_presets.{name}"))?;
        let ctx = format!("look_presets.{name}");
        let o = obj(v, &ctx)?;
        only(
            o,
            &[
                "clip",
                "hat",
                "glasses",
                "item",
                "fur",
                "build",
                "tail",
                "duration_ms",
            ],
            &ctx,
        )?;
        let clip = match opt(o, "clip") {
            None | Some(Json::Null) => None,
            Some(c) => Some(base_id(text(c, &format!("{ctx}.clip"))?, &ctx)?),
        };
        let mut fields = Vec::new();
        for key in ["hat", "glasses", "item", "fur", "build", "tail"] {
            fields.push((key.to_string(), field(o, key, &ctx)?.clone()));
        }
        let look = parse_look(&fields, &ctx)?;
        let duration = optional_duration(o, &ctx)?;
        presets.push(Preset {
            name: name.clone(),
            look,
            clip,
            duration,
        });
    }
    let base = presets
        .iter()
        .find(|p| p.name == "base")
        .ok_or_else(|| "look_presets: missing 'base' preset".to_string())?;
    if base.look != default_look {
        return Err("look_presets.base: must match look_defaults".into());
    }
    if base.clip.is_some() {
        return Err("look_presets.base: must not define a clip".into());
    }
    let token_lists = [
        ("hat", HAT_TOKENS, 0usize),
        ("glasses", GLASSES_TOKENS, 1),
        ("item", ITEM_TOKENS, 2),
        ("fur", FUR_TOKENS, 3),
        ("build", BUILD_TOKENS, 4),
        ("tail", TAIL_TOKENS, 5),
    ];
    for (label, list, idx) in token_lists {
        for &token in list {
            let default_value = look_field(default_look, idx);
            if token == default_value {
                continue;
            }
            let covered = presets
                .iter()
                .any(|p| p.clip.is_some() && look_field(p.look, idx) == token);
            if !covered {
                return Err(format!(
                    "look_presets: token '{label}={token}' is not covered by any preset clip"
                ));
            }
        }
    }

    let expr_names: Vec<&str> = expressions.iter().map(|(n, _)| n.as_str()).collect();
    let preset_names: Vec<&str> = presets.iter().map(|p| p.name.as_str()).collect();

    let clip_obj = obj(field(top, "reaction_clips", "root")?, "reaction_clips")?;
    let mut reaction_clips = Vec::new();
    for (name, v) in clip_obj {
        let ctx = format!("reaction_clips.{name}");
        let id = check_clip(name, &ctx)?;
        let o = obj(v, &ctx)?;
        only(o, &["base", "expression", "look", "duration_ms"], &ctx)?;
        let base_token = text(field(o, "base", &ctx)?, &format!("{ctx}.base"))?;
        if !BASE_TOKENS.contains(&base_token) {
            return Err(format!("{ctx}.base: unknown base token '{base_token}'"));
        }
        let base = match base_token {
            "bob" => Base::Bob,
            "catalog" => Base::Catalog,
            "sitting" => Base::Sitting,
            "dance" => Base::Dance,
            "bounce" => Base::Bounce,
            "shiver" => Base::Shiver,
            _ => unreachable!(),
        };
        let expr_name = text(field(o, "expression", &ctx)?, &format!("{ctx}.expression"))?;
        if !expr_names.contains(&expr_name) {
            return Err(format!(
                "{ctx}.expression: unknown expression '{expr_name}'"
            ));
        }
        let look_name = text(field(o, "look", &ctx)?, &format!("{ctx}.look"))?;
        if !preset_names.contains(&look_name) {
            return Err(format!("{ctx}.look: unknown look preset '{look_name}'"));
        }
        let expr = expressions.iter().find(|(n, _)| n == expr_name).unwrap().1;
        let look = presets.iter().find(|p| p.name == look_name).unwrap().look;
        let duration = optional_duration(o, &ctx)?;
        reaction_clips.push(ReactionClip {
            id,
            base,
            expr,
            look,
            duration,
        });
    }
    for &id in pet::ALL {
        if id.spec().mode == pet::Mode::React && !reaction_clips.iter().any(|c| c.id == id) {
            return Err(format!(
                "reaction_clips: missing entry for React clip '{}'",
                id.name()
            ));
        }
    }

    let emotion_obj = obj(field(top, "emotions", "root")?, "emotions")?;
    let mut emotions = Vec::new();
    for (token, v) in emotion_obj {
        let ctx = format!("emotions.{token}");
        ident(token, &ctx)?;
        let o = obj(v, &ctx)?;
        only(o, &["clip", "duration_ms"], &ctx)?;
        let clip = base_id(text(field(o, "clip", &ctx)?, &format!("{ctx}.clip"))?, &ctx)?;
        let duration = optional_duration(o, &ctx)?;
        emotions.push(EmotionDef {
            token: token.clone(),
            clip,
            duration,
        });
    }
    for &req in REQUIRED_EMOTIONS {
        if !emotions.iter().any(|e| e.token == req) {
            return Err(format!("emotions: missing canonical emotion '{req}'"));
        }
    }
    if emotions.len() > 255 {
        return Err("emotions: too many tokens".into());
    }

    let action_obj = obj(field(top, "actions", "root")?, "actions")?;
    let mut actions = Vec::new();
    for (token, v) in action_obj {
        let ctx = format!("actions.{token}");
        ident(token, &ctx)?;
        let o = obj(v, &ctx)?;
        only(o, &["clip", "duration_ms"], &ctx)?;
        let clip = match opt(o, "clip") {
            None | Some(Json::Null) => None,
            Some(c) => Some(base_id(text(c, &format!("{ctx}.clip"))?, &ctx)?),
        };
        let duration = optional_duration(o, &ctx)?;
        actions.push(ActionDef {
            token: token.clone(),
            clip,
            duration,
        });
    }
    for &req in REQUIRED_ACTIONS {
        if !actions.iter().any(|a| a.token == req) {
            return Err(format!("actions: missing canonical action '{req}'"));
        }
    }
    if actions.len() > 255 {
        return Err("actions: too many tokens".into());
    }

    let defaults = obj(field(top, "defaults", "root")?, "defaults")?;
    only(
        defaults,
        &["emotion", "action", "intensity", "duration_ms"],
        "defaults",
    )?;
    let default_emotion =
        text(field(defaults, "emotion", "defaults")?, "defaults.emotion")?.to_string();
    if !emotions.iter().any(|e| e.token == default_emotion) {
        return Err(format!(
            "defaults.emotion: unknown emotion '{default_emotion}'"
        ));
    }
    let default_action =
        text(field(defaults, "action", "defaults")?, "defaults.action")?.to_string();
    if !actions.iter().any(|a| a.token == default_action) {
        return Err(format!(
            "defaults.action: unknown action '{default_action}'"
        ));
    }
    let intensity = uint(
        field(defaults, "intensity", "defaults")?,
        "defaults.intensity",
    )?;
    if intensity > 100 {
        return Err(format!(
            "defaults.intensity: {intensity} out of range 0..100"
        ));
    }
    let default_duration = duration_ms(
        field(defaults, "duration_ms", "defaults")?,
        "defaults.duration_ms",
    )?;

    Ok(Model {
        default_emotion,
        default_action,
        default_intensity: intensity as u8,
        default_duration,
        default_look,
        emotions,
        actions,
        expressions,
        presets,
        reaction_clips,
    })
}

#[path = "cat/bake.rs"]
mod bake;
pub use bake::*;
