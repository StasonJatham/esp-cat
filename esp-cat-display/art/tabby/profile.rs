use super::{PAW, Painter};
use crate::pet::art::*;

pub(super) const FAR: &[&str] = &[
    "..####..", ".#yyyy#.", "#yyyyyy#", "#ytyyty#", ".#tttt#.", "..####..",
];
const HAUNCH: &[&str] = &[
    "......########",
    "....##goorggro##",
    "...#gyggoogoogor#",
    "..#gyyyygggggoorr#",
    ".#ggyyyygggggrrrr#",
    ".#ggggggggggoooor#",
    "#oggggggggggooor+#",
    "#oggggggggoorrrr+#",
    "#oggggggggggooor+#",
    "#rooooooggggggoor#",
    ".#rooooooooorrr+#",
    "..#rrrrooorrr++#",
    "...############",
];
fn rear(p: &mut Painter, pose: &Pose) {
    for s in [-1, 1] {
        p.stamp(
            19,
            20,
            s,
            &[
                "##########",
                "oooooooor+#",
                "oogooggooo#",
                "rrggggooor#",
                "roggoorrrro#",
                "oggggggoooro#",
                "rogggggggooro#",
                "rrgggggoooorr#",
                "gggggooorrroo#",
                "oogggggooooorr#",
                "rrroggoooorrr+#",
                "rogggggooorrr+#",
                "rooggggggooor+#",
                "+roooooooorr+#",
                "++rrrrrrrr++#",
                "############",
            ],
        );
    }
    p.stamp(
        14,
        29,
        1,
        &[
            "....#####",
            "...oggoogo##",
            ".oggggoorroggo##.......###",
            ".ooggoorrogggor#######roo#",
            ".orroorrooggoorroogoorrooo#",
            "...#rrroooggoorroogoorroor#",
            "....##rrooggoorroogoorro+#",
            "......##rrroorrroorr+++##",
            "........###############",
        ],
    );
    p.stamp(
        35,
        21 + pose.tail.clamp(0, 4) / 2,
        1,
        &[
            "....#####",
            "...#wwwww#",
            "..#wwwwwww#",
            "..#wwwwwwy#",
            "...#yyyyyo#",
            "....#ooooo#",
            "....#rrrro#",
            "....#ooooo#",
            "...#ggggor#",
            "..#gggoor#",
            ".#ooorro+#",
            "oorrroo+#",
            "ooooor+#",
            "rrrr++#",
            "######",
        ],
    );
}
fn standing(p: &mut Painter, pose: &Pose) {
    let stretch = pose.posture == Posture::Stretch;
    let rise = if stretch { 10 } else { 14 };
    let sway = (pose.tail / 2).clamp(0, 2);
    let top = if stretch { 1 } else { 5 };
    p.stamp(
        35 - sway,
        top,
        1,
        &[
            "..#####",
            ".#wwwww#",
            "#wwwwwww#",
            "#wwwwwww#",
            "#yyyyyyy#",
            ".#yyyyyyo#",
            "..#oooooo#",
            "..#rrrrrr#",
            "...#gggggo#",
            "...#oooooo#",
            "...#rrrroo#",
            "...#ooorro#",
            "..#ggggor#",
            "..#ogooor#",
            ".#orrorr#",
            ".#oorrr#",
            "#gggor#",
            "#ooor#",
            "rrrr#",
        ],
    );

    p.stamp(
        26,
        22,
        1,
        &[
            "#orrrro###",
            "#orrroorr#",
            "#roorroor#",
            "#roorrrr#",
            "#rooor#",
            "#roorr#",
            "#roorr#",
            ".#rror#",
            ".#ryyo#",
            ".#ryyo#",
            ".#tyyt#",
        ],
    );
    p.stamp(26, 31, 1, FAR);
    let offset = (pose.tail / 4).clamp(0, 1);
    p.stamp(
        18,
        rise + offset,
        1,
        &[
            "............########",
            "........###ogoroggoo#",
            ".....###oggggoroogoro#",
            "...##gggoorogoggggooo+#",
            ".##gggggggoogggoooorr+#",
            "#ggggggggggggggoorrrro#",
            "gggggggggggggggooooooo#",
            "gggyyyyggggggggoooorro#",
            "gyyyyyyyyygggggoorrro+#",
            "yyyyyyyyyyyyggggoooro+#",
            "wwwwwwwwyyyygggooooorr#",
            "wwwwwwwyyyygrogggooor#",
            "wwwwwwyyyggor#ogggor+#",
            "yyyyyyygoo+#..#oggoor#",
            "tttttttrr+#....#ogoor#",
            "##########.....#ogoor#",
        ],
    );
    for y in rise + 13..=34 {
        let d = if y < 26 {
            1
        } else if y > 29 {
            0
        } else {
            -1
        };
        p.stamp(34 + d, y, 1, &[if y < 30 { "#gggoor#" } else { "#yyygo#" }]);
    }
    p.stamp(33, 32, 1, PAW);
}
fn side(p: &mut Painter, pose: &Pose) {
    p.stamp(
        13,
        15 + pose.breath,
        1,
        &[
            ".........#########",
            "......###ggroogror##",
            "....##gyyggoogggoogr##",
            "...#ggyyyygggggggggoor#",
            "..#ggyyyygggggggoorrrr#",
            ".#ggyyyygggggggggooorro#",
            "#gyyyyyyggggggggggoooor#",
            "#yyyyyyyggggggggggoooor#",
            "#wwwwyyyyggggggooorrrro#",
            "#wwwwwwwyggggoorrroooor#",
            "#wwwwwwwyygggggooooooor#",
            "#wwwwwwwyyygggggoooooor#",
            "#wwwwwwwwyyyyggggoorrro#",
            "#wwwwwwwwyyyyggggooorr#",
            ".#wwwwwwyyyyyyygooor+#",
            "..#yyygggggggoooorr+#",
            "...#ooooooorrrrrr++#",
            "....###############",
        ],
    );
    p.stamp(21, 23, 1, HAUNCH);
    p.stamp(23, 32, 1, PAW);
}
pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    match pose.posture {
        Posture::Back => return rear(p, pose),
        Posture::Side => side(p, pose),
        _ => standing(p, pose),
    }
    let stretch = pose.posture == Posture::Stretch;
    for side in [-1, 1] {
        let (x, y) = pose.paw_anchor(side);
        for v in 21..=y + 1 {
            let reach = if stretch {
                (y + 1 - v) * 5 / 4
            } else {
                (y + 1 - v) / 4
            };
            let row = match (side, v) {
                (-1, 21..=25) => "#ogggggoo#",
                (-1, 26..=29) => "#ogooorr#",
                (-1, _) => "#tyyyo#",
                (_, 21..=25) => "#wwyyyyggoor#",
                (_, 26..=27) => "#wyyyggorrr#",
                (_, 28..=29) => "#yygggoor#",
                (_, 30..=31) => "#yggorr#",
                _ => "#wyyoor#",
            };
            p.stamp(x - 3 + reach, v, 1, &[row]);
        }
    }
    if stretch {
        for side in [-1, 1] {
            let (x, y) = pose.paw_anchor(side);
            p.stamp(
                x - 2,
                y - 5,
                1,
                &[
                    ".....#gggggor#",
                    "....#yggggorr#",
                    "...#ygggorrr#",
                    "..#yygggoor#",
                    ".#yyggoor+#",
                    "#ygggorr+#",
                    "#yygoo###",
                    ".#oor#",
                ],
            );
        }
        p.stamp(
            22,
            21,
            1,
            &[
                "yyyyyyyyggo#",
                "yyyyyyggoor#",
                "wwwwyyggoo#",
                "wwwwyyggo#",
                "wwwwwyyg#",
                "wwwwwyy#",
                "wwwwyy#",
                "wwyyy#",
                "yygg#",
            ],
        );
    } else {
        p.stamp(
            11,
            22,
            1,
            &[
                "yyyyyyyyyyy",
                "wwwwwwwwwyy",
                "wwwwwwwwygg",
                "wwwwwwwyyg",
                "wwwwwwwyy",
                "wwwwwyyy",
                "wwwwyyy",
                "yywyy",
                "yyyg",
                "gg#",
            ],
        );
    }
}
