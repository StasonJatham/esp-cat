use super::{Context, Engine, Id, Mode, art::*};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gesture {
    Head,
    Stroke,
    Belly,
    Tail,
    Annoyed,
    Feed(Dish),
    WindowLeft,
    WindowRight,
    Snuggle,
}

impl Gesture {
    pub fn name(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Stroke => "stroke",
            Self::Belly => "belly",
            Self::Tail => "tail",
            Self::Annoyed => "annoyed",
            Self::Feed(_) => "feed",
            Self::WindowLeft => "window_left",
            Self::WindowRight => "window_right",
            Self::Snuggle => "snuggle",
        }
    }

    pub fn pose(self, index: u8) -> Pose {
        let f = usize::from(index.min(3));
        let phase = f as i32;
        let mut p = sitting(0);
        p.twitch = f == 1;
        p.tail = phase;
        match self {
            Self::Head => {
                p.eyes = if f == 1 { Eyes::Closed } else { Eyes::Happy };
                p.look.mouth = Mouth::Smile;
                p.prop = Prop::Hearts;
                p.head_dy = -(phase / 2);
            }
            Self::Stroke | Self::Snuggle => {
                p.eyes = Eyes::Closed;
                p.head_dx = phase - 1;
                p.head_dy = -(phase / 2);
                p.look.mouth = Mouth::Smile;
                p.breath = (phase & 1) - 1;
                if self == Self::Snuggle {
                    p.prop = Prop::Hearts;
                    p.x += phase - 1;
                    p.paw_l = phase;
                } else {
                    p.push_effect(Effect::Note);
                }
            }
            Self::Belly => {
                p.eyes = if f > 1 { Eyes::Wide } else { Eyes::Happy };
                p.look.mouth = Mouth::Open;
                p.paw_l = phase * 2;
                p.paw_r = phase;
                p.y -= phase / 2;
            }
            Self::Tail | Self::Annoyed => {
                p.eyes = if self == Self::Tail {
                    Eyes::Suspicious
                } else {
                    Eyes::Angry
                };
                p.gaze = 1;
                p.head_dx = phase / 2;
                p.ear_l = 1;
                p.ear_r = 2;
                p.tail_curl = 1 - phase;
                p.tail = 2 * (phase & 1) + phase / 2;
            }
            Self::Feed(dish) => dish.serve(&mut p, [15, 6, 9, 12][f]),
            Self::WindowLeft | Self::WindowRight => {
                p.gaze = if self == Self::WindowLeft { -1 } else { 1 };
                p.gaze_y = -1;
                p.head_dx = p.gaze * phase.min(2);
                p.head_dy = -phase.min(1);
            }
        }
        p
    }
}

impl Engine {
    pub fn gesture(&self) -> Option<Gesture> {
        (self.frame.id == Id::Petting).then_some(self.gesture)
    }

    pub fn touch(&mut self, c: Context, now: u64) -> bool {
        self.respond(c, now, Gesture::Head)
    }

    pub fn respond(&mut self, c: Context, now: u64, gesture: Gesture) -> bool {
        let Some(id) = self.choose(c, Mode::Tap, now, 0) else {
            return false;
        };
        if id.spec().priority < self.frame.id.spec().priority {
            return false;
        }
        match gesture {
            Gesture::Feed(_) => self.feelings.hungry = self.feelings.hungry.saturating_sub(20),
            Gesture::Annoyed | Gesture::Tail => {}
            _ => self.feelings.happy = self.feelings.happy.saturating_add(35).min(100),
        }
        self.reaction = None;
        self.v2 = None;
        self.gesture = gesture;
        self.start(id, now, 0);
        if matches!(gesture, Gesture::Feed(_)) {
            self.steps = &[(2, 220), (3, 240), (0, 600)];
        }
        true
    }
}
