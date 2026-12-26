use super::*;

const TOKEN_CONSTS: &[(&str, &str)] = &[
    ("targets", "V2_TARGET_TOKENS"),
    ("motions", "V2_MOTION_TOKENS"),
    ("body_poses", "V2_BODY_POSE_TOKENS"),
    ("paws", "V2_PAW_TOKENS"),
    ("hind_legs", "V2_HIND_TOKENS"),
    ("tails", "V2_TAIL_POS_TOKENS"),
    ("tail_motions", "V2_TAIL_MOTION_TOKENS"),
    ("tail_styles", "V2_TAIL_STYLE_TOKENS"),
    ("fur_colors", "V2_FUR_TOKENS"),
    ("fur_markings", "V2_FUR_MARKING_TOKENS"),
    ("gaze", "V2_FACE_GAZE_TOKENS"),
    ("brows", "V2_FACE_BROWS_TOKENS"),
    ("whiskers", "V2_WHISKER_TOKENS"),
    ("eyes", "V2_FACE_EYES_TOKENS"),
    ("mouth", "V2_FACE_MOUTH_TOKENS"),
    ("ears", "V2_FACE_EARS_TOKENS"),
    ("ear_motions", "V2_EAR_MOTION_TOKENS"),
    ("hat", "V2_HAT_TOKENS"),
    ("glasses", "V2_GLASSES_TOKENS"),
    ("clothing", "V2_NECK_TOKENS"),
    ("item", "V2_ITEM_TOKENS"),
    ("held_items", "V2_HELD_ITEM_TOKENS"),
    ("props", "V2_PROP_TOKENS"),
    ("effects", "V2_EFFECT_TOKENS"),
    ("bubble_types", "V2_BUBBLE_TYPE_TOKENS"),
    ("bubble_styles", "V2_BUBBLE_STYLE_TOKENS"),
    ("bubble_icons", "V2_BUBBLE_ICON_TOKENS"),
    ("transitions", "V2_TRANSITION_TOKENS"),
    ("build", "V2_BUILD_TOKENS"),
];

struct FlatNode {
    kind: u8,
    channel: u8,
    value: i16,
    to: i16,
    has_to: bool,
    delay_ms: u32,
    duration_ms: u32,
    repeat: u8,
    speed_pct: u16,
    intensity: bool,
    transition_ms: u16,
    first: u16,
    count: u8,
}

fn flatten(node: &Node, out: &mut Vec<FlatNode>) -> u16 {
    let idx = out.len() as u16;
    out.push(FlatNode {
        kind: 0,
        channel: 0,
        value: 0,
        to: 0,
        has_to: false,
        delay_ms: 0,
        duration_ms: 0,
        repeat: 1,
        speed_pct: 100,
        intensity: false,
        transition_ms: 0,
        first: 0,
        count: 0,
    });
    match node {
        Node::Leaf {
            channel,
            value,
            to,
            delay_ms,
            duration_ms,
            repeat,
            speed_pct,
            intensity,
            transition_ms,
        } => {
            out[idx as usize] = FlatNode {
                kind: 0,
                channel: *channel,
                value: *value,
                to: to.unwrap_or(0),
                has_to: to.is_some(),
                delay_ms: *delay_ms as u32,
                duration_ms: *duration_ms as u32,
                repeat: *repeat as u8,
                speed_pct: *speed_pct as u16,
                intensity: *intensity,
                transition_ms: *transition_ms as u16,
                first: 0,
                count: 0,
            };
        }
        Node::Parallel {
            children,
            delay_ms,
            repeat,
            speed_pct,
            intensity,
        } => {
            let first = out.len() as u16;
            for c in children {
                flatten(c, out);
            }
            out[idx as usize] = FlatNode {
                kind: 1,
                channel: 0,
                value: 0,
                to: 0,
                has_to: false,
                delay_ms: *delay_ms as u32,
                duration_ms: 0,
                repeat: *repeat as u8,
                speed_pct: *speed_pct as u16,
                intensity: *intensity,
                transition_ms: 0,
                first,
                count: children.len() as u8,
            };
        }
        Node::Sequence {
            children,
            delay_ms,
            repeat,
            speed_pct,
            intensity,
        } => {
            let first = out.len() as u16;
            for c in children {
                flatten(c, out);
            }
            out[idx as usize] = FlatNode {
                kind: 2,
                channel: 0,
                value: 0,
                to: 0,
                has_to: false,
                delay_ms: *delay_ms as u32,
                duration_ms: 0,
                repeat: *repeat as u8,
                speed_pct: *speed_pct as u16,
                intensity: *intensity,
                transition_ms: 0,
                first,
                count: children.len() as u8,
            };
        }
    }
    idx
}

