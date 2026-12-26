use super::auth::authorized;
use super::data::{Data, MISSING, Mood, Room, Theme, Weather};
use super::timer::duration;
use crate::animation::{V2ParseError, V2State, V2WireError, parse_pipe_state, parse_simple_react};
use crate::pet::Reaction;

pub(crate) fn value(s: &str, max: f32) -> [u8; 6] {
    let Ok(n) = s.parse::<f32>() else {
        return MISSING;
    };
    if !(0.0..=max).contains(&n) {
        return MISSING;
    }
    let v = (n * 10. + 0.5) as u32;
    let mut b = *b"      ";

    let end = if v < 1000 { 3 } else { 4 };
    let mut a = v / 10;
    for x in b[..end].iter_mut().rev() {
        *x = b'0' + (a % 10) as u8;
        a /= 10;
        if a == 0 {
            break;
        }
    }
    b[end] = b',';
    b[end + 1] = b'0' + (v % 10) as u8;
    b
}

fn hm(input: &str) -> Option<[u8; 5]> {
    let m = input.parse::<u32>().ok()?;
    if m >= 6000 {
        return None;
    }
    Some([
        b'0' + (m / 600) as u8,
        b'0' + (m / 60 % 10) as u8,
        b':',
        b'0' + (m % 60 / 10) as u8,
        b'0' + (m % 10) as u8,
    ])
}

