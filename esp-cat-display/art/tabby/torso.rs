use super::{PAW, Painter};
use crate::pet::art::*;

const HAUNCH: &[&str] = &[
    "......######",
    "....##ggggor##",
    "...#gggggooor+#",
    "..#gggggoorrro#",
    ".#ggggggooooor+#",
    ".#gggggoooorrr+#",
    "#oggggggooorroo#",
    "#oggggggggoooor#",
    "#rooooooggggoo+#",
    ".#rooooooooor+#",
    "..##rrrrrrr++#",
    "....#########",
];

const SPINE: &[&str] = &[
    "......##############",
    "...###goo+oogoorooggo##",
    "..#ggggorrogggoroggggo+#",
    ".#gyggggrogggggggggooor+#",
    "#gyyyyygggggggggggooorr+#",
    "#gyyyyyyyggggggggoooooor#",
    "#wwwwyyyyyggggggooorrro+#",
    "#wwwwwwyyyygggggoooorro+#",
    "#ywwwwwwwyyyygggooooooo+#",
    ".#yywwwwwwyyyygggggooor#",
    "..#yyyyyyygggggoooooor#",
    "...#tgggggoooooooorr+#",
    "....##rrrrrrrrrr++###",
    "......############",
];

fn belly_up(p: &mut Painter, pose: &Pose) {
    let br = pose.breath;
    p.stamp(18, 23 + br, 1, SPINE);
    p.stamp(
        27,
        22 + br,
        1,
        &[
            ".yyyyyy",
            "yywwwwwy",
            "wwwwwwwwy",
            "wwwwwwwwwy",
            "wwwwwwwwwy",
            "wwwwwwwwyy",
            "wwwwwwwyy",
            "wwwwwwyy",
            "wwwwyyy",
        ],
    );
    for side in [-1, 1] {
        let (x, y) = pose.paw_anchor(side);
        for v in y + 3..=25 {
            p.stamp(
                x - 3 + ((v - y - 3) / 4),
                v,
                1,
                &[if v < 20 { "#wygoor#" } else { "#ygggor#" }],
            );
        }
    }
    p.stamp(
        35,
        21,
        1,
        &[
            "....#wyygo#",
            "...#wyygo#",
            "..#wyygoo#",
            ".#yyggor#",
            "#yggorr#",
            "#goorr#",
            "ooorr#",
            "ooor#",
        ],
    );
    p.stamp(38, 17, 1, super::stance::PADS);
}
fn seated(p: &mut Painter, pose: &Pose) {
    use Posture::*;
    let br = pose.breath;
    let (x, y) = match pose.posture {
        Crouch => (16, 16),
        Chin => (19, 20),
        _ => (17, 21),
    };
    p.stamp(x, y + br, 1, SPINE);
    p.stamp(x + 8, 24, 1, HAUNCH);
    p.stamp(x + 9, 32, 1, PAW);
    let chest = 26;
    p.stamp(
        11,
        chest,
        1,
        &[
            "#yyyyyyyyyyygggooog#",
            "#wwwwwwwwwwyyyyggoor#",
            "#wwwwwwwwwwwwwyyggor#",
            "#wwwwwwwwwwwwwwyyggr#",
            "#wwwwwwwwwwwwwyygggr#",
            "#wwwwwwwwwwwwyyyggor#",
            "#wwwwwwwwwwwyyyggor#",
            ".#wwwwwwwwyyyygoor#",
            "..#ttttttttgoorr+#",
            "...##############",
        ],
    );
}
pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    use Posture::*;
    match pose.posture {
        Sit | Hide => return,
        BellyUp => return belly_up(p, pose),
        Side | Stand | Stretch | Back => return super::profile::draw(p, pose),
        Prone | Crouch | Chin => seated(p, pose),
    }
    for side in [-1, 1] {
        let (x, y) = pose.paw_anchor(side);
        for v in 23..=y + 1 {
            let row = match v {
                23..=25 => "#yggggor#",
                26..=27 => "#yggoorr#",
                28..=29 => "#ygggor#",
                30 => "#yyggo#",
                _ => "#wwyyo#",
            };
            p.stamp(x - 3, v, 1, &[row]);
        }
    }
}
