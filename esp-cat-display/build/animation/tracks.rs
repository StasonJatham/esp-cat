use super::*;

pub(super) fn token_index(list: &[String], token: &str, ctx: &str) -> Result<u8, String> {
    list.iter()
        .position(|t| t == token)
        .map(|i| i as u8)
        .ok_or_else(|| format!("{ctx}: unknown token '{token}'"))
}

pub(super) fn parse_look_obj(v: &Json, character: &Character, ctx: &str) -> Result<Look, String> {
    let o = obj(v, ctx)?;
    only(
        o,
        &[
            "hat",
            "glasses",
            "mouth_item",
            "item",
            "fur",
            "build",
            "tail",
        ],
        ctx,
    )?;
    let mouth_ctx = format!("{ctx}.mouth_item");
    let mouth_val = match (opt(o, "mouth_item"), opt(o, "item")) {
        (Some(_), Some(_)) => return Err(format!("{ctx}: duplicate item field")),
        (Some(v), None) | (None, Some(v)) => text(v, &mouth_ctx)?,
        (None, None) => return Err(format!("{ctx}: missing 'mouth_item'")),
    };
    Ok(Look {
        hat: token_index(
            character.tokens("hat")?,
            text(field(o, "hat", ctx)?, &format!("{ctx}.hat"))?,
            &format!("{ctx}.hat"),
        )?,
        glasses: token_index(
            character.tokens("glasses")?,
            text(field(o, "glasses", ctx)?, &format!("{ctx}.glasses"))?,
            &format!("{ctx}.glasses"),
        )?,
        mouth_item: token_index(character.tokens("item")?, mouth_val, &mouth_ctx)?,
        fur: token_index(
            character.tokens("fur_colors")?,
            text(field(o, "fur", ctx)?, &format!("{ctx}.fur"))?,
            &format!("{ctx}.fur"),
        )?,
        build: token_index(
            character.tokens("build")?,
            text(field(o, "build", ctx)?, &format!("{ctx}.build"))?,
            &format!("{ctx}.build"),
        )?,
        tail: token_index(
            character.tokens("tail_styles")?,
            text(field(o, "tail", ctx)?, &format!("{ctx}.tail"))?,
            &format!("{ctx}.tail"),
        )?,
    })
}

pub(super) fn parse_face_obj(v: &Json, character: &Character, ctx: &str) -> Result<Face, String> {
    let o = obj(v, ctx)?;
    only(o, &["eyes", "mouth", "ears", "gaze", "brows"], ctx)?;
    Ok(Face {
        eyes: token_index(
            character.tokens("eyes")?,
            text(field(o, "eyes", ctx)?, &format!("{ctx}.eyes"))?,
            &format!("{ctx}.eyes"),
        )?,
        mouth: token_index(
            character.tokens("mouth")?,
            text(field(o, "mouth", ctx)?, &format!("{ctx}.mouth"))?,
            &format!("{ctx}.mouth"),
        )?,
        ears: token_index(
            character.tokens("ears")?,
            text(field(o, "ears", ctx)?, &format!("{ctx}.ears"))?,
            &format!("{ctx}.ears"),
        )?,
        gaze: token_index(
            character.tokens("gaze")?,
            text(field(o, "gaze", ctx)?, &format!("{ctx}.gaze"))?,
            &format!("{ctx}.gaze"),
        )?,
        brows: token_index(
            character.tokens("brows")?,
            text(field(o, "brows", ctx)?, &format!("{ctx}.brows"))?,
            &format!("{ctx}.brows"),
        )?,
    })
}

