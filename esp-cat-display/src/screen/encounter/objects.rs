use super::{Data, Eyes, Pose, Room, Sprite, reach};
use crate::pet::{Id, IdleScene, Object, Story, art::Posture};

type Target = (i32, i32, Sprite);

const ALERT: Sprite = &[
    ".####.", "#pppp#", "#p77p#", "#p77p#", "#pppp#", "#p77p#", "#pppp#", ".####.",
];
const CHECK: Sprite = &[
    ".....NN", "....N7N", "N..N7TN", "N7N7TN.", ".N7TN..", "..NN...",
];
const MOUSE: Sprite = &[
    "....NN.NN.",
    "...NppNppN",
    "..NvvvvvN.",
    "NNvv7#vvvN",
    "NpvvvvvvvN",
    ".NNwwwwNN.",
];
const BALL: Sprite = &[
    "..####...",
    ".#pPPp#..",
    "#pppPPp#.",
    "#PpppPP#.",
    "#pPpPpp#.",
    "#ppPPpP#.",
    ".#PppP#..",
    "..####PpP",
];
const TANGLED: Sprite = &[
    "..pp....pp.......p.",
    ".p..p..p..ppp...p..",
    "p...ppp....p.ppp...",
    "pppp..p...p....p..p",
    "......pppp.....ppp.",
];
const CARTON: Sprite = &[
    "..##############..",
    ".#gggggg#gggggg#..",
    "#gggggg#gggggg#...",
    "#################",
    ".#ooooooyyooooo#.",
    ".#ooooooyyooooo#.",
    ".#ooo++ooooo++o#.",
    ".#ooo++ooooo++o#.",
    ".#rrrrrrrrrrrrr#.",
    ".###############.",
];
const CUP: Sprite = &[
    ".######..",
    "#++++++#.",
    "#7aaaab##",
    "#77aaab.#",
    "#7abbbb##",
    "NbbbbbN..",
    ".NNNNN...",
];
const SPILL: Sprite = &[
    ".NNNNNN.", "NbbbbbbN", "Naaa777N", "NaaaaaaN", "NNNNNNNN", "..+++...", "++t+++++",
];
const CLOTH: Sprite = &[".NNNNNN.", "N77bb77N", "N7bb77bN", ".NNNNNN."];
const LID: Sprite = &[
    "NNNNNNNNNNNNNNNNNNNNN",
    "NvvvvvvvwwwwvvvvvvvvN",
    "NNNNNNNNNNNNNNNNNNNNN",
];
const BOOK: Sprite = &[
    ".NNNNNN...NNNNNN.",
    "NwwwwwwN.NwwwwwwN",
    "NwvvvvwwNwwvvvvwN",
    "NwwwwwwwNwwwwwwwN",
    "NwvvvvwwNwwvvvvwN",
    "NwwwwwwwNwwwwwwwN",
    "NPPPPPPPNPPPPPPPN",
    ".NNNNNNNNNNNNNNN.",
];
const PAGE: Sprite = &[
    ".NNNNNNNNNN......",
    "Nwwwwwww7wN......",
    "Nwvvvvww7wN.....N",
    "Nwwwwwww7wNwwwwwN",
    "Nwvvvvww7wNvvvvwN",
    "Nwwwwwww7wNwwwwwN",
    "NPPPPPPPNPPPPPPPN",
    ".NNNNNNNNNNNNNNN.",
];
const PLANT: Sprite = &[
    ".....LL.", ".LL.LTG.", ".GTGTG..", "..GG..LL", "...GGTG.", "...GG...", "########", "#gggggg#",
    ".#orr#..", ".#rrr#..", "..###...",
];
const BENT: Sprite = &[
    "........", "......LL", "..LL.LTG", "..GTGTG.", "...GG.LL", "...GGTG.", "########", "#gggggg#",
    ".#orr#..", ".#rrr#..", "..###...",
];
const CALENDAR: Sprite = &[
    "..N...N..",
    ".NNNNNNN.",
    "NpppppppN",
    "NwwwwwwwN",
    "NwvvwvvwN",
    "NwwwwwwwN",
    "NwvvwPPwN",
    "NwwwwwwwN",
    ".NNNNNNN.",
];
const TURN: Sprite = &[
    "..N...N..",
    ".NNNNNNN.",
    "NpppppppN",
    "NwwwwwwwN",
    "NwvvwNNNN",
    "NwwwNwwN.",
    "NwvvNwN..",
    "NwwwNN..N",
    ".NNNNNNN.",
];
const LAMP: Sprite = &[
    "..N..", "..N..", "..N..", "..N..", "..N..", "..N..", "..N..", "..N..", "..N..", "..N..",
    "..N..", "..N..", "..N..", "..N..", "..N..", "..N..", "..N..", ".NNN.", "N171N", "N111N",
    ".N2N.",
];