fn valid_stamp(stamp: &[u8]) -> bool {
    if stamp.len() != 12 || !stamp.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let n = |i: usize| u16::from(stamp[i] - b'0');
    let hour = n(0) * 10 + n(1);
    let minute = n(2) * 10 + n(3);
    let day = n(4) * 10 + n(5);
    let month = n(6) * 10 + n(7);
    let year = n(8) * 1000 + n(9) * 100 + n(10) * 10 + n(11);
    if !(2000..=2200).contains(&year) {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    hour < 24 && minute < 60 && (1..=max_day).contains(&day)
}

pub fn parse(req: &str, key: impl Into<super::PanelKey>) -> Option<(Data, bool)> {
    let mut lines = req.lines();
    let mut fields = lines
        .next()?
        .strip_prefix("POST /")?
        .strip_suffix(" HTTP/1.1")?
        .split('/');
    if !authorized(req, key) {
        return None;
    }
    let temp = fields.next()?;
    let meeting = match fields.next()? {
        "on" => 2,
        "off" => 1,
        _ => 0,
    };
    let humidity = fields.next()?;
    let stamp = fields.next()?.as_bytes();
    if !valid_stamp(stamp) {
        return None;
    }
    let mut clock = *b"00:00";
    clock[..2].copy_from_slice(&stamp[..2]);
    clock[3..].copy_from_slice(&stamp[2..4]);
    let mut date = *b"00.00.0000";
    date[..2].copy_from_slice(&stamp[4..6]);
    date[3..5].copy_from_slice(&stamp[6..8]);
    date[6..].copy_from_slice(&stamp[8..]);
    let day = fields.next()? == "above_horizon";
    let rates = [fields.next()?, fields.next()?];
    let keep_rates = rates == ["keep", "keep"];
    let wan = rates.map(|v| value(v, 9999.9));
    let status = match fields.next()? {
        "headset" => 2,
        "hold" => 3,
        "disabled" => 4,
        "without" | "empty" => 1,
        "unclear" => 5,
        _ => 0,
    };
    let session = fields.next()?;
    let total = hm(fields.next()?).unwrap_or(*b"--:--");
    let mut range = Data::OFF.range;
    let mut last_date = Data::OFF.last_date;
    let reported = if let Some(sec) = session.strip_prefix('s') {
        Some(sec.parse::<u32>().ok()?)
    } else if let Some(min) = session.strip_prefix('a') {
        Some(min.parse::<u32>().ok()?.checked_mul(60)?)
    } else {
        None
    };
    let active = meeting == 2 || reported.is_some() || status == 2;
    let elapsed = reported.unwrap_or(0);
    if active {
        range[..8].copy_from_slice(&duration(elapsed));
    } else if session.len() == 12 && session.as_bytes().iter().all(u8::is_ascii_digit) {
        let p = session.as_bytes();
        range = [
            p[4], p[5], b':', p[6], p[7], b'/', p[8], p[9], b':', p[10], p[11],
        ];
        last_date = [p[0], p[1], b'.', p[2], p[3], b'.'];
    }
    let mood = Mood::parse(fields.next().unwrap_or("n"));
    let mut rem = [""; 4];
    let mut rem_count = 0usize;
    for field in fields {
        if rem_count >= rem.len() {
            return None;
        }
        rem[rem_count] = field;
        rem_count += 1;
    }
    let mut widget_profile = crate::widgets_v2::WidgetProfile::default_profile();
    let mut prefix = rem_count;
    if rem_count > 0 {
        let last = rem[rem_count - 1];
        let widget_candidate = last.contains('=')
            || last.contains(':')
            || last.contains(',')
            || last == "-"
            || (last.is_empty() && (rem_count >= 3 || (rem_count == 2 && !rem[0].is_empty())));
        if widget_candidate {
            widget_profile = crate::widgets_v2::parse_segment(last)?;
            prefix -= 1;
        }
    }
    let mut signals = 0u32;
    let mut needs = None;
    let bonus_seconds = if prefix == 3 {
        prefix -= 1;
        let value = rem[2].strip_prefix('b')?;
        let value = if let Some((duration, encoded)) = value.split_once('~') {
            let digits: &[u8; 5] = encoded.as_bytes().try_into().ok()?;
            if !digits.iter().all(u8::is_ascii_hexdigit) {
                return None;
            }
            needs =
                Some(digits.map(|b| {
                    ((char::from(b).to_digit(16).unwrap_or_default() * 100 + 7) / 15) as u8
                }));
            duration
        } else {
            value
        };
        if !value.bytes().all(|v| v.is_ascii_digit()) {
            return None;
        }
        value
            .parse::<u16>()
            .ok()
            .filter(|v| (1..=900).contains(v))?
    } else {
        Data::OFF.bonus_seconds
    };
    let room = if prefix != 0 && rem[0].starts_with('@') {
        let (theme, offset) = match rem[0].as_bytes().get(1) {
            Some(b'M') => (Theme::Mountains, 2),
            Some(b'P') => (Theme::Retreat, 2),
            Some(b'O') => (Theme::Office, 2),
            Some(b'D') => (Theme::Sign, 2),
            _ => (Theme::City, 1),
        };
        let [phase @ b'0'..=b'4', weather, ..] = rem[0].as_bytes()[offset..] else {
            return None;
        };
        let weather = Weather::parse(weather)?;
        rem[0] = &rem[0][offset + 2..];
        let warning = if let Some(rest) = rem[0].strip_prefix('~') {
            let digit @ b'1'..=b'3' = *rest.as_bytes().first()? else {
                return None;
            };
            rem[0] = &rest[1..];
            digit - b'0'
        } else if weather == Weather::Exceptional {
            2
        } else {
            0
        };
        let pollen = if let Some(rest) = rem[0].strip_prefix('.') {
            let digit @ b'1'..=b'3' = *rest.as_bytes().first()? else {
                return None;
            };
            rem[0] = &rest[1..];
            digit - b'0'
        } else {
            0
        };
        Some(Room {
            theme,
            pollen,
            warning,
            phase: phase - b'0',
            weather,
        })
    } else {
        None
    };
    let mut idle = None;
    if prefix != 0
        && room.is_some()
        && let Some(input) = rem[0].strip_prefix(',')
    {
        let (info, rest) = super::Idle::parse(input)?;
        if !active {
            idle = Some(info);
        }
        rem[0] = rest;
    }
    let mut speech = None;
    if prefix != 0
        && let Some(input) = rem[0].strip_prefix('$')
    {
        let (info, rest) = super::Speech::parse(input)?;
        rem[0] = rest;
        if !active {
            speech = Some(info);
        }
    }
    let internet_down = prefix != 0 && rem[0].starts_with('!');
    if internet_down {
        rem[0] = &rem[0][1..];
    }
    let holiday_mode = prefix != 0 && rem[0].starts_with('Z');
    if holiday_mode {
        rem[0] = &rem[0][1..];
    }
    let mut epoch_ms = 0u64;
    match prefix {
        0 => {}
        1 => {
            signals = parse_signals(rem[0])?;
        }
        2 => {
            signals = parse_signals(rem[0])?;
            epoch_ms = rem[1].parse::<u64>().ok()?.checked_mul(1000)?;
        }
        _ => return None,
    }
    Some((
        Data {
            online: true,
            speech,
            idle,
            room,
            internet_down,
            status,
            active,
            elapsed,
            mood,
            signals,
            total,
            last_date,
            range,
            day,
            meeting,
            clock,
            date,
            climate: [value(temp, 99.9), value(humidity, 100.)],
            wan,
            holiday_mode,
            bonus_seconds,
            needs,
            weather_tick: 0,
            epoch_ms,
            accessories: [0; 3],
            widgets: widget_profile,
        },
        keep_rates,
    ))
}

pub fn parse_react(req: &str, key: impl Into<super::PanelKey>) -> Option<Reaction> {
    if !authorized(req, key) {
        return None;
    }
    let line = req.lines().next()?;
    let rest = line
        .strip_prefix("POST /react/")?
        .strip_suffix(" HTTP/1.1")?;
    let mut parts = [""; 10];
    let mut it = rest.split('/');
    for slot in &mut parts {
        *slot = it.next()?;
    }
    if it.next().is_some() {
        return None;
    }
    Reaction::parse_tokens(&parts)
}

fn map_v2_err(e: V2ParseError) -> V2WireError {
    match e {
        V2ParseError::Malformed => V2WireError::Malformed,
        V2ParseError::Reject(r) => V2WireError::Reject(r),
    }
}

pub fn parse_v2_react(req: &str, key: impl Into<super::PanelKey>) -> Result<V2State, V2WireError> {
    if !authorized(req, key) {
        return Err(V2WireError::Forbidden);
    }
    let line = req.lines().next().ok_or(V2WireError::Malformed)?;
    let rest = line
        .strip_prefix("POST /v2/react/")
        .ok_or(V2WireError::Malformed)?
        .strip_suffix(" HTTP/1.1")
        .ok_or(V2WireError::Malformed)?;
    let mut parts = [""; 5];
    let mut it = rest.split('/');
    for slot in &mut parts {
        *slot = it.next().ok_or(V2WireError::Malformed)?;
    }
    if it.next().is_some() {
        return Err(V2WireError::Malformed);
    }
    parse_simple_react(&parts).map_err(map_v2_err)
}

pub fn parse_v2_state_body(body: &str) -> Result<V2State, V2WireError> {
    parse_pipe_state(body).map_err(map_v2_err)
}

pub fn parse_v2_state(req: &str, key: impl Into<super::PanelKey>) -> Result<V2State, V2WireError> {
    if !authorized(req, key) {
        return Err(V2WireError::Forbidden);
    }
    let (head, body) = req.split_once("\r\n\r\n").ok_or(V2WireError::Malformed)?;
    let mut lines = head.lines();
    let first = lines.next().ok_or(V2WireError::Malformed)?;
    if first != "POST /v2/state HTTP/1.1" {
        return Err(V2WireError::Malformed);
    }
    let mut content_length: Option<usize> = None;
    let mut content_type_ok = true;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let k = k.trim();
            let v = v.trim();
            if k.eq_ignore_ascii_case("Content-Length") {
                content_length = v.parse::<usize>().ok();
                if content_length.is_none() {
                    return Err(V2WireError::Malformed);
                }
            } else if k.eq_ignore_ascii_case("Content-Type") {
                content_type_ok =
                    v.len() >= 10 && v.as_bytes()[..10].eq_ignore_ascii_case(b"text/plain");
            }
        }
    }
    if !content_type_ok {
        return Err(V2WireError::Malformed);
    }
    if let Some(len) = content_length
        && len != body.len()
    {
        return Err(V2WireError::Malformed);
    }
    if body.len() > 1024 {
        return Err(V2WireError::Reject(
            crate::animation::V2Reason::LimitExceeded,
        ));
    }
    parse_pipe_state(body).map_err(map_v2_err)
}

