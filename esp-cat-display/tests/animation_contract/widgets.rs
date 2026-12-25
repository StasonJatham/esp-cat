use super::*;

#[test]
fn widgets_v2_caps_and_wire_segment_validation() {
    use esp_cat::widgets_v2::{self, SensorIcon, WidgetKind};
    let caps = json::parse(caps_json()).unwrap();
    let features = find_key(&caps, "features").unwrap();
    match features {
        json::Json::Arr(a) => {
            assert!(
                a.iter()
                    .any(|v| matches!(v, json::Json::Str(s) if s == "widgets_v2"))
            );
            assert!(
                a.iter()
                    .any(|v| matches!(v, json::Json::Str(s) if s == "panel_widgets"))
            );
        }
        _ => panic!(),
    }
    let w = find_key(&caps, "widgets_v2").unwrap();
    assert_eq!(find_key(w, "version"), Some(&json::Json::Num(2.0)));
    assert_eq!(find_key(w, "slots"), Some(&json::Json::Num(9.0)));
    assert_eq!(
        find_key(w, "limits").and_then(|l| find_key(l, "max_segment_len")),
        Some(&json::Json::Num(512.0))
    );
    let types = match find_key(w, "types").unwrap() {
        json::Json::Arr(a) => a,
        _ => panic!(),
    };
    for t in [
        "clock",
        "calendar",
        "room_status",
        "pet",
        "meeting",
        "sensor",
    ] {
        assert!(
            types
                .iter()
                .any(|v| matches!(v, json::Json::Str(s) if s == t)),
            "{t}"
        );
    }
    let default = widgets_v2::WidgetProfile::default_profile();
    assert!(!default.active);
    for i in 0..9usize {
        assert_eq!(
            default.slot(i).unwrap().kind,
            WidgetKind::default_for_slot(i)
        );
    }
    assert_eq!(default.slot(5).unwrap().sensor.unit.as_str(), "C");
    assert_eq!(default.slot(5).unwrap().sensor.icon, SensorIcon::Thermo);
    let valid = "0=clock:1400,1=calendar:THU_24.12,2=room_status:BUERO_1,3=pet:-,4=meeting:-,5=sensor:20.85:C:thermo:ROOM_TMP:0,6=sensor:43.87:pct:drop::0,7=sensor:34.28:mbit:down::0,8=sensor:36.32:mbit:up::1";
    let parsed = widgets_v2::parse_segment(valid).unwrap();
    assert!(parsed.active);
    assert_eq!(parsed.supplied_mask, 0x1FF);
    assert_eq!(parsed.slot(0).unwrap().clock(), Some((14, 0)));
    assert_eq!(parsed.slot(1).unwrap().text_str(), "THU 24.12");
    assert_eq!(parsed.slot(2).unwrap().text_str(), "BUERO 1");
    assert_eq!(parsed.slot(3).unwrap().kind, WidgetKind::Pet);
    assert_eq!(parsed.slot(4).unwrap().kind, WidgetKind::Meeting);
    let s5 = parsed.slot(5).unwrap();
    assert_eq!(s5.kind, WidgetKind::Sensor);
    assert_eq!(s5.sensor.value, Some(20.85));
    assert_eq!(s5.sensor.unit_str(), "C");
    assert_eq!(s5.sensor.icon, SensorIcon::Thermo);
    assert_eq!(s5.sensor.label_str(), "ROOM_TMP");
    assert!(!s5.sensor.alert);
    assert_eq!(parsed.slot(8).unwrap().sensor.value, Some(36.32));
    assert!(parsed.slot(8).unwrap().sensor.alert);
    assert!(parsed.has_alert());
    let sp = parsed.screen_profile();
    assert_eq!(sp.slot(0).unwrap().kind, esp_cat::screen::WidgetKind::Clock);
    assert_eq!(sp.slot(0).unwrap().text.as_bytes(), b"1400");
    assert_eq!(sp.slot(2).unwrap().text.as_bytes(), b"BUERO 1");
    assert_eq!(
        sp.slot(5).unwrap().kind,
        esp_cat::screen::WidgetKind::Sensor
    );
    assert_eq!(sp.slot(5).unwrap().value.as_bytes(), b"20.85");
    assert_eq!(sp.slot(5).unwrap().unit.as_bytes(), b"C");
    assert_eq!(sp.slot(5).unwrap().label.as_bytes(), b"ROOM_TMP");
    assert!(sp.slot(8).unwrap().alert);
    let omitted = widgets_v2::parse_segment("0=clock:0930,5=sensor:-:pct:drop::0").unwrap();
    assert!(omitted.active);
    assert_eq!(omitted.supplied_mask, (1 << 0) | (1 << 5));
    assert_eq!(omitted.slot(0).unwrap().clock(), Some((9, 30)));
    assert_eq!(omitted.slot(5).unwrap().sensor.value, None);
    assert_eq!(omitted.slot(3).unwrap().kind, WidgetKind::None);
    assert!(!omitted.slot(3).unwrap().present);
    assert!(!omitted.has_alert());
    let omitted_sp = omitted.screen_profile();
    assert!(omitted_sp.slot(0).unwrap().enabled);
    assert!(!omitted_sp.slot(3).unwrap().enabled);
    assert_eq!(
        default.screen_profile(),
        esp_cat::screen::WidgetProfile::new()
    );
    assert_eq!(
        widgets_v2::parse_segment("").unwrap(),
        widgets_v2::WidgetProfile::default_profile()
    );
    assert_eq!(
        widgets_v2::parse_segment("-").unwrap(),
        widgets_v2::WidgetProfile::default_profile()
    );
    for bad in [
        "9=clock:1400",
        "a=clock:1400",
        "0=clock:2500",
        "0=clock:1260",
        "0=clock:12",
        "0=clock:12:00",
        "0=calendar:",
        "0=calendar:BAD/NAME",
        "0=room_status:buero",
        "0=room_status:WAY_TOO_LONG_ROOM_NAME",
        "0=pet:wave",
        "0=meeting:1",
        "0=unknown:-",
        "0=sensor:20:C:thermo:lower:0",
        "0=sensor:20:C:thermo:TOOLONGLABEL:0",
        "0=sensor:20:C:nope::0",
        "0=sensor:200000:C:thermo::0",
        "0=sensor:20:C:thermo::2",
        "0=sensor:20:C:thermo::0:extra",
        "0=clock:1400,",
        "0=clock:1400,0=clock:1401",
        "0=clock:1400=1",
        "0=clock:1400;1=calendar:-",
    ] {
        assert!(
            widgets_v2::parse_segment(bad).is_none(),
            "accepted invalid widget segment {bad}"
        );
    }
    let oversized = format!("0=sensor:20.85:C:thermo:{}:0", "A".repeat(600));
    assert!(widgets_v2::parse_segment(&oversized).is_none());
}