pub(super) fn parse_bubble_obj(
    v: &Json,
    character: &Character,
    limits: &Limits,
    ctx: &str,
) -> Result<Bubble, String> {
    let o = obj(v, ctx)?;
    only(
        o,
        &["type", "style", "icon", "text", "value", "secondary"],
        ctx,
    )?;
    let kind_s = text(field(o, "type", ctx)?, &format!("{ctx}.type"))?;
    let kind = token_index(
        character.tokens("bubble_types")?,
        kind_s,
        &format!("{ctx}.type"),
    )?;
    if kind_s == "none" {
        return Ok(Bubble {
            kind,
            style: 0,
            icon: 0,
            text: String::new(),
            value: String::new(),
            secondary: String::new(),
        });
    }
    let style = token_index(
        character.tokens("bubble_styles")?,
        text(field(o, "style", ctx)?, &format!("{ctx}.style"))?,
        &format!("{ctx}.style"),
    )?;
    let icon = match opt(o, "icon") {
        Some(v) => token_index(
            character.tokens("bubble_icons")?,
            text(v, &format!("{ctx}.icon"))?,
            &format!("{ctx}.icon"),
        )?,
        None => token_index(
            character.tokens("bubble_icons")?,
            "none",
            &format!("{ctx}.icon"),
        )?,
    };
    let text_s = match opt(o, "text") {
        Some(v) => text(v, &format!("{ctx}.text"))?.to_string(),
        None => String::new(),
    };
    ascii_text(
        &text_s,
        limits.max_text_len as usize,
        &format!("{ctx}.text"),
        true,
    )?;
    if (kind_s == "thought" || kind_s == "speech") && text_s.is_empty() {
        return Err(format!("{ctx}.text: required for {kind_s} bubbles"));
    }
    let value = match opt(o, "value") {
        Some(v) => text(v, &format!("{ctx}.value"))?.to_string(),
        None => String::new(),
    };
    ascii_text(
        &value,
        limits.max_value_len as usize,
        &format!("{ctx}.value"),
        true,
    )?;
    let secondary = match opt(o, "secondary") {
        Some(v) => text(v, &format!("{ctx}.secondary"))?.to_string(),
        None => String::new(),
    };
    ascii_text(
        &secondary,
        limits.max_secondary_len as usize,
        &format!("{ctx}.secondary"),
        true,
    )?;
    Ok(Bubble {
        kind,
        style,
        icon,
        text: text_s,
        value,
        secondary,
    })
}

pub(super) fn parse_effects_arr(
    v: &Json,
    character: &Character,
    limits: &Limits,
    ctx: &str,
) -> Result<Vec<Effect>, String> {
    let list = arr(v, ctx)?;
    if list.len() as u64 > limits.max_effects {
        return Err(format!("{ctx}: exceeds max_effects {}", limits.max_effects));
    }
    let mut out = Vec::new();
    for (i, item) in list.iter().enumerate() {
        let ictx = format!("{ctx}[{i}]");
        let o = obj(item, &ictx)?;
        only(o, &["type", "intensity", "duration_ms"], &ictx)?;
        let kind = token_index(
            character.tokens("effects")?,
            text(field(o, "type", &ictx)?, &format!("{ictx}.type"))?,
            &format!("{ictx}.type"),
        )?;
        let intensity = match opt(o, "intensity") {
            Some(v) => {
                let n = uint(v, &format!("{ictx}.intensity"))?;
                if n > limits.max_intensity {
                    return Err(format!("{ictx}.intensity: {n} out of range"));
                }
                n as u8
            }
            None => 50,
        };
        let duration_ms = match opt(o, "duration_ms") {
            Some(v) => {
                let n = uint(v, &format!("{ictx}.duration_ms"))?;
                if n < limits.min_duration_ms || n > limits.max_duration_ms {
                    return Err(format!("{ictx}.duration_ms: {n} out of range"));
                }
                n as u32
            }
            None => 1000,
        };
        if out.iter().any(|e: &Effect| e.kind == kind) {
            return Err(format!("{ictx}: duplicate effect"));
        }
        out.push(Effect {
            kind,
            intensity,
            duration_ms,
        });
    }
    Ok(out)
}

pub(super) struct NodeStats {
    leaves: u64,
    total: u64,
    max_depth: u64,
}

