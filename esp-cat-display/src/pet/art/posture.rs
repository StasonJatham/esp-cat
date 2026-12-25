use super::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Posture {
    Sit,
    Side,
    Back,
    Prone,
    BellyUp,
    Crouch,
    Stand,
    Stretch,
    Hide,
    Chin,
}

impl Posture {
    pub(crate) fn wrist(self, side: i32) -> Option<(i32, i32)> {
        let middle = match self {
            Self::Sit | Self::Back => return None,
            Self::Side => (14, 4, 32 + side),
            Self::Prone => (16, 7, 32),
            Self::BellyUp => (31, 3, 20 - 3 * side),
            Self::Crouch => (17, 9, 32),
            Self::Stand => (15, 5, 32 + side),
            Self::Stretch => (9, 6, 33),
            Self::Hide => (22, 10, 23),
            Self::Chin => (22, 6, 32),
        };
        Some((middle.0 + middle.1 * side, middle.2))
    }
}
impl Pose {
    pub fn rise_and_stretch(&mut self, phase: usize) {
        use Posture::*;
        let f = phase.min(3);
        self.set_posture([Stand, Stand, Stretch, Side][f]);
        self.paw_l = [0, 1, 0, 0][f];
        self.paw_r = 0;
        self.tail = [0, 0, 2, 4][f];
    }

    pub fn set_posture(&mut self, stance: Posture) {
        self.posture = stance;
        self.curl = None;
        self.stretch = 0;
        self.whiskers = stance != Posture::Back;
        self.head_dx = 0;
        self.head_dy = 0;
        self.breath = self.breath.clamp(-1, 1);
        (self.x, self.y) = match stance {
            Posture::Sit => (20, 2),
            Posture::Side => (17, 4),
            Posture::Back => (19, 3),
            Posture::Prone => (17, 10),
            Posture::BellyUp => (16, 15),
            Posture::Crouch => (19, 11),
            Posture::Stand => (16, 4),
            Posture::Stretch => (17, 8),
            Posture::Hide => (22, 10),
            Posture::Chin => (19, 13),
        };
        if matches!(
            stance,
            Posture::Side | Posture::Crouch | Posture::Stand | Posture::Stretch
        ) {
            self.gaze = -2;
        }
        if matches!(stance, Posture::BellyUp | Posture::Stretch | Posture::Chin) {
            self.eyes = Eyes::Closed;
        }
    }
}
