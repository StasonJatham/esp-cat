use super::{Context, Id, IdleScene};
use crate::pet::{Steps, art::*};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Story {
    Classic,
    SlowMorning,
    Programmer,
    LostMouse,
    Cardboard,
    Yarn,
    CozyRain,
    Supper,
    ClockOut,
    Nightmare,
    Spill,
    WinterBreak,
    Room,
}

impl Story {
    pub(super) fn pick(id: Id, c: Context, dish: Option<Dish>, roll: u32) -> Self {
        use Story::*;
        let pick = match id {
            Id::Lunch if dish == Some(Dish::Pizza) => Supper,
            _ if roll.is_multiple_of(4) => Classic,
            Id::ReactSurprised if WinterBreak.fits(c) => WinterBreak,
            Id::ReactSurprised if SlowMorning.fits(c) => SlowMorning,
            Id::ReactDance => Programmer,
            Id::ReactWave if ClockOut.fits(c) => ClockOut,
            Id::ReactWave => LostMouse,
            Id::ReactJump if roll & 4 == 0 => Yarn,
            Id::ReactJump => Cardboard,
            Id::ReactRelaxed if CozyRain.fits(c) => CozyRain,
            Id::ReactBashful if Nightmare.fits(c) => Nightmare,
            Id::ReactBashful => Spill,
            Id::ReactProud | Id::ReactRelaxed => Room,
            _ => Classic,
        };
        if pick.fits(c) { pick } else { Classic }
    }

    pub(super) fn fits(self, c: Context) -> bool {
        match self {
            Self::WinterBreak => {
                (5..11).contains(&c.hour)
                    && c.has(Context::SNOW | Context::FROST)
                    && !c.has(Context::WARM | Context::HOT)
            }
            Self::SlowMorning => (5..11).contains(&c.hour),
            Self::Programmer | Self::LostMouse => (6..18).contains(&c.hour),
            Self::CozyRain => c.has(Context::RAIN),
            Self::ClockOut => (17..21).contains(&c.hour),
            Self::Nightmare => !(6..20).contains(&c.hour),
            _ => true,
        }
    }

    pub(super) const fn timing(self, next: Id) -> Steps {
        match next {
            Id::ReactRelaxed if matches!(self, Story::ClockOut) => {
                &[(0, 170), (1, 230), (2, 890), (1, 270), (3, 560)]
            }
            Id::Work => &[(1, 170), (2, 150), (1, 180), (2, 220), (3, 560)],
            Id::ReactSleepy => &[(1, 600), (2, 1000), (3, 1000)],
            Id::ReactJump => &[(1, 200), (2, 180), (3, 340)],
            _ => &[(1, 350), (2, 400), (3, 650)],
        }
    }

    fn beats(self) -> &'static [Id] {
        use Id::*;
        match self {
            Self::Programmer => &[Work, ReactSurprised, Work, ReactDance],
            Self::LostMouse => &[Work, ReactCurious, ReactProud],
            Self::Cardboard | Self::Yarn => &[],
            Self::CozyRain | Self::Room => &[ReactCurious, ReactRelaxed, ReactSleepy],
            Self::ClockOut => &[Work, ReactRelaxed, ReactCurious],
            Self::Nightmare => &[ReactSleepy, ReactSurprised, ReactRelaxed],
            Self::Spill => &[ReactDrink, ReactSurprised, ReactBashful],
            Self::SlowMorning => &[Yawn, ReactCurious, Coffee, ReactProud],
            Self::WinterBreak => &[ReactSurprised, ReactRelaxed, Coffee],

            Self::Classic | Self::Supper => &[],
        }
    }
}

impl IdleScene {
    pub fn story_name(self) -> &'static str {
        match self.story {
            Story::Classic => "classic",
            Story::SlowMorning => "slow_morning",
            Story::Programmer => "programmer",
            Story::LostMouse => "lost_mouse",
            Story::Cardboard => "cardboard",
            Story::Yarn => "yarn",
            Story::CozyRain => "cozy_rain",
            Story::Supper => "supper",
            Story::ClockOut => "clock_out",
            Story::Nightmare => "nightmare",
            Story::Spill => "spill",
            Story::WinterBreak => "winter_break",
            Story::Room => "room",
        }
    }

    pub(super) fn advance_story(&mut self) -> Option<Steps> {
        if let Some(next) = self
            .game_beat()
            .or_else(|| self.story.beats().get(usize::from(self.stage)).copied())
        {
            self.stage += 1;
            self.beat = next;
            return Some(self.story.timing(next));
        }
        if self.stage != 0 {
            self.story = Story::Classic;
            self.stage = 0;
            self.beat = Id::ReactProud;
        }
        None
    }
}