fn parse_leaf_or_group(
    v: &Json,
    character: &Character,
    limits: &Limits,
    ctx: &str,
    depth: u64,
    stats: &mut NodeStats,
    allowed_channels: Option<&[String]>,
) -> Result<Node, String> {
    if depth > limits.max_depth {
        return Err(format!(
            "{ctx}: depth exceeds max_depth {}",
            limits.max_depth
        ));
    }
    if depth > stats.max_depth {
        stats.max_depth = depth;
    }
    stats.total += 1;
    if stats.total > limits.max_steps {
        return Err(format!("{ctx}: exceeds max_steps {}", limits.max_steps));
    }
    let o = obj(v, ctx)?;
    let group_keys: Vec<&str> = ["parallel", "tracks", "sequence"]
        .into_iter()
        .filter(|k| opt(o, k).is_some())
        .collect();
    if group_keys.len() > 1 {
        return Err(format!("{ctx}: multiple parallel/sequence groups"));
    }
    if let Some(&group_key) = group_keys.first() {
        only(
            o,
            &[group_key, "delay_ms", "repeat", "speed_pct", "intensity"],
            ctx,
        )?;
        let children_v = arr(field(o, group_key, ctx)?, &format!("{ctx}.{group_key}"))?;
        if children_v.is_empty() {
            return Err(format!("{ctx}.{group_key}: must not be empty"));
        }
        let delay_ms = match opt(o, "delay_ms") {
            Some(v) => {
                let n = uint(v, &format!("{ctx}.delay_ms"))?;
                if n > limits.max_track_delay_ms || n > limits.max_delay_ms {
                    return Err(format!("{ctx}.delay_ms: {n} out of range"));
                }
                n
            }
            None => 0,
        };
        let repeat = match opt(o, "repeat") {
            Some(v) => {
                let n = uint(v, &format!("{ctx}.repeat"))?;
                if n == 0 || n > limits.max_repeat {
                    return Err(format!(
                        "{ctx}.repeat: {n} out of range 1..{}",
                        limits.max_repeat
                    ));
                }
                n
            }
            None => 1,
        };
        let speed_pct = match opt(o, "speed_pct") {
            Some(v) => {
                let n = uint(v, &format!("{ctx}.speed_pct"))?;
                if n < limits.min_speed_pct || n > limits.max_speed_pct {
                    return Err(format!("{ctx}.speed_pct: {n} out of range"));
                }
                n
            }
            None => 100,
        };
        let intensity = match opt(o, "intensity") {
            Some(v) => boolean(v, &format!("{ctx}.intensity"))?,
            None => false,
        };
        let mut children = Vec::new();
        for (i, child) in children_v.iter().enumerate() {
            children.push(parse_leaf_or_group(
                child,
                character,
                limits,
                &format!("{ctx}.{group_key}[{i}]"),
                depth + 1,
                stats,
                allowed_channels,
            )?);
        }
        if group_key == "sequence" {
            return Ok(Node::Sequence {
                children,
                delay_ms,
                repeat,
                speed_pct,
                intensity,
            });
        }
        let mut seen_leaf_channels = Vec::new();
        for child in &children {
            if let Node::Leaf { channel, .. } = child {
                if seen_leaf_channels.contains(channel) {
                    return Err(format!(
                        "{ctx}: conflicting parallel channel '{}'",
                        CHANNELS[*channel as usize].token
                    ));
                }
                seen_leaf_channels.push(*channel);
            }
        }
        return Ok(Node::Parallel {
            children,
            delay_ms,
            repeat,
            speed_pct,
            intensity,
        });
    }
    only(
        o,
        &[
            "channel",
            "value",
            "to",
            "delay_ms",
            "duration_ms",
            "repeat",
            "speed_pct",
            "intensity",
            "transition_ms",
        ],
        ctx,
    )?;
    stats.leaves += 1;
    if stats.leaves > limits.max_tracks {
        return Err(format!("{ctx}: exceeds max_tracks {}", limits.max_tracks));
    }
    let channel_token = text(field(o, "channel", ctx)?, &format!("{ctx}.channel"))?;
    let def = CHANNELS
        .iter()
        .find(|c| c.token == channel_token)
        .ok_or_else(|| format!("{ctx}.channel: unknown channel '{channel_token}'"))?;
    let channel = def.index().unwrap() as u8;
    if let Some(allowed) = allowed_channels
        && !allowed.iter().any(|c| c == channel_token)
    {
        return Err(format!(
            "{ctx}.channel: '{channel_token}' not allowed for target"
        ));
    }
    let parse_val = |v: &Json, vctx: &str| -> Result<i16, String> {
        if let Some(list_key) = def.token_list {
            let list = character.tokens(list_key)?;
            let s = text(v, vctx)?;
            Ok(token_index(list, s, vctx)? as i16)
        } else {
            let value = sint(v, vctx)?;
            if value < def.min as i64 || value > def.max as i64 {
                return Err(format!(
                    "{vctx}: value {value} out of range {}..{}",
                    def.min, def.max
                ));
            }
            Ok(value as i16)
        }
    };
    let value = parse_val(field(o, "value", ctx)?, &format!("{ctx}.value"))?;
    let to = match opt(o, "to") {
        Some(v) => {
            if def.token_list.is_some() {
                return Err(format!(
                    "{ctx}.to: interpolation requires a numeric channel"
                ));
            }
            Some(parse_val(v, &format!("{ctx}.to"))?)
        }
        None => None,
    };
    let delay_ms = match opt(o, "delay_ms") {
        Some(v) => {
            let n = uint(v, &format!("{ctx}.delay_ms"))?;
            if n > limits.max_track_delay_ms || n > limits.max_delay_ms {
                return Err(format!("{ctx}.delay_ms: {n} out of range"));
            }
            n
        }
        None => 0,
    };
    let duration_ms = uint(field(o, "duration_ms", ctx)?, &format!("{ctx}.duration_ms"))?;
    if duration_ms < limits.min_duration_ms || duration_ms > limits.max_track_duration_ms {
        return Err(format!(
            "{ctx}.duration_ms: {duration_ms} out of range {}..{}",
            limits.min_duration_ms, limits.max_track_duration_ms
        ));
    }
    let repeat = match opt(o, "repeat") {
        Some(v) => {
            let n = uint(v, &format!("{ctx}.repeat"))?;
            if n == 0 || n > limits.max_repeat {
                return Err(format!(
                    "{ctx}.repeat: {n} out of range 1..{}",
                    limits.max_repeat
                ));
            }
            n
        }
        None => 1,
    };
    let speed_pct = match opt(o, "speed_pct") {
        Some(v) => {
            let n = uint(v, &format!("{ctx}.speed_pct"))?;
            if n < limits.min_speed_pct || n > limits.max_speed_pct {
                return Err(format!("{ctx}.speed_pct: {n} out of range"));
            }
            n
        }
        None => 100,
    };
    let intensity = match opt(o, "intensity") {
        Some(v) => boolean(v, &format!("{ctx}.intensity"))?,
        None => false,
    };
    let transition_ms = match opt(o, "transition_ms") {
        Some(v) => {
            let n = uint(v, &format!("{ctx}.transition_ms"))?;
            if n > limits.max_transition_ms {
                return Err(format!("{ctx}.transition_ms: {n} out of range"));
            }
            n
        }
        None => 0,
    };
    Ok(Node::Leaf {
        channel,
        value,
        to,
        delay_ms,
        duration_ms,
        repeat,
        speed_pct,
        intensity,
        transition_ms,
    })
}

