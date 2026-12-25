use super::{IdleScene, stream};
use crate::pet::{Feelings, Frame, Id, Steps, art::*};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Motion(u8);

impl IdleScene {
    pub fn motion_id(self) -> u8 {
        if self.stage == 0 {
            self.motion.0 & 7
        } else {
            8 + self.stage
        }
    }

    pub(in crate::pet) fn opening_steps(&self) -> Steps {
        if matches!(self.beat, Id::ReactCurious | Id::Latte) {
            return &[(0, 380), (1, 330), (2, 410), (3, 610)];
        }
        match (self.motion.0 >> 5) & 3 {
            0 => &[(0, 180), (1, 260), (2, 360), (3, 210)],
            1 => &[(0, 240), (1, 180), (2, 220), (1, 150), (2, 230), (3, 220)],
            2 => &[(0, 180), (1, 380), (2, 240), (3, 300)],
            _ => &[(0, 160), (1, 190), (2, 310), (3, 190)],
        }
    }
}

impl Motion {
    pub(super) fn next(self, random: u32, branch: bool) -> Self {
        let mut next = Motion(random as u8);
        if next.0 & 7 == self.0 & 7 {
            next.0 ^= 4;
        }
        if (branch || self.quiet()) && next.quiet() {
            next.0 &= !3;
        }
        next
    }

    pub(super) fn steps(self, beat: Id, random: u32, feelings: Feelings) -> Steps {
        match stream(random, 9) % 5 {
            0 if matches!(beat, Id::ReactWave | Id::ReactDance) && !self.quiet() => {
                &[(1, 200), (2, 220), (1, 160), (2, 180), (3, 240)]
            }
            1 => &[(1, 280), (2, 520), (3, 310)],
            2 => &[(1, 160), (2, 220), (3, 180)],
            _ => (beat.spec().play)(random, feelings),
        }
    }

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
                        side * [0, -2, -1, 2][f]
                    } else {
                        side * peak
                    };
                    p.head_dx = if variant == 0 {
                        side * [0, 0, -1, 1][f]
                    } else {
                        turn
                    };
                    p.gaze_y = -i32::from(variant == 2 && matches!(f, 1 | 2));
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
        p.tail_curl = [0, 0, -side, side][f];
        let beat = if self.0 & 8 == 0 { 1 } else { 3 };
        if f == beat {
            if side < 0 {
                p.ear_l = strength;
            } else {
                p.ear_r = strength;
            }
        }
        p.tail = match (self.0 >> 4) & 3 {
            0 => [0, 0, 1, 2][f] * strength,
            1 => [0, 0, 1, 3][f],
            2 => [0, 2, 1, -1][f],
            _ => [0, -1, -1, 0][f],
        };
    }
}
