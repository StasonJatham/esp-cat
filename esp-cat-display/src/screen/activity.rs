use super::{Id, ViewState, WidgetKind, columns, pollen, storm};
use crate::{animation::Composition, pet::Mode};
use core::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Scene {
    action: &'static str,
    reason: &'static str,
    story: &'static str,
    motion: u8,
    gear: [u8; 3],
}
impl Scene {
    fn visible(
        view: &ViewState,
        candidate: Option<&Composition>,
        gear: Option<[u8; 3]>,
        requested: bool,
        notice: bool,
    ) -> Self {
        let composition = candidate.filter(|_| gear.is_some());
        let mut frame = view.frame;
        if composition.is_none()
            && let Some(room) = view.displayed_room()
        {
            frame = if room.warning > 0 {
                storm::pose(room.warning, view.data.weather_tick, frame)
            } else {
                pollen::pose(room.pollen, view.data.weather_tick, frame)
            };
        }
        let id = frame.id;
        let mut scene = Self {
            action: id.name(),
            reason: "schedule",
            story: "none",
            motion: 0,
            gear: gear.unwrap_or_else(|| columns::accessories(&view.data, frame)),
        };
        scene.reason = if !view
            .widgets
            .slots
            .iter()
            .any(|slot| slot.enabled && slot.kind == WidgetKind::Pet)
        {
            scene.action = "hidden";
            "layout"
        } else if notice {
            "notice"
        } else if view.data.active {
            "meeting"
        } else if id.is_visitor() {
            "visitor"
        } else if let Some(g) = composition.and_then(|c| c.gesture) {
            scene.action = g.name();
            "touch"
        } else if let Some(idle) = composition.and_then(|c| c.idle_scene) {
            scene.action = idle.beat.name();
            scene.story = super::encounter::story_label(idle, view.displayed_room());
            scene.motion = idle.motion_id();
            "idle"
        } else if id != view.frame.id {
            "weather"
        } else if requested {
            if let Some(c) = composition {
                scene.motion = c.animation;
            }
            "api"
        } else if id == Id::Guard {
            "guard"
        } else if id == Id::NightWork || (id == Id::Work && view.data.context().at_desk()) {
            "office"
        } else {
            match id.spec().mode {
                Mode::Bonus => "idle",
                Mode::Event => "sensor",
                Mode::Tap => "touch",
                _ => "schedule",
            }
        };
        scene
    }
}

#[derive(Clone, Copy, Default)]
struct Changes {
    items: [Option<(u64, Scene)>; 6],
    seq: u32,
    rejected: u32,
    last: Option<crate::animation::V2Reason>,
    lost: u32,
}
impl Changes {
    fn push(&mut self, ms: u64, scene: Scene) {
        if self.items[0].is_some_and(|(_, last)| last == scene) {
            return;
        }
        self.lost += u32::from(self.items[5].is_some());
        self.items.rotate_right(1);
        self.items[0] = Some((ms, scene));
        self.seq = self.seq.wrapping_add(1);
    }
    fn ack(&mut self, seq: u32) {
        let retain = self.seq.wrapping_sub(seq) as usize + 1;
        if let Some(old) = self.items.get_mut(retain..) {
            old.fill(None);
        }
    }
    fn write(self, out: &mut impl Write, now: u64) -> core::fmt::Result {
        write!(
            out,
            "X-Paul-Activity: {now},{},{},{}",
            self.seq, self.rejected, self.lost
        )?;
        if let Some(reason) = self.last {
            write!(out, ",{}", reason.as_str())?;
        }
        for (at, s) in self.items.into_iter().rev().flatten() {
            let [h, g, a] = s.gear;
            write!(
                out,
                ";{at},{},{},{},{},{h:02x}{g:02x}{a:02x}",
                s.action, s.reason, s.story, s.motion
            )?;
        }
        out.write_str("\r\n")
    }
}

#[cfg(feature = "firmware")]
pub use device::*;
#[cfg(feature = "firmware")]
mod device {
    use super::*;
    use core::cell::RefCell;
    use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};
    use embassy_time::Instant;
    static EVENTS: Mutex<CriticalSectionRawMutex, RefCell<Changes>> =
        Mutex::new(RefCell::new(Changes {
            items: [None; 6],
            seq: 0,
            rejected: 0,
            last: None,
            lost: 0,
        }));
    pub fn observe(
        view: &ViewState,
        c: Option<&Composition>,
        gear: Option<[u8; 3]>,
        requested: bool,
        patrol_move: u8,
        notice: bool,
    ) {
        let mut scene = Scene::visible(view, c, gear, requested, notice);
        if scene.reason == "guard" {
            scene.motion = patrol_move;
            if patrol_move == crate::pet::GUARD_NAP {
                scene.action = "GuardNap";
            }
        }
        EVENTS.lock(|q| q.borrow_mut().push(Instant::now().as_millis(), scene));
    }
    pub fn reject(reason: crate::animation::V2Reason) {
        EVENTS.lock(|q| {
            let mut queue = q.borrow_mut();
            queue.rejected += 1;
            queue.last = Some(reason);
        });
    }
    pub fn header(out: &mut impl Write) -> Option<u32> {
        let snapshot = EVENTS.lock(|q| *q.borrow());
        snapshot
            .write(out, Instant::now().as_millis())
            .ok()
            .map(|()| snapshot.seq)
    }
    pub fn ack(seq: u32) {
        EVENTS.lock(|q| q.borrow_mut().ack(seq));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_tick_keeps_the_unchanged_composed_pet() {
        let mut data = crate::state::Data::OFF;
        data.online = true;
        let view = ViewState::dashboard(data, true, Id::Petting.rest());
        let mut pet = super::super::LivePet::EMPTY;
        let mut c = Composition::base();
        c.gesture = Some(crate::pet::Gesture::Head);
        let mut dirty = super::super::DirtyColumns::all();
        assert!(pet.prepare(&view, Some(&c), &mut dirty));
        assert!(!pet.prepare(&view, Some(&c), &mut dirty));
        let scene = Scene::visible(&view, Some(&c), pet.visible_gear(), false, false);
        assert_eq!((scene.action, scene.reason), ("head", "touch"));
        assert_eq!(
            Scene::visible(&view, None, None, false, true).reason,
            "notice"
        );
    }
    #[test]
    fn completed_frames_coalesce_and_ack_preserves_inflight_changes() {
        let mut q = Changes::default();
        let view = ViewState::dashboard(crate::state::Data::OFF, true, Id::Work.rest());
        let mut scene = Scene::visible(&view, None, None, false, false);
        q.push(1, scene);
        q.push(2, scene);
        assert_eq!(q.seq, 1);
        for i in 1..=6 {
            scene.motion = i;
            q.push(i.into(), scene);
        }
        assert_eq!(q.lost, 1);
        q.ack(6);
        let mut s = String::new();
        q.write(&mut s, 10).unwrap();
        assert!(s.starts_with("X-Paul-Activity: 10,7,0,1;5,"));
        assert_eq!(s.matches(';').count(), 2);
    }
}
