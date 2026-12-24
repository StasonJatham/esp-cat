use super::*;

pub(super) fn parse_limits(v: &Json, ctx: &str) -> Result<Limits, String> {
    let o = obj(v, ctx)?;
    only(o, LIMIT_KEYS, ctx)?;
    let get = |k: &str| -> Result<u64, String> { uint(field(o, k, ctx)?, &format!("{ctx}.{k}")) };
    let l = Limits {
        max_tracks: get("max_tracks")?,
        max_effects: get("max_effects")?,
        max_steps: get("max_steps")?,
        max_depth: get("max_depth")?,
        max_repeat: get("max_repeat")?,
        max_animations: get("max_animations")?,
        max_text_len: get("max_text_len")?,
        max_value_len: get("max_value_len")?,
        max_secondary_len: get("max_secondary_len")?,
        max_wire_len: get("max_wire_len")?,
        min_duration_ms: get("min_duration_ms")?,
        max_duration_ms: get("max_duration_ms")?,
        min_speed_pct: get("min_speed_pct")?,
        max_speed_pct: get("max_speed_pct")?,
        max_intensity: get("max_intensity")?,
        max_priority: get("max_priority")?,
        max_cooldown_ms: get("max_cooldown_ms")?,
        max_track_delay_ms: get("max_track_delay_ms")?,
        max_track_duration_ms: get("max_track_duration_ms")?,
        max_transition_ms: get("max_transition_ms")?,
        max_delay_ms: get("max_delay_ms")?,
        max_tracks_per_motion: get("max_tracks_per_motion")?,
    };
    let checks = [
        ("max_tracks", l.max_tracks, 1, 8),
        ("max_effects", l.max_effects, 1, 4),
        ("max_steps", l.max_steps, 1, 96),
        ("max_depth", l.max_depth, 1, 8),
        ("max_repeat", l.max_repeat, 1, 8),
        ("max_animations", l.max_animations, 1, 64),
        ("max_text_len", l.max_text_len, 1, 24),
        ("max_value_len", l.max_value_len, 1, 16),
        ("max_secondary_len", l.max_secondary_len, 1, 16),
        ("max_wire_len", l.max_wire_len, 64, 1024),
        ("min_duration_ms", l.min_duration_ms, 100, 600000),
        ("max_duration_ms", l.max_duration_ms, 100, 600000),
        ("min_speed_pct", l.min_speed_pct, 25, 200),
        ("max_speed_pct", l.max_speed_pct, 25, 200),
        ("max_intensity", l.max_intensity, 1, 100),
        ("max_priority", l.max_priority, 1, 1000),
        ("max_cooldown_ms", l.max_cooldown_ms, 0, 600000),
        ("max_track_delay_ms", l.max_track_delay_ms, 0, 600000),
        (
            "max_track_duration_ms",
            l.max_track_duration_ms,
            100,
            600000,
        ),
        ("max_transition_ms", l.max_transition_ms, 0, 2000),
        ("max_delay_ms", l.max_delay_ms, 0, 600000),
        ("max_tracks_per_motion", l.max_tracks_per_motion, 1, 8),
    ];
    for (name, value, min, max) in checks {
        if value < min || value > max {
            return Err(format!("{ctx}.{name}: {value} out of range {min}..{max}"));
        }
    }
    if l.min_duration_ms > l.max_duration_ms {
        return Err(format!("{ctx}: min_duration_ms exceeds max_duration_ms"));
    }
    if l.min_speed_pct > l.max_speed_pct {
        return Err(format!("{ctx}: min_speed_pct exceeds max_speed_pct"));
    }
    if l.max_tracks > 8
        || l.max_effects > 4
        || l.max_text_len > 24
        || l.max_value_len > 16
        || l.max_secondary_len > 16
        || l.max_wire_len > 1024
    {
        return Err(format!("{ctx}: hard protocol limit exceeded"));
    }
    Ok(l)
}

