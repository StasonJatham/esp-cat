use super::*;

#[test]
fn excited_celebrate_rich_state_runs_simultaneous_tracks_effects_and_transition() {
    let tracks = [
        Track::new(Target::Body, MotionKind::Bounce, 3, 120, 85, 0, 800),
        Track::new(Target::PawLeft, MotionKind::Wave, 3, 100, 80, 0, 700),
        Track::new(Target::Tail, MotionKind::Wag, 2, 110, 90, 0, 900),
        Track::new(Target::Head, MotionKind::Nod, 2, 100, 85, 60, 700),
    ];
    assert_eq!(Track::DEFAULT.repeat, 1);
    let base = Pose {
        eyes: Eyes::Happy,
        brow: Brow::Raised,
        look: CatLook {
            hat: Hat::Crown,
            glasses: Glasses::Shades,
            fur: Fur::Orange,
            build: Build::Fluffy,
            tail: TailStyle::Fluffy,
            mouth: Mouth::Smile,
            ears: Ears::Tufted,
            head: HeadShape::Fluffy,
            ..CatLook::DEFAULT
        },
        effects: [
            Effect::CoinRain,
            Effect::Sparkle,
            Effect::None,
            Effect::None,
        ],
        ..bob(0)
    };
    let base_img = render(base, 0);
    let mut changed_body = false;
    let mut changed_paw = false;
    let mut changed_tail = false;
    let mut changed_head = false;
    let mut frames = Vec::new();
    for t in [0u32, 200, 500, 800, 1100, 1400, 1800, 2400] {
        let p = apply_track_list(base, &tracks, t, 85, 100);
        if (p.y, p.x) != (base.y, base.x) {
            changed_body = true;
        }
        if p.paw_l > 0 || p.paw_r > 0 {
            changed_paw = true;
        }
        if p.tail != base.tail || p.tail_curl != base.tail_curl {
            changed_tail = true;
        }
        if (p.head_dy, p.ear_l, p.ear_r) != (base.head_dy, base.ear_l, base.ear_r) {
            changed_head = true;
        }
        assert_eq!(p.look.hat, Hat::Crown);
        assert_eq!(p.look.glasses, Glasses::Shades);
        assert_eq!(p.eyes, Eyes::Happy);
        let c = render(p, 0);
        assert!(count(&c, 0xffd34d) > 0);
        assert!(count(&c, 0x9c4022) > 0 || count(&c, 0xff8d29) > 0);
        frames.push(hash(&c));
    }
    assert!(changed_body && changed_paw && changed_tail && changed_head);
    assert!(frames.windows(2).any(|w| w[0] != w[1]));
    assert!(
        diff(
            &base_img,
            &render(apply_track_list(base, &tracks, 700, 85, 100), 0)
        ) > 0
    );

    let pop_early = apply_transition(base, Transition::PopIn, Transition::Settle, 0, 800);
    assert!(diff(&render(pop_early, 0), &base_img) > 0);
    let settled = apply_transition(base, Transition::PopIn, Transition::Settle, 400, 800);
    assert_eq!(render(settled, 0).p, base_img.p);
    let exit_early = apply_transition(base, Transition::None, Transition::Settle, 700, 800);
    assert!(diff(&render(exit_early, 0), &base_img) > 0);
    for t in TRANSITION_TOKENS {
        assert!(Transition::parse(t).is_some(), "transition {t}");
    }
    assert_eq!(Transition::parse("fade"), Some(Transition::Fade));
    assert_eq!(Transition::parse("slide"), Some(Transition::Slide));

    let scaled_tracks = [
        Track::new(Target::Body, MotionKind::Bounce, 3, 120, 0, 0, 800),
        Track::new(Target::PawLeft, MotionKind::Wave, 3, 100, 0, 0, 700),
        Track::new(Target::Tail, MotionKind::Wag, 2, 110, 0, 0, 900),
        Track::new(Target::Head, MotionKind::Nod, 2, 100, 0, 60, 700),
    ];
    let low = apply_track_list(base, &scaled_tracks, 500, 20, 100);
    let high = apply_track_list(base, &scaled_tracks, 500, 95, 100);
    assert_ne!(render(low, 0).p, render(high, 0).p);
    assert_ne!(
        (low.y, low.paw_l, low.tail),
        (high.y, high.paw_l, high.tail)
    );
    assert!(cycle_ms(95) < cycle_ms(20));
    assert!(scale_amp(4, 95) > scale_amp(4, 20));
    for &name in MOTION_TOKENS {
        let motion = MotionKind::parse(name).unwrap();
        assert!(!motion.as_str().is_empty(), "{name}");
    }
    for target in Target::ALL {
        assert!(Target::parse(target.as_str()).is_some());
    }
}

