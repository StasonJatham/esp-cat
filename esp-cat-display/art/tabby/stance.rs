use super::{PAW, Painter};
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose, layer: Layer) -> bool {
    use Posture::*;
    let kind = pose.posture;
    match layer {
        Layer::Body => super::torso::draw(p, pose),
        Layer::Tail if matches!(kind, Hide | BellyUp | Back | Stretch | Stand) => {}
        Layer::Face | Layer::Eyes | Layer::Mouth | Layer::Glasses
            if matches!(kind, Side | Stand | Stretch) =>
        {
            let mut profile = *pose;
            profile.head_dx -= 2;
            profile.gaze = -2;
            match layer {
                Layer::Face => super::face::draw(p, &profile),
                Layer::Eyes => super::eyes::draw(p, &profile),
                Layer::Mouth => super::mouth::draw(p, &profile),
                _ => super::glasses::draw(p, &profile),
            }
        }
        Layer::Head if kind == Back => rear(p, pose),
        Layer::Face | Layer::Eyes | Layer::Mouth | Layer::Glasses if kind == Back => {}
        Layer::Item if kind == Back => {}
        Layer::Neck => collar(p, pose),
        Layer::Arms => {}
        Layer::FrontProp => {
            if kind == Hide {
                carton(p);
            }
            if kind != Back {
                for side in [-1, 1] {
                    let (x, y) = pose.paw_anchor(side);
                    p.stamp(
                        x - 3,
                        y,
                        1,
                        if kind == BellyUp {
                            PADS
                        } else if side == -1 && matches!(kind, Stand | Stretch | Side) {
                            super::profile::FAR
                        } else {
                            PAW
                        },
                    );
                }
            }
        }
        _ => return false,
    }
    true
}

pub(super) const PADS: &[&str] = &[
    "..####..", ".#wwww#.", "#wpwwpw#", "#wwppww#", ".#wppw#.", "..####..",
];

fn rear(p: &mut Painter, pose: &Pose) {
    let (x, y) = pose.head_origin();
    for s in [-1, 1] {
        p.stamp(
            x,
            y,
            s,
            &[
                "..........###",
                ".........#gg#",
                "........#ggo#",
                ".......#ggoo#",
                "#######ggoor#",
                "gggggggggoor#",
                "ogggoggggooo#",
                "roggroggggroo#",
                "roggroggggggor#",
                "ogggogooooorr#",
                "ggggggggggorr#",
                "ggggggggoooooo#",
                "gggggggggorrro#",
                "gggggggoooorr#",
                "ggggggoooooooor#",
                "gggggoooooooor##",
                "gggggooooorrrr#",
                "oooooooooooorrr#",
                "oooooooorrrrr##",
                "ooooooorrrr##",
                "rrrrrrrrrr#",
                "##########",
            ],
        );
    }
}

fn collar(p: &mut Painter, pose: &Pose) {
    if pose.look.neck == Neck::Scarf
        && !matches!(
            pose.posture,
            Posture::Chin | Posture::BellyUp | Posture::Hide
        )
    {
        let (x, y) = pose.head_origin();
        p.stamp(
            x - 11,
            y + 20,
            1,
            &[
                ".#####################.",
                "#bbbaaaabbbbaaabbbbaa#",
                "#aaaabbbbbaaaabbbbbaa#",
                ".####################.",
            ],
        );
    }
}

fn carton(p: &mut Painter) {
    for y in 24..=37 {
        p.stamp(6, y, 1, &["#544444444444444yy444444444444455#"]);
    }
    p.stamp(
        4,
        23,
        1,
        &[
            "######################################",
            "#444444444444444444444444444444444444#",
            "#555555555555555555555555555555555555#",
            "######################################",
        ],
    );
    p.stamp(6, 37, 1, &["##################################"]);
    p.stamp(
        28,
        29,
        1,
        &[".77777777.", ".7#7#77#7.", ".7#7#77#7.", ".77777777."],
    );
}
