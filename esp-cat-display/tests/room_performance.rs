use esp_cat::{
    pet::Engine,
    screen::{DirtyColumns, LivePet, STRIP_BYTES, ViewState, column_widgets},
    state,
};
#[test]
fn continuous_window_matches_full_and_uncached_columns() {
    let path = "POST /21/off/42/151923122026/below_horizon/34/7/disabled/231210301055/69/n/@1SZ/1798095000/0=clock:1519,1=calendar:WXR5_BERLIN,2=room_status:WIFI_RSSI,3=pet:-,4=meeting:- HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let d = state::parse(path, "k").unwrap().0;
    let mut saved = 0;
    for (seed, theme) in [8, 35, 9, 43, 22].into_iter().zip([
        state::Theme::City,
        state::Theme::Mountains,
        state::Theme::Office,
        state::Theme::Retreat,
        state::Theme::Sign,
    ]) {
        let mut d = d;
        d.room.as_mut().unwrap().theme = theme;
        let mut c = d.context();
        c.hour = if seed == 8 { 18 } else { 15 };
        c.signals = 0;
        let mut e = Engine::new(c, 0);
        e.set_theme(Some(theme));
        e.advance(c, 20000, seed);
        let mut v = ViewState::dashboard(d, false, e.frame);
        assert!(v.stable_room(&v));
        let mut interrupted = v;
        interrupted.data.active = true;
        assert!(!v.stable_room(&interrupted) && !interrupted.stable_room(&v));
        interrupted.data.active = false;
        interrupted.data.online = false;
        assert!(!interrupted.stable_room(&v));
        let mut pets = [LivePet::EMPTY, LivePet::EMPTY, LivePet::EMPTY];
        let mut pix = [vec![0; 480 * 320], vec![0; 480 * 320], vec![0; 480 * 320]];
        let mut bytes = [0; 3];
        let mut changed = 0;
        for i in 0..80u32 {
            let t = 20000 + 100 * u64::from(i);
            let prev = v;
            e.advance(c, t, (i + seed).wrapping_mul(2654435761));
            v.frame = e.frame;
            if let Some(room) = v.data.room.as_mut() {
                room.warning = if (20..40).contains(&i) { 2 } else { 0 };
                room.pollen = if (40..60).contains(&i) { 3 } else { 0 };
            }
            v.data.accessories = e.accessories(t);
            v.data.weather_tick = (i / 3) as u8;
            for (j, pet) in pets.iter_mut().enumerate() {
                let mut dirty = if i == 0 || j == 2 {
                    DirtyColumns::all()
                } else {
                    DirtyColumns::between_refs(&prev, &v)
                };
                pet.prepare(&v, e.display_composition(t).as_ref(), &mut dirty);
                let sent = pet.update_room(&v, dirty, &mut pix[j], &mut [0; 320], j == 0);
                if let Some(s) = sent.single_window() {
                    bytes[j] += (s.end - s.start) * STRIP_BYTES;
                    if j == 0 {
                        changed += 1;
                    }
                }
            }
            if i % 10 == 0 {
                for (x, col) in pix[0].chunks_exact(320).enumerate() {
                    let mut reference = [0; 320];
                    let mut cache = [usize::MAX; 12];
                    column_widgets(
                        &v.data,
                        v.day,
                        x,
                        &mut reference,
                        &mut cache,
                        v.frame,
                        &v.widgets,
                    );
                    pets[0].column(&v, x, &mut reference, &mut cache);
                    assert!(
                        col == reference,
                        "{theme:?} step {i} x {x} {:?} {:?} {:?}",
                        v.frame,
                        col.iter()
                            .zip(reference)
                            .enumerate()
                            .find(|(_, (a, b))| **a != *b),
                        pix[0] == pix[2]
                    );
                }
            }
            assert!(pix[0] == pix[1]);
            assert!(pix[0] == pix[2], "seed {seed} step {i}");
        }
        saved += bytes[0] - bytes[1];
        println!("seed {seed} writes {changed} bytes {bytes:?}");
    }
    assert!(saved > 0);
}
