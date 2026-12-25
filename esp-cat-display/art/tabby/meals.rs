use super::{PAW, Painter};
use crate::pet::art::{Dish, Grip, Pose, Serving};

fn dish(d: Dish) -> &'static [&'static str] {
    match d {
        Dish::Pizza => &[
            "....###########....",
            "..##44441114444##..",
            ".#4111RR111G11114#.",
            "#41RR1RR1G111RR114#",
            "#411111111RR1RR114#",
            "#4411G1RR1RR111144#",
            ".#544111111111445#.",
            "..##55544444555##..",
            "....###########....",
        ],
        Dish::Fish => &[
            "........GG.........",
            ".....###GG###...##.",
            "...##bbbbbbbb###b#.",
            ".##b77bDbbDbbbaa#..",
            ".#7#77bbDbbDbbbb#..",
            ".#777777777777##b#.",
            "..##aaaaaa####..##.",
            "...G######G...111..",
            "..GGG....GGG..121..",
        ],
        Dish::Spaghetti => &[
            ".......GGG.........",
            ".....GGGGL.GG......",
            "....#RRRGLGG##.....",
            "...#RR8RRRR8RR#....",
            "..#1R8RR8RRRR11#...",
            ".#1211RRR8111211#..",
            "#1121121211211211#.",
            "#2112112122112112#.",
            ".#22222222222222#..",
        ],
        Dish::Ramen => &[
            "..............4..4.",
            "...####......4..4..",
            "..#7777#..G.4..4...",
            ".#771177#GG4..4....",
            ".#7111171121212NN#.",
            "#11277112112111NNN#",
            "###################",
            ".#R77RR77RR77RR77#.",
            "..#8888888888888#..",
        ],
        Dish::Burger => &[
            ".....#########.....",
            "...##447444744##...",
            "..#4744447444474#..",
            "..#2222222222222#..",
            ".#GGLLGGLGGGLGLGG#.",
            "..#RRRRRRRRRRRRR#..",
            ".#661111116661166#.",
            "..#6666116666666#..",
            "..#4444444444444#..",
            "...#############...",
        ],
        Dish::Sushi => &[
            "............GG.....",
            "..########.GGGGG...",
            ".#pp7pp7pp#.NNNNN..",
            "#Rp7pp7ppR#N77777N.",
            ".#RRRRRRR#N7GGRR77N",
            ".#7777777#N77G1177N",
            ".#7lllll7#NN77777NN",
            "..#######.NNNNNNNN.",
            "...........DDDDDD..",
        ],
        Dish::Taco => &[
            "......GGRRGG.......",
            "....GGGGRLGGGRG....",
            "...GGRGGRGGGRRRG...",
            "..GGR11GG77GGRGGG..",
            ".#G1111111111GGRR#.",
            ".#1111211111111GG#.",
            "#1111111112111111G#",
            "#21112111111112112#",
            ".#222222222222222#.",
        ],
        Dish::Pancakes => &[
            ".......####........",
            "......#7711#.......",
            "....44511155444....",
            "..444455555554444..",
            ".#222225552552222#.",
            "..555555555555555..",
            ".#222225552222222#.",
            "..555555555555555..",
            ".#222222222222222#.",
            "..555555555555555..",
        ],
        Dish::Eggs => &[
            ".....###....####...",
            "...##777####7777#..",
            "..#77777777711177#.",
            ".#7711177771122177#",
            "#77112217777221777#",
            "#7771227777777777#.",
            ".#77777777llllll#..",
            "..#llllll#..GG##...",
            "...######..GGGG....",
        ],
        Dish::Cake => &[
            ".........GG........",
            ".......#RRG#.......",
            "......#R7RR#.......",
            ".....777887777.....",
            "...7777777777777...",
            "..#pp77ppp77pppp#..",
            "..#4444444444444#..",
            "..#7777RRR777777#..",
            "..#4444444444444#..",
            "..#5555555555555#..",
        ],
    }
}

fn bite(d: Dish, n: u8) -> &'static [&'static str] {
    match (d, n) {
        (Dish::Pizza, 0) => &[
            ".......44",
            "....11114",
            "..11RR114",
            "1111RR114",
            "..1111114",
            ".....1114",
            "........4",
        ],
        (Dish::Pizza, 1) => &[
            "....44", ".11114", "1RR114", ".RR114", "111114", "..1114", ".....4",
        ],
        (Dish::Pizza, _) => &[".44", "114", ".14", "114", "114", ".14", "..4"],
        (Dish::Fish, 0) => &[
            "...bbb..a",
            ".bbDbbbba",
            "b7#bbDbba",
            "7777777.a",
            ".aaaaa..a",
        ],
        (Dish::Fish, 1) => &[".bb..a", "Dbbaaa", ".bDbba", "7777.a", "aaa..a"],
        (Dish::Fish, _) => &["..a", "baa", ".ba", "77a", "..a"],
        (Dish::Sushi, 0) => &[".pp7pp7p.", "Rp7pp7ppR", ".7777777.", ".7lllll7."],
        (Dish::Sushi, 1) => &[".pp7p.", "pp7ppR", ".77777", "lllll."],
        (Dish::Sushi, _) => &["7p.", "ppR", "777", "ll."],
        (_, 0) => &[
            "..GGRRG..",
            ".GRGGRGG.",
            "11111GGRG",
            "11121111G",
            "211111112",
        ],
        (_, 1) => &[".RRG..", "GGRGG.", ".11GRG", "21111G", "111112"],
        (_, _) => &["RG.", ".GG", "1RG", "11G", "112"],
    }
}

fn feed(p: &mut Painter, dish: Dish, grip: Grip) {
    let (x, y) = grip.food;
    let n = grip.stage;
    for row in y + 4..=32 {
        let left = x + (30 - x) * (row - y - 4) / (32 - y - 4).max(1);
        p.stamp(left, row, 1, &["#ygo+#"]);
    }
    if n < 3 {
        let rows = bite(dish, n);
        let start = x + 1 - rows[0].len() as i32;
        for (i, row) in rows.iter().enumerate() {
            let left = start + (row.len() - row.trim_start_matches('.').len()) as i32;
            let width = row.trim_matches('.').len();
            let edge = &"###########"[..width + 2];
            p.stamp(left - 1, y + i as i32 - 1, 1, &[edge, edge, edge]);
        }
        p.stamp(start, y, 1, rows);
    }
    p.stamp(grip.wrist.0 - 3, grip.wrist.1, 1, PAW);
}

pub(super) fn draw(p: &mut Painter, pose: &Pose, d: Dish, phase: u8) {
    let rows = dish(d);
    p.stamp(
        10,
        35,
        1,
        &[
            "#7777777777777777777#",
            ".#bbbbbbbbbbbbbbbbb#.",
            "...###############...",
        ],
    );
    p.stamp(11, 35 - rows.len() as i32, 1, rows);
    if let Some(grip) = pose.meal_grip(1) {
        feed(p, d, grip);
    } else if d.recipe().serving == Serving::Noodles {
        let (x, y) = pose.head_origin();
        if (8..=12).contains(&phase) {
            let len = [5, 8, 7, 4, 2][usize::from(phase - 8)];
            for i in 0..len {
                let dx = [0, 0, 1, 1, 0, 0, -1, -1][i];
                p.stamp(x + dx, y + 17 + i as i32, 1, &["512"]);
            }
        }
        if d.recipe().sauce && (9..=15).contains(&phase) {
            p.stamp(
                x - 5,
                y + 16,
                1,
                &[".R......RR.", "R8.......8.", ".R........."],
            );
        }
    }
}
