use super::*;
pub const SPEC: Clip = Clip {
    pause: 750,
    play: |r, e| {
        if r % 100 < (10 + e.curious / 2) as u32 {
            &[(10, 510), (11, 420), (10, 250), (1, 115)]
        } else {
            micro(
                r,
                &[(6, 150), (7, 140), (8, 135), (9, 250), (6, 140), (7, 170)],
            )
        }
    },
    ..DAILY
};
pub fn pose(f: usize) -> Pose {
    Pose {
        prop: Prop::Laptop,
        head_dx: -i32::from(f == 6),
        ear_r: i32::from(f == 10),
        breath: i32::from(f == 9),
        tail_curl: i32::from(f == 9) - i32::from(f == 11),
        typing: match f {
            6 | 8 => -1,
            7 => 1,
            _ => 0,
        },
        gaze_y: if f == 10 { -1 } else { 1 },
        ..sitting(f)
    }
}