impl IdleScene {
    pub(super) fn adventure_pose(self, f: usize) -> Pose {
        use Posture::*;
        use Story::*;
        let mut p = sitting([0, 5, 4, 3][f]);
        let key = (self.story, self.stage);
        match key {
            (Programmer, 1..=3) | (LostMouse | ClockOut, 1) => {
                p = Id::Work.pose([0, 6, 7, 10][f]);
                if self.beat == Id::ReactSurprised {
                    p.eyes = Eyes::Wide;
                    p.look.mouth = Mouth::Open;
                    p.head_dy = [0, -1, -1, 0][f];
                    p.typing = 0;
                }
            }
            (Programmer, 4) => {
                p.eyes = Eyes::Happy;
                p.paw_l = [0, 3, 4, 2][f];
                p.paw_r = [1, 3, 4, 1][f];
                p.y = [3, 2, 1, 2][f];
                p.look.mouth = Mouth::Smile;
            }
            (SlowMorning, 1) => p = Id::Yawn.pose([1, 6, 8, 2][f]),
            (SlowMorning | WinterBreak, 3) => {
                p = Id::Coffee.pose([0, 1, 3, 7][f]);
                if self.story == WinterBreak {
                    p.look.neck = Neck::Scarf;
                }
            }
            (WinterBreak, 1) => {
                p.head_dx = [0, -1, 1, 0][f];
                p.eyes = Eyes::Cold;
            }
            (WinterBreak, 2) => {
                p.look.neck = Neck::Scarf;
                p.eyes = Eyes::Happy;
            }
            (Nightmare, 1) => {
                p.set_posture(BellyUp);
                p.paw_l = [0, 1, 3, 0][f];
                p.twitch = f == 2;
            }
            (Spill | Nightmare, 2) => {
                p.eyes = Eyes::Wide;
                p.look.mouth = Mouth::Open;
                p.head_dy = [0, -1, 0, 1][f];
                p.gaze_y = 1;
                p.gaze = -2;
            }
            (ClockOut, 2) => {
                p.rise_and_stretch(f);
                p.head_dy = [1, -2, 1, 0][f];
                p.head_dx = [1, 0, -1, 0][f];
                p.breath = [0, -1, 1, 0][f];
                p.eyes = [Eyes::Half, Eyes::Closed, Eyes::Closed, Eyes::Happy][f];
                p.look.mouth = if f == 2 { Mouth::Open } else { Mouth::Smile };
            }
            (ClockOut, 3) | (CozyRain, 1) => {
                p.set_posture(Back);
                p.head_dx = [-1, 0, 1, 0][f];
            }
            (CozyRain, 2) | (Spill, 3) => {
                p.set_posture(Prone);
                p.paw_l = [0, 2, 1, 0][f];
                p.paw_r = [2, 0, 1, 2][f];
            }
            (CozyRain, 3) => p.set_posture(Chin),
            (Yarn | Cardboard, 1) | (LostMouse, 2) => {
                p.set_posture(Crouch);
                p.paw_l = [0, 1, 3, 0][f];
                p.head_dx = [1, 0, -1, 0][f];
                p.gaze_y = 1;
            }
            (Yarn, 2) => {
                p.set_posture(Stand);
                p.paw_l = [2, 0, 1, 3][f];
                p.paw_r = [0, 2, 1, 0][f];
                p.head_dx = [-1, 0, 1, 1][f];
                p.head_dy = [0, -1, 0, 1][f];
                p.gaze = [-1, 0, 1, 2][f];
                p.eyes = Eyes::Open;
                p.tail = [0, 0, 2, 4][f];
                p.breath = [0, 1, 0, -1][f];
            }
            (Yarn | Cardboard, 3) if self.beat == Id::ReactSleepy => {
                p.set_posture(Chin);
                p.eyes = if f < 2 { Eyes::Half } else { Eyes::Closed };
                p.head_dy = [0, 1, 2, 2][f];
            }
            (Yarn | Cardboard, 3) if self.beat == Id::ReactProud => {
                p.eyes = Eyes::Happy;
                p.look.mouth = Mouth::Smile;
                p.paw_r = [0, 2, 4, 2][f];
                p.head_dy = [0, -1, -1, 0][f];
            }
            (Yarn, 3) => {
                p.set_posture(BellyUp);
                p.eyes = Eyes::Wide;
                p.paw_r = [1, 2, 3, 1][f];
            }
            (Cardboard, 2) => {
                p.set_posture(Stand);
                p.head_dy = [2, 1, -2, 2][f];
                p.tail = [0, 0, 2, 4][f];
                p.paw_l = [0, 2, 3, 1][f];
                p.paw_r = [0, 0, 2, 0][f];
            }
            (Cardboard, 3) => {
                p.set_posture(Hide);
                p.gaze = [-2, -1, 1, 2][f];
                p.eyes = if f == 1 { Eyes::Closed } else { Eyes::Open };
            }
            (SlowMorning, 2) | (Spill, 1) => {
                p.set_posture(Side);
                p.head_dx = [1, 0, -1, 0][f];
                p.paw_l = [0, 1, 2, 1][f];
                p.gaze_y = 1;
            }
            (Room, _) => {
                p.gaze = -2;
                p.gaze_y = 1;
                p.paw_l = [0, 1, 3, 0][f];
            }
            _ => {
                p.look.mouth = Mouth::Smile;
                p.eyes = Eyes::Happy;
                p.head_dy = [0, -1, 0, 1][f];
            }
        }
        p
    }
}

#[test]
fn classic_and_toy_decisions_use_independent_bits() {
    let mut counts = [0; 3];
    for roll in 0..256 {
        let i = match Story::pick(Id::ReactJump, Context::default(), None, roll) {
            Story::Classic => 0,
            Story::Cardboard => 1,
            Story::Yarn => 2,
            _ => unreachable!(),
        };
        counts[i] += 1;
    }
    assert_eq!(counts, [64, 96, 96]);
}