#[test]
fn phases_are_ordered_and_intensity_changes_amplitude_timing_and_expression() {
    for intensity in [0u8, 25, 50, 75, 100] {
        let b = phase_bounds(intensity);
        assert!(b[0] < b[1] && b[1] < b[2] && b[2] < b[3]);
        assert_eq!(b[3], cycle_ms(intensity));
        let mut seen = Vec::new();
        for t in [
            b[0] / 2,
            (b[0] + b[1]) / 2,
            (b[1] + b[2]) / 2,
            (b[2] + b[3]) / 2,
        ] {
            let (phase, pct) = phase_at(t, intensity);
            assert!(pct <= 100);
            if seen.last() != Some(&phase) {
                seen.push(phase);
            }
        }
        assert_eq!(
            seen,
            [
                Phase::Idle,
                Phase::Anticipation,
                Phase::Action,
                Phase::Recovery
            ]
        );
    }
    let low_b = phase_bounds(10);
    let high_b = phase_bounds(95);
    assert!(low_b[0] > high_b[0]);
    assert!(low_b[1] - low_b[0] > high_b[1] - high_b[0]);
    assert!((low_b[2] - low_b[1]) * 100 / low_b[3] < (high_b[2] - high_b[1]) * 100 / high_b[3]);
    assert!(cycle_ms(10) > cycle_ms(95));
    let pose = showcase_dance();
    let mut max_low = 0i32;
    let mut max_high = 0i32;
    let mut low_frames = Vec::new();
    let mut high_frames = Vec::new();
    for t in 0..1800u32 {
        let lp = apply_tracks(pose, t, 10, DANCE_TRACKS);
        let hp = apply_tracks(pose, t, 95, DANCE_TRACKS);
        max_low = max_low.max((pose.y - lp.y).abs() + lp.paw_l.abs() + lp.paw_r.abs());
        max_high = max_high.max((pose.y - hp.y).abs() + hp.paw_l.abs() + hp.paw_r.abs());
        if t % 200 == 0 {
            low_frames.push(hash(&render(lp, 0)));
            high_frames.push(hash(&render(hp, 0)));
        }
    }
    assert!(max_high > max_low, "{max_high} vs {max_low}");
    assert!(low_frames.windows(2).any(|w| w[0] != w[1]));
    assert!(high_frames.windows(2).any(|w| w[0] != w[1]));
    assert_ne!(low_frames, high_frames);
    let high = apply_tracks(pose, 500, 95, DANCE_TRACKS);
    let low = apply_tracks(pose, 500, 10, DANCE_TRACKS);
    assert_eq!(high.brow, Brow::Raised);
    assert_ne!(low.brow, Brow::Raised);
    for phase in PHASES {
        assert!(!phase.as_str().is_empty());
        assert!(phase.index() < 4);
    }
    let (phase, pct) = phase_span(500);
    assert!(!phase.as_str().is_empty());
    assert!(pct <= 100);
}

