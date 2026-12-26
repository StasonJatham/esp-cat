use esp_cat::notice::Contact;
use esp_cat::notice::Presentation;

#[test]
fn no_inbox_on_panel_and_no_text_behind_badge() {
    assert!(size_of::<Presentation>() <= 224 + 2 * size_of::<esp_cat::notice::Notice>());
    let mut panel = Presentation::new();
    assert_eq!(panel.command("?", 0).unwrap().status, "empty");
    let payload = "17|2|1500|1|Gruß | 23°C";
    assert_eq!(panel.command(payload, 100).unwrap().status, "showing");
    assert_eq!(panel.command(payload, 200).unwrap().remaining_ms, 1400);
    let badge = panel.update(600, true);
    assert!(badge.message.is_none());
    assert_eq!(badge.count, 2);
    assert_eq!(panel.command("?", 5000).unwrap().remaining_ms, 1000);
    assert_eq!(panel.command(payload, 5100).unwrap().status, "blocked");
    assert!(panel.update(5250, false).message.is_none());
    assert_eq!(panel.command("?", 5251).unwrap().status, "ready");
    assert_eq!(panel.command(payload, 6000).unwrap().remaining_ms, 1000);
    assert!(panel.update(6999, false).message.is_some());
    assert_eq!(panel.wait_ms(6999), 1);
    assert!(panel.update(7000, false).message.is_none());
    assert_eq!(panel.command(payload, 7100).unwrap().status, "expired");
    assert_eq!(panel.command("18|2|0|0|", 7110).unwrap().status, "badge");
    assert!(!panel.tap(300, 450));
    assert!(panel.tap(255, 208));
    assert_eq!(panel.command("?", 7200).unwrap().status, "open");
    assert!(panel.update(7300, false).message.is_none());
    panel.command("19|2|1500|1|Gruß", 7400).unwrap();
    assert!(panel.tap(92, 225));
    assert_eq!(panel.command("?", 7500).unwrap().status, "later");
    assert!(panel.update(7550, false).message.is_none());
    panel.command("20|2|1500|1|Gruß", 7600).unwrap();
    assert!(panel.tap(92, 380));
    assert_eq!(panel.command("?", 7650).unwrap().status, "read");
    let badge = panel.update(7700, false);
    assert_eq!(badge.count, 1);
    assert!(badge.message.is_none());
    panel.command("21|1|500|0|Timed", 7800).unwrap();
    assert_eq!(panel.update(8300, false).count, 0);
    assert_eq!(panel.command("0", 8300).unwrap().id, 0);
}

#[test]
fn interrupted_delivery_and_malformed_commands_never_reveal_text() {
    let mut panel = Presentation::new();
    panel.update(0, true);
    assert_eq!(
        panel.command("7|1|3000|0|Hello", 0).unwrap().status,
        "blocked"
    );
    for invalid in [
        "7|1|0|1|hi",
        "0|1|1|0|hi",
        "8|0|1|0|hi",
        "8|5|100|0|hi",
        "8|1|86400001|1|h",
        "8|1|2|2|h",
        "8|1|2|1| ",
        "8|1|2|1|x\ny",
        "8|1|2|1|🛸",
    ] {
        assert!(panel.command(invalid, 5).is_none());
    }
    assert!(panel.update(1000, false).message.is_none());
    assert_eq!(panel.command("?", 2000).unwrap().remaining_ms, 3000);
}