fn find_key<'a>(v: &'a json::Json, key: &str) -> Option<&'a json::Json> {
    match v {
        json::Json::Obj(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}

const OFFICE_WIDGETS: &str = "0=clock:1224,1=calendar:THU_24.12,2=room_status:BUERO,3=pet:-,4=meeting:-,5=sensor:20.85:C:thermo:ROOM_TMP:0,6=sensor:43.87:pct:drop::0,7=sensor:34.28:mbit:down::0,8=sensor:36.32:mbit:up::0";

#[test]
fn state_post_optional_widget_segment_and_office_snapshot() {
    use esp_cat::widgets_v2::WidgetKind;
    let path = format!(
        "POST /20.85/off/43.87/122424122026/above_horizon/34.28/36.32/unclear/-/69/n/rp/{OFFICE_WIDGETS} HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    let (d, keep) = state::parse(&path, "k").unwrap();
    assert!(!keep);
    assert!(d.online);
    assert!(!d.active);
    assert_eq!(d.status, 5);
    assert_eq!(&d.clock, b"12:24");
    assert_eq!(&d.date, b"24.12.2026");
    assert_eq!(d.climate, [*b" 20,9 ", *b" 43,9 "]);
    assert_eq!(d.wan, [*b" 34,3 ", *b" 36,3 "]);
    assert_eq!(d.signals, Context::RAIN | Context::PARCEL);
    assert!(d.context().has(Context::RAIN));
    assert!(d.widgets.active);
    assert_eq!(d.widgets.supplied_mask, 0x1FF);
    assert_eq!(d.widgets.slot(0).unwrap().kind, WidgetKind::Clock);
    assert_eq!(d.widgets.slot(0).unwrap().clock(), Some((12, 24)));
    assert_eq!(d.widgets.slot(1).unwrap().text_str(), "THU 24.12");
    assert_eq!(d.widgets.slot(2).unwrap().text_str(), "BUERO");
    assert_eq!(d.widgets.slot(3).unwrap().kind, WidgetKind::Pet);
    assert_eq!(d.widgets.slot(4).unwrap().kind, WidgetKind::Meeting);
    let screen_profile = d.widgets.screen_profile();
    assert_eq!(screen_profile.slot(0).unwrap().text.as_bytes(), b"1224");
    assert_eq!(screen_profile.slot(5).unwrap().value.as_bytes(), b"20.85");
    assert_eq!(d.widgets.slot(5).unwrap().sensor.value, Some(20.85));
    assert_eq!(d.widgets.slot(6).unwrap().sensor.value, Some(43.87));
    assert_eq!(d.widgets.slot(7).unwrap().sensor.value, Some(34.28));
    assert_eq!(d.widgets.slot(8).unwrap().sensor.value, Some(36.32));
    assert_eq!(d.widgets.slot(5).unwrap().sensor.label_str(), "ROOM_TMP");
    assert!(!d.widgets.has_alert());

    let with_epoch = format!(
        "POST /20.85/off/43.87/122424122026/above_horizon/34.28/36.32/unclear/-/69/n/rp/1798095000/{OFFICE_WIDGETS} HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    let (d, _) = state::parse(&with_epoch, "k").unwrap();
    assert_eq!(d.epoch_ms, 1_798_095_000_000);
    assert_eq!(d.signals, Context::RAIN | Context::PARCEL);
    assert!(d.widgets.active);
    assert_eq!(d.widgets.slot(5).unwrap().sensor.value, Some(20.85));

    let legacy = "POST /20.85/off/43.87/122424122026/above_horizon/34.28/36.32/unclear/-/69/n/rp/1798095000 HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let (d, _) = state::parse(legacy, "k").unwrap();
    assert_eq!(d.epoch_ms, 1_798_095_000_000);
    assert!(!d.widgets.active);
    assert_eq!(d.widgets.slot(0).unwrap().kind, WidgetKind::Clock);
    assert_eq!(d.widgets.slot(5).unwrap().sensor.unit_str(), "C");
    let legacy_empty = "POST /20.85/off/43.87/122424122026/above_horizon/34.28/36.32/unclear/-/69/n/ HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let (d, _) = state::parse(legacy_empty, "k").unwrap();
    assert!(!d.widgets.active);
    let widget_empty_trailing = "POST /20.85/off/43.87/122424122026/above_horizon/34.28/36.32/unclear/-/69/n/rp/1798095000/ HTTP/1.1\r\nX-Panel-Key: k\r\n".to_string();
    let (d, _) = state::parse(&widget_empty_trailing, "k").unwrap();
    assert_eq!(d.epoch_ms, 1_798_095_000_000);
    assert!(!d.widgets.active);

    let alert_widgets = OFFICE_WIDGETS.replace("mbit:up::0", "mbit:up::1");
    let alert_path = format!(
        "POST /20.85/off/43.87/122424122026/above_horizon/34.28/36.32/unclear/-/69/n/{alert_widgets} HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    assert!(
        state::parse(&alert_path, "k")
            .unwrap()
            .0
            .widgets
            .has_alert()
    );

    for bad in [
        "0=clock:2500".to_string(),
        "9=clock:1400".to_string(),
        "0=clock:1400,0=clock:1401".to_string(),
        "0=unknown:-".to_string(),
        "0=sensor:20:C:thermo::2".to_string(),
        format!("0=sensor:20.85:C:thermo:{}:0", "A".repeat(600)),
        "0=clock:1400;1=calendar:-".to_string(),
    ] {
        let req = format!(
            "POST /20.85/off/43.87/122424122026/above_horizon/34.28/36.32/unclear/-/69/n/{bad} HTTP/1.1\r\nX-Panel-Key: k\r\n"
        );
        assert!(
            state::parse(&req, "k").is_none(),
            "accepted invalid widget state {bad}"
        );
    }
    let bad_auth = format!(
        "POST /20.85/off/43.87/122424122026/above_horizon/34.28/36.32/unclear/-/69/n/{OFFICE_WIDGETS} HTTP/1.1\r\nX-Panel-Key: bad\r\n"
    );
    assert!(state::parse(&bad_auth, "k").is_none());
}

#[test]
fn live_ha_snapshot_host_parser_scheduler_caps_validation() {
    use esp_cat::widgets_v2::WidgetKind;
    let widgets = "0=clock:0934,1=calendar:THU_24.12,2=room_status:BUERO,3=pet:-,4=meeting:-,5=sensor:20.73:C:thermo:ROOM_TMP:0,6=sensor:44.1:pct:drop::0,7=sensor:281.68:mbit:down::0,8=sensor:148.27:mbit:up::0";
    let path = format!(
        "POST /20.73/off/44.1/093424122026/above_horizon/281.68/148.27/empty/-/69/q0-5520-2/{widgets} HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    let (d, keep) = state::parse(&path, "k").unwrap();
    assert!(!keep);
    assert!(d.day);
    assert!(!d.active);
    assert_eq!(&d.clock, b"09:34");
    assert_eq!(&d.date, b"24.12.2026");
    assert_eq!(d.climate, [*b" 20,7 ", *b" 44,1 "]);
    assert_eq!(d.wan, [*b" 281,7", *b" 148,3"]);
    assert_eq!(
        d.mood,
        esp_cat::state::Mood::Quote {
            symbol: 0,
            label: [0; 19],
            price: *b"  55,20",
            change: *b"+0,20%  "
        }
    );
    assert!(d.widgets.active);
    assert_eq!(d.widgets.slot(0).unwrap().clock(), Some((9, 34)));
    assert_eq!(d.widgets.slot(2).unwrap().text_str(), "BUERO");
    assert_eq!(d.widgets.slot(5).unwrap().sensor.value, Some(20.73));
    assert_eq!(d.widgets.slot(6).unwrap().sensor.value, Some(44.1));
    assert_eq!(d.widgets.slot(7).unwrap().sensor.value, Some(281.68));
    assert_eq!(d.widgets.slot(8).unwrap().sensor.value, Some(148.27));
    assert_eq!(d.widgets.slot(3).unwrap().kind, WidgetKind::Pet);
    assert_eq!(d.context().hour, 9);
    assert!(d.context().online);
    assert!(!d.context().meeting);
    assert!(d.context().gain);
    let engine = Engine::new(d.context(), 0);
    assert_eq!(engine.frame.id, Id::Work);
    let caps = json::parse(caps_json()).unwrap();
    let w = find_key(&caps, "widgets_v2").unwrap();
    assert_eq!(find_key(w, "slots"), Some(&json::Json::Num(9.0)));
    let stock = parse_pipe_state(
        "v2|neutral|stock|80|0|100|-|-|-|bubble:quote,pixel,stock_up,RY6_F,55.20,+0.2%|-|-|85|0",
    );
    let stock = stock.unwrap();
    let mut engine = Engine::new(ctx(10), 0);
    assert_eq!(engine.react_v2(stock, 0), V2Outcome::Accepted);
    let comp = engine.v2_composition(500).unwrap();
    assert_eq!(comp.bubble.value.as_str(), "55.20");
    assert_eq!(comp.bubble.secondary.as_str(), "+0.2%");
    assert_eq!(comp.bubble_text(), "RY6_F");
    assert_eq!(comp.effect_kind(0), Some("stock_up"));
    assert_eq!(comp.action_token(), "stock");
    let _ = BoundedText::<24>::try_from_str("NVDA").unwrap();
}
