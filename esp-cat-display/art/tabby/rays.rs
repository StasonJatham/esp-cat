const FAN: [&[i32]; 3] = [
    &[13, 13, 12, 12, 12, 11, 11],
    &[15; 7],
    &[17, 17, 18, 18, 18, 19, 19],
];
const CURLED: [&[i32]; 2] = [&[14, 14, 14, 13], &[16; 4]];

fn draw_rays(p: &mut Painter, pose: &Pose, f: usize, blocked: impl Fn(usize, usize) -> bool) {
    let (x, y, root, rays) = if pose.curl.is_some_and(|v| v >= 3) {
        (12, pose.y + pose.breath + 2, 6, CURLED.as_slice())
    } else {
        let (x, y) = pose.head_origin();
        let lift = match pose.prop {
            Prop::Meal(d, 8..=13) if d.held() => 3,
            Prop::Meal(_, 8) => 1,
            Prop::Bowl if bend(f) == 3 => 1,
            _ => 0,
        };
        (x, y - lift, 10, FAN.as_slice())
    };
    for side in [-1, 1] {
        for ray in rays {
            let length = ray
                .iter()
                .enumerate()
                .take_while(|&(i, &dy)| {
                    let u = x + side * (root + i as i32);
                    let v = y + dy;
                    (0..40).contains(&v)
                        && [u, u + side]
                            .into_iter()
                            .all(|px| (0..48).contains(&px) && !blocked(px as usize, v as usize))
                })
                .count();
            if length < 3 {
                continue;
            }
            for (i, &dy) in ray[..length].iter().enumerate() {
                let ink = if i + 2 >= length { "W" } else { "5" };
                p.stamp(x + side * (root + i as i32), y + dy, 1, &[ink]);
            }
        }
    }
}
