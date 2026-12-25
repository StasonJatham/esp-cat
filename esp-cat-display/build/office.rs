use super::{Canvas, PANEL};

const MINT: u32 = 0x80e4bf;
const GOLD: u32 = 0xffbc63;
const BLUE: u32 = 0x89d1f6;

pub(super) fn digits(save: &mut impl FnMut(&str, Canvas, bool)) {
    for (i, color) in [MINT, GOLD, BLUE, 0xfff9eb, 0xff6961]
        .into_iter()
        .enumerate()
    {
        for c in "0123456789,:Wh%k-+C°".chars() {
            let mut tile = Canvas::new(16, 24, PANEL);
            tile.label(8, 12, 20., &c.to_string(), color);
            save(
                if i == 0 && c == '0' {
                    "OFFICE_VALUE"
                } else {
                    ""
                },
                tile,
                false,
            );
        }
    }
}

fn icon(tile: &mut Canvas, left: usize, top: usize, scale: usize, pattern: &str) {
    for (y, row) in pattern.split('/').enumerate() {
        for (x, p) in row.bytes().enumerate() {
            let color = match p {
                b'b' => BLUE,
                b'm' => MINT,
                b'd' => 0x395575,
                b'w' => 0xffefc4,
                b'g' => GOLD,
                _ => continue,
            };
            tile.rect(left + x * scale, top + y * scale, scale, scale, 0, color);
        }
    }
}

pub(super) fn paint(tile: &mut Canvas, i: usize) {
    let battery = ".........../.........../mmmmmmmmm../m.......m../m.......mmm/m.......mmm/m.......mmm/m.......m../mmmmmmmmm..";
    let sun = ".....g...../.g.......g./...ggggg.../..gwwwwwg../..gwwwwwg../g.gwwwwwg.g/..gwwwwwg../..gwwwwwg../...ggggg.../.g.......g./.....g.....";
    let house = ".....b...../....bbb..b./...bbwbb.b./..bbwwwbbb./.bbwwwwwbb./bbwwwwwwwbb/.bwwwwwwwb./.bwddwwwb../.bwddwbbwb./.bwddwwwwb./.bbddbbbbb.";
    let bolt = "......ggg../.....ggg.../....ggg..../...ggg...../..gggggggg./.gggggggg../.....ggg.../....ggg..../...ggg...../..gg.......";
    let rows = match i {
        7 => {
            icon(
                tile,
                163,
                22,
                3,
                "...bbbbb.../.bbwwwwwbb./.bwdddddwb./bw.......wb/bw.......wb/bw.......wb/bdbb...bbdb/bdbb...bbdb/bdbb...bbdb/.dbb...bbd./..db...bd..",
            );
            return;
        }
        8 => {
            icon(
                tile,
                156,
                25,
                3,
                "...mmmmm.../.mm.....mm./.m.......m./m.........m/m.........m/m....ww...m/m.....ww..m/m.........m/.m.......m./.mm.....mm./...mmmmm...",
            );
            tile.label(-18, 79, 16., "Erstmals", 0xb5cce6);
            return;
        }
        9 => {
            tile.label(-18, 79, 16., "In den letzten 12 Stunden", 0xb5cce6);
            return;
        }
        10 => {
            tile.label(-18, 42, 17., "PC", BLUE);
            tile.label(-18, 75, 17., "Schrank", GOLD);
            return;
        }
        11 => [("Akkustand", battery), ("Solar", sun), ("Netzbezug", house)],
        12 => [
            (
                "Heute noch",
                ".....g...../.g.......g./.........../...ggggg.../..gwwwwwg../g.gwwwwwg.g/bbbbbbbbbbb/.........../..bbbbbbb../....bbb....",
            ),
            ("Morgen", sun),
            (
                "Spitze um",
                ".....g...../....ggg..g./...ggggg.g./..g..g..gg./.g...g...g./.....g...../.....g...../.....g...../.....g...../.........../bbbbbbbbbbb",
            ),
        ],
        13 => [
            ("USV-Akku", battery),
            ("USV-Last", bolt),
            (
                "Min : Sek",
                "...bbbbb.../.bb.....bb./.b...w...b./b....w....b/b....w....b/b....ww...b/b......w..b/b.........b/.b.......b./.bb.....bb./...bbbbb...",
            ),
        ],
        _ => return,
    };
    for (j, (title, pattern)) in rows.into_iter().enumerate() {
        let y = 19 + j * 31;
        icon(tile, 17, y - 11, 2, pattern);
        tile.label(-46, y as i32, 15., title, 0xb5cce6);
    }
}