fn parse_signals(s: &str) -> Option<u32> {
    let mut bits = 0;
    for c in s.chars() {
        let signal = crate::pet::Context::signal_from_char(c)?;
        if bits & 0xf000 != 0 && signal & 0xf000 != 0 {
            return None;
        }
        bits |= signal;
    }
    Some(bits)
}

#[test]
fn holiday_signal() {
    assert_eq!(parse_signals("rCk"), Some(0x3011));
    assert_eq!(parse_signals("viC"), Some(0x13008));
    assert_eq!(parse_signals("AB"), None);
    assert_eq!(parse_signals("M"), None);
}

#[test]
fn live_payload() {
    let line = "POST /21.77/on/42.61/181923122026/below_horizon/34.3/unknown/disabled/231208590951/69 HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let (d, keep) = parse(line, "k").unwrap();
    assert!(!keep);
    assert!(
        parse(&line.replace("34.3/unknown", "keep/keep"), "k")
            .unwrap()
            .1
    );
    assert!(parse(line, "bad").is_none());
    assert_eq!(d.meeting, 2);
    assert!(!d.day);
    assert_eq!(&d.clock, b"18:19");
    assert_eq!(&d.date, b"23.12.2026");
    assert_eq!(d.climate, [*b" 21,8 ", *b" 42,6 "]);
    assert_eq!(d.wan, [*b" 34,3 ", MISSING]);
    assert_eq!(value("9999.9", 9999.9), *b"9999,9");
    assert!(d.active);
    assert_eq!(&d.range[..8], b"00:00:00");
    assert_eq!(
        &parse(&line.replace("/on/", "/off/"), "k").unwrap().0.range,
        b"08:59/09:51"
    );
    assert_eq!(&d.total, b"01:09");
    let (ongoing, _) = parse(&line.replace("231208590951", "a13"), "k").unwrap();
    assert_eq!(&ongoing.range[..8], b"00:13:00");
    assert_eq!(d.signals, 0);
    let (sig, _) = parse(&line.replace("/69 HTTP", "/69/n/rp HTTP"), "k").unwrap();
    assert_eq!(
        sig.signals,
        crate::pet::Context::RAIN | crate::pet::Context::PARCEL
    );
    let (empty, _) = parse(&line.replace("/69 HTTP", "/69/n/ HTTP"), "k").unwrap();
    assert_eq!(empty.signals, 0);
    assert!(parse(&line.replace("/69 HTTP", "/69/n/z HTTP"), "k").is_none());
    assert!(super::theme_tap(300, 450));
    assert!(!super::theme_tap(10, 20));
}

