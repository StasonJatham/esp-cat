use super::{IdleScene, stream};
use crate::pet::{Feelings, Frame, Id, Steps, art::*};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Motion(u8);

impl IdleScene {
    pub(in crate::pet) fn opening_steps(&self) -> Steps {
        match (self.motion.0 >> 5) & 3 {
            0 => &[(0, 180), (1, 260), (2, 360), (3, 210)],
            1 => &[(0, 240), (1, 180), (2, 220), (1, 150), (2, 230), (3, 220)],
            2 => &[(0, 180), (1, 380), (2, 240), (3, 300)],
            _ => &[(0, 160), (1, 190), (2, 310), (3, 190)],
        }
    }

    pub(in crate::pet) fn next_steps(&mut self, id: Id, random: u32, feelings: Feelings) -> Steps {
        if matches!(id, Id::Sleep | Id::Lunch | Id::ReactDrink) {
            return (id.spec().play)(random, feelings);
        }
        let choice = stream(random, 10);
        self.beat = match (id, self.beat) {
            (Id::ReactCurious, Id::ReactCurious) if choice & 1 == 0 => Id::ReactJump,
            (Id::ReactCurious, Id::ReactJump) if choice.is_multiple_of(3) => Id::ReactBashful,
            (Id::ReactCurious, Id::ReactJump) => Id::ReactProud,
            (Id::ReactWave, Id::ReactWave) if choice.is_multiple_of(3) => Id::ReactBashful,
            (Id::ReactDance, Id::ReactDance) if choice.is_multiple_of(3) => Id::ReactJump,
            (Id::ReactDance, Id::ReactJump) => Id::ReactRelaxed,
            _ => id,
        };
        let play = self.beat.spec().play;
        let mut next = Motion(stream(random, 6) as u8);
        if next.0 & 7 == self.motion.0 & 7 {
            next.0 ^= 4;
        }
        if (self.beat != id || self.motion.quiet()) && next.quiet() {
            next.0 &= !3;
        }
        self.motion = next;
        match stream(random, 9) % 5 {
            0 if matches!(self.beat, Id::ReactWave | Id::ReactDance) && !next.quiet() => {
                &[(1, 200), (2, 220), (1, 160), (2, 180), (3, 240)]
            }
            1 => &[(1, 280), (2, 520), (3, 310)],
            2 => &[(1, 160), (2, 220), (3, 180)],
            _ => play(random, feelings),
        }
    }
}

impl Motion {
    pub(super) fn new(random: u32) -> Self {
        Self(((random >> 8) % 3) as u8 | (random as u8 & !3))
    }

    fn quiet(self) -> bool {
        self.0 & 3 == 3
    }

    pub(super) fn apply(self, frame: Frame, p: &mut Pose) {
        let f = usize::from(frame.index);
        let side = if self.0 & 4 == 0 { -1 } else { 1 };
        let variant = self.0 & 3;
        let strength = 1 + i32::from(self.0 >> 7);
        let peak = [0, 1, 2, 1][f];
        let turn = side * i32::from(peak == 2);

        if self.quiet() {
            *p = sitting(f);
            p.head_dx = turn;
            p.gaze = side * peak;
            p.breath = -i32::from(f == 2);
        } else {
            p.eyes = match f {
                1 if variant == 1 => Eyes::Half,
                3 if self.0 & 64 != 0 => Eyes::Closed,
                _ => Eyes::Open,
            };
            p.paw_l = 0;
            p.paw_r = 0;
            p.stretch = 0;
            let mut raise = 0;
            match frame.id {
                Id::ReactDance => {
                    p.head_dx = side * [0, -1, 0, 1][f];
                    p.breath = [0, -1, 0, 1][f];
                    if variant == 0 {
                        raise = peak * (1 + strength);
                    } else if variant == 1 {
                        p.leg_l = i32::from(f == 1) * 2;
                        p.leg_r = i32::from(f == 3) * 2;
                    }
                    p.push_effect(Effect::Note);
                }
                Id::ReactWave => {
                    raise = peak * (1 + strength);
                    p.head_dx = -turn;
                    if variant == 1 && f == 3 {
                        raise = 0;
                    }
                }
                Id::ReactJump => {
                    p.y = [2, 3, 2 - strength, 2][f];
                    p.leg_l = peak;
                    p.leg_r = peak;
                    if variant == 0 {
                        p.stretch = peak;
                    }
                    p.push_effect(Effect::Sparkle);
                }
                Id::ReactBashful => {
                    p.gaze = -side * peak;
                    p.head_dx = -turn;
                    if variant == 0 {
                        raise = peak * 2;
                    }
                }
                Id::ReactCurious => {
                    p.gaze = if variant == 0 {
                        side * [0, -2, 0, 2][f]
                    } else {
                        side * peak
                    };
                    p.head_dx = p.gaze / 2;
                    p.gaze_y = -i32::from(variant == 2 && f == 2);
                    p.y = [2, 3, 1, 2][f];
                    p.head_dy = i32::from(f == 1);
                    if variant != 0 && f == 2 {
                        raise = 2 + strength;
                        p.eyes = Eyes::Wide;
                    }
                }
                Id::ReactSurprised => {
                    p.brow = Brow::Raised;
                    if f == 2 {
                        p.eyes = Eyes::Wide;
                    }
                    p.mouth = i32::from(f == 1 || f == 2);
                    p.head_dx = turn;
                    p.gaze_y = -i32::from(f == 1);
                }
                Id::ReactProud | Id::ReactRelaxed => {
                    p.head_dx = turn;
                    p.gaze = side * peak;
                    p.head_dy += i32::from(variant == 1 && f == 3);
                }
                _ => {}
            }
            if side < 0 {
                p.paw_l = raise;
            } else {
                p.paw_r = raise;
            }
        }
        p.tail_curl = i32::from(f == 3) * side;
        let beat = if self.0 & 8 == 0 { 1 } else { 3 };
        if f == beat {
            if side < 0 {
                p.ear_l = strength;
            } else {
                p.ear_r = strength;
            }
        }
        p.tail = match (self.0 >> 4) & 3 {
            0 => peak * strength,
            1 => [0, 0, 1, 3][f],
            2 => [0, 2, 1, -1][f],
            _ => [0, -1, -2, 0][f],
        };
    }
}