#[test]
fn bubble_styles_icons_text_value_and_secondary_render_deterministically() {
    let dark = tabby::bubble::draw_bubble(
        tabby::bubble::BubbleSpec {
            kind: BubbleKind::Thought,
            icon: BubbleIcon::StockUp,
            text: "NVDA",
            value: "187.42",
            secondary: "+4.82%",
        },
        0xffffff,
        0xeeeeee,
        0x101010,
        0x1c8c3a,
    );
    let light = tabby::bubble::draw_bubble(
        tabby::bubble::BubbleSpec {
            kind: BubbleKind::Thought,
            icon: BubbleIcon::StockUp,
            text: "NVDA",
            value: "187.42",
            secondary: "+4.82%",
        },
        0x111111,
        0x222222,
        0xf5f5f5,
        0x1c8c3a,
    );
    assert_eq!((dark.w, dark.h), (240, 64));
    assert_eq!((light.w, light.h), (240, 64));
    let repeat = tabby::bubble::draw_bubble(
        tabby::bubble::BubbleSpec {
            kind: BubbleKind::Thought,
            icon: BubbleIcon::StockUp,
            text: "NVDA",
            value: "187.42",
            secondary: "+4.82%",
        },
        0xffffff,
        0xeeeeee,
        0x101010,
        0x1c8c3a,
    );
    assert_eq!(dark.p, repeat.p);
    assert_ne!(dark.p, light.p);
    let speech = tabby::bubble::draw_bubble(
        tabby::bubble::BubbleSpec {
            kind: BubbleKind::Speech,
            icon: BubbleIcon::Heart,
            text: "SUPER",
            value: "",
            secondary: "",
        },
        0xffffff,
        0xeeeeee,
        0x101010,
        0xe23b3b,
    );
    assert_ne!(speech.p, dark.p);
    let text_changed = tabby::bubble::draw_bubble(
        tabby::bubble::BubbleSpec {
            kind: BubbleKind::Thought,
            icon: BubbleIcon::StockUp,
            text: "ACME",
            value: "187.42",
            secondary: "+4.82%",
        },
        0xffffff,
        0xeeeeee,
        0x101010,
        0x1c8c3a,
    );
    assert_ne!(text_changed.p, dark.p);
    let value_changed = tabby::bubble::draw_bubble(
        tabby::bubble::BubbleSpec {
            kind: BubbleKind::Thought,
            icon: BubbleIcon::StockUp,
            text: "NVDA",
            value: "188.42",
            secondary: "+4.82%",
        },
        0xffffff,
        0xeeeeee,
        0x101010,
        0x1c8c3a,
    );
    assert_ne!(value_changed.p, dark.p);
    let secondary_changed = tabby::bubble::draw_bubble(
        tabby::bubble::BubbleSpec {
            kind: BubbleKind::Thought,
            icon: BubbleIcon::StockUp,
            text: "NVDA",
            value: "187.42",
            secondary: "-4.82%",
        },
        0xffffff,
        0xeeeeee,
        0x101010,
        0x1c8c3a,
    );
    assert_ne!(secondary_changed.p, dark.p);
    let mut icons = Vec::new();
    for icon in BUBBLE_ICON_TOKENS {
        let parsed = BubbleIcon::parse(icon).unwrap();
        let c = tabby::bubble::draw_bubble(
            tabby::bubble::BubbleSpec {
                kind: BubbleKind::Speech,
                icon: parsed,
                text: "OK",
                value: "",
                secondary: "",
            },
            0xffffff,
            0xeeeeee,
            0x101010,
            0xba4754,
        );
        assert!(c.p.iter().any(|&p| p != 0xffffff));
        icons.push(hash(&c));
    }
    assert!(icons.windows(2).any(|w| w[0] != w[1]));
    for kind in BUBBLE_TYPE_TOKENS {
        assert!(BubbleKind::parse(kind).is_some());
    }
    for style in BUBBLE_STYLE_TOKENS {
        assert!(BubbleStyle::parse(style).is_some());
    }
    assert_eq!(tabby::bubble::text_width("ABC", 2), 36);
}