#[test]
fn react_payload() {
    let req = "POST /react/happy/wave/80/0/none/round/fish/cream/fluffy/short HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let r = super::parse_react(req, "k").unwrap();
    assert_eq!(r.emotion.as_str(), "happy");
    assert_eq!(r.action.as_str(), "wave");
    assert_eq!((r.intensity, r.duration_ms), (80, 0));
    assert_eq!(
        (
            r.hat.as_str(),
            r.glasses.as_str(),
            r.item.as_str(),
            r.fur.as_str(),
            r.build.as_str(),
            r.tail.as_str()
        ),
        ("none", "round", "fish", "cream", "fluffy", "short")
    );
    assert!(super::parse_react(req, "bad").is_none());
    assert!(super::parse_react(&req.replace("HTTP/1.1", "HTTP/1.0"), "k").is_none());
    assert!(super::parse_react(&req.replace("/react/", "/state/"), "k").is_none());
    let clamped = super::parse_react(
        "POST /react/sad/auto/150/999999/none/none/none/orange/normal/classic HTTP/1.1\r\nX-Panel-Key: k\r\n",
        "k",
    )
    .unwrap();
    assert_eq!((clamped.intensity, clamped.duration_ms), (100, 600_000));
}

#[test]
fn payload_stamp_and_epoch() {
    let base = "POST /21/on/42/181923122026/below_horizon/34/3/disabled/s1/69/n HTTP/1.1\r\nX-Panel-Key: k\r\n";
    assert_eq!(parse(base, "k").unwrap().0.epoch_ms, 0);
    let stamp = |s: &str| parse(&base.replace("181923122026", s), "k");
    assert!(stamp("241923122026").is_none());
    assert!(stamp("186023122026").is_none());
    assert!(stamp("181932122026").is_none());
    assert!(stamp("181923132026").is_none());
    assert!(stamp("181900122026").is_none());
    assert!(stamp("181929022025").is_none());
    assert!(stamp("181929022024").is_some());
    assert!(stamp("181931122026").is_some());
    assert!(stamp("181923122000").is_some());
    assert!(stamp("181923122200").is_some());
    assert!(stamp("181929022000").is_some());
    assert!(stamp("181929022200").is_none());
    assert!(stamp("181923121999").is_none());
    assert!(stamp("181923122201").is_none());

    let with_epoch = "POST /21/on/42/181923122026/below_horizon/34/3/disabled/s1/69/n/rp/1700000000 HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let (d, _) = parse(with_epoch, "k").unwrap();
    assert_eq!(d.epoch_ms, 1_700_000_000_000);
    assert_eq!(d.bonus_seconds, 60);
    let custom = |s: &str| {
        parse(
            &with_epoch.replace(" HTTP", &format!("/{s}/0=clock:1819 HTTP")),
            "k",
        )
        .map(|(d, _)| d.bonus_seconds)
    };
    assert_eq!(custom("b125"), Some(125));
    for invalid in ["b0", "b901", "b-1", "b+2", "b", "12"] {
        assert_eq!(custom(invalid), None);
    }
    assert_eq!(d.wall_ms(), Some(1_700_000_000_000));
    assert_ne!(parse(base, "k").unwrap().0.wall_ms(), None);

    let epoch = |s: &str| {
        parse(
            &base.replace("/69/n HTTP", &format!("/69/n//{s} HTTP")),
            "k",
        )
        .map(|(d, _)| d.epoch_ms)
    };
    assert_eq!(epoch("1700000000"), Some(1_700_000_000_000));
    assert_eq!(epoch(""), None);
    assert_eq!(epoch("-1"), None);
    assert_eq!(epoch("abc"), None);
    assert_eq!(epoch("18446744073709552"), None);
    assert_eq!(epoch("18446744073709551"), Some(18_446_744_073_709_551_000));
    assert_eq!(
        parse(&base.replace("/69/n HTTP", "/69/n/rp/1700000000 HTTP"), "k")
            .unwrap()
            .0
            .epoch_ms,
        1_700_000_000_000
    );
    assert!(
        parse(
            &base.replace("/69/n HTTP", "/69/n/rp/1700000000/1 HTTP"),
            "k"
        )
        .is_none()
    );
}

