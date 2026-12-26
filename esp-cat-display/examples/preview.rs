use esp_cat::pet::{ALL, Frame, Id};
use esp_cat::screen;
use esp_cat::state;

fn preview_frame(scene: &str, index: &str, meeting: bool) -> Result<Frame, String> {
    let clip = match scene {
        "offline" => Id::Disconnected,
        "stock" => Id::Gain,
        "weather" | "wifi" | "notice" | "badge" | "laptop" => Id::Work,
        _ => ALL
            .iter()
            .copied()
            .find(|id| id.name().eq_ignore_ascii_case(scene))
            .or_else(|| {
                let key = esp_cat::animation::lookup_animation(scene)?;
                Some(
                    esp_cat::animation::V2_ANIMATIONS
                        .get(usize::from(key))?
                        .clip,
                )
            })
            .ok_or_else(|| format!("Unknown preview scene: {scene}"))?,
    };
    let id = if meeting { Id::Meeting } else { clip };
    let index = index
        .parse::<u8>()
        .map_err(|_| format!("Invalid frame: {index}"))?;
    if index >= id.spec().frames {
        return Err(format!(
            "{id:?} frame {index} outside 0..{}",
            id.spec().frames
        ));
    }
    Ok(Frame { id, index })
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().map(String::as_str).unwrap_or("preview.ppm");
    let scene = args
        .get(1)
        .map_or("work", String::as_str)
        .to_ascii_lowercase();
    let scene = scene.as_str();
    let quiet = scene == "meeting-bell";
    let scene = if quiet { "meeting" } else { scene };
    let frame = args.get(2).map_or("0", String::as_str);
    let mood = match scene {
        "meeting" => "n",
        "door" => "d",
        "guard" => "g",
        "cold" => "c",
        "gain" | "stock" => "q3-12732-24",
        "loss" => "l3-12732-24",
        _ => "n",
    };
    let signals = match scene {
        "coffee" => "k",
        "espresso" => "e",
        "latte" => "l",
        _ => "",
    };
    let active = scene == "meeting";
    let mode = if active { "on" } else { "off" };
    let req = format!(
        "POST /21.77/{mode}/42.61/140023122026/above_horizon/34.3/7.8/disabled/-/69/{mood}/{signals} HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    let req = match std::env::var("ESP_CAT_PREVIEW_PATH") {
        Ok(path) => format!(
            "POST /{} HTTP/1.1\r\nX-Panel-Key: k\r\n",
            path.trim_start_matches('/')
        ),
        Err(_) => req,
    };
    let mut d = state::parse(&req, "k").ok_or("Invalid preview data")?.0;
    if !d.widgets.active {
        d.widgets =
            esp_cat::widgets_v2::parse_segment("1=calendar:WXP5_BERLIN,2=room_status:WIFI_RSSI")
                .ok_or("Invalid widget preview")?;
    }
    screen::set_wifi_rssi(-61);
    d.internet_down = scene == "offline";
    let frame = preview_frame(scene, frame, d.active)?;
    d.weather_tick = std::env::var("ESP_CAT_WEATHER_TICK").map_or(Ok(frame.index), |v| {
        v.parse().map_err(|_| "Invalid weather tick")
    })?;
    let mut panel = screen::ViewState::dashboard(d, d.day, frame);
    let mut video: Option<screen::DoorFrame> = matches!(scene, "visitor" | "doorbell").then(|| {
        core::array::from_fn(|i| {
            let plane = screen::DOOR_WIDTH * screen::DOOR_HEIGHT;
            if i < plane {
                (32 + (i % screen::DOOR_WIDTH) * 190 / screen::DOOR_WIDTH) as u8
            } else {
                128
            }
        })
    });
    if let (Some(pixels), Some(path)) = (&mut video, std::env::var_os("ESP_CAT_PREVIEW_YUV410")) {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        if bytes.len() != pixels.len() {
            return Err("Expected one 240x216 YUV410p frame".into());
        }
        pixels.copy_from_slice(&bytes);
    }
    let video = panel.visitor(video.as_ref().map(|pixels| pixels.as_slice()));
    let mut inbox = esp_cat::notice::Presentation::new();
    if matches!(scene, "notice" | "badge") {
        let text = args.get(3).map_or(
            "Die Waschmaschine ist fertig. Bitte die Wäsche aufhängen!",
            String::as_str,
        );
        if scene == "notice" {
            panel.data.room = None;
        }
        let command = std::env::var("ESP_CAT_PREVIEW_NOTICE")
            .unwrap_or_else(|_| format!("1|1|60000|1|{text}"));
        inbox.command(&command, 0).ok_or("Invalid notification")?;
    }
    let overlay = inbox.update(0, scene == "badge");
    let mut img = vec![0u8; 960 * 320 * 3];
    for day in [false, true] {
        panel.day = day;
        let mut pet = screen::LivePet::EMPTY;
        if let Ok(payload) = std::env::var("ESP_CAT_PREVIEW_STATE") {
            let state = esp_cat::animation::parse_pipe_state(&payload)
                .map_err(|_| "Invalid preview state")?;
            let context = panel.data.context();
            let mut engine = esp_cat::pet::Engine::new(context, 0);
            if engine.react_v2(state, 0) != esp_cat::animation::V2Outcome::Accepted {
                return Err("Rejected preview state".into());
            }
            engine.advance(context, 400, 42);
            panel.frame = engine.frame;
            pet.prepare(
                &panel,
                engine.v2_composition(400).as_ref(),
                &mut screen::DirtyColumns::all(),
            );
        } else if panel.data.speech.is_some() {
            pet.prepare(&panel, None, &mut screen::DirtyColumns::all());
        }
        if let Ok(ms) = std::env::var("ESP_CAT_VACUUM_MS") {
            panel.data.signals |= esp_cat::pet::Context::VACUUM;
            pet.prepare_at(
                &panel,
                None,
                &mut screen::DirtyColumns::all(),
                ms.parse().map_err(|_| "Invalid environment time")?,
            );
        }
        for x in 0..480 {
            let mut col = [0u16; 320];
            screen::column_widgets(
                &panel.data,
                day,
                x,
                &mut col,
                &mut [usize::MAX; 12],
                panel.frame,
                &panel.widgets,
            );
            pet.column(&panel, x, &mut col, &mut [usize::MAX; 12]);
            if let Some(video) = video {
                panel.video_layout().column(
                    video,
                    state::visitor::Format::Original,
                    x,
                    &mut col,
                    &mut [usize::MAX; 12],
                );
            }
            screen::notice_column(&overlay, day, x, &mut col, &mut [usize::MAX; 12]);
            if quiet {
                screen::Bell::at(
                    screen::Bell::DURATION.saturating_sub(u64::from(frame.index) * 90),
                )
                .0
                .column(day, x, &mut col, &mut [usize::MAX; 12]);
            }
            for (i, p) in col.iter().enumerate() {
                let v = p.swap_bytes();
                let j = ((319 - i) * 960 + x + 480 * day as usize) * 3;
                img[j] = (v >> 8) as u8 & 248;
                img[j + 1] = (v >> 3) as u8 & 252;
                img[j + 2] = (v << 3) as u8;
            }
        }
    }
    let mut ppm = b"P6\n960 320\n255\n".to_vec();
    ppm.extend_from_slice(&img);
    std::fs::write(out, ppm).map_err(|e| format!("{out}: {e}"))?;
    println!("wrote {out} ({:?} frame {})", frame.id, frame.index);
    Ok(())
}

#[test]
fn preview_resolves_the_catalogue_and_rejects_bad_requests() {
    for &id in ALL {
        let n = id.spec().frames;
        let last = preview_frame(id.name(), &(n - 1).to_string(), false).unwrap();
        assert_eq!((last.id, last.index), (id, n - 1));
        assert!(preview_frame(id.name(), &n.to_string(), false).is_err());
    }
    assert!(preview_frame("missing_scene", "0", false).is_err());
    assert!(preview_frame("door", "abc", false).is_err());
    assert_eq!(preview_frame("door", "0", true).unwrap().id, Id::Meeting);
    assert_eq!(
        preview_frame("crown_happy_dance", "0", false).unwrap().id,
        Id::ReactDance
    );
}