fn str_list(v: &[String]) -> String {
    let mut s = String::from("&[");
    for item in v {
        s += &format!("{:?},", item);
    }
    s.push(']');
    s
}

fn jstr(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn jlist(v: &[String]) -> String {
    let mut out = String::from("[");
    for (i, item) in v.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out += &jstr(item);
    }
    out.push(']');
    out
}

fn caps_json(reg: &Registry) -> String {
    let mut s = String::from("{");
    s += "\"schema_version\":2,\"wire_version\":2,\"version\":2,";
    s += &format!(
        "\"character\":{{\"id\":{},\"species\":{},\"description\":{},\"materials\":{},\"colors\":{},\"layers\":[",
        jstr(&reg.character.id),
        jstr(&reg.character.species),
        jstr(&reg.character.description),
        jlist(&reg.character.materials),
        jlist(reg.tokens("fur_colors").unwrap_or(&[])),
    );
    for (i, l) in reg.character.layers.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &format!(
            "{{\"name\":{},\"z\":{},\"slot\":{},\"tokens\":{}}}",
            jstr(&l.name),
            l.z,
            jstr(&l.slot),
            jlist(&l.tokens)
        );
    }
    s += "],\"occlusion\":[";
    for (i, (a, b)) in reg.character.occlusion.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &format!("{{\"above\":{},\"below\":{}}}", jstr(a), jstr(b));
    }
    s += "],\"attachments\":[";
    for (i, a) in reg.character.attachments.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &format!(
            "{{\"name\":{},\"layer\":{},\"anchor\":{},\"independent\":{}}}",
            jstr(&a.name),
            jstr(&a.layer),
            jstr(&a.anchor),
            a.independent
        );
    }
    s += "],\"tokens\":{";
    for (i, (k, v)) in reg.tokens.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &format!("{}:{}", jstr(k), jlist(v));
    }
    s += "},\"exclusive_groups\":[";
    for (i, g) in reg.character.exclusive_groups.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &jlist(g);
    }
    s += &format!("],\"max_props\":{}}}", reg.character.max_props);
    s += &format!(
        ",\"emotions\":{},\"actions\":{},\"limits\":{{\"max_tracks\":{},\"max_effects\":{},\"max_steps\":{},\"max_depth\":{},\"max_repeat\":{},\"max_animations\":{},\"max_text_len\":{},\"max_value_len\":{},\"max_secondary_len\":{},\"max_wire_len\":{},\"min_duration_ms\":{},\"max_duration_ms\":{},\"min_speed_pct\":{},\"max_speed_pct\":{},\"max_intensity\":{},\"max_priority\":{},\"max_cooldown_ms\":{},\"max_track_delay_ms\":{},\"max_track_duration_ms\":{},\"max_transition_ms\":{},\"max_delay_ms\":{},\"max_tracks_per_motion\":{}}}",
        jlist(&reg.emotions),
        jlist(&reg.actions),
        reg.limits.max_tracks,
        reg.limits.max_effects,
        reg.limits.max_steps,
        reg.limits.max_depth,
        reg.limits.max_repeat,
        reg.limits.max_animations,
        reg.limits.max_text_len,
        reg.limits.max_value_len,
        reg.limits.max_secondary_len,
        reg.limits.max_wire_len,
        reg.limits.min_duration_ms,
        reg.limits.max_duration_ms,
        reg.limits.min_speed_pct,
        reg.limits.max_speed_pct,
        reg.limits.max_intensity,
        reg.limits.max_priority,
        reg.limits.max_cooldown_ms,
        reg.limits.max_track_delay_ms,
        reg.limits.max_track_duration_ms,
        reg.limits.max_transition_ms,
        reg.limits.max_delay_ms,
        reg.limits.max_tracks_per_motion,
    );
    s += &format!(
        ",\"defaults\":{{\"emotion\":{},\"action\":{},\"intensity\":{},\"duration_ms\":{},\"speed_pct\":{},\"priority\":{},\"cooldown_ms\":{},\"transition\":{{\"enter\":{},\"exit\":{},\"restore_previous\":{}}}}}",
        jstr(&reg.emotions[reg.defaults.emotion as usize]),
        jstr(&reg.actions[reg.defaults.action as usize]),
        reg.defaults.intensity,
        reg.defaults.duration_ms,
        reg.defaults.speed_pct,
        reg.defaults.priority,
        reg.defaults.cooldown_ms,
        jstr(&reg.tokens("transitions").unwrap()[reg.defaults.transition_enter as usize]),
        jstr(&reg.tokens("transitions").unwrap()[reg.defaults.transition_exit as usize]),
        reg.defaults.restore_previous,
    );
    s += ",\"animations\":[";
    for (i, a) in reg.animations.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &format!(
            "{{\"name\":{},\"clip\":{},\"emotion\":{},\"action\":{},\"default_duration_ms\":{},\"priority\":{},\"cooldown_ms\":{}}}",
            jstr(&a.name),
            jstr(&a.clip),
            jstr(&reg.emotions[a.emotion as usize]),
            jstr(&reg.actions[a.action as usize]),
            a.default_duration_ms,
            a.priority,
            a.cooldown_ms
        );
    }
    s += "],\"animation_names\":[";
    for (i, a) in reg.animations.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &jstr(&a.name);
    }
    for (i, (alias, _)) in reg.aliases.iter().enumerate() {
        if !(reg.animations.is_empty() && i == 0) {
            s.push(',');
        }
        s += &jstr(alias);
    }
    s += "],\"animation_defaults\":{";
    for (i, a) in reg.animations.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &format!("{}:{}", jstr(&a.name), a.default_duration_ms);
    }
    for (i, (alias, idx)) in reg.aliases.iter().enumerate() {
        if !(reg.animations.is_empty() && i == 0) {
            s.push(',');
        }
        s += &format!(
            "{}:{}",
            jstr(alias),
            reg.animations[*idx as usize].default_duration_ms
        );
    }
    s += "},\"aliases\":{";
    for (i, (alias, idx)) in reg.aliases.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &format!(
            "{}:{}",
            jstr(alias),
            jstr(&reg.animations[*idx as usize].name)
        );
    }
    s += "},\"motions\":[";
    for (i, m) in reg.motions.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s += &format!(
            "{{\"target\":{},\"motion\":{},\"default_duration_ms\":{}}}",
            jstr(&reg.tokens("targets").unwrap()[m.target as usize]),
            jstr(&reg.tokens("motions").unwrap()[m.motion as usize]),
            m.default_duration_ms
        );
    }
    s += "],\"features\":[\"declarative_state\",\"pipe_wire\",\"parallel\",\"sequence\",\"delay\",\"repeat\",\"speed_pct\",\"intensity_scaling\",\"transition\",\"restore\",\"bubble_text\",\"effects\",\"no_reaction\",\"v1_react_compat\",\"simple_v2_react\",\"widgets_v2\",\"panel_widgets\",\"seasonal_hats\",\"internet_status\",\"rooms_v1\",\"mountains_v1\",\"layouts_v1\",\"office_v1\",\"idle_v1\",\"weather_fx_v1\",\"quote_label_v1\",\"quote_pct_v2\",\"pet_needs_v1\",\"office_presence_v1\",\"vacuum_v1\",\"text_widget_v1\",\"bubble_hex_v1\",\"glyphs_v2\",\"notice_cache_v1\",\"notice_pages_v1\",\"presentation_v3\"],";
    s += "\"widgets_v2\":{\"version\":2,\"slots\":9,\"slot_ids\":[0,1,2,3,4,5,6,7,8],\"types\":[\"clock\",\"calendar\",\"room_status\",\"pet\",\"meeting\",\"sensor\"],\"default_profile\":[{\"slot\":0,\"type\":\"clock\"},{\"slot\":1,\"type\":\"calendar\"},{\"slot\":2,\"type\":\"room_status\"},{\"slot\":3,\"type\":\"pet\"},{\"slot\":4,\"type\":\"meeting\"},{\"slot\":5,\"type\":\"sensor\",\"unit\":\"C\",\"icon\":\"thermo\"},{\"slot\":6,\"type\":\"sensor\",\"unit\":\"pct\",\"icon\":\"drop\"},{\"slot\":7,\"type\":\"sensor\",\"unit\":\"mbit\",\"icon\":\"down\"},{\"slot\":8,\"type\":\"sensor\",\"unit\":\"mbit\",\"icon\":\"up\"}],\"limits\":{\"max_segment_len\":512,\"max_value_len\":16,\"max_unit_len\":12,\"max_label_len\":8,\"max_room_len\":12,\"max_calendar_len\":16},\"features\":[\"trailing_segment\",\"optional_slots\",\"strict_reject\",\"no_partial_update\",\"legacy_fallback\",\"sensor_alert\"],\"legacy_compat\":true,\"panel_widgets\":true},";
    s += &format!(
        "\"wire\":{{\"version\":2,\"endpoint\":\"/v2/state\",\"content_type\":\"text/plain\",\"max_bytes\":{},\"simple_endpoint\":\"/v2/react/<animation>/<intensity>/<duration_ms>/<speed_pct>/<text>\",\"fields\":[\"version\",\"emotion\",\"action\",\"intensity\",\"duration_ms\",\"speed_pct\",\"look\",\"face\",\"tracks\",\"bubble\",\"effects\",\"transition\",\"priority\",\"cooldown_ms\"],\"separators\":\"| field, : subfield, ; item\",\"empty\":\"-\"}}",
        reg.limits.max_wire_len
    );
    s += &format!(
        ",\"no_reaction\":true,\"no_reaction_status\":200,\"max_text_len\":{},\"max_tracks\":{},\"max_effects\":{},\"max_steps\":{},\"max_duration_ms\":{},\"rejection_reasons\":[\"meeting\",\"offline\",\"cooldown\",\"priority\",\"touch\",\"no_reaction\",\"unknown_animation\",\"unknown_token\",\"limit_exceeded\",\"unsupported_schema\",\"unsupported_feature\",\"timeout\"]",
        reg.limits.max_text_len,
        reg.limits.max_tracks,
        reg.limits.max_effects,
        reg.limits.max_steps,
        reg.limits.max_duration_ms
    );
    s.push('}');
    s
}

