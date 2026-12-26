use crate::{
    pet::{
        Context, Frame, Id,
        art::{Eyes, Pose},
    },
    screen::{DirtyColumns, SlotRect},
    state::Data,
};

mod vacuum;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Depth {
    Behind,
    Foreground,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Object {
    Vacuum,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Actor {
    pub object: Object,
    pub depth: Depth,
    pub x: u16,
    pub y: u16,
    phase: u8,
    pub(crate) swat: u8,
}

impl Actor {
    pub(crate) fn mark(self, dirty: &mut DirtyColumns) {
        let width = match self.object {
            Object::Vacuum => vacuum::WIDTH,
        };
        for x in usize::from(self.x)..usize::from(self.x) + width {
            dirty.set(x);
        }
    }

    pub(crate) fn column(self, x: usize, out: &mut [u16]) {
        match self.object {
            Object::Vacuum => vacuum::column(self, x, out),
        }
    }

    pub(crate) fn interact(self, frame: Frame, pose: &mut Pose) {
        if self.swat == 0
            || !matches!(frame.id, Id::Work | Id::Morning | Id::Guard)
            || (frame.id == Id::Guard && matches!(frame.index, 5 | 6 | 10..=15))
        {
            return;
        }
        pose.head_dx = 1;
        pose.gaze = 1;
        pose.gaze_y = if self.swat >= 10 { -1 } else { 1 };
        pose.eyes = match self.swat {
            4..=9 => Eyes::Angry,
            11 => Eyes::Closed,
            _ => Eyes::Half,
        };
        pose.twitch = self.swat == 3;
        pose.head_dy = i32::from(matches!(self.swat, 6..=8));
        pose.swat = [0, 0, 0, 1, 2, 3, 3, 4, 4, 2, 1, 0, 0][usize::from(self.swat)];
    }
}

pub const STEP_MS: u64 = 100;

pub fn enabled(data: &Data) -> bool {
    data.online && !data.active && data.signals & Context::VACUUM != 0
}

pub fn sample(data: &Data, rect: SlotRect, now_ms: u64) -> Option<Actor> {
    enabled(data).then(|| vacuum::sample(rect, now_ms / STEP_MS))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orbit_and_encounters_have_independent_clocks() {
        let rect = SlotRect {
            x: 248,
            y: 94,
            w: 192,
            h: 180,
        };
        let mut hits = 0;
        for tick in 0..128 * 100 {
            let item = vacuum::sample(rect, tick);
            assert!(usize::from(item.x) + vacuum::WIDTH <= 480);
            assert!(item.y + 24 <= 280);
            let mut work = Id::Work.pose(6);
            item.interact(Id::Work.rest(), &mut work);
            assert_eq!(work.prop, crate::pet::art::Prop::Laptop);
            if work.swat == 4 {
                hits += 1;
                assert!(item.depth == Depth::Foreground && (345..390).contains(&item.x));
            }
        }
        assert_eq!(hits, 100);
        assert_eq!(vacuum::sample(rect, 0).x, 0);
        let mut data = Data {
            online: true,
            signals: Context::VACUUM,
            ..Data::OFF
        };
        assert!(sample(&data, rect, 5000).is_some());
        data.active = true;
        assert!(sample(&data, rect, 5000).is_none());
        data.active = false;
        data.signals = 0;
        assert!(sample(&data, rect, 5000).is_none());
    }
}
