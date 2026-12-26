use esp_cat::{
    animation::parse_pipe_state,
    notice::Presentation,
    state::{self, Speech},
};
use std::fmt::Write;

fn speech(payload: &str, meeting: &str) -> Option<Speech> {
    let request = format!(
        "POST /21/{meeting}/42/151923122026/below_horizon/34/7/disabled/-/69/n/@1S${payload}./1798095000 HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    state::parse(&request, "k")?.0.speech
}

#[test]
fn ten_thousand_utf8_round_trips() {
    let chars: Vec<_> = ('!'..='~')
        .chain(
            include_str!("../../docs/presentation-glyphs.txt")
                .trim()
                .chars(),
        )
        .collect();
    let mut panel = Presentation::new();
    for i in 0..10000 {
        let a = chars[i % chars.len()];
        let b = chars[(i / chars.len() + i) % chars.len()];
        let text = format!("{a},:|;.%/{i}{b}");
        let mut hex = String::new();
        for byte in text.bytes() {
            write!(hex, "{byte:02x}").unwrap();
        }
        let flag = i % 4;
        let speech_wire = format!("{flag}{hex}");
        let s = speech(&speech_wire, "off").unwrap();
        assert_eq!(s.touch, flag >= 2);
        assert_eq!(Some(s), speech(&speech_wire.to_ascii_uppercase(), "off"));
        let bubble =
            format!("v2|happy|dance|85|0|120|-|-|-|bubblehex:speech,pixel,-,{hex},-,-|-|-|85|1000");
        assert_eq!(
            parse_pipe_state(&bubble).unwrap().bubble.text.as_str(),
            text
        );
        let id = i + 1;
        panel
            .command(&format!("{id}|1|5000|p15:1:2:1:0|{text}"), 0)
            .unwrap();
        let notice = panel.update(0, false).message.unwrap();
        assert_eq!(&notice.lines[0][1..8], b",:|;.%/");
        assert!(speech(&format!("{speech_wire}f"), "off").is_none());
        assert!(speech(&format!("{flag}{hex}ff"), "off").is_none());
        assert!(
            panel
                .command(&format!("{id}|1|5000|p15:1:2:1:0|{text}🛸"), 0)
                .is_none()
        );
        assert_eq!(panel.update(0, false).message.unwrap().lines, notice.lines);
    }
}

#[test]
fn speech_enforces_boundaries_and_preemption() {
    let max = format!("0{}", "f09f9a80".repeat(6));
    assert!(speech(&max, "off").is_some());
    assert!(speech(&max, "on").is_none());
    assert!(speech(&format!("{max}41"), "off").is_none());
    for bad in [
        "",
        "0",
        "441",
        "020",
        "0ff",
        "0c0af",
        "0f09f9bb8",
        "04100",
        "0,41",
        "041|42",
        "004",
        "0zz",
    ] {
        assert!(speech(bad, "off").is_none(), "{bad}");
    }
}
