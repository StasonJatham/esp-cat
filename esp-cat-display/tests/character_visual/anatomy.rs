use super::*;

#[test]
fn items_follow_the_actual_wrist_through_each_lift() {
    for s in [-1, 1] {
        for lift in 0..=6 {
            let mut pose = sitting(0);
            if s < 0 {
                pose.paw_l = lift;
                pose.paw_item_l = Item::Cookie;
            } else {
                pose.paw_r = lift;
                pose.paw_item_r = Item::Cookie;
            }
            let arms = tabby::layer_canvas(pose, 0, Layer::Arms);
            let held = tabby::layer_canvas(pose, 0, Layer::Item);
            let (x, y) = pose.paw_anchor(s);
            let contact = (y * 48 + x) as usize;
            assert_ne!(arms.p[contact], tabby::TRANSPARENT, "side {s} lift {lift}");
            assert_ne!(held.p[contact], tabby::TRANSPARENT);
            assert_eq!(
                arms.p[35 * 48 + (20 + s * 5) as usize] == tabby::TRANSPARENT,
                lift > 0
            );
        }
    }
}

#[test]
fn laptop_owns_both_front_paws_even_during_typing_tracks() {
    for lift in 0..=3 {
        let pose = Pose {
            prop: Prop::Laptop,
            paw_l: lift,
            paw_r: lift,
            ..sitting(0)
        };
        let arms = tabby::layer_canvas(pose, 0, Layer::Arms);
        assert!(arms.p.iter().all(|&pixel| pixel == tabby::TRANSPARENT));
    }
}

#[test]
fn secondary_motion_moves_the_tip_without_displacing_the_tail_root() {
    let pose = sitting(0);
    let still = tabby::layer_canvas(pose, 0, Layer::Tail);
    for tail_curl in [-2, 2] {
        let flexed = tabby::layer_canvas(Pose { tail_curl, ..pose }, 0, Layer::Tail);
        assert!(diff(&still, &flexed) > 10);
        assert_eq!(&still.p[28 * 48..], &flexed.p[28 * 48..]);
    }
}

#[test]
fn work_releases_the_key_before_the_body_settles() {
    let tap = Id::Work.pose(8);
    let settle = Id::Work.pose(9);
    assert!(tap.paw_anchor(-1).1 < settle.paw_anchor(-1).1);
    assert!(tap.head_origin().1 < settle.head_origin().1);
    assert_ne!(tap.tail_curl, settle.tail_curl);
}

#[test]
fn santa_tassel_lags_while_the_brim_tracks_the_head() {
    let mut still = sitting(0);
    still.look.hat = Hat::Santa;
    still.y = 6;
    let moving = Pose {
        x: still.x + 1,
        head_dx: -1,
        ..still
    };
    let a = tabby::layer_canvas(still, 0, Layer::Hat);
    let b = tabby::layer_canvas(moving, 0, Layer::Hat);
    assert_ne!(a.p, b.p);
    for (i, pixel) in a.p.iter().enumerate() {
        if i % 48 < 29 {
            assert_eq!(b.p[i], *pixel);
        }
    }
}

#[test]
fn postures_are_distinct() {
    use Posture::*;
    let poses = [
        Sit, Side, Back, Prone, BellyUp, Crouch, Stand, Stretch, Hide, Chin,
    ];
    let mut canvases = vec![];
    for hat in [Hat::None, Hat::Santa] {
        for kind in poses {
            let mut pose = sitting(0);
            pose.set_posture(kind);
            pose.look.hat = hat;
            let c = tabby::small(pose, 0, 0x151f33);
            for prev in &canvases {
                assert!(diff(prev, &c) > 40);
            }
            canvases.push(c);
        }
    }
}
#[test]
fn posture_motion_keeps_both_wrist_anchors_and_live_pixels() {
    use Posture::*;
    let mut live = esp_cat::live::Painter::EMPTY;
    for kind in [
        Side, Back, Prone, BellyUp, Crouch, Stand, Stretch, Hide, Chin,
    ] {
        for f in 0..4 {
            let mut pose = sitting(f);
            pose.set_posture(kind);
            pose.paw_l = f as i32;
            pose.paw_r = 3 - f as i32;
            pose.look.hat = Hat::Santa;
            let hands = tabby::layer_canvas(pose, f, Layer::FrontProp);
            if kind == Back {
                for layer in [Layer::Face, Layer::Eyes, Layer::Mouth, Layer::FrontProp] {
                    assert!(
                        tabby::layer_canvas(pose, f, layer)
                            .p
                            .iter()
                            .all(|&v| v == tabby::TRANSPARENT)
                    );
                }
            } else {
                for side in [-1, 1] {
                    let (x, y) = pose.paw_anchor(side);
                    assert_ne!(hands.p[(y * 48 + x) as usize], tabby::TRANSPARENT);
                }
            }
            let hat = tabby::layer_canvas(pose, f, Layer::Hat);
            for day in [true, false] {
                live.draw(&pose, f, day);
                assert_eq!(live.draw(&pose, f, day), 0);
                let baked = tabby::small(pose, f, if day { PAPER } else { 0 });
                for (i, &c) in baked.p.iter().enumerate() {
                    if hat.p[i] != tabby::TRANSPARENT {
                        assert_eq!(hat.p[i], c, "{kind:?} frame {f} hat obscured at {i}");
                    }
                    let rgb = (((c >> 8) & 0xf800) | ((c >> 5) & 0x7e0) | ((c >> 3) & 31)) as u16;
                    assert_eq!(
                        live.pixel(live.column(i % 48)[i / 48]),
                        rgb.to_be(),
                        "{kind:?} frame {f} pixel {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn profile_tracks_four_targets_and_gear_matches_visible_layers() {
    use Posture::*;
    for glasses in [Glasses::None, Glasses::Round] {
        let images = [-1, 0, 1, 2].map(|gaze| {
            let mut p = sitting(0);
            p.set_posture(Stand);
            p.gaze = gaze;
            p.look.glasses = glasses;
            render(p, 0)
        });
        for (i, image) in images.iter().enumerate() {
            assert!(images[..i].iter().all(|other| diff(image, other) > 0));
        }
    }
    for kind in [
        Sit, Side, Back, Prone, BellyUp, Crouch, Stand, Stretch, Hide, Chin,
    ] {
        let mut p = sitting(0);
        p.set_posture(kind);
        p.look.hat = Hat::Crown;
        p.look.glasses = Glasses::Round;
        p.look.neck = Neck::Scarf;
        p.look.item = Item::Cookie;
        for (layer, gear) in [Layer::Hat, Layer::Glasses, Layer::Neck]
            .into_iter()
            .zip(p.visible_gear())
        {
            let pixels = tabby::layer_canvas(p, 0, layer);
            assert_eq!(
                gear != 0,
                pixels.p.iter().any(|&v| v != tabby::TRANSPARENT),
                "{kind:?} {layer:?}"
            );
        }
        assert_eq!(p.compatible(Layer::Item), kind != Back);
        assert_eq!(
            p.compatible(Layer::Tail),
            matches!(kind, Sit | Side | Prone | Crouch | Chin)
        );
    }
}

#[test]
fn weight_shift_keeps_support_planted_before_tail_follows() {
    let mut p = sitting(0);
    for f in 0..4 {
        p.rise_and_stretch(f);
        assert_eq!(p.tail, [0, 0, 2, 4][f]);
        if f <= 1 {
            assert_eq!(p.paw_anchor(1), (20, 33));
        }
    }
}