pub(in crate::screen) fn pendant(target: Option<Target>) -> Option<u8> {
    target
        .filter(|t| t.2.len() == LAMP.len() && t.2 == LAMP)
        .map(|t| t.0 as u8 + 2)
}
const PAD: Sprite = &[
    ".NNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNN.",
    "NpppPPpppPPpppPPpppPPpppPPpppPPppN",
    ".PPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPP.",
    ".NNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNN.",
];
const GLASS: Sprite = &["...b..b.", "..7..7..", ".b..7..b", "...b..7.", ".....b.."];

const CLOSED: Sprite = &[
    ".NNNNNNNN.",
    "NPPPPPPPPN",
    "NP7777PPPN",
    "NPPPPPPPPN",
    "NPPPPPPPPN",
    "NwwwwwwwwN",
    ".NNNNNNNN.",
];

enum Action {
    TapGlass,
    Pull,
    Brush,
    Read,
    TurnPage,
    Knead,
    Climb,
}

impl Object {
    fn slot(self) -> (Action, Posture, i32, i32) {
        use Action::*;
        use Posture::*;
        match self {
            Self::Window => (TapGlass, Sit, 5, 20),
            Self::Lamp => (Pull, Sit, 37, 0),
            Self::Plant => (Brush, Side, 2, 26),
            Self::Book => (Read, Prone, 12, 29),
            Self::Calendar => (TurnPage, Sit, 0, 20),
            Self::Cushion => (Knead, Prone, 3, 35),
            Self::Sill => (Climb, Stand, 20, 33),
        }
    }
}

fn room_object(room: Option<Room>, scene: IdleScene, p: &mut Pose, f: usize) -> Option<Target> {
    use Action::*;
    let object = scene.selection(room.map(|r| r.theme))?;
    let stage = scene.stage;
    let touch = stage == 2;
    let settle = stage == 3;
    let peak = touch && f == 2;
    let swing = [0, 1, 2, 1][f];
    let (action, posture, x, y) = object.slot();
    if touch {
        p.set_posture(posture);
    }
    Some(match action {
        TapGlass => {
            if settle {
                p.set_posture(Posture::Back);
                return None;
            }
            p.gaze_y = -1;
            p.paw_l = if touch { [1, 3, 4, 2][f] } else { 0 };
            p.head_dx = -1;
            if !touch {
                return None;
            }
            let (x, y) = p.paw_anchor(-1);
            ((x - 6).max(0), y - 5, GLASS)
        }
        Pull => {
            p.gaze_y = -1;
            p.gaze = 2;
            p.paw_l = 0;
            p.paw_r = if touch { [1, 3, 4, 2][f] } else { 0 };
            p.head_dx = 1;
            let shift = if touch {
                [0, -1, -2, 3][f]
            } else if settle {
                [1, -1, 1, 0][f]
            } else {
                0
            };
            (x + shift, y, LAMP)
        }
        Brush => {
            p.set_posture(Posture::Side);
            p.head_dx = if touch { -swing.min(1) } else { 0 };
            p.paw_l = if touch { swing } else { 0 };
            if peak {
                p.eyes = Eyes::Closed;
            }
            (x, y, if peak { BENT } else { PLANT })
        }
        Read => {
            p.gaze = if f < 2 { -1 } else { 1 };
            if settle {
                p.eyes = Eyes::Half;
            }
            p.paw_l = 0;
            p.paw_r = if touch { swing } else { 0 };
            if !scene.book_open && (stage == 1 || touch && f < 2) {
                (x + 4, y + 1, CLOSED)
            } else {
                (x, y, if peak { PAGE } else { BOOK })
            }
        }
        TurnPage => {
            p.head_dx = -1;
            p.paw_l = if touch { 2 + swing } else { 0 };
            (x, y, if peak { TURN } else { CALENDAR })
        }
        Knead => {
            if settle {
                p.set_posture(Posture::Chin);
            } else if touch {
                p.paw_l = [0, 2, 0, 2][f];
                p.paw_r = 2 - p.paw_l;
            }
            (x, y + i32::from(peak), PAD)
        }
        Climb => {
            if !touch {
                p.set_posture(if settle {
                    Posture::Prone
                } else {
                    Posture::Side
                });
            }
            p.head_dx = if touch { [-1, 0, 1, 1][f] } else { 0 };
            if touch {
                p.paw_r = 2 - p.paw_l.min(2);
            }
            return None;
        }
    })
}

