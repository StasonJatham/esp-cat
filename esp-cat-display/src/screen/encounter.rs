mod objects;
use crate::{
    pet::{
        Context,
        art::{Eyes, Glasses, Pose},
    },
    state::{Data, Room, Theme, Weather},
};
#[cfg(any(feature = "firmware", test))]
pub(super) use objects::story_label;
pub(super) use objects::{interact, pendant};

type Sprite = &'static [&'static str];

const DROP: Sprite = &[
    "...N...", "..NbN..", ".Nb7aN.", ".N77ac.", "Nb7baac", "Nbaaaac", ".NcccN.", "..NNN..",
];
const SPLASH: Sprite = &["b.....b", "c.7.b.c", ".a...a.", "...b..."];
const FLAKE: Sprite = &[
    "...b...", ".bD7Db.", ".D777D.", "b77777b", ".D777D.", ".bD7Db.", "...b...",
];
const LEAF: Sprite = &["...NNN", ".NGGTN", "NGTTGN", "NTTGN.", ".NNN..", "N....."];
const PLANE: Sprite = &[
    "......NN", "...NN77N", "NN7777N.", "N77baN..", ".NNc7N..", "..NaN...", "..NN....",
];
const WINGS: Sprite = &[".b...b.", "aab#bpp", "abb#ppP", ".ac#Pp.", "..c.P.."];
const FLAP: Sprite = &[".b...b.", "..b#p..", "..a#P..", "..c.P.."];
const ROBIN: Sprite = &[
    "..NNN...", ".Nw#vN..", "1wppvNN.", ".NppvvvN", "..NwwNN.", "...NN...",
];
const FIREFLY: Sprite = &[".b.b.", "bb#bb", ".212.", ".171.", "..1.."];

pub(super) fn reach(
    room: Room,
    data: &Data,
    pose: &mut Pose,
    f: usize,
) -> Option<(i32, i32, Sprite)> {
    if room.theme == Theme::Sign || room.warning != 0 || f >= 4 {
        return None;
    }
    let insects = matches!(data.date[3..5], [b'0', b'4'..=b'9'])
        && data.signals & (Context::FROST | Context::SNOW) == 0;
    let (sprite, release) = match room.weather {
        Weather::Rain | Weather::Downpour | Weather::Thunderstorm if f == 3 => (SPLASH, (38, 19)),
        Weather::Rain | Weather::Downpour | Weather::Thunderstorm => (DROP, (38, 19)),
        Weather::Snow | Weather::Sleet | Weather::Hail => (FLAKE, (44, 13)),
        Weather::Wind | Weather::OvercastWind => (LEAF, (44, 14)),
        _ if room.theme == Theme::Office => (PLANE, (43, 9)),
        _ if !insects => (ROBIN, (44, 11)),
        _ if room.phase == 4 => (FIREFLY, (44, 11)),
        _ if room.theme == Theme::Mountains => (LEAF, (44, 14)),
        _ if f.is_multiple_of(2) => (WINGS, (44, 12)),
        _ => (FLAP, (44, 12)),
    };
    pose.paw_l = 0;
    pose.paw_r = [0, 1, 4, 2][f];
    pose.tail = [0, 4, 9, 5][f];
    pose.tail_curl = [0, 0, 1, 1][f];
    pose.gaze = if pose.look.glasses == Glasses::None {
        2
    } else {
        1
    };
    pose.gaze_y = [-1, 0, 1, if release.1 > 15 { 1 } else { -1 }][f];
    pose.head_dx = [0, 1, 1, 0][f];
    pose.head_dy = [-1, 0, 1, 0][f];
    pose.eyes = Eyes::Open;
    let (x, y) = pose.paw_anchor(1);
    let (cx, bottom) = [(43, 8), (41, 13), (x + 3, y + 1), release][f];
    Some((
        cx - sprite[0].len() as i32 / 2,
        bottom - sprite.len() as i32,
        sprite,
    ))
}

#[test]
fn targets_follow_season_and_touch_the_same_paw() {
    use crate::pet::art::sitting;
    let mut room = Room {
        theme: Theme::City,
        weather: Weather::Clear,
        phase: 1,
        warning: 0,
        pollen: 0,
    };
    let mut data = Data::OFF;
    data.date = *b"23.12.2026";
    let mut pose = sitting(0);
    assert_eq!(reach(room, &data, &mut pose, 2).unwrap().2, ROBIN);
    data.date = *b"01.05.2026";
    assert_eq!(reach(room, &data, &mut pose, 2).unwrap().2, WINGS);
    data.signals = Context::FROST;
    assert_eq!(reach(room, &data, &mut pose, 2).unwrap().2, ROBIN);
    data.signals = 0;
    for (theme, weather, target) in [
        (Theme::City, Weather::Rain, DROP),
        (Theme::Office, Weather::Clear, PLANE),
        (Theme::Mountains, Weather::Clear, LEAF),
        (Theme::Retreat, Weather::Snow, FLAKE),
    ] {
        room.theme = theme;
        room.weather = weather;
        let (x, y, sprite) = reach(room, &data, &mut pose, 2).unwrap();
        assert_eq!(sprite, target);
        assert_eq!(pose.paw_l, 0);
        let (px, py) = pose.paw_anchor(1);
        assert_eq!(y + sprite.len() as i32 - 1, py);
        assert!((x - px).abs() <= 1);
    }
    room.theme = Theme::Sign;
    assert!(reach(room, &data, &mut pose, 2).is_none());
    room.theme = Theme::City;
    room.warning = 2;
    assert!(reach(room, &data, &mut pose, 2).is_none());
}

#[test]
fn the_room_target_moves_within_bounds_and_clears_its_old_columns() {
    use crate::{live::Painter, pet::art::sitting};
    let mut painter = Painter::EMPTY;
    for weather in [Weather::Clear, Weather::Rain, Weather::Snow, Weather::Wind] {
        let room = Room {
            theme: Theme::City,
            weather,
            phase: 1,
            warning: 0,
            pollen: 0,
        };
        for f in 0..4 {
            let mut pose = sitting(f);
            let stamp = reach(room, &Data::OFF, &mut pose, f).unwrap();
            let (x, y, sprite) = stamp;
            assert!(x >= 0 && x + sprite[0].len() as i32 <= 48);
            assert!(y >= 0 && y + sprite.len() as i32 <= 40);
            painter.draw(&pose, f, false);
            let mut before = Painter::EMPTY;
            before.draw(&pose, f, false);
            let changed = painter.draw_with(&pose, f, false, Some(stamp));
            assert_ne!(changed, 0);
            assert_eq!(painter.draw(&pose, f, false), changed);
            for u in 0..48 {
                assert_eq!(painter.column(u), before.column(u));
            }
        }
    }
}