#[test]
fn compatibility_identity_bounds_and_resource_budgets_hold() {
    assert_eq!(LAYER_COUNT, 14);
    assert_eq!(TARGET_COUNT, 21);
    assert_eq!(TRACK_LIMIT, 8);
    assert_eq!(EFFECT_LIMIT, 4);
    assert_eq!(EFFECT_TOKENS.len(), 12);
    assert!(MOTION_TOKENS.contains(&"bounce"));
    assert!(MOTION_TOKENS.contains(&"wave"));
    assert!(MOTION_TOKENS.contains(&"wag"));
    assert!(MOTION_TOKENS.contains(&"nod"));
    assert!(MOTION_TOKENS.contains(&"blink"));
    assert!(MOTION_TOKENS.contains(&"breathe"));
    assert!(MOTION_TOKENS.contains(&"reach"));
    assert!(MOTION_TOKENS.contains(&"walk"));
    assert!(MOTION_TOKENS.contains(&"look"));
    assert!(MOTION_TOKENS.contains(&"chew"));
    assert!(EFFECT_TOKENS.contains(&"coin_rain"));
    for &hat in HAT_TOKENS {
        assert!(Hat::parse(hat).is_some());
    }
    for &g in GLASSES_TOKENS {
        assert!(Glasses::parse(g).is_some());
    }
    for &i in ITEM_TOKENS {
        assert!(Item::parse(i).is_some());
    }
    for &f in FUR_TOKENS {
        assert!(Fur::parse(f).is_some());
    }
    for &b in BUILD_TOKENS {
        assert!(Build::parse(b).is_some());
    }
    for &t in TAIL_TOKENS {
        assert!(TailStyle::parse(t).is_some());
    }
    for &b in BROW_TOKENS {
        assert!(Brow::parse(b).is_some());
    }
    for &g in GAZE_TOKENS {
        let gaze = Gaze::parse(g).unwrap();
        let mut p = sitting(0);
        gaze.apply(&mut p);
        assert_eq!((p.gaze, p.gaze_y), gaze.offsets());
        assert_eq!(gaze.as_str(), g);
    }
    let base = showcase_dance();
    let img = render(base, 0);
    let orange_pixels: usize = ORANGE.iter().map(|&c| count(&img, c)).sum();
    assert!(
        orange_pixels > 250,
        "orange identity pixels {orange_pixels}"
    );
    assert!(non_paper(&img) > 300);
    let mut combos = 0usize;
    for (hat, glasses, item, fur, build, tail) in [
        ("none", "none", "none", "orange", "normal", "classic"),
        ("crown", "shades", "espresso", "orange", "fluffy", "fluffy"),
        ("beanie", "round", "mug", "gray", "slim", "short"),
        ("party", "nerd", "cookie", "cream", "normal", "classic"),
        ("cap", "shades", "fish", "black", "fluffy", "fluffy"),
    ] {
        let o = LookOverlay::parse_tokens(hat, glasses, item, fur, build, tail).unwrap();
        for &tracks in &[DANCE_TRACKS, WORK_TRACKS, MEETING_TRACKS, SLEEP_TRACKS, 0] {
            for t in [0u32, 250, 900, 1700] {
                let p = apply_tracks(o.with(base), t, 75, tracks);
                let c = render(p, 0);
                assert_eq!((c.w, c.h), (48, 40));
                assert!(c.p.iter().any(|&px| px != PAPER));
                assert_eq!(c.p, render(p, 0).p);
                combos += 1;
            }
        }
    }
    assert!(combos >= 100);
    let combo_space = HAT_TOKENS.len()
        * GLASSES_TOKENS.len()
        * ITEM_TOKENS.len()
        * FUR_TOKENS.len()
        * BUILD_TOKENS.len()
        * TAIL_TOKENS.len();
    assert!(combo_space > 6000);
    assert!(LAYER_COUNT + BUBBLE_TYPE_TOKENS.len() + EFFECT_TOKENS.len() < 100);
    let rich = LookOverlay::new(
        Hat::Crown,
        Glasses::Shades,
        Item::Espresso,
        Fur::Orange,
        Build::Fluffy,
        TailStyle::Fluffy,
    )
    .with(Pose {
        eyes: Eyes::Happy,
        prop: Prop::Laptop,
        effects: [
            Effect::CoinRain,
            Effect::Sparkle,
            Effect::None,
            Effect::None,
        ],
        ..base
    });
    let full = tabby::small(rich, 0, PAPER);
    let full_bytes = rle_bytes(&full);
    let mut layer_bytes = 0usize;
    let mut layer_nonempty = 0usize;
    for layer in Layer::ORDER {
        let c = tabby::layer_canvas(rich, 0, layer);
        let b = rle_bytes(&c);
        if c.p.iter().any(|&p| p != tabby::TRANSPARENT) {
            layer_nonempty += 1;
            layer_bytes += b;
        }
    }
    assert!(layer_nonempty >= 9);
    assert!(
        layer_bytes < full_bytes * 8 + 4096,
        "{layer_bytes} {full_bytes}"
    );
    let scaled = tabby::cat(rich, 0, PAPER, false);
    assert_eq!((scaled.w, scaled.h), (48, 224));
    let compact = tabby::cat(rich, 0, PAPER, true);
    assert_eq!((compact.w, compact.h), (48, 224));
    let assets = std::fs::metadata(concat!(env!("OUT_DIR"), "/assets.rs")).ok();
    let now = std::time::Instant::now();
    let mut acc = 0u64;
    for i in 0..200u32 {
        let p = apply_tracks(rich, i * 37, 80, DANCE_TRACKS);
        acc ^= hash(&render(p, i as usize % 4));
    }
    let elapsed = now.elapsed();
    assert_ne!(acc, 0);
    println!(
        "character_visual: full_rle={full_bytes}B layers_rle={layer_bytes}B active_layers={layer_nonempty} render_200={}us avg={}us assets_rs={:?}",
        elapsed.as_micros(),
        elapsed.as_micros() / 200,
        assets.map(|m| m.len())
    );
    for arch in [false, true] {
        let p = apply_tracks(rich, 900, 80, DANCE_TRACKS);
        let c = tabby::small(p, 0, if arch { 0x000000 } else { 0xffffff });
        assert!(c.p.iter().any(|&px| px != if arch { 0 } else { 0xffffff }));
    }
}

