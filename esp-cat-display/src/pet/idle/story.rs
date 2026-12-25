use super::{IdleScene, stream};
use crate::pet::{Feelings, Id, Steps, art::*};

fn follow(beat: Id, action: Id, roll: u32, needs: Feelings, hour: u8) -> Id {
    use Id::*;
    let percent = roll % 100;
    match beat {
        ReactDrink if percent < 45 + u32::from(needs.tired) / 2 => Yawn,
        ReactDrink if roll & 1 == 0 => Coffee,
        Yawn if action == ReactRelaxed => ReactSleepy,
        ReactDrink | Yawn => Latte,
        Latte => ReactSleepy,
        ReactSleepy | Coffee if action == ReactDrink => {
            if (6..18).contains(&hour) {
                Work
            } else {
                ReactRelaxed
            }
        }
        ReactSurprised => ReactCurious,
        ReactCurious if percent < 50 + u32::from(needs.curious) / 3 => ReactJump,
        ReactCurious => ReactBashful,
        ReactJump if percent < 55 + u32::from(needs.happy) / 3 => ReactProud,
        ReactJump => ReactBashful,
        ReactWave if percent < 40 => ReactBashful,
        ReactWave => ReactDance,
        ReactDance if percent < 60 => ReactJump,
        ReactDance => ReactProud,
        ReactRelaxed if action == ReactRelaxed => Yawn,
        ReactRelaxed if percent < 30 => action,
        ReactRelaxed => ReactCurious,
        _ => ReactRelaxed,
    }
}

impl IdleScene {
    pub(in crate::pet) fn finished(self, id: Id) -> bool {
        (id == Id::ReactDrink && matches!(self.beat, Id::Work | Id::ReactRelaxed))
            || self.game_finished()
    }

    pub(in crate::pet) fn next_steps(
        &mut self,
        id: Id,
        random: u32,
        feelings: Feelings,
        hour: u8,
    ) -> Steps {
        if matches!(id, Id::Sleep | Id::Lunch) {
            return (id.spec().play)(random, feelings);
        }
        if let Some(steps) = self.advance_story() {
            return steps;
        }
        self.beat = follow(self.beat, id, stream(random, 10), feelings, hour);
        self.motion = self.motion.next(stream(random, 6), self.beat != id);
        match self.beat {
            Id::Yawn => &[(1, 200), (2, 550), (1, 180), (3, 380)],
            Id::Coffee | Id::Latte => &[(0, 620), (1, 220), (2, 520), (3, 1050)],
            Id::ReactSleepy => &[(1, 160), (2, 220), (3, 520)],
            Id::Work if random.is_multiple_of(3) => &[(3, 530), (0, 240)],
            Id::Work => &[(1, 180), (2, 160), (1, 170), (2, 210), (0, 360)],
            Id::ReactCurious => &[(1, 330), (2, 300), (3, 510)],
            _ => self.motion.steps(self.beat, random, feelings),
        }
    }

    pub(in crate::pet) fn pause(self, random: u32) -> u32 {
        if self.stage != 0 {
            return 220 + random % 250;
        }
        match self.beat {
            Id::Work | Id::Sleep | Id::Lunch => 1000 + random % 2001,
            Id::ReactRelaxed => 1400 + random % 2601,
            _ => 180 + random % 241,
        }
    }

    pub(super) fn story_pose(self, action: Id, f: usize) -> Option<Pose> {
        if self.stage != 0 {
            return Some(self.adventure_pose(f));
        }
        Some(match self.beat {
            Id::ReactDrink => {
                let mut p = Id::Work.pose([6, 7, 9, 0][f]);
                p.eyes = [Eyes::Open, Eyes::Half, Eyes::Closed, Eyes::Half][f];
                p.head_dy = [0, 0, 1, 1][f];
                p
            }
            Id::Yawn => Id::Yawn.pose([1, 6, 8, 2][f]),
            Id::Coffee | Id::Latte => self.beat.pose([0, 1, 3, 7][f]),
            Id::ReactSleepy if action == Id::ReactRelaxed => {
                let mut p = sitting(0);
                p.paw_l = [1, 3, 6, 2][f];
                p.head_dx = [0, -1, -2, -1][f];
                p.head_dy = [0, 1, 2, 1][f];
                p.eyes = if f == 3 { Eyes::Happy } else { Eyes::Closed };
                p.look.mouth = if f == 2 { Mouth::Chew } else { Mouth::Smile };
                p
            }
            Id::ReactSleepy => {
                let mut p = Id::Latte.pose(7);
                p.milk_foam &= f == 0;
                p.eyes = if f == 3 { Eyes::Happy } else { Eyes::Closed };
                p.look.mouth = [Mouth::Neutral, Mouth::Chew, Mouth::Sip, Mouth::Smile][f];
                p.head_dx = [0, -1, 1, 0][f];
                p
            }
            Id::Work => Id::Work.pose([0, 6, 7, 10][f]),
            _ => return None,
        })
    }
}
