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
