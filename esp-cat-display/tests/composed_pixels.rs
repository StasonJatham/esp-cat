use esp_cat::{
    animation::{V2Outcome, parse_pipe_state},
    pet::{Context, Engine},
    screen,
    state::{self, Data},
};
fn data(
    stamp: &str,
    temp: &str,
    hum: &str,
    mood: &str,
    active: bool,
    down: &str,
    up: &str,
) -> Data {
    let mode = if active { "on" } else { "off" };
    let req = format!(
        "POST /{temp}/{mode}/{hum}/{stamp}/below_horizon/{down}/{up}/disabled/-/69/{mood} HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    state::parse(&req, "k").unwrap().0
}
fn base_data() -> Data {
    data("140023122026", "21.77", "42.61", "n", false, "34.3", "7.8")
}
fn pipe_parts() -> [&'static str; 14] {
    [
        "v2",
        "happy",
        "dance",
        "85",
        "0",
        "120",
        "look:crown,shades,none,orange,fluffy,classic",
        "face:happy,smile,upright,up_right,raised",
        "tracks:body:bounce:4:120:90:0:900;paw_left:wave:3:100:80:0:700;tail:wag:2:110:90:0:900;head:nod:2:100:85:60:700",
        "bubble:thought,pixel,stock_up,NVDA,187.42,+4.82%",
        "effects:coin_rain:60:4000",
        "transition:pop_in,settle,true",
        "85",
        "1000",
    ]
}
fn render(parts: [&str; 14]) -> Vec<u16> {
    let c = Context {
        online: true,
        hour: 14,
        ..Default::default()
    };
    let mut engine = Engine::new(c, 0);
    let d = base_data();
    let mut pet = screen::LivePet::EMPTY;
    let st = parse_pipe_state(&parts.join("|")).unwrap();
    assert_eq!(engine.react_v2(st, 0), V2Outcome::Accepted);
    let mut out = vec![];
    for i in 0..20 {
        let now = i * 100;
        engine.advance(c, now, 42);
        let view = screen::ViewState::dashboard(d, false, engine.frame);
        let mut dirty = screen::DirtyColumns::EMPTY;
        pet.prepare(&view, engine.v2_composition(now).as_ref(), &mut dirty);
        if i == 0 {
            assert!(dirty.is_dirty(120));
        }
        for x in 32..272 {
            let mut col = [0; 320];
            screen::column(&d, false, x, &mut col, &mut [usize::MAX; 12], engine.frame);
            pet.column(&view, x, &mut col, &mut [usize::MAX; 12]);
            if i > 0 && !dirty.is_dirty(x) {
                let previous = out.len() - 240 * 224;
                assert_eq!(&out[previous..previous + 224], &col[56..280]);
            }
            out.extend_from_slice(&col[56..280]);
        }
    }
    out
}
#[test]
fn composition_reaches_lcd_pixels() {
    let mut p = pipe_parts();
    p[4] = "5000";
    let a = render(p);
    let mut unchanged = Vec::new();
    for (i, s) in [
        (6, "-"),
        (7, "-"),
        (8, "-"),
        (9, "-"),
        (10, "-"),
        (3, "10"),
        (5, "80"),
    ] {
        let mut b = p;
        b[i] = s;
        let changes = a.iter().zip(render(b)).filter(|(x, y)| **x != *y).count();
        println!("field {i}: {changes}");
        if changes == 0 {
            unchanged.push(i);
        }
    }
    assert!(unchanged.is_empty(), "{unchanged:?}");
}

#[test]
fn priority_and_cooldown_do_not_override_meetings() {
    let c = Context {
        online: true,
        hour: 14,
        ..Default::default()
    };
    let mut engine = Engine::new(c, 0);
    let mut p = pipe_parts();
    p[12] = "400";
    p[13] = "60000";
    let parse = |fields: [&str; 14]| parse_pipe_state(&fields.join("|")).unwrap();
    assert_eq!(engine.react_v2(parse(p), 0), V2Outcome::Accepted);
    p[12] = "500";
    p[13] = "59000";
    assert_eq!(
        engine.react_v2(parse(p), 10),
        V2Outcome::Rejected(esp_cat::animation::V2Reason::Cooldown)
    );
    p[7] = "-";
    p[12] = "100";
    assert_eq!(
        engine.react_v2(parse(p), 20),
        V2Outcome::Rejected(esp_cat::animation::V2Reason::Priority)
    );
    p[12] = "1000";
    assert_eq!(engine.react_v2(parse(p), 30), V2Outcome::Accepted);
    engine.sync(Context { meeting: true, ..c }, 40);
    assert!(engine.v2_active().is_none());
    assert_eq!(
        engine.react_v2(parse(p), 50),
        V2Outcome::Rejected(esp_cat::animation::V2Reason::Meeting)
    );
    assert_eq!(engine.frame.id, esp_cat::pet::Id::Meeting);
}

#[test]
fn registry_renders_in_both_themes_and_clears_without_stale_pixels() {
    let c = Context {
        online: true,
        hour: 14,
        ..Default::default()
    };
    for def in esp_cat::animation::V2_ANIMATIONS {
        let mut engine = Engine::new(c, 0);
        let st =
            esp_cat::animation::parse_simple_react(&[def.name, "85", "5000", "100", "-"]).unwrap();
        assert_eq!(engine.react_v2(st, 0), V2Outcome::Accepted, "{}", def.name);
        for day in [false, true] {
            let mut pet = screen::LivePet::EMPTY;
            let view = screen::ViewState::dashboard(base_data(), day, engine.frame);
            let mut dirty = screen::DirtyColumns::EMPTY;
            let comp = engine.v2_composition(420).unwrap();
            assert!(pet.prepare(&view, Some(&comp), &mut dirty));
            assert_eq!(dirty.columns(), 240, "{}", def.name);
            let mut ink = 0;
            for x in 32..272 {
                let mut col = [0; 320];
                pet.column(&view, x, &mut col, &mut [usize::MAX; 12]);
                ink += col[56..280]
                    .iter()
                    .filter(|&&v| v != 0 && v != u16::MAX)
                    .count();
                assert_eq!(col[280], 0);
                assert_eq!(col[55], 0);
            }
            assert!(ink > 100, "{}", def.name);
            dirty = screen::DirtyColumns::EMPTY;
            assert!(!pet.prepare(&view, Some(&comp), &mut dirty));
            assert_eq!(dirty.columns(), 0, "{}", def.name);
            let mut meeting = view;
            meeting.data.active = true;
            assert!(!pet.prepare(&meeting, Some(&comp), &mut dirty));
            assert_eq!(dirty.columns(), 240);
            let mut col = [0; 320];
            pet.column(&meeting, 120, &mut col, &mut [usize::MAX; 12]);
            assert_eq!(col, [0; 320]);
            let mut visitor = view;
            visitor.frame = esp_cat::pet::Id::Work.rest();
            assert!(visitor.watch_door());
            assert!(!pet.prepare(&visitor, Some(&comp), &mut dirty));
            assert!(!pet.prepare(&view, None, &mut dirty));
            let mut disabled = view;
            disabled.widgets.slots[3].enabled = false;
            assert!(!pet.prepare(&disabled, Some(&comp), &mut dirty));
        }
    }
}

#[test]
fn independent_channels_reach_pixels() {
    let mut p = pipe_parts();
    p[4] = "5000";
    p[6] = "look:none,none,none,orange,normal,classic";
    p[7] = "face:open,neutral,upright,center,neutral";
    p[8] = "-";
    p[9] = "-";
    p[10] = "-";
    p[2] = "idle";
    let a = render(p);
    for (i, s) in [
        (7, "face:open,smile,upright,center,neutral"),
        (7, "face:open,neutral,upright,up_right,neutral"),
        (7, "face:open,neutral,upright,center,raised"),
        (7, "face:closed,neutral,upright,center,neutral"),
        (7, "face:open,neutral,folded,center,neutral"),
        (8, "tracks:head:nod:3:100:100:0:900"),
        (8, "tracks:tail:wag:3:100:100:0:900"),
        (8, "tracks:paw_left:wave:3:100:100:0:900"),
        (8, "tracks:body:bounce:3:100:100:0:900"),
        (6, "look:party,none,none,orange,normal,classic"),
        (6, "look:none,round,none,orange,normal,classic"),
        (6, "look:none,none,none,gray,normal,classic"),
        (6, "look:none,none,none,orange,slim,classic"),
        (6, "look:none,none,none,orange,normal,short"),
    ] {
        let mut b = p;
        b[i] = s;
        assert!(a != render(b), "{s}");
    }
    assert!(core::mem::size_of::<screen::LivePet>() <= 4608);
}

#[test]
fn explicit_latte_and_milk_drink_use_the_same_sip_sequence() {
    let mut parts = pipe_parts();
    parts[2] = "drink";
    parts[6] = "look:none,none,latte,orange,normal,classic";
    parts[7..12].fill("-");
    for state in [
        esp_cat::animation::parse_simple_react(&["latte", "75", "5000", "100", "-"]).unwrap(),
        parse_pipe_state(&parts.join("|")).unwrap(),
    ] {
        let c = Context {
            online: true,
            hour: 10,
            ..Default::default()
        };
        let mut engine = Engine::new(c, 0);
        assert_eq!(engine.react_v2(state, 0), V2Outcome::Accepted);
        assert_eq!(engine.frame.id, esp_cat::pet::Id::Latte);
        assert_eq!(engine.v2_composition(1500).unwrap().look_item(), "latte");
    }
}

#[test]
fn utf8_fields_are_decoded_after_framing() {
    let mut parts = pipe_parts();
    parts[9] = "bubblehex:thought,pixel,-,4772c3bcc39f652c205061756c2120e29da4,31383a3330,3b7c";
    let b = parse_pipe_state(&parts.join("|")).unwrap().bubble;
    assert_eq!(b.text.as_str(), "Grüße, Paul! ❤");
    assert_eq!(b.value.as_str(), "18:30");
    assert_eq!(b.secondary.as_str(), ";|");
    for bad in ["0", "zz", "c3", "0a", "00", "ff", "f09f9bb8"] {
        let field = format!("bubblehex:thought,pixel,-,{bad},-,-");
        let mut malformed = pipe_parts();
        malformed[9] = &field;
        assert!(parse_pipe_state(&malformed.join("|")).is_err());
    }
}