#[test]
fn room_prefix_is_optional_and_independent_of_signals() {
    let parse_room = |flags: &str| {
        let line = std::format!(
            "POST /21/off/42/181923122026/below_horizon/34/7/disabled/-/69/n/{flags}/1798095000/b120/2=room_status:WIFI_RSSI HTTP/1.1\r\nX-Panel-Key: k\r\n"
        );
        parse(&line, "k").map(|(data, _)| data)
    };
    let classic = parse_room("!Zr").unwrap();
    assert_eq!(classic.room, None);
    for phase in 0..5 {
        for &weather in b"SPCRNFLWTMHDBVE" {
            let input = std::format!("@{phase}{}!Zr", char::from(weather));
            let room = Room {
                theme: Theme::City,
                pollen: 0,
                warning: if weather == b'E' { 2 } else { 0 },
                phase,
                weather: Weather::parse(weather).unwrap(),
            };
            for (prefix, theme) in [
                ("@P", Theme::Retreat),
                ("@O", Theme::Office),
                ("@D", Theme::Sign),
            ] {
                assert_eq!(
                    parse_room(&input.replace("@", prefix)).unwrap().room,
                    Some(Room { theme, ..room })
                );
            }
            let alpine = parse_room(&input.replace("@", "@M")).unwrap();
            assert_eq!(
                alpine.room,
                Some(Room {
                    theme: Theme::Mountains,
                    ..room
                })
            );
            assert_eq!(
                parse_room(&input),
                Some(Data {
                    room: Some(room),
                    ..classic
                })
            );
        }
    }
    for level in 1..=3 {
        let d = parse_room(&std::format!("@4R~{level}!Zr")).unwrap();
        assert_eq!(d.room.unwrap().warning, level);
        assert!(d.internet_down && d.holiday_mode);
    }
    for level in 1..=3 {
        let d = parse_room(&std::format!("@1S~2.{level}!Zr")).unwrap();
        assert_eq!(d.room.unwrap().pollen, level);
        assert!(d.internet_down && d.holiday_mode);
    }
    for flags in ["@1S.", "@1S.0", "@1S.4", "@1S.1.2"] {
        assert!(parse_room(flags).is_none());
    }
    assert_eq!(parse_room("@4R").unwrap().signals, 0);
    for invalid in [
        "@", "@0", "@5S", "@4R~0", "@4R~4", "@4R~", "@M1S.4", "@M5S", "@M", "@M2", "@☀", "@4é",
        "@4s", "@4X", "@4S@0S", "!@2T", "Z@3R",
    ] {
        assert!(parse_room(invalid).is_none(), "{invalid}");
    }
}
