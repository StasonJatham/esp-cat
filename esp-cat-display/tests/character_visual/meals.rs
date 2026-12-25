use super::*;

#[test]
fn lunch_whiskers_stay_separate_and_lift_during_the_bite() {
    for &dish in Dish::ALL {
        for paper in [0, PAPER] {
            for festive in [false, true] {
                for f in 0..usize::from(Id::Lunch.spec().frames) {
                    let mut pose = Id::Lunch.pose(f);
                    dish.serve(&mut pose, f);
                    if festive {
                        pose.paint = Id::Christmas.pose(0).paint;
                        pose.y = pose.y.max(5);
                    }
                    let (x, y) = pose.head_origin();
                    let cat = tabby::small(pose, f, paper);
                    pose.whiskers = false;
                    let bare = tabby::small(pose, f, paper);
                    for side in [-1, 1] {
                        let tips: Vec<_> = (0..cat.h)
                            .filter(|&row| {
                                let i = row * cat.w + (x + side * 16) as usize;
                                cat.p[i] != bare.p[i]
                            })
                            .map(|row| row as i32 - y)
                            .collect();
                        assert_eq!(tips.len(), 3, "{dish:?} frame {f}, side {side}");
                        assert!(tips.windows(2).all(|pair| pair[1] - pair[0] >= 2));
                        assert_eq!(
                            tips[1],
                            if dish.held() && (8..=13).contains(&f) {
                                12
                            } else if f == 8 {
                                14
                            } else {
                                15
                            }
                        );
                    }
                }
            }
        }
    }
}

fn meal(dish: Dish, frame: usize) -> Canvas {
    let mut pose = Id::Lunch.pose(frame);
    dish.serve(&mut pose, frame);
    tabby::small(pose, frame, 0)
}

#[test]
fn bites_shrink_then_the_paw_returns_empty() {
    for (dish, inks) in [
        (Dish::Pizza, [0xffd34d, 0xc98a4a]),
        (Dish::Fish, [0xa7ddff, 0x5ca7ed]),
    ] {
        let counts = [9, 11, 13, 14].map(|f| {
            let image = meal(dish, f);
            image.p[17 * 48..25 * 48]
                .iter()
                .filter(|c| inks.contains(c))
                .count()
        });
        assert!(
            counts.windows(2).all(|pair| pair[0] > pair[1]),
            "{dish:?} {counts:?}"
        );
        assert_eq!(counts[3], 0);
    }
}

#[test]
fn only_tomato_pasta_leaves_sauce_after_slurping() {
    for d in [Dish::Spaghetti, Dish::Ramen] {
        for f in [0, 12, 15] {
            let image = meal(d, f);
            assert_eq!(
                image.p[18 * 48..21 * 48].contains(&0xea5052),
                d == Dish::Spaghetti && f != 0
            );
        }
    }
}