pub fn validate_character(src: &str, rust: &RustRegistry) -> Result<Character, String> {
    let root = json::parse(src).map_err(|e| format!("character: invalid JSON: {e}"))?;
    let top = obj(&root, "character")?;
    only(
        top,
        &[
            "schema_version",
            "identity",
            "materials",
            "colors",
            "layers",
            "occlusion",
            "attachments",
            "tokens",
            "compatibility",
            "limits",
        ],
        "character",
    )?;
    if uint(
        field(top, "schema_version", "character")?,
        "character.schema_version",
    )? != 2
    {
        return Err("character.schema_version must be 2".into());
    }
    let id = obj(field(top, "identity", "character")?, "character.identity")?;
    only(
        id,
        &["id", "species", "description", "proportions"],
        "character.identity",
    )?;
    let identity_id = unique_token(field(id, "id", "identity")?, "identity.id")?;
    let species = unique_token(field(id, "species", "identity")?, "identity.species")?;
    let description = text(
        field(id, "description", "identity")?,
        "identity.description",
    )?
    .to_string();
    ascii_text(&description, 96, "identity.description", false)?;
    let props = obj(
        field(id, "proportions", "identity")?,
        "identity.proportions",
    )?;
    only(
        props,
        &["canvas_w", "canvas_h", "body", "fur"],
        "identity.proportions",
    )?;
    let cw = uint(
        field(props, "canvas_w", "identity.proportions")?,
        "proportions.canvas_w",
    )?;
    let ch = uint(
        field(props, "canvas_h", "identity.proportions")?,
        "proportions.canvas_h",
    )?;
    if cw != 48 || ch != 40 {
        return Err("identity.proportions: canvas must be 48x40".into());
    }
    let body = text(
        field(props, "body", "identity.proportions")?,
        "proportions.body",
    )?;
    if body != "fluffy" {
        return Err("identity.proportions.body must be fluffy".into());
    }
    let fur = text(
        field(props, "fur", "identity.proportions")?,
        "proportions.fur",
    )?;
    if fur != "orange" {
        return Err("identity.proportions.fur must be orange".into());
    }
    let materials = list_of_tokens(top, "materials", "character")?;
    if materials.is_empty() {
        return Err("character.materials: at least one material required".into());
    }
    let colors = list_of_tokens(top, "colors", "character")?;
    require_equal(&colors, rust.fur, "character.colors")?;

    let layer_json = arr(field(top, "layers", "character")?, "character.layers")?;
    if layer_json.len() != LAYER_ORDER.len() {
        return Err(format!(
            "character.layers: expected {} layers in canonical order",
            LAYER_ORDER.len()
        ));
    }
    let mut layers = Vec::new();
    for (i, (item, expected)) in layer_json.iter().zip(LAYER_ORDER.iter()).enumerate() {
        let ctx = format!("character.layers[{i}]");
        let o = obj(item, &ctx)?;
        only(o, &["name", "z", "slot", "tokens"], &ctx)?;
        let name = text(field(o, "name", &ctx)?, &format!("{ctx}.name"))?;
        if name != *expected {
            return Err(format!("{ctx}.name: expected '{expected}', got '{name}'"));
        }
        let z = uint(field(o, "z", &ctx)?, &format!("{ctx}.z"))?;
        if z != (i as u64 + 1) {
            return Err(format!("{ctx}.z: expected {}, got {z}", i + 1));
        }
        let slot = text(field(o, "slot", &ctx)?, &format!("{ctx}.slot"))?.to_string();
        token(&slot, &format!("{ctx}.slot"))?;
        let toks = list_of_tokens(o, "tokens", &ctx)?;
        match name {
            "tail" => require_equal(&toks, rust.tail, &format!("{ctx}.tokens"))?,
            "body" => require_superset(&toks, rust.build, &format!("{ctx}.tokens"))?,
            "arms" => require_equal(&toks, rust.arms, &format!("{ctx}.tokens"))?,
            "head" => require_equal(&toks, rust.head, &format!("{ctx}.tokens"))?,
            "face" => {
                for e in rust.expressions {
                    if !toks.iter().any(|t| t == e) {
                        return Err(format!("{ctx}.tokens: missing expression '{e}'"));
                    }
                }
            }
            "eyes" => require_equal(&toks, rust.eyes, &format!("{ctx}.tokens"))?,
            "mouth" => require_equal(&toks, rust.mouth, &format!("{ctx}.tokens"))?,
            "glasses" => require_equal(&toks, rust.glasses, &format!("{ctx}.tokens"))?,
            "hat" => require_equal(&toks, rust.hat, &format!("{ctx}.tokens"))?,
            "neck" => require_equal(&toks, rust.neck, &format!("{ctx}.tokens"))?,
            "item" => require_equal(&toks, rust.item, &format!("{ctx}.tokens"))?,
            "front_props" => require_superset(&toks, rust.props, &format!("{ctx}.tokens"))?,
            "effects" => {}
            "bubble" => {}
            _ => {}
        }
        layers.push(Layer {
            name: name.to_string(),
            z,
            slot,
            tokens: toks,
        });
    }
    let occ_json = arr(field(top, "occlusion", "character")?, "character.occlusion")?;
    if occ_json.is_empty() {
        return Err("character.occlusion: rules required".into());
    }
    let mut occlusion = Vec::new();
    for (i, v) in occ_json.iter().enumerate() {
        let ctx = format!("character.occlusion[{i}]");
        let o = obj(v, &ctx)?;
        only(o, &["above", "below"], &ctx)?;
        let above = text(field(o, "above", &ctx)?, &format!("{ctx}.above"))?.to_string();
        let below = text(field(o, "below", &ctx)?, &format!("{ctx}.below"))?.to_string();
        let ai = layers
            .iter()
            .find(|l| l.name == above)
            .ok_or_else(|| format!("{ctx}: unknown layer '{above}'"))?;
        let bi = layers
            .iter()
            .find(|l| l.name == below)
            .ok_or_else(|| format!("{ctx}: unknown layer '{below}'"))?;
        if ai.z <= bi.z {
            return Err(format!(
                "{ctx}: occlusion '{above}' must be above '{below}'"
            ));
        }
        occlusion.push((above, below));
    }
    for pair in LAYER_ORDER.windows(2) {
        if !occlusion.iter().any(|(a, b)| a == pair[1] && b == pair[0]) {
            return Err(format!(
                "character.occlusion: missing adjacent rule '{}' above '{}'",
                pair[1], pair[0]
            ));
        }
    }

    let att_json = arr(
        field(top, "attachments", "character")?,
        "character.attachments",
    )?;
    let mut attachments = Vec::new();
    for (i, v) in att_json.iter().enumerate() {
        let ctx = format!("character.attachments[{i}]");
        let o = obj(v, &ctx)?;
        only(o, &["name", "layer", "anchor", "independent"], &ctx)?;
        let name = unique_token(field(o, "name", &ctx)?, &format!("{ctx}.name"))?;
        let layer = text(field(o, "layer", &ctx)?, &format!("{ctx}.layer"))?.to_string();
        if !layers.iter().any(|l| l.name == layer) {
            return Err(format!("{ctx}.layer: unknown layer '{layer}'"));
        }
        let anchor = unique_token(field(o, "anchor", &ctx)?, &format!("{ctx}.anchor"))?;
        let independent = boolean(
            field(o, "independent", &ctx)?,
            &format!("{ctx}.independent"),
        )?;
        if !independent {
            return Err(format!("{ctx}: attachments must be independent"));
        }
        if attachments.iter().any(|a: &Attachment| a.name == name) {
            return Err(format!("{ctx}: duplicate attachment '{name}'"));
        }
        attachments.push(Attachment {
            name,
            layer,
            anchor,
            independent,
        });
    }

    let tok_obj = obj(field(top, "tokens", "character")?, "character.tokens")?;
    let mut tokens = Vec::new();
    for (k, _) in tok_obj {
        if !TOKEN_KEYS.contains(&k.as_str()) {
            return Err(format!("character.tokens: unknown key '{k}'"));
        }
    }
    for &k in TOKEN_KEYS {
        let vals = list_of_tokens(tok_obj, k, "character.tokens")?;
        if vals.is_empty() {
            return Err(format!("character.tokens.{k}: must not be empty"));
        }
        tokens.push((k.to_string(), vals));
    }
    let char_for_lookup = Character {
        id: identity_id,
        species,
        description,
        materials,
        layers,
        occlusion,
        attachments,
        tokens,
        limits: parse_limits(field(top, "limits", "character")?, "character.limits")?,
        exclusive_groups: Vec::new(),
        target_channels: Vec::new(),
        max_props: 0,
    };
    let tok = |key: &str| char_for_lookup.tokens(key).map(|v| v.to_vec());
    let target_toks = tok("targets")?;
    require_superset(&target_toks, TARGETS, "character.tokens.targets")?;
    if target_toks.len() != TARGETS.len() {
        return Err("character.tokens.targets: unknown extra target".into());
    }
    require_equal(&tok("eyes")?, rust.eyes, "character.tokens.eyes")?;
    require_equal(&tok("mouth")?, rust.mouth, "character.tokens.mouth")?;
    require_equal(&tok("hat")?, rust.hat, "character.tokens.hat")?;
    require_equal(&tok("glasses")?, rust.glasses, "character.tokens.glasses")?;
    require_equal(&tok("item")?, rust.item, "character.tokens.item")?;
    require_equal(&tok("fur_colors")?, rust.fur, "character.tokens.fur_colors")?;
    require_equal(&tok("build")?, rust.build, "character.tokens.build")?;
    require_equal(&tok("props")?, rust.props, "character.tokens.props")?;
    require_equal(&tok("clothing")?, rust.neck, "character.tokens.clothing")?;
    require_equal(
        &tok("tail_styles")?,
        rust.tail,
        "character.tokens.tail_styles",
    )?;
    require_superset(&tok("ears")?, rust.ears, "character.tokens.ears")?;
    for e in &tok("ears")? {
        if !rust.ears.contains(&e.as_str()) && e != "upright" {
            return Err(format!("character.tokens.ears: unknown token '{e}'"));
        }
    }
    let comp_json = obj(
        field(top, "compatibility", "character")?,
        "character.compatibility",
    )?;
    only(
        comp_json,
        &["exclusive_groups", "max_props", "allow_hat_with_action"],
        "character.compatibility",
    )?;
    if !boolean(
        field(
            comp_json,
            "allow_hat_with_action",
            "character.compatibility",
        )?,
        "compatibility.allow_hat_with_action",
    )? {
        return Err("character.compatibility.allow_hat_with_action must be true".into());
    }
    let max_props = uint(
        field(comp_json, "max_props", "character.compatibility")?,
        "compatibility.max_props",
    )?;
    if max_props > 4 {
        return Err("character.compatibility.max_props out of range".into());
    }
    let groups_json = arr(
        field(comp_json, "exclusive_groups", "character.compatibility")?,
        "compatibility.exclusive_groups",
    )?;
    let mut exclusive_groups = Vec::new();
    let known_slots = [
        "hat",
        "glasses",
        "neck",
        "item",
        "item_paw_left",
        "item_paw_right",
        "prop",
        "bubble",
    ];
    for (i, g) in groups_json.iter().enumerate() {
        let ctx = format!("compatibility.exclusive_groups[{i}]");
        let list = arr(g, &ctx)?;
        if list.len() < 2 {
            return Err(format!("{ctx}: group must contain at least two slots"));
        }
        let mut group = Vec::new();
        for item in list {
            let s = text(item, &ctx)?;
            if !known_slots.contains(&s) {
                return Err(format!("{ctx}: unknown slot '{s}'"));
            }
            if group.contains(&s.to_string()) {
                return Err(format!("{ctx}: duplicate slot '{s}'"));
            }
            group.push(s.to_string());
        }
        exclusive_groups.push(group);
    }
    let bubble_types = tok("bubble_types")?;
    let effects = tok("effects")?;
    if !char_for_lookup
        .tokens("tail_styles")?
        .iter()
        .any(|t| t == "classic")
    {
        return Err("character.tokens.tail_styles: missing classic".into());
    }
    let mut character = char_for_lookup;
    for l in &mut character.layers {
        match l.name.as_str() {
            "body" => {
                if !l.tokens.iter().any(|t| t == "fluffy") {
                    return Err("character.layers.body: missing fluffy token".into());
                }
            }
            "face" => {
                let expected: Vec<String> =
                    rust.expressions.iter().map(|s| s.to_string()).collect();
                require_equal(&l.tokens, rust.expressions, "character.layers.face.tokens")?;
                l.tokens = expected;
            }
            "effects" => {
                for t in &l.tokens {
                    if !effects.contains(t) {
                        return Err(format!(
                            "character.layers.effects.tokens: unknown token '{t}'"
                        ));
                    }
                }
            }
            "bubble" => {
                for t in &l.tokens {
                    if !bubble_types.contains(t) {
                        return Err(format!(
                            "character.layers.bubble.tokens: unknown token '{t}'"
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    character.exclusive_groups = exclusive_groups;
    character.max_props = max_props;
    let mut target_channels = Vec::new();
    for &(target, channels) in TARGET_CHANNELS {
        for ch in channels {
            if !CHANNELS.iter().any(|c| c.token == *ch) {
                return Err(format!("internal target_channels: unknown channel '{ch}'"));
            }
        }
        target_channels.push((
            target.to_string(),
            channels.iter().map(|s| s.to_string()).collect(),
        ));
    }
    for ch in CHANNELS {
        if !TARGET_CHANNELS
            .iter()
            .any(|(_, list)| list.contains(&ch.token))
        {
            return Err(format!(
                "internal target_channels: channel '{}' unassigned",
                ch.token
            ));
        }
    }
    character.target_channels = target_channels;
    Ok(character)
}
