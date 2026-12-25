use super::{Engine, Id, Steps};

pub const GUARD_NAP: u8 = 9;
const NOD: Steps = &[(10, 620), (11, 360), (10, 280), (11, 460), (12, 910)];
const DRIFT: Steps = &[(10, 1020), (11, 630), (12, 1300)];
const BREATHE: Steps = &[(13, 1180), (12, 1560)];
const STIR: Steps = &[(13, 730), (11, 290), (13, 510), (12, 1880)];
const ROUSE: Steps = &[(10, 470), (2, 150), (15, 520), (4, 310), (1, 320), (0, 410)];
const STARTLE: Steps = &[(14, 340), (2, 110), (15, 390), (1, 250), (4, 370), (0, 420)];

#[derive(Default)]
pub(super) struct Watch {
    nap_at: u64,
    wake_at: u64,
}

impl Engine {
    pub fn alert_guard(&mut self, now: u64) {
        if self.frame.id != Id::Guard {
            return;
        }
        self.watch = Watch::default();
        if self.patrol_move == GUARD_NAP {
            self.patrol_move = 0;
            self.steps = STARTLE;
            self.step(now);
        }
    }

    pub(super) fn night_watch(&mut self, now: u64, random: u32) -> bool {
        if !self.context.is_night() || self.context.has(super::Context::PRESENT) {
            self.alert_guard(now);
            return false;
        }
        if now >= self.watch.wake_at {
            if self.patrol_move == GUARD_NAP && random.is_multiple_of(3) {
                self.patrol_move = 0;
                self.steps = ROUSE;
                self.step(now);
            } else {
                self.alert_guard(now);
            }
            let duration = 75_000 + u64::from(random % 90_001);
            self.watch.nap_at = now + duration * 4;
            self.watch.wake_at = self.watch.nap_at + duration;
        }
        if self.patrol_move == GUARD_NAP && !self.steps.is_empty() && now >= self.due {
            self.resume_steps(now);
            self.due = self.due.min(self.watch.wake_at);
            return true;
        }
        if now < self.watch.nap_at || now < self.due || !self.steps.is_empty() {
            return false;
        }
        if self.patrol_move != GUARD_NAP {
            if self.frame.index != 0 {
                return false;
            }
            let delay = now - self.watch.nap_at;
            self.watch.wake_at += delay + delay / 4;
            self.patrol_move = GUARD_NAP;
            self.steps = if random.is_multiple_of(2) { NOD } else { DRIFT };
        } else {
            self.steps = if random.is_multiple_of(9) {
                STIR
            } else {
                BREATHE
            };
        }
        self.step(now);
        self.due = self.due.min(self.watch.wake_at);
        true
    }
}
