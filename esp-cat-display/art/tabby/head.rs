use super::Painter;
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    let (x, y) = pose.head_origin();
    let style = pose.look;
    for s in [-1, 1] {
        let twitch = pose.twitch && s == 1;
        let ear = if s == 1 { pose.ear_r } else { pose.ear_l };
        let ear_y = y + ear.clamp(-2, 3);
        if pose.eyes == Eyes::Suspicious {
            p.stamp(
                x,
                y + 3,
                s,
                &[
                    "...........#####",
                    ".......####gggo#",
                    "......#gggpppo#",
                    "......#ggrppo#",
                    "......#gooro#",
                ],
            );
        } else if style.ears == Ears::Folded {
            p.stamp(
                x,
                y + 1,
                s,
                &["....####", "...#ggo#", "..#goor#", "..#ooor#", "...####"],
            );
        } else if twitch {
            p.stamp(
                x,
                ear_y,
                s,
                &[
                    ".",
                    ".............###",
                    "...........##gg#",
                    ".........##ggpr#",
                    "........#ogrpp#",
                    ".......#gorrpr#",
                    "......#ogorpp#",
                    "......#gooor#",
                ],
            );
        } else {
            p.stamp(
                x,
                ear_y,
                s,
                &[
                    "..........###",
                    ".........#gg#",
                    "........#ggo#",
                    ".......#ggpo#",
                    "......#goppo#",
                    ".....#gopPpo#",
                    ".....#gopPpor#",
                    ".....#gooorrr#",
                ],
            );
        }
        if style.ears == Ears::Tufted {
            p.stamp(x, ear_y + 2, s, &[".....##", "....#gg#", ".....#go#"]);
        }
        p.stamp(
            x,
            y + 4,
            s,
            &[
                "#######",
                "rgggggo##",
                "roggrrgggo##",
                "roogrogggggoo#",
                "ooggroooooooor#",
                "gggggoooooorr#",
                "gggggggooorrr#",
                "ygggggggoooooo#",
                "yyggggggggorrro#",
                "yyggggggggoorr#",
                "wwyyygggggggoor#",
                "wwwwwyygggyyyo###",
                "wwwwwwwyyyyyyyr#",
                "wwwwwwwwyyyyyt###",
                "wwwwwwwyyyyyt##",
                "wwwwwyyyyy##",
                "tttttttttt#",
                "++++++####",
            ],
        );
    }
    if style.head == HeadShape::Fluffy {
        for s in [-1, 1] {
            p.stamp(x + s * 15, y + 12, s, &[".ggg", "ggoy", ".gg."]);
        }
    }
}