pub(super) fn parse_root_tracks(
    o: &[(String, Json)],
    character: &Character,
    limits: &Limits,
    ctx: &str,
    allowed_channels: Option<&[String]>,
    max_leaves: u64,
) -> Result<(Node, NodeStats), String> {
    let keys: Vec<&str> = ["tracks", "parallel", "sequence"]
        .into_iter()
        .filter(|k| opt(o, k).is_some())
        .collect();
    if keys.len() != 1 {
        return Err(format!(
            "{ctx}: expected exactly one of tracks/parallel/sequence"
        ));
    }
    let key = keys[0];
    let list = arr(field(o, key, ctx)?, &format!("{ctx}.{key}"))?;
    if list.is_empty() {
        return Err(format!("{ctx}.{key}: must not be empty"));
    }
    let mut stats = NodeStats {
        leaves: 0,
        total: 1,
        max_depth: 1,
    };
    let mut children = Vec::new();
    for (i, item) in list.iter().enumerate() {
        children.push(parse_leaf_or_group(
            item,
            character,
            limits,
            &format!("{ctx}.{key}[{i}]"),
            1,
            &mut stats,
            allowed_channels,
        )?);
    }
    if stats.leaves > max_leaves {
        return Err(format!("{ctx}: exceeds max tracks {max_leaves}"));
    }
    let node = if key == "sequence" {
        Node::Sequence {
            children,
            delay_ms: 0,
            repeat: 1,
            speed_pct: 100,
            intensity: false,
        }
    } else {
        let mut seen = Vec::new();
        for child in &children {
            if let Node::Leaf { channel, .. } = child {
                if seen.contains(channel) {
                    return Err(format!(
                        "{ctx}: conflicting parallel channel '{}'",
                        CHANNELS[*channel as usize].token
                    ));
                }
                seen.push(*channel);
            }
        }
        Node::Parallel {
            children,
            delay_ms: 0,
            repeat: 1,
            speed_pct: 100,
            intensity: false,
        }
    };
    Ok((node, stats))
}

pub(super) fn check_channels_under_target(
    node: &Node,
    allowed: &[String],
    ctx: &str,
) -> Result<(), String> {
    match node {
        Node::Leaf { channel, .. } => {
            let tok = CHANNELS[*channel as usize].token;
            if !allowed.iter().any(|c| c == tok) {
                return Err(format!("{ctx}: channel '{tok}' incompatible with target"));
            }
        }
        Node::Parallel { children, .. } | Node::Sequence { children, .. } => {
            for child in children {
                check_channels_under_target(child, allowed, ctx)?;
            }
        }
    }
    Ok(())
}

pub(super) fn camel(s: &str) -> String {
    let mut out = String::new();
    for part in s.split(['_', '-']) {
        let mut chars = part.chars();
        if let Some(c) = chars.next() {
            out.extend(c.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

pub(super) fn snake_id(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
