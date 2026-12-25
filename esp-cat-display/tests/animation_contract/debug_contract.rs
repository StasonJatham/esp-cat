use super::json;
use esp_cat::animation::V2Reason;
use esp_cat::debug::{self, Section};
use esp_cat::pet::Id;

fn find<'a>(v: &'a json::Json, key: &str) -> Option<&'a json::Json> {
    match v {
        json::Json::Obj(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}

#[test]
fn debug_sections_parse_and_reject_malformed() {
    assert_eq!(Section::parse_target("/debug"), Ok(Section::All));
    assert_eq!(
        Section::parse_target("/debug?section=identity"),
        Ok(Section::Identity)
    );
    assert_eq!(
        Section::parse_target("/debug?section=runtime"),
        Ok(Section::Runtime)
    );
    assert_eq!(
        Section::parse_target("/debug?section=display"),
        Ok(Section::Display)
    );
    assert_eq!(
        Section::parse_target("/debug?section=reactions"),
        Ok(Section::Reactions)
    );
    assert_eq!(
        Section::parse_target("/debug?section=network"),
        Ok(Section::Network)
    );
    assert_eq!(
        Section::parse_target("/debug?section=all"),
        Ok(Section::All)
    );
    for bad in [
        "/debug?",
        "/debug?section=",
        "/debug?section=unknown",
        "/debug?section=identity&section=runtime",
        "/debug?foo=bar",
        "/debug?section=../etc",
        "/debug/extra",
        "/debugx",
    ] {
        assert!(Section::parse_target(bad).is_err(), "{bad}");
    }
}

#[test]
fn debug_json_is_bounded_valid_deterministic_and_reflects_counters() {
    debug::reset_for_test();
    debug::record_tick(10_000);
    debug::record_ip([192, 0, 2, 23]);
    debug::record_mac([0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]);
    debug::record_mode(debug::MODE_MEETING);
    debug::record_animation(Some(5), 3, 2);
    debug::record_clip(Id::Meeting as u8, 2);
    debug::record_state_post(8_500, 204);
    debug::record_render(1_200, 80, 180, 400, 600);
    debug::record_event(2_300);
    debug::record_render(900, 16, 100, 300, 490);
    debug::record_event(1_100);
    debug::record_skipped_redraw();
    debug::reaction_received();
    debug::reaction_accepted();
    debug::reaction_played();
    debug::reaction_received();
    debug::reaction_rejected(V2Reason::Meeting);
    debug::record_state_post_failed(400);

    let all = debug::render(Section::All);
    let text = core::str::from_utf8(all.as_bytes()).unwrap();
    assert!(
        all.as_bytes().len() <= 1024,
        "debug all response {} bytes",
        all.as_bytes().len()
    );
    let parsed = json::parse(text).unwrap();
    assert_eq!(
        find(&parsed, "section"),
        Some(&json::Json::Str("all".into()))
    );
    let identity = find(&parsed, "identity").unwrap();
    assert_eq!(
        find(identity, "firmware"),
        Some(&json::Json::Str(env!("CARGO_PKG_VERSION").into()))
    );
    assert_eq!(
        find(identity, "chip"),
        Some(&json::Json::Str("esp32s3".into()))
    );
    assert_eq!(find(identity, "uptime_ms"), Some(&json::Json::Num(10000.0)));
    assert_eq!(
        find(identity, "mac"),
        Some(&json::Json::Str("aa:bb:cc:dd:ee:ff".into()))
    );
    let runtime = find(&parsed, "runtime").unwrap();
    assert_eq!(
        find(runtime, "mode"),
        Some(&json::Json::Str("meeting".into()))
    );
    assert_eq!(
        find(runtime, "clip"),
        Some(&json::Json::Str("Meeting".into()))
    );
    assert_eq!(find(runtime, "frame"), Some(&json::Json::Num(2.0)));
    assert_eq!(find(runtime, "tracks"), Some(&json::Json::Num(3.0)));
    assert_eq!(
        find(runtime, "reaction"),
        Some(&json::Json::Str("v2".into()))
    );
    assert_eq!(
        find(runtime, "heartbeat_age_ms"),
        Some(&json::Json::Num(1500.0))
    );
    assert_eq!(find(runtime, "heap_used_bytes"), Some(&json::Json::Null));
    assert_eq!(find(runtime, "heap_free_bytes"), Some(&json::Json::Null));
    let display = find(&parsed, "display").unwrap();
    assert_eq!(find(display, "render_cycles"), Some(&json::Json::Num(2.0)));
    assert_eq!(
        find(display, "last_render_us"),
        Some(&json::Json::Num(900.0))
    );
    assert_eq!(
        find(display, "max_render_us"),
        Some(&json::Json::Num(1200.0))
    );
    assert_eq!(find(display, "spi_strips"), Some(&json::Json::Num(16.0)));
    assert_eq!(find(display, "spi_bytes"), Some(&json::Json::Num(61440.0)));
    assert_eq!(find(display, "full_updates"), Some(&json::Json::Num(1.0)));
    assert_eq!(find(display, "dirty_updates"), Some(&json::Json::Num(1.0)));
    assert_eq!(
        find(display, "skipped_redraws"),
        Some(&json::Json::Num(1.0))
    );
    assert_eq!(
        find(display, "event_last_us"),
        Some(&json::Json::Num(1100.0))
    );
    assert_eq!(
        find(display, "event_max_us"),
        Some(&json::Json::Num(2300.0))
    );
    let detail = debug::render(Section::Display);
    let response = json::parse(core::str::from_utf8(detail.as_bytes()).unwrap()).unwrap();
    let timing = find(&response, "display").unwrap();
    for (field, expected) in [("plan_us", 100.0), ("fill_us", 300.0), ("wait_us", 490.0)] {
        assert_eq!(find(timing, field), Some(&json::Json::Num(expected)));
        assert!(find(display, field).is_none());
    }
    let reactions = find(&parsed, "reactions").unwrap();
    assert_eq!(find(reactions, "received"), Some(&json::Json::Num(2.0)));
    assert_eq!(find(reactions, "accepted"), Some(&json::Json::Num(1.0)));
    assert_eq!(find(reactions, "rejected"), Some(&json::Json::Num(1.0)));
    assert_eq!(find(reactions, "played"), Some(&json::Json::Num(1.0)));
    assert_eq!(
        find(reactions, "last_rejection"),
        Some(&json::Json::Str("meeting".into()))
    );
    let network = find(&parsed, "network").unwrap();
    assert_eq!(
        find(network, "ip"),
        Some(&json::Json::Str("192.0.2.23".into()))
    );
    assert_eq!(
        find(network, "last_post_status"),
        Some(&json::Json::Num(400.0))
    );
    assert_eq!(
        find(network, "last_post_count"),
        Some(&json::Json::Num(2.0))
    );
    assert_eq!(
        find(network, "last_post_age_ms"),
        Some(&json::Json::Num(1500.0))
    );
    assert_eq!(find(network, "rssi"), Some(&json::Json::Null));

    let identity_only = debug::render(Section::Identity);
    let s = core::str::from_utf8(identity_only.as_bytes()).unwrap();
    let p = json::parse(s).unwrap();
    assert!(find(&p, "identity").is_some());
    assert!(find(&p, "display").is_none());
    assert_eq!(
        debug::render(Section::Identity).as_bytes(),
        identity_only.as_bytes()
    );
}
