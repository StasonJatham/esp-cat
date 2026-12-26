use super::*;

#[test]
fn compiler_accepts_shipped_character_and_animation_definitions() {
    let fixture = RustFixture::new();
    fixture.with_refs(|rust| {
        let reg = compiler::validate_registry(CHARACTER, ANIMATIONS, rust).unwrap();
        assert_eq!(reg.character.layers.len(), 14);
        assert_eq!(reg.animations.len(), 26);
        let names: Vec<&str> = reg.animations.iter().map(|a| a.name.as_str()).collect();
        for required in [
            "proud",
            "bashful",
            "relaxed",
            "patisserie",
            "artist",
            "magic",
            "sweetheart",
            "pilot",
            "happy",
            "dance",
            "crown_happy_dance",
            "sleepy_espresso",
            "latte",
            "laptop",
            "meeting",
            "sleeping",
            "stock",
        ] {
            assert!(names.contains(&required), "missing animation {required}");
        }
        for m in &reg.motions {
            assert!(m.default_duration_ms >= 100);
        }
        for a in &reg.animations {
            assert!(!a.clip.is_empty());
            assert!(duration::validate_duration(a.default_duration_ms as u64).is_ok());
        }
    });
}

#[test]
fn compiler_rejects_unknown_tokens_missing_clips_schema_and_limits() {
    let bad_version = ANIMATIONS.replace("\"version\": 2,", "\"version\": 3,");
    assert!(
        validate(CHARACTER, &bad_version)
            .unwrap_err()
            .contains("version must be 2")
    );
    let bad_char_version = CHARACTER.replace("\"schema_version\": 2,", "\"schema_version\": 1,");
    assert!(
        validate(&bad_char_version, ANIMATIONS)
            .unwrap_err()
            .contains("schema_version must be 2")
    );
    let no_reaction = ANIMATIONS.replace("\"no_reaction\": true,", "\"no_reaction\": false,");
    assert!(
        validate(CHARACTER, &no_reaction)
            .unwrap_err()
            .contains("no_reaction must be true")
    );
    let bad_clip =
        ANIMATIONS.replacen("\"clip\": \"react_happy\"", "\"clip\": \"missing_clip\"", 1);
    assert!(
        validate(CHARACTER, &bad_clip)
            .unwrap_err()
            .contains("unknown clip 'missing_clip'")
    );
    let bad_hat = ANIMATIONS.replacen("\"hat\": \"crown\"", "\"hat\": \"fedora\"", 1);
    assert!(
        validate(CHARACTER, &bad_hat)
            .unwrap_err()
            .contains("unknown token 'fedora'")
    );
    let bad_channel =
        ANIMATIONS.replacen("\"channel\": \"body_y\"", "\"channel\": \"rocket_y\"", 1);
    assert!(
        validate(CHARACTER, &bad_channel)
            .unwrap_err()
            .contains("unknown channel 'rocket_y'")
    );
    let bad_value = ANIMATIONS.replacen("\"value\": -2,", "\"value\": -99,", 1);
    assert!(
        validate(CHARACTER, &bad_value)
            .unwrap_err()
            .contains("out of range")
    );
    let bad_duration = ANIMATIONS.replacen("\"duration_ms\": 220", "\"duration_ms\": 50", 1);
    assert!(
        validate(CHARACTER, &bad_duration)
            .unwrap_err()
            .contains("duration_ms")
    );
    let bad_text = ANIMATIONS.replacen(
        "\"text\": \"Nice!\"",
        "\"text\": \"This thought is far too long\"",
        1,
    );
    assert!(
        validate(CHARACTER, &bad_text)
            .unwrap_err()
            .contains("exceeds 24 bytes")
    );
    let bad_motion = ANIMATIONS.replacen("\"motion\": \"blink\"", "\"motion\": \"teleport\"", 1);
    assert!(
        validate(CHARACTER, &bad_motion)
            .unwrap_err()
            .contains("unknown token 'teleport'")
    );
    let bad_pair = ANIMATIONS.replacen(
        "\"channel\": \"mouth\",\n          \"value\": \"chew\",",
        "\"channel\": \"body_x\",\n          \"value\": 1,",
        1,
    );
    let e = validate(CHARACTER, &bad_pair).unwrap_err();
    assert!(e.contains("not allowed for target"), "{e}");
    let dup_parallel = ANIMATIONS
        .replacen(
            "\"channel\": \"body_y\",\n          \"value\": -3,",
            "\"channel\": \"body_x\",\n          \"value\": -3,",
            1,
        )
        .replace(
            "\"channel\": \"body_breath\",\n          \"value\": 2,",
            "\"channel\": \"body_x\",\n          \"value\": 2,",
        );
    let e = validate(CHARACTER, &dup_parallel).unwrap_err();
    assert!(e.contains("conflicting parallel channel"), "{e}");
    let too_many = ANIMATIONS
        .replace("\"max_tracks\": 8,", "\"max_tracks\": 2,")
        .replace("\"max_tracks\": 8\n", "\"max_tracks\": 2\n");
    let character_limits = CHARACTER.replace("\"max_tracks\": 8,", "\"max_tracks\": 2,");
    let e = validate(&character_limits, &too_many).unwrap_err();
    assert!(e.contains("max_tracks"), "{e}");
    let bad_layer = CHARACTER.replace("\"name\": \"hat\"", "\"name\": \"helmet\"");
    assert!(
        validate(&bad_layer, ANIMATIONS)
            .unwrap_err()
            .contains("expected 'hat'")
    );
    let bad_limit_mismatch = ANIMATIONS.replace("\"max_text_len\": 24,", "\"max_text_len\": 20,");
    assert!(
        validate(CHARACTER, &bad_limit_mismatch)
            .unwrap_err()
            .contains("max_text_len")
    );
}