pub(in crate::screen) fn interact(
    scene: IdleScene,
    room: Option<Room>,
    data: &Data,
    p: &mut Pose,
    f: usize,
) -> Option<Target> {
    use Story::*;
    if f >= 4 {
        return None;
    }
    if scene.stage == 0 {
        return room
            .filter(|_| scene.beat == Id::ReactCurious)
            .and_then(|r| reach(r, data, p, f));
    }
    Some(match (scene.story, scene.stage) {
        (Room, _) => return room_object(room, scene, p, f),
        (Programmer, 2) => (39, 5, ALERT),
        (Programmer, 3) if f == 3 => (38, 5, CHECK),
        (LostMouse, 2) => (2, 34, LID),
        (LostMouse, 3) => ([3, 5, 8, 9][f], 31, MOUSE),
        (Cardboard, 1) => (0, 28, CARTON),
        (Cardboard, 2) => ([3, 7, 10, 13][f], 28, CARTON),
        (Yarn, 1) => ([2, 3, 7, 10][f], 30, BALL),
        (Yarn, 2) => ([12, 16, 21, 25][f], 30, BALL),
        (Yarn, 3) if scene.beat != Id::ReactBashful => (24, 31, BALL),
        (Cardboard, 3) if scene.beat != Id::ReactBashful => (0, 28, CARTON),
        (Yarn, 3) => (22, 18 + (f % 2) as i32, TANGLED),
        (SlowMorning, 2) | (Spill, 1) => (2, 30, CUP),
        (Spill, 2) => (1, 31, SPILL),
        (Spill, 3) => ([2, 6, 3, 7][f], 33, CLOTH),
        (ClockOut, 2) => (10, 35, LID),
        _ => return None,
    })
}

#[cfg(any(feature = "firmware", test))]
pub(in crate::screen) fn story_label(scene: IdleScene, room: Option<Room>) -> &'static str {
    if scene.story != Story::Room || scene.stage == 0 {
        return scene.story_name();
    }
    let Some(object) = scene.selection(room.map(|r| r.theme)) else {
        return scene.story_name();
    };
    match object {
        Object::Window => "window",
        Object::Lamp => "lamp",
        Object::Plant => "plant",
        Object::Book => "book",
        Object::Calendar => "calendar",
        Object::Cushion => "cushion",
        Object::Sill => "sill",
    }
}

#[test]
fn registered_objects_animate_and_every_sprite_stays_inside_pauls_canvas() {
    use crate::{
        live::Painter,
        pet::{Context, Engine},
        state::{Theme, Weather},
    };
    let c = Context {
        online: true,
        hour: 15,
        ..Context::default()
    };
    let mut objects = [false; 7];
    let mut painter = Painter::EMPTY;
    for theme in [
        Some(Theme::City),
        Some(Theme::Mountains),
        Some(Theme::Office),
        Some(Theme::Retreat),
        Some(Theme::Sign),
        None,
    ] {
        for seed in 0..256 {
            let mut engine = Engine::new(c, 0);
            engine.set_theme(theme);
            engine.advance(c, 20000, seed);
            while let Some(scene) = engine.idle_scene() {
                if matches!(scene.story, Story::Classic | Story::Supper) {
                    break;
                }
                if scene.stage != 0 {
                    let room = theme.map(|theme| Room {
                        theme,
                        phase: 1,
                        weather: Weather::Clear,
                        warning: 0,
                        pollen: 0,
                    });
                    let mut p = scene.pose(engine.frame, false);
                    let f = usize::from(engine.frame.index);
                    let target = interact(scene, room, &Data::OFF, &mut p, f);
                    if let Some((x, y, sprite)) = target {
                        assert!(
                            x >= 0 && sprite.iter().all(|row| x + row.len() as i32 <= 48),
                            "{x} {scene:?}"
                        );
                        assert!(y >= 0 && y + sprite.len() as i32 <= 40, "{y} {scene:?}");
                    }
                    if scene.story == Story::Room {
                        let obj = scene.selection(theme).unwrap();
                        if matches!(theme, None | Some(Theme::Sign)) {
                            assert!(matches!(obj, Object::Book | Object::Cushion));
                        }
                        if scene.stage == 2 && f == 2 {
                            if !objects[obj as usize] {
                                println!("{} {theme:?} seed={seed}", story_label(scene, room));
                            }
                            if !objects[obj as usize] {
                                assert_eq!(p.posture, obj.slot().1);
                            }
                            for phase in 0..5 {
                                for &code in b"SPCRNFLWTMHDBVE" {
                                    let alternate = room.map(|r| Room {
                                        phase,
                                        weather: Weather::parse(code).unwrap(),
                                        ..r
                                    });
                                    let mut pose = scene.pose(engine.frame, false);
                                    assert_eq!(
                                        interact(scene, alternate, &Data::OFF, &mut pose, f),
                                        target
                                    );
                                }
                            }
                            objects[obj as usize] = true;
                            if obj == Object::Lamp {
                                let (px, py) = p.paw_anchor(1);
                                let (x, y, rows) = target.unwrap();
                                assert!((x + 2 - px).abs() <= 3);
                                assert_eq!(y + rows.len() as i32 - 1, py);
                            }
                            assert!(
                                target.is_some()
                                    || obj == Object::Sill && p.posture == Posture::Stand
                            );
                        }
                    }
                    painter.draw_with(&p, f, false, target);
                }
                engine.advance(c, engine.due, seed);
            }
        }
    }
    assert!(objects.into_iter().all(|found| found));
}