#[test]
fn every_length_wraps_without_losing_characters() {
    let mut panel = Presentation::new();
    for size in 1..=150 {
        let text: String = "abcdefg hi jklm nopqrstuvwxyz"
            .chars()
            .cycle()
            .take(size)
            .collect();
        panel
            .command(&format!("{size}|1|1000|0|{text}"), 0)
            .unwrap();
        let notice = panel.update(0, false).message.unwrap();
        let bytes: Vec<_> = notice
            .lines
            .iter()
            .flatten()
            .copied()
            .filter(|b| *b != b' ')
            .collect();
        assert_eq!(bytes, text.replace(' ', "").as_bytes());
    }
    for c in ["X", "€"] {
        assert!(
            panel
                .command(&format!("555|1|86400000|0|{}", c.repeat(150)), 1)
                .is_some()
        );
        assert!(
            panel
                .command(&format!("556|1|86400000|0|{}", c.repeat(151)), 1)
                .is_none()
        );
    }
}
#[test]
fn raw_touch_hits_visible_controls_once_and_survives_badge_handoff() {
    let mut panel = Presentation::new();
    let mut touch = esp_cat::notice::Touch::default();
    let later = [0, 1, 0x80, 92, 0, 248, 0, 0];
    let badge = [0x10, 1, 0, 255, 0, 208, 0, 0];
    let read = [0, 1, 0, 92, 1, 127, 0, 0];
    assert!(!panel.watching_touch());
    panel.command("1|1|5000|1|Test", 0).unwrap();
    for (i, sample) in [later, badge, read].into_iter().enumerate() {
        let watching = panel.watching_touch();
        assert!(watching);
        let Contact::Down(x, y) = touch.sample(sample) else {
            panic!()
        };
        assert!(panel.tap(x, y));
        assert_eq!(touch.sample(sample), Contact::Move(x, y));
        assert_eq!(touch.sample([0x10, 1, 0x40, 92, 0, 248, 0, 0]), Contact::Up);
        match i {
            0 => assert_eq!(panel.command("?", 50).unwrap().status, "later"),
            1 => {
                assert_eq!(panel.command("2|1|0|0|", 100).unwrap().status, "open");
                panel.command("3|1|5000|1|Test", 200).unwrap();
            }
            _ => assert_eq!(panel.command("?", 300).unwrap().status, "read"),
        }
    }
    assert!(!panel.watching_touch());
    assert_eq!(touch.sample([0, 1, 1, 64, 0, 0, 0, 0]), Contact::Cancel);
}

#[test]
fn badge_accepts_touch_without_suspending_background_animation() {
    let mut panel = Presentation::new();
    panel.command("1|1|0|0|", 0).unwrap();
    assert!(panel.watching_touch());
    assert!(!panel.showing());
    let mut touch = esp_cat::notice::Touch::default();
    assert!(!touch.needs_poll());
    let Contact::Down(x, y) = touch.sample([0, 1, 0, 255, 0, 208, 0, 0]) else {
        panic!()
    };
    assert!(panel.tap(x, y));
    assert!(touch.needs_poll());
    assert_eq!(touch.sample([0; 8]), Contact::Up);
    assert!(!touch.needs_poll());
    panel.command("2|1|5000|1|Notice", 100).unwrap();
    assert!(panel.showing());
    assert!(!touch.needs_poll());
    panel.update(5100, false);
    assert!(panel.watching_touch());
    assert!(!panel.showing());
}

#[test]
fn page_navigation_is_bounded_and_defers_to_meeting() {
    let mut panel = Presentation::new();
    for invalid in [
        "p16:1:2:0:0|bad",
        "p15:0:2:0:0|bad",
        "p15:3:2:0:0|bad",
        "p15:1:2:1:1|bad",
        "p15:1:2:2:0|bad",
        "p15:1:2:0:0|1234567890123456789012",
        "p15:1:2:0:0|a\nb\nc\nd\ne\nf\ng",
    ] {
        assert!(panel.command(&format!("1|1|30000|{invalid}"), 0).is_none());
    }
    let first = "1|1|30000|p15:1:3:1:2|Paul 📰\n😸 🚀 |;:€";
    panel.command(first, 0).unwrap();
    let msg = panel.update(0, false).message.unwrap();
    assert_eq!(
        (msg.page, msg.total, msg.rows, msg.emphasis, msg.secondary),
        (1, 3, 2, 1, 2)
    );
    assert!(panel.tap(139, 215));
    assert_eq!(panel.command("?", 1000).unwrap().status, "showing");
    assert!(panel.tap(139, 418));
    assert_eq!(panel.command("?", 2000).unwrap().status, "next");
    assert_eq!(panel.command(first, 2001).unwrap().status, "next");
    panel.command("2|1|28000|p15:2:3:0:0|Second", 2002).unwrap();
    assert!(panel.tap(139, 215));
    assert_eq!(panel.command("?", 2003).unwrap().status, "prev");
    assert!(panel.update(2004, true).message.is_none());
    assert_eq!(panel.command("?", 2005).unwrap().status, "blocked");
    panel.update(2200, false);
    panel.command("2|1|27000|p1:2:3:0:0|Second", 2200).unwrap();
    assert!(panel.tap(139, 418));
    assert!(panel.tap(92, 225));
    assert_eq!(panel.command("?", 2210).unwrap().status, "showing");
    assert!(panel.tap(92, 380));
    assert_eq!(panel.command("?", 2220).unwrap().status, "read");
}

