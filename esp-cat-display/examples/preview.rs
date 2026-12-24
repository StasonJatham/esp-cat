use esp_cat::pet::{Frame, Id};
use esp_cat::screen;
use esp_cat::state;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().map(String::as_str).unwrap_or("preview.ppm");
    let scene = args.get(1).map(String::as_str).unwrap_or("work");
    let frame = args.get(2).and_then(|v| v.parse::<u8>().ok()).unwrap_or(0);
    let mood = match scene {
        "meeting" => "n",
        "door" => "d",
        "guard" => "g",
        "cold" => "c",
        "gain" => "q3-12732-24",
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
    let mut d = state::parse(&req, "k").expect("invalid preview data").0;
    if matches!(scene, "wifi" | "visitor" | "weather" | "offline") {
        d.widgets = esp_cat::widgets_v2::parse_segment(if matches!(scene, "weather" | "offline") {
            "1=calendar:WXP9_BERLIN,2=room_status:WIFI_RSSI"
        } else {
            "2=room_status:WIFI_RSSI"
        })
        .unwrap();
        screen::set_wifi_rssi(-61);
    }
    d.internet_down = scene == "offline";
    let id = match scene {
        "offline" => Id::Disconnected,
        "meeting" => Id::Meeting,
        "door" => Id::Door,
        "christmas" => Id::Christmas,
        "bloom" => Id::Bloom,
        "crescent" => Id::Crescent,
        "candle" => Id::Candle,
        "lotus" => Id::Lotus,
        "lantern" => Id::Lantern,
        "diya" => Id::Diya,
        "harvest" => Id::Harvest,
        "quiet" => Id::Quiet,
        "confetti" => Id::Confetti,
        "starry" => Id::Starry,
        "evergreen" => Id::Evergreen,
        "snow" => Id::Snow,
        "sun" => Id::Sun,
        "overcast" => Id::Overcast,
        "warm" => Id::Warm,
        "frost" => Id::Frost,
        "rain" => Id::Rain,
        "heat" => Id::Heat,
        "guard" => Id::Guard,
        "cold" => Id::Cold,
        "gain" | "stock" => Id::Gain,
        "coffee" => Id::Coffee,
        "espresso" => Id::Espresso,
        "latte" => Id::Latte,
        "sleep" => Id::Sleep,
        "lunch" => Id::Lunch,
        "laptop" => Id::Work,
        _ => esp_cat::animation::lookup_animation(scene)
            .map(|i| esp_cat::animation::V2_ANIMATIONS[i as usize].clip)
            .unwrap_or(Id::Work),
    };
    let id = if d.active { Id::Meeting } else { id };
    let frame = Frame {
        id,
        index: frame % id.spec().frames,
    };
    let mut panel = screen::ViewState::dashboard(d, d.day, frame);
    let video: Option<screen::DoorFrame> = (scene == "visitor").then(|| {
        core::array::from_fn(|i| {
            let plane = screen::DOOR_WIDTH * screen::DOOR_HEIGHT;
            if i < plane {
                (32 + (i % screen::DOOR_WIDTH) * 190 / screen::DOOR_WIDTH) as u8
            } else {
                128
            }
        })
    });
    let video = panel.visitor(video.as_ref().map(|pixels| pixels.as_slice()));
    let mut img = vec![0u8; 960 * 320 * 3];
    for day in [false, true] {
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
            if let Some(video) = video {
                screen::door_column(video, x, &mut col, &mut [usize::MAX; 12]);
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
    std::fs::write(out, ppm).unwrap();
    println!("wrote {out}");
}
