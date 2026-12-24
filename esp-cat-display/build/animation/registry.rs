use super::*;

pub fn validate_registry(
    character_src: &str,
    animations_src: &str,
    rust: &RustRegistry,
) -> Result<Registry, String> {
    let character = validate_character(character_src, rust)?;
    let root = json::parse(animations_src).map_err(|e| format!("animations: invalid JSON: {e}"))?;
    let top = obj(&root, "animations")?;
    only(
        top,
        &[
            "version",
            "no_reaction",
            "limits",
            "defaults",
            "emotions",
            "actions",
            "motions",
            "aliases",
            "animations",
        ],
        "animations",
    )?;
    if uint(field(top, "version", "animations")?, "animations.version")? != 2 {
        return Err("animations.version must be 2".into());
    }
    if !boolean(
        field(top, "no_reaction", "animations")?,
        "animations.no_reaction",
    )? {
        return Err("animations.no_reaction must be true".into());
    }
    let limits = parse_limits(field(top, "limits", "animations")?, "animations.limits")?;
    let cl = &character.limits;
    let same = [
        ("max_tracks", limits.max_tracks, cl.max_tracks),
        ("max_effects", limits.max_effects, cl.max_effects),
        ("max_steps", limits.max_steps, cl.max_steps),
        ("max_depth", limits.max_depth, cl.max_depth),
        ("max_repeat", limits.max_repeat, cl.max_repeat),
        ("max_animations", limits.max_animations, cl.max_animations),
        ("max_text_len", limits.max_text_len, cl.max_text_len),
        ("max_value_len", limits.max_value_len, cl.max_value_len),
        (
            "max_secondary_len",
            limits.max_secondary_len,
            cl.max_secondary_len,
        ),
        ("max_wire_len", limits.max_wire_len, cl.max_wire_len),
        (
            "min_duration_ms",
            limits.min_duration_ms,
            cl.min_duration_ms,
        ),
        (
            "max_duration_ms",
            limits.max_duration_ms,
            cl.max_duration_ms,
        ),
        ("min_speed_pct", limits.min_speed_pct, cl.min_speed_pct),
        ("max_speed_pct", limits.max_speed_pct, cl.max_speed_pct),
        ("max_intensity", limits.max_intensity, cl.max_intensity),
        ("max_priority", limits.max_priority, cl.max_priority),
        (
            "max_cooldown_ms",
            limits.max_cooldown_ms,
            cl.max_cooldown_ms,
        ),
        (
            "max_track_delay_ms",
            limits.max_track_delay_ms,
            cl.max_track_delay_ms,
        ),
        (
            "max_track_duration_ms",
            limits.max_track_duration_ms,
            cl.max_track_duration_ms,
        ),
        (
            "max_transition_ms",
            limits.max_transition_ms,
            cl.max_transition_ms,
        ),
        ("max_delay_ms", limits.max_delay_ms, cl.max_delay_ms),
        (
            "max_tracks_per_motion",
            limits.max_tracks_per_motion,
            cl.max_tracks_per_motion,
        ),
    ];
    for (name, a, b) in same {
        if a != b {
            return Err(format!(
                "animations.limits.{name}: must match character.limits ({a} != {b})"
            ));
        }
    }

    let emotions = list_of_tokens(top, "emotions", "animations")?;
    let actions = list_of_tokens(top, "actions", "animations")?;
    for &e in rust.emotions {
        if !emotions.iter().any(|x| x == e) {
            return Err(format!("animations.emotions: missing Rust emotion '{e}'"));
        }
    }
    for &a in rust.actions {
        if !actions.iter().any(|x| x == a) {
            return Err(format!("animations.actions: missing Rust action '{a}'"));
        }
    }
    let defaults_obj = obj(field(top, "defaults", "animations")?, "animations.defaults")?;
    only(
        defaults_obj,
        &[
            "emotion",
            "action",
            "intensity",
            "duration_ms",
            "speed_pct",
            "look",
            "face",
            "transition",
            "priority",
            "cooldown_ms",
        ],
        "animations.defaults",
    )?;
    let default_emotion_s = text(
        field(defaults_obj, "emotion", "defaults")?,
        "defaults.emotion",
    )?;
    let default_emotion = token_index(&emotions, default_emotion_s, "defaults.emotion")?;
    let default_action_s = text(
        field(defaults_obj, "action", "defaults")?,
        "defaults.action",
    )?;
    let default_action = token_index(&actions, default_action_s, "defaults.action")?;
    let default_intensity = uint(
        field(defaults_obj, "intensity", "defaults")?,
        "defaults.intensity",
    )?;
    if default_intensity > limits.max_intensity {
        return Err("defaults.intensity out of range".into());
    }
    let default_duration = uint(
        field(defaults_obj, "duration_ms", "defaults")?,
        "defaults.duration_ms",
    )?;
    let default_duration = duration::validate_duration(default_duration)
        .map_err(|e| format!("defaults.duration_ms: {e}"))?;
    if (default_duration as u64) < limits.min_duration_ms
        || (default_duration as u64) > limits.max_duration_ms
    {
        return Err("defaults.duration_ms outside configured limits".into());
    }
    let default_speed = uint(
        field(defaults_obj, "speed_pct", "defaults")?,
        "defaults.speed_pct",
    )?;
    if default_speed < limits.min_speed_pct || default_speed > limits.max_speed_pct {
        return Err("defaults.speed_pct out of range".into());
    }
    let default_look = parse_look_obj(
        field(defaults_obj, "look", "defaults")?,
        &character,
        "defaults.look",
    )?;
    let default_face = parse_face_obj(
        field(defaults_obj, "face", "defaults")?,
        &character,
        "defaults.face",
    )?;
    let trans = obj(
        field(defaults_obj, "transition", "defaults")?,
        "defaults.transition",
    )?;
    only(
        trans,
        &["enter", "exit", "restore_previous"],
        "defaults.transition",
    )?;
    let t_enter = token_index(
        character.tokens("transitions")?,
        text(
            field(trans, "enter", "defaults.transition")?,
            "transition.enter",
        )?,
        "transition.enter",
    )?;
    let t_exit = token_index(
        character.tokens("transitions")?,
        text(
            field(trans, "exit", "defaults.transition")?,
            "transition.exit",
        )?,
        "transition.exit",
    )?;
    let t_restore = boolean(
        field(trans, "restore_previous", "defaults.transition")?,
        "transition.restore_previous",
    )?;
    let default_priority = uint(
        field(defaults_obj, "priority", "defaults")?,
        "defaults.priority",
    )?;
    if default_priority > limits.max_priority {
        return Err("defaults.priority out of range".into());
    }
    let default_cooldown = uint(
        field(defaults_obj, "cooldown_ms", "defaults")?,
        "defaults.cooldown_ms",
    )?;
    if default_cooldown > limits.max_cooldown_ms {
        return Err("defaults.cooldown_ms out of range".into());
    }
    let defaults = Defaults {
        emotion: default_emotion,
        action: default_action,
        intensity: default_intensity as u8,
        duration_ms: default_duration,
        speed_pct: default_speed as u16,
        look: default_look,
        face: default_face,
        transition_enter: t_enter,
        transition_exit: t_exit,
        restore_previous: t_restore,
        priority: default_priority as u16,
        cooldown_ms: default_cooldown as u32,
    };

    let motions_json = arr(field(top, "motions", "animations")?, "animations.motions")?;
    if motions_json.is_empty() {
        return Err("animations.motions: at least one motion required".into());
    }
    let mut motions = Vec::new();
    for (i, mv) in motions_json.iter().enumerate() {
        let ctx = format!("animations.motions[{i}]");
        let o = obj(mv, &ctx)?;
        only(
            o,
            &[
                "target",
                "motion",
                "default_duration_ms",
                "tracks",
                "parallel",
                "sequence",
            ],
            &ctx,
        )?;
        let target_s = text(field(o, "target", &ctx)?, &format!("{ctx}.target"))?;
        let target = token_index(
            character.tokens("targets")?,
            target_s,
            &format!("{ctx}.target"),
        )?;
        let motion_s = text(field(o, "motion", &ctx)?, &format!("{ctx}.motion"))?;
        token(motion_s, &format!("{ctx}.motion"))?;
        let motion = token_index(
            character.tokens("motions")?,
            motion_s,
            &format!("{ctx}.motion"),
        )?;
        if motions
            .iter()
            .any(|m: &Motion| m.target == target && m.motion == motion)
        {
            return Err(format!(
                "{ctx}: duplicate target/motion pair '{target_s}:{motion_s}'"
            ));
        }
        let dd = uint(
            field(o, "default_duration_ms", &ctx)?,
            &format!("{ctx}.default_duration_ms"),
        )?;
        duration::validate_duration(dd).map_err(|e| format!("{ctx}.default_duration_ms: {e}"))?;
        if (dd as u64) < limits.min_duration_ms || (dd as u64) > limits.max_duration_ms {
            return Err(format!(
                "{ctx}.default_duration_ms out of configured limits"
            ));
        }
        let allowed: Vec<String> = character
            .target_channels
            .iter()
            .find(|(t, _)| t == target_s)
            .map(|(_, c)| c.clone())
            .ok_or_else(|| format!("{ctx}: target '{target_s}' has no channel mapping"))?;
        let (root, _stats) = parse_root_tracks(
            o,
            &character,
            &limits,
            &ctx,
            Some(&allowed),
            limits.max_tracks_per_motion,
        )?;
        check_channels_under_target(&root, &allowed, &ctx)?;
        motions.push(Motion {
            target,
            motion,
            default_duration_ms: dd as u32,
            root,
        });
    }
    if motions.len() > 64 {
        return Err("animations.motions: too many motions".into());
    }

    let anim_obj = obj(
        field(top, "animations", "animations")?,
        "animations.animations",
    )?;
    if anim_obj.is_empty() {
        return Err("animations.animations: must not be empty".into());
    }
    if anim_obj.len() as u64 > limits.max_animations {
        return Err(format!(
            "animations.animations: exceeds max_animations {}",
            limits.max_animations
        ));
    }
    let mut animations = Vec::new();
    for (name, av) in anim_obj {
        let ctx = format!("animations.{name}");
        token(name, &ctx)?;
        if name == "no_reaction" {
            return Err(format!("{ctx}: reserved animation name"));
        }
        let o = obj(av, &ctx)?;
        only(
            o,
            &[
                "clip",
                "emotion",
                "action",
                "default_duration_ms",
                "priority",
                "cooldown_ms",
                "expression",
                "look",
                "face",
                "props",
                "effects",
                "bubble",
                "transition_ms",
                "restore",
                "start_ms",
                "end_ms",
                "loop",
                "tracks",
                "parallel",
                "sequence",
            ],
            &ctx,
        )?;
        let clip_s = text(field(o, "clip", &ctx)?, &format!("{ctx}.clip"))?;
        token(clip_s, &format!("{ctx}.clip"))?;
        if !rust.clips.contains(&clip_s) {
            return Err(format!("{ctx}.clip: unknown clip '{clip_s}'"));
        }
        let clip_variant = camel(clip_s);
        let emotion_s = text(field(o, "emotion", &ctx)?, &format!("{ctx}.emotion"))?;
        let emotion = token_index(&emotions, emotion_s, &format!("{ctx}.emotion"))?;
        let action_s = text(field(o, "action", &ctx)?, &format!("{ctx}.action"))?;
        let action = token_index(&actions, action_s, &format!("{ctx}.action"))?;
        let dd = uint(
            field(o, "default_duration_ms", &ctx)?,
            &format!("{ctx}.default_duration_ms"),
        )?;
        duration::validate_duration(dd).map_err(|e| format!("{ctx}.default_duration_ms: {e}"))?;
        if (dd as u64) < limits.min_duration_ms || (dd as u64) > limits.max_duration_ms {
            return Err(format!(
                "{ctx}.default_duration_ms out of configured limits"
            ));
        }
        let priority = uint(field(o, "priority", &ctx)?, &format!("{ctx}.priority"))?;
        if priority > limits.max_priority {
            return Err(format!("{ctx}.priority out of range"));
        }
        let cooldown = uint(
            field(o, "cooldown_ms", &ctx)?,
            &format!("{ctx}.cooldown_ms"),
        )?;
        if cooldown > limits.max_cooldown_ms {
            return Err(format!("{ctx}.cooldown_ms out of range"));
        }
        let expr_s = text(field(o, "expression", &ctx)?, &format!("{ctx}.expression"))?;
        if !rust.expressions.contains(&expr_s) {
            return Err(format!("{ctx}.expression: unknown expression '{expr_s}'"));
        }
        let expression = rust.expressions.iter().position(|e| *e == expr_s).unwrap() as u8;
        let look = parse_look_obj(field(o, "look", &ctx)?, &character, &format!("{ctx}.look"))?;
        let face = parse_face_obj(field(o, "face", &ctx)?, &character, &format!("{ctx}.face"))?;
        let props_list = match opt(o, "props") {
            Some(v) => {
                let a = arr(v, &format!("{ctx}.props"))?;
                if a.len() as u64 > character.max_props {
                    return Err(format!(
                        "{ctx}.props: exceeds max_props {}",
                        character.max_props
                    ));
                }
                let mut props = Vec::new();
                for (i, p) in a.iter().enumerate() {
                    let s = text(p, &format!("{ctx}.props[{i}]"))?;
                    let id =
                        token_index(character.tokens("props")?, s, &format!("{ctx}.props[{i}]"))?;
                    if props.contains(&id) {
                        return Err(format!("{ctx}.props: duplicate prop '{s}'"));
                    }
                    if s != "none" {
                        props.push(id);
                    }
                }
                props
            }
            None => Vec::new(),
        };
        let effects = match opt(o, "effects") {
            Some(v) => parse_effects_arr(v, &character, &limits, &format!("{ctx}.effects"))?,
            None => Vec::new(),
        };
        let bubble = match opt(o, "bubble") {
            Some(v) => parse_bubble_obj(v, &character, &limits, &format!("{ctx}.bubble"))?,
            None => Bubble {
                kind: token_index(
                    character.tokens("bubble_types")?,
                    "none",
                    &format!("{ctx}.bubble.type"),
                )?,
                style: 0,
                icon: token_index(
                    character.tokens("bubble_icons")?,
                    "none",
                    &format!("{ctx}.bubble.icon"),
                )?,
                text: String::new(),
                value: String::new(),
                secondary: String::new(),
            },
        };
        let transition_ms = match opt(o, "transition_ms") {
            Some(v) => {
                let n = uint(v, &format!("{ctx}.transition_ms"))?;
                if n > limits.max_transition_ms {
                    return Err(format!("{ctx}.transition_ms out of range"));
                }
                n as u16
            }
            None => 0,
        };
        let restore = boolean(field(o, "restore", &ctx)?, &format!("{ctx}.restore"))?;
        let start_ms = match opt(o, "start_ms") {
            Some(v) => {
                let n = uint(v, &format!("{ctx}.start_ms"))?;
                if n > limits.max_delay_ms {
                    return Err(format!("{ctx}.start_ms out of range"));
                }
                n as u16
            }
            None => 0,
        };
        let end_ms = match opt(o, "end_ms") {
            Some(v) => {
                let n = uint(v, &format!("{ctx}.end_ms"))?;
                if n > limits.max_delay_ms {
                    return Err(format!("{ctx}.end_ms out of range"));
                }
                n as u16
            }
            None => 0,
        };
        let loop_anim = match opt(o, "loop") {
            Some(v) => boolean(v, &format!("{ctx}.loop"))?,
            None => false,
        };
        let (root, _stats) =
            parse_root_tracks(o, &character, &limits, &ctx, None, limits.max_tracks)?;
        animations.push(Animation {
            name: name.clone(),
            clip: clip_s.to_string(),
            clip_variant,
            emotion,
            action,
            default_duration_ms: dd as u32,
            priority: priority as u16,
            cooldown_ms: cooldown as u32,
            expression,
            look,
            face,
            props: props_list,
            effects,
            bubble,
            transition_ms,
            restore,
            start_ms,
            end_ms,
            loop_anim,
            root,
        });
    }

    let aliases_obj = match opt(top, "aliases") {
        Some(v) => obj(v, "animations.aliases")?,
        None => &[],
    };
    let mut aliases = Vec::new();
    for (alias, target) in aliases_obj {
        let ctx = format!("animations.aliases.{alias}");
        token(alias, &ctx)?;
        if alias == "no_reaction" {
            return Err(format!("{ctx}: reserved alias"));
        }
        if animations.iter().any(|a| a.name == *alias) {
            return Err(format!("{ctx}: alias collides with animation name"));
        }
        let target_s = text(target, &ctx)?;
        let idx = animations
            .iter()
            .position(|a| a.name == target_s)
            .ok_or_else(|| format!("{ctx}: unknown animation '{target_s}'"))?;
        aliases.push((alias.clone(), idx as u8));
    }
    if animations.len() + aliases.len() > limits.max_animations as usize {
        return Err(format!(
            "animations: animation+alias count exceeds max_animations {}",
            limits.max_animations
        ));
    }
    let tokens = character.tokens.clone();
    Ok(Registry {
        character,
        limits,
        tokens,
        defaults,
        emotions,
        actions,
        aliases,
        motions,
        animations,
    })
}