#[test]
fn short_tap_after_redraw_and_ok_while_previous_page_is_pending() {
    let mut panel = Presentation::new();
    assert_eq!(panel.poll_interval(false), None);
    panel.command("1|1|0|0|", 0).unwrap();
    assert_eq!(panel.poll_interval(false), Some(100));
    panel.command("2|1|30000|p12:2:2:0:0|Second", 1).unwrap();
    assert_eq!(panel.poll_interval(false), Some(12));
    let mut touch = esp_cat::notice::Touch::default();
    let Contact::Down(x, y) = touch.sample([0, 1, 128, 138, 0, 225, 0, 0]) else {
        panic!()
    };
    assert!(panel.tap(x, y));
    assert!(panel.update(25, false).message.unwrap().turning);
    assert_eq!(panel.command("?", 26).unwrap().status, "prev");
    assert_eq!(touch.sample([0; 8]), Contact::Up);
    let Contact::Down(x, y) = touch.sample([0, 1, 128, 92, 1, 127, 0, 0]) else {
        panic!()
    };
    assert!(panel.tap(x, y));
    assert_eq!(panel.command("?", 75).unwrap().status, "read");
    assert!(panel.update(76, false).message.is_none());
}

#[test]
fn page_text_is_an_extended_target_but_never_acknowledges() {
    for (x, y, expected) in [
        (202, 75, "prev"),
        (445, 120, "next"),
        (291, 185, "prev"),
        (360, 181, "next"),
        (383, 235, "read"),
    ] {
        let mut panel = Presentation::new();
        panel.command("1|1|30000|p12:2:3:0:0|Test", 0).unwrap();
        assert!(panel.tap(319 - y, x));
        assert_eq!(panel.command("?", 1).unwrap().status, expected);
    }
}

#[test]
fn adjacent_pages_turn_locally_until_ha_supplies_the_next_window() {
    let mut panel = Presentation::new();
    panel.command("14|1|30000|p15:1:4:0:0|Eins", 0).unwrap();
    panel.command("+14|30000|p15:2:4:1:0|Zwei 😺", 1).unwrap();
    assert!(panel.tap(139, 420));
    let second_view = panel.update(3, false);
    let second = second_view.message.unwrap();
    assert_eq!(
        (second.page, second.emphasis, second.turning),
        (2, 1, false)
    );
    assert_eq!(second.lines[0][0], b'Z');
    assert!(panel.tap(139, 223));
    assert_ne!(second_view.stamp(), panel.update(4, false).stamp());
    assert_eq!(panel.update(4, false).message.unwrap().page, 1);
    assert!(panel.tap(139, 420));
    let status = panel.command("?", 1000).unwrap();
    assert_eq!(
        (status.status, status.page, status.remaining_ms),
        ("showing", 2, 29000)
    );
    panel.command("+14|29000|p15:3:4:0:1|Drei", 1001).unwrap();
    assert!(panel.tap(139, 420));
    assert_eq!(panel.update(1010, false).message.unwrap().secondary, 1);
    assert!(panel.tap(96, 380));
    let read = panel.command("+14|27000|p15:4:4:0:0|Vier", 2000).unwrap();
    assert_eq!((read.status, read.page), ("read", 3));
    assert!(panel.update(2100, false).message.is_none());
}

#[test]
fn cache_is_bounded_and_invalidated_on_meeting_and_message_change() {
    let mut panel = Presentation::new();
    let mut now = 0;
    for id in 1..=4 {
        let msg = format!("{id}|1|60000|p15:1:3:0:0|Hallo");
        panel.command(&msg, now).unwrap();
        panel.command("+99|10000|p15:2:3:0:0|Alt", now).unwrap();
        panel
            .command(&format!("+{id}|60000|p15:2:3:0:0|Welt"), now)
            .unwrap();
        if id % 2 == 0 {
            panel.update(now + 1, true);
            panel.update(now + 2, false);
            panel.command(&msg, now + 3).unwrap();
            assert!(panel.tap(139, 420));
            assert_eq!(panel.command("?", now + 5).unwrap().status, "next");
        } else {
            for turn in 0..10000 {
                let right = turn % 2 == 0;
                assert!(panel.tap(139, if right { 420 } else { 222 }));
                assert_eq!(
                    panel.update(now, false).message.unwrap().page,
                    if right { 2 } else { 1 }
                );
            }
        }
        now += 10;
    }
    println!(
        "presentation={} notice={}",
        size_of::<Presentation>(),
        size_of::<esp_cat::notice::Notice>()
    );
}