pub fn emit(reg: &Registry, rust: &RustRegistry, dir: &std::path::Path) -> Result<(), String> {
    let mut s = String::new();
    for (key, const_name) in TOKEN_CONSTS {
        let vals = reg.tokens(key).map_err(|e| format!("emit: {e}"))?;
        s += &format!("pub const {const_name}: &[&str] = {};\n", str_list(vals));
    }
    s += &format!(
        "pub const V2_EMOTION_TOKENS: &[&str] = {};\n",
        str_list(&reg.emotions)
    );
    s += &format!(
        "pub const V2_ACTION_TOKENS: &[&str] = {};\n",
        str_list(&reg.actions)
    );
    let expr: Vec<String> = rust.expressions.iter().map(|x| x.to_string()).collect();
    s += &format!(
        "pub const V2_EXPRESSION_TOKENS: &[&str] = {};\n",
        str_list(&expr)
    );

    let mut nodes = Vec::new();
    let mut anim_roots = Vec::new();
    for a in &reg.animations {
        anim_roots.push(flatten(&a.root, &mut nodes));
    }
    let mut motion_roots = Vec::new();
    for m in &reg.motions {
        motion_roots.push(flatten(&m.root, &mut nodes));
    }
    s += &format!(
        "pub const V2_DEFAULTS: V2Defaults = V2Defaults {{ emotion: {}, action: {}, intensity: {}, duration_ms: {}, speed_pct: {}, look: V2Look {{ hat: {}, glasses: {}, mouth_item: {}, fur: {}, build: {}, tail: {} }}, face: V2Face {{ eyes: {}, mouth: {}, ears: {}, gaze: {}, brows: {} }}, transition: V2TransitionDefaults {{ enter: {}, exit: {}, restore_previous: {} }}, priority: {}, cooldown_ms: {} }};\n",
        reg.defaults.emotion,
        reg.defaults.action,
        reg.defaults.intensity,
        reg.defaults.duration_ms,
        reg.defaults.speed_pct,
        reg.defaults.look.hat,
        reg.defaults.look.glasses,
        reg.defaults.look.mouth_item,
        reg.defaults.look.fur,
        reg.defaults.look.build,
        reg.defaults.look.tail,
        reg.defaults.face.eyes,
        reg.defaults.face.mouth,
        reg.defaults.face.ears,
        reg.defaults.face.gaze,
        reg.defaults.face.brows,
        reg.defaults.transition_enter,
        reg.defaults.transition_exit,
        reg.defaults.restore_previous,
        reg.defaults.priority,
        reg.defaults.cooldown_ms,
    );
    s += "pub const V2_NODES: &[V2Node] = &[\n";
    for n in &nodes {
        s += &format!(
            "    V2Node {{ kind: {}, channel: {}, value: {}, to: {}, has_to: {}, delay_ms: {}, duration_ms: {}, repeat: {}, speed_pct: {}, intensity: {}, transition_ms: {}, first: {}, count: {} }},\n",
            n.kind,
            n.channel,
            n.value,
            n.to,
            n.has_to,
            n.delay_ms,
            n.duration_ms,
            n.repeat,
            n.speed_pct,
            n.intensity,
            n.transition_ms,
            n.first,
            n.count
        );
    }
    s += "];\n";
    s += "pub const V2_ANIMATIONS: &[V2Animation] = &[\n";
    for (i, a) in reg.animations.iter().enumerate() {
        s += "    V2Animation {\n";
        s += &format!("        name: {:?},\n", a.name);
        s += &format!("        clip: Id::{},\n", a.clip_variant);
        s += &format!("        emotion: {},\n", a.emotion);
        s += &format!("        action: {},\n", a.action);
        s += &format!("        default_duration_ms: {},\n", a.default_duration_ms);
        s += &format!("        priority: {},\n", a.priority);
        s += &format!("        cooldown_ms: {},\n", a.cooldown_ms);
        s += &format!("        expression: {},\n", a.expression);
        s += &format!(
            "        look: V2Look {{ hat: {}, glasses: {}, mouth_item: {}, fur: {}, build: {}, tail: {} }},\n",
            a.look.hat, a.look.glasses, a.look.mouth_item, a.look.fur, a.look.build, a.look.tail
        );
        s += &format!(
            "        face: V2Face {{ eyes: {}, mouth: {}, ears: {}, gaze: {}, brows: {} }},\n",
            a.face.eyes, a.face.mouth, a.face.ears, a.face.gaze, a.face.brows
        );
        s += "        props: &[";
        for p in &a.props {
            s += &format!("{},", p);
        }
        s += "],\n";
        s += "        effects: &[";
        for e in &a.effects {
            s += &format!(
                "V2EffectDef {{ kind: {}, intensity: {}, duration_ms: {} }},",
                e.kind, e.intensity, e.duration_ms
            );
        }
        s += "],\n";
        s += &format!(
            "        bubble: V2BubbleDef {{ kind: {}, style: {}, icon: {}, text: {:?}, value: {:?}, secondary: {:?} }},\n",
            a.bubble.kind,
            a.bubble.style,
            a.bubble.icon,
            a.bubble.text,
            a.bubble.value,
            a.bubble.secondary
        );
        s += &format!("        transition_ms: {},\n", a.transition_ms);
        s += &format!("        restore: {},\n", a.restore);
        s += &format!("        start_ms: {},\n", a.start_ms);
        s += &format!("        end_ms: {},\n", a.end_ms);
        s += &format!("        loop_anim: {},\n", a.loop_anim);
        s += &format!("        root: {},\n", anim_roots[i]);
        s += "    },\n";
    }
    s += "];\n";
    s += "pub const V2_MOTIONS: &[V2Motion] = &[\n";
    for (i, m) in reg.motions.iter().enumerate() {
        s += &format!(
            "    V2Motion {{ target: {}, motion: {}, default_duration_ms: {}, root: {} }},\n",
            m.target, m.motion, m.default_duration_ms, motion_roots[i]
        );
    }
    s += "];\n";
    s += &format!("pub const V2_CAPS_JSON: &str = {:?};\n", caps_json(reg));
    s += "pub fn v2_animation_lookup(name: &str) -> Option<u8> {\n    match name {\n";
    for (i, a) in reg.animations.iter().enumerate() {
        s += &format!("        {:?} => Some({i}),\n", a.name);
    }
    for (alias, idx) in &reg.aliases {
        s += &format!("        {:?} => Some({idx}),\n", alias);
    }
    s += "        _ => None,\n    }\n}\n";
    let auto_actions: Vec<u8> = reg
        .actions
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == "auto" || *a == "idle")
        .map(|(i, _)| i as u8)
        .collect();
    s += "pub const V2_NEUTRAL_ACTIONS: &[u8] = &[";
    for a in &auto_actions {
        s += &format!("{a},");
    }
    s += "];\n";
    let default_anim = reg
        .animations
        .iter()
        .position(|a| a.name == "idle")
        .unwrap_or(0) as u8;
    let find_action_anim = |action_name: &str| -> Option<u8> {
        if let Some((_, idx)) = reg.aliases.iter().find(|(a, _)| a == action_name) {
            return Some(*idx);
        }
        if let Some(i) = reg.animations.iter().position(|a| a.name == action_name) {
            return Some(i as u8);
        }
        if let Some(i) = reg.actions.iter().position(|a| a == action_name) {
            reg.animations
                .iter()
                .position(|a| a.action == i as u8)
                .map(|x| x as u8)
        } else {
            None
        }
    };
    let find_emotion_anim = |emotion_name: &str| -> Option<u8> {
        if let Some((_, idx)) = reg.aliases.iter().find(|(a, _)| a == emotion_name) {
            return Some(*idx);
        }
        if let Some(i) = reg.animations.iter().position(|a| a.name == emotion_name) {
            return Some(i as u8);
        }
        if let Some(i) = reg.emotions.iter().position(|e| e == emotion_name) {
            reg.animations
                .iter()
                .position(|a| a.emotion == i as u8)
                .map(|x| x as u8)
        } else {
            None
        }
    };
    s += "pub fn v2_action_animation(action: u8) -> Option<u8> {\n    match action {\n";
    for (i, name) in reg.actions.iter().enumerate() {
        if let Some(idx) = find_action_anim(name) {
            s += &format!("        {i} => Some({idx}),\n");
        }
    }
    s += "        _ => None,\n    }\n}\n";
    s += "pub fn v2_emotion_animation(emotion: u8) -> Option<u8> {\n    match emotion {\n";
    for (i, name) in reg.emotions.iter().enumerate() {
        if let Some(idx) = find_emotion_anim(name) {
            s += &format!("        {i} => Some({idx}),\n");
        }
    }
    s += "        _ => None,\n    }\n}\n";
    s += &format!("pub const V2_DEFAULT_ANIMATION: u8 = {default_anim};\n");
    s += "pub fn v2_resolve_animation(emotion: u8, action: u8) -> u8 {\n    let action_anim = v2_action_animation(action);\n    if V2_NEUTRAL_ACTIONS.contains(&action) {\n        return v2_emotion_animation(emotion).or(action_anim).unwrap_or(V2_DEFAULT_ANIMATION);\n    }\n    action_anim.or_else(|| v2_emotion_animation(emotion)).unwrap_or(V2_DEFAULT_ANIMATION)\n}\n";
    std::fs::write(dir.join("animation_tables.rs"), s)
        .map_err(|e| format!("write animation_tables.rs: {e}"))?;
    Ok(())
}

pub fn load(
    character_path: &str,
    animations_path: &str,
    rust: &RustRegistry,
) -> Result<Registry, String> {
    let csrc = std::fs::read_to_string(character_path)
        .map_err(|e| format!("{character_path}: read failed: {e}"))?;
    let asrc = std::fs::read_to_string(animations_path)
        .map_err(|e| format!("{animations_path}: read failed: {e}"))?;
    validate_registry(&csrc, &asrc, rust)
        .map_err(|e| format!("{character_path}/{animations_path}: {e}"))
}

pub fn clips_from_ids(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|s| snake_id(s)).collect()
}
