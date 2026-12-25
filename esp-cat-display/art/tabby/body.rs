use super::{PAW, Painter};
use crate::pet::art::*;

fn fluff(p: &mut Painter, br: i32) {
    let left = ["..g", ".goy", "goyg", ".oo."];
    let right = ["g..", "yog", "gyyo", ".oo."];
    p.stamp(1, 21 + br, 1, &left);
    p.stamp(37, 21 + br, 1, &right);
}

fn hind_legs(p: &mut Painter, pose: &Pose) {
    let y = 32 + pose.breath;
    p.stamp(8, y - pose.leg_l.clamp(0, 3), 1, PAW);
    p.stamp(32, y - pose.leg_r.clamp(0, 3), 1, PAW);
}

fn markings(p: &mut Painter, pose: &Pose) {
    let br = pose.breath;
    match pose.markings {
        Marking::Tabby => {}
        Marking::Bib => {
            p.stamp(
                16,
                23 + br,
                1,
                &[
                    "..wwww..", ".wwttww.", "wwttttww", "wttttttw", ".wttttw.", "..wttw..",
                ],
            );
        }
        Marking::Patches => {
            p.stamp(13, 22 + br, 1, &["www", "wtw", "www"]);
            p.stamp(25, 27 + br, 1, &["..ww", ".wtw", "www."]);
        }
    }
}

pub(super) fn draw(p: &mut Painter, pose: &Pose, sleep: bool, motion: i32) {
    let br = pose.breath;
    if sleep {
        hind_legs(p, pose);
        let lift = (motion >= 2) as i32;
        p.stamp(
            18,
            16 - lift + br,
            1,
            &[
                "........##########",
                ".....###gggooorrro###",
                "...##gggoor+oooo+rooo##",
                "..#gggggoo+roooorroooor#",
                ".#gggggggorroooorooooor+#",
                "#gggggggggrooooooooorrrr#",
                "#ggggggggggggooooooooroo#",
                "#gggggggggggggoooooooooor#",
                "#yyyygggggggggooooooooorr#",
                "#yyyyygggggggggooooorrr++#",
                "#yyyyyyyygggggggoooooorro#",
                "#yyyyyyyyygggggggooooooor#",
                "#yyyyyyyyyyyyygggggooorr#",
                "#wwyyyyyyyyyyyyyyyggorr#",
                "#wwwwyyyyyyyyyygggooorr#",
                "#wwwwwwwwyyyyyyggooorrr#",
                "#tttyyyyygggggoooorrr+#",
                ".#rrrrrrrrrrrrrrrrr++#",
                "..###################",
            ],
        );
        let curl = pose.curl.unwrap_or(0);
        markings(p, pose);
        if curl >= 3 {
            draw_sleep_curl(p, pose);
        }
        draw_sleep_extras(p, curl, motion);
        return;
    }
    if !matches!(pose.prop, Prop::Laptop | Prop::Butterfly) {
        hind_legs(p, pose);
    }
    let body = [
        "##########",
        "yyyyyygggo#",
        "wwwwyyggoo#",
        "wwwwwyygggo#",
        "wwwwwwwyooor#",
        "wwwwwwwwwggo#",
        "wwwwwwwwyyggo##",
        "wwwwwwwyygorrr#",
        "wwwwwwwwwyoooor#",
        "wwwwwygggoooor+#",
        "wwwwyygggooorrr#",
        "wwwyyggooogoorr#",
        "wwyyggooogoorr+#",
        "wtyggooooorrro+#",
        "yygoooorroooor#",
        "tgggoorroooorr#",
        "tooorrrrroo++#",
        "trrrrrr++++##",
        "############",
    ];
    let offset = if pose.look.build == Build::Slim { 2 } else { 0 };
    for s in [-1, 1] {
        p.stamp(20 - s * offset, 18 + br, s, &body);
    }
    markings(p, pose);
    if pose.look.build == Build::Fluffy {
        fluff(p, br);
    }
}

pub(super) fn draw_sleep_curl(p: &mut Painter, pose: &Pose) {
    let y = pose.y + pose.breath;
    p.stamp(
        2,
        y + 2,
        1,
        &[
            "....................###",
            "..................##gg#",
            "..####..........##gogo#",
            "..#ggg#######.##goppgo#",
            "...#pogggroog#ggopProo#",
            "...#Pogroorogggoorrrooo#",
            "...#oggrggrogggooogoooor#",
            "..#ogggggggggooorrgooorr#",
            ".#oroggggggggggoooroorrr#",
            ".#rrgggggygggggggooooooor#",
            ".#ogggggyggggggggoooorrro#",
            "#ggg#ggyygggggg#gggooooro#",
            ".#yy###yyggg###ggggoooor#",
            ".#yyyyywwwwyyggggyyyyorr##",
            "#wwwwwwwwwwwwwyyyyyygor#",
            ".#wwwpppwwwwwyywyyo##",
            ".#wwww#wwwwwwwwwwyyy#",
            "..##w#w##wwwwwwyyy##",
            "....#ttttttttttt##",
            ".....###########",
        ],
    );
    if pose.twitch {
        p.stamp(22, y + 2, 1, &["###", "#go##", "#oggo#"]);
    }
}

pub(super) fn draw_sleep_extras(p: &mut Painter, curl: i32, motion: i32) {
    p.stamp(4, 31, 1, PAW);
    p.stamp(11, 32, 1, PAW);
    p.stamp(
        21,
        27,
        1,
        &[
            "...................####",
            "..................#ggoo#",
            ".................#ggooo#",
            "..............###gooro+#",
            ".........#####gggoorr+#",
            ".....####ooorgggoorr++#",
            "..###yyooroorggorr+++#",
            ".#wwyygorooorgoorr++#",
            "#wwwyygoroorroorr++#",
            "#wwyyygoooorroor++#",
            ".#tyygoooorrr++###",
            "..#############",
        ],
    );
    if curl == 4 {
        p.stamp(28, 9 - motion, 1, &["zzzz", "..z", ".z", "zzzz"]);
        p.stamp(35, 4 - motion, 1, &["zzzzz", "...z", "..z", ".z", "zzzzz"]);
    }
}