#[test]
fn clear_frames_leave_eye_pixels_visible() {
    for glasses in [Glasses::Round, Glasses::Nerd] {
        let mut pose = sitting(0);
        pose.look.glasses = glasses;
        let rim = tabby::layer_canvas(pose, 0, Layer::Glasses);
        assert!(rim.p.iter().any(|&pixel| pixel != tabby::TRANSPARENT));
        for eyes in [
            Eyes::Open,
            Eyes::Half,
            Eyes::Closed,
            Eyes::Happy,
            Eyes::Wide,
            Eyes::Money,
        ] {
            pose.eyes = eyes;
            for gaze in -1..=1 {
                pose.gaze = gaze;
                for gaze_y in -1..=1 {
                    pose.gaze_y = gaze_y;
                    let eye = tabby::layer_canvas(pose, 0, Layer::Eyes);
                    assert!(
                        eye.p
                            .iter()
                            .zip(&rim.p)
                            .all(|(&a, &b)| a == tabby::TRANSPARENT || b == tabby::TRANSPARENT),
                        "{glasses:?} {eyes:?} {gaze} {gaze_y}"
                    );
                }
            }
        }
    }
}

#[test]
fn dancing_keeps_every_hat_intact_in_live_and_baked_columns() {
    use esp_cat::{animation, pet::Frame, screen, state};

    let mut data = state::parse(
        "POST /21/off/42/140023122026/below_horizon/34/7/disabled/-/69/n HTTP/1.1\r\nX-Panel-Key: k\r\n",
        "k",
    ).unwrap().0;
    for token in HAT_TOKENS[1..].iter().copied().chain(["santa"]) {
        data.holiday_mode = token == "santa";
        let hat = if data.holiday_mode {
            Hat::Santa
        } else {
            Hat::parse(token).unwrap()
        };
        let mut reference = sitting(0);
        reference.y = 8;
        reference.look.hat = hat;
        let art = tabby::layer_canvas(reference, 0, Layer::Hat);
        let mut comp = animation::Composition::base();
        if data.holiday_mode {
            data.accessories = [0; 3];
        } else {
            comp.look.hat = animation::token_id(animation::V2_HAT_TOKENS, token).unwrap();
            data.accessories = [hat as u8, 0, 0];
        }
        let mut pet = screen::LivePet::EMPTY;
        for index in 0..Id::ReactDance.spec().frames {
            let frame = Frame {
                id: Id::ReactDance,
                index,
            };
            let view = screen::ViewState::dashboard(data, false, frame);
            let mut dirty = screen::DirtyColumns::EMPTY;
            pet.prepare(&view, Some(&comp), &mut dirty);
            for live in [false, true] {
                let mut pose = frame.id.pose(usize::from(index));
                if live {
                    comp.apply_pose(&mut pose);
                } else {
                    pose.x = [19, 20, 21, 20][usize::from(index)];
                }
                let (cx, cy) = pose.head_origin();
                let origin = cy.max(hat.headroom() - 2);
                for x in 1..47 {
                    let mut col = [0; 320];
                    let px = 32 + 5 * (x + cx - 20) as usize;
                    if live {
                        pet.column(&view, px, &mut col, &mut [usize::MAX; 12]);
                    } else {
                        screen::column(&data, false, px, &mut col, &mut [usize::MAX; 12], frame);
                    }
                    for y in 0..20 {
                        let color = art.p[y * 48 + x as usize];
                        if color == tabby::TRANSPARENT {
                            continue;
                        }
                        let rgb =
                            ((color >> 8) & 0xf800) | ((color >> 5) & 0x7e0) | ((color >> 3) & 31);
                        let row = 52 + 5 * (origin + y as i32 - 8);
                        assert_eq!(
                            col[319 - row as usize],
                            (rgb as u16).to_be(),
                            "{token} live={live} frame={index} ({x},{y})"
                        );
                    }
                }
            }
        }
    }
}