#[test]
fn generated_registry_caps_match_compiled_tables_and_bounds() {
    let caps_str = caps_json();
    let parsed = json::parse(caps_str).unwrap();
    let root = match parsed {
        json::Json::Obj(o) => o,
        _ => panic!("caps not object"),
    };
    let find = |key: &str| root.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    assert_eq!(find("schema_version"), Some(&json::Json::Num(2.0)));
    assert_eq!(find("no_reaction"), Some(&json::Json::Bool(true)));
    assert_eq!(find("max_text_len"), Some(&json::Json::Num(24.0)));
    assert_eq!(find("max_tracks"), Some(&json::Json::Num(8.0)));
    assert_eq!(find("max_effects"), Some(&json::Json::Num(4.0)));
    assert_eq!(find("max_duration_ms"), Some(&json::Json::Num(600000.0)));
    let anims = match find("animations").unwrap() {
        json::Json::Arr(a) => a,
        _ => panic!("animations not array"),
    };
    let names: Vec<String> = anims
        .iter()
        .map(|v| match v {
            json::Json::Obj(o) => match &o.iter().find(|(k, _)| k == "name").unwrap().1 {
                json::Json::Str(s) => s.clone(),
                _ => panic!(),
            },
            _ => panic!(),
        })
        .collect();
    for required in [
        "happy",
        "dance",
        "crown_happy_dance",
        "sleepy_espresso",
        "laptop",
        "meeting",
        "sleeping",
        "stock",
    ] {
        assert!(
            names.iter().any(|n| n == required),
            "caps missing {required}"
        );
    }
    let durations = match find("animation_defaults").unwrap() {
        json::Json::Obj(o) => o,
        _ => panic!("animation_defaults not object"),
    };
    assert!(
        durations
            .iter()
            .any(|(k, v)| k == "happy" && *v == json::Json::Num(2500.0))
    );
    assert!(
        durations
            .iter()
            .any(|(k, v)| k == "crown_happy_dance" && *v == json::Json::Num(3200.0))
    );
    let character = match find("character").unwrap() {
        json::Json::Obj(o) => o,
        _ => panic!(),
    };
    let layers = match &character.iter().find(|(k, _)| k == "layers").unwrap().1 {
        json::Json::Arr(a) => a,
        _ => panic!(),
    };
    let layer_names: Vec<String> = layers
        .iter()
        .map(|v| match v {
            json::Json::Obj(o) => match &o.iter().find(|(k, _)| k == "name").unwrap().1 {
                json::Json::Str(s) => s.clone(),
                _ => panic!(),
            },
            _ => panic!(),
        })
        .collect();
    assert_eq!(
        layer_names,
        [
            "tail",
            "body",
            "arms",
            "head",
            "face",
            "eyes",
            "mouth",
            "glasses",
            "hat",
            "neck",
            "item",
            "front_props",
            "effects",
            "bubble"
        ]
    );
    let features = match find("features").unwrap() {
        json::Json::Arr(a) => a,
        _ => panic!(),
    };
    for required in [
        "declarative_state",
        "pipe_wire",
        "no_reaction",
        "v1_react_compat",
        "rooms_v1",
        "mountains_v1",
        "layouts_v1",
        "office_v1",
        "idle_v1",
        "weather_fx_v1",
        "pet_needs_v1",
        "office_presence_v1",
        "vacuum_v1",
        "quote_label_v1",
        "quote_pct_v2",
    ] {
        assert!(
            features
                .iter()
                .any(|v| matches!(v, json::Json::Str(s) if s == required))
        );
    }
    assert!(
        caps_str.len() > 500 && caps_str.len() < 16384,
        "caps size {}",
        caps_str.len()
    );
    for a in animation::V2_ANIMATIONS {
        let name = a.name;
        assert!(lookup_animation(name).is_some());
        let st = V2State {
            animation: lookup_animation(name).unwrap(),
            ..V2State::defaults()
        };
        let caps_default = durations
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| match v {
                json::Json::Num(n) => *n as u32,
                _ => panic!(),
            })
            .unwrap();
        assert_eq!(
            st.resolved_duration_ms(),
            caps_default,
            "duration sync {name}"
        );
    }
}
