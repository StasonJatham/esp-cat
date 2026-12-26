use super::*;
use crate::{
    notice::Contact,
    pet::{Engine, Gesture, art::Dish},
    state::Theme,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageTurn {
    WidgetBack,
    WidgetNext,
    SpeechBack,
    SpeechNext,
}

impl ViewState {
    pub fn page_turn(&self, contact: Contact) -> Option<PageTurn> {
        let Contact::Down(raw_x, raw_y) = contact else {
            return None;
        };
        if raw_x >= 320
            || raw_y >= 480
            || self.data.active
            || !self.data.online
            || self.frame.id.is_visitor()
        {
            return None;
        }
        let (x, y) = (usize::from(raw_y), usize::from(319 - raw_x));
        let room = self.displayed_room();
        if room.is_some_and(|r| !r.theme.custom())
            && x < 216
            && (94..187).contains(&y)
            && self
                .data
                .idle
                .is_some_and(|tile| tile.kind == b'Z' && tile.level & 128 != 0)
        {
            return Some(if x < 108 {
                PageTurn::WidgetBack
            } else {
                PageTurn::WidgetNext
            });
        }
        if !self.data.speech.is_some_and(|s| s.touch) || room.is_some_and(|r| r.warning != 0) {
            return None;
        }
        let (dx, dy, w, h) = self.pet_hit(x, y)?;
        if dy * 224 >= 48 * h {
            return None;
        }
        Some(if dx < w / 2 {
            PageTurn::SpeechBack
        } else {
            PageTurn::SpeechNext
        })
    }

    fn window(&self, x: usize, y: usize) -> Option<Gesture> {
        let scene = self.displayed_room()?;
        let (left, top, right, bottom) = match scene.theme {
            Theme::City | Theme::Mountains => (228, 0, 480, 226),
            Theme::Retreat => (8, 48, 472, 181),
            Theme::Office => (21, 71, 242, 231),
            Theme::Sign => return None,
        };
        if !(left..right).contains(&x) || !(top..bottom).contains(&y) {
            return None;
        }
        let rect = room::pet_rect(scene, self.frame);
        Some(if x < rect.x + rect.w / 2 {
            Gesture::WindowLeft
        } else {
            Gesture::WindowRight
        })
    }

    fn pet_hit(&self, x: usize, y: usize) -> Option<(usize, usize, usize, usize)> {
        for (i, slot) in self.widgets.slots.iter().enumerate() {
            if !slot.enabled || slot.kind != WidgetKind::Pet {
                continue;
            }
            let rect = if i == 3
                && let Some(scene) = self.displayed_room()
            {
                room::pet_rect(scene, self.frame)
            } else if wide(&self.widgets, i) {
                footer_rect(i)
            } else {
                SLOT_RECTS[i]
            };
            let (left, w, h) = composed::sprite_area(rect);
            let top = rect.y + (rect.h - h) / 2;
            if !(left..left + w).contains(&x) || !(top..top + h).contains(&y) {
                continue;
            }
            return Some((x - left, y - top, w, h));
        }
        None
    }

    fn target(&self, engine: &Engine, now: u64, x: usize, y: usize) -> Option<Gesture> {
        if let Some((dx, dy, w, h)) = self.pet_hit(x, y) {
            let u = dx * 48 / w;
            let v = dy * 45 / h;
            if (34..=46).contains(&u) && (13..=40).contains(&v) {
                return Some(Gesture::Tail);
            }
            if (4..34).contains(&u) && (3..=41).contains(&v) {
                let head_bottom = if self.frame.id == Id::Sleep {
                    33
                } else if let Some(scene) = engine.idle_scene() {
                    let pose = scene.pose(self.frame, seasonal_hat(&self.data) != 0);
                    (21 + pose.head_origin().1).clamp(20, 33) as usize
                } else {
                    23
                };
                if v < head_bottom {
                    return Some(Gesture::Head);
                }
                if (8..=32).contains(&u)
                    && let Some(dish) = self.food(engine, now)
                {
                    return Some(Gesture::Feed(dish));
                }
                return Some(Gesture::Belly);
            }
        }
        self.window(x, y)
    }

    fn food(&self, engine: &Engine, now: u64) -> Option<Dish> {
        if let Some(Gesture::Feed(dish)) = engine.gesture() {
            return Some(dish);
        }
        if let Some(c) = engine.v2_composition(now)
            && c.action_token() == "eat"
        {
            return Dish::parse(c.channel_token(34).unwrap_or(c.look_item()));
        }
        (self.frame.id == Id::Lunch).then(|| {
            engine
                .idle_scene()
                .and_then(|scene| scene.dish)
                .unwrap_or_else(|| Dish::daily(&self.data.date))
        })
    }
}

struct Press {
    x: u16,
    y: u16,
    since: u64,
    response: Gesture,
}

#[derive(Default)]
pub struct Gestures {
    press: Option<Press>,
    last: u64,
    taps: u8,
}

impl Gestures {
    pub fn cancel(&mut self) {
        *self = Self::default();
    }

    pub fn sample(
        &mut self,
        input: Contact,
        data: &Data,
        engine: &Engine,
        now: u64,
    ) -> Option<Gesture> {
        if data.active || !data.online || engine.frame.id.is_visitor() || input == Contact::Cancel {
            self.cancel();
            return None;
        }
        if let Contact::Down(x, y) = input {
            if x >= 320 || y >= 480 || crate::state::theme_tap(x, y) {
                self.cancel();
                return None;
            }
            let view = ViewState::dashboard(*data, data.day, engine.frame);
            self.press = view
                .target(engine, now, usize::from(y), usize::from(319 - x))
                .map(|response| Press {
                    x,
                    y,
                    since: now,
                    response,
                });
            return None;
        }
        let press = self.press.as_mut()?;
        if let Contact::Move(x, y) = input {
            let distance = x.abs_diff(press.x).max(y.abs_diff(press.y));
            if distance > 100 {
                self.cancel();
                return None;
            }
            if distance >= 22 && press.response == Gesture::Head {
                press.response = Gesture::Stroke;
            }
        }
        if matches!(press.response, Gesture::Head | Gesture::Belly)
            && now.saturating_sub(press.since) >= 650
        {
            press.response = Gesture::Snuggle;
        } else if input != Contact::Up && press.response != Gesture::Stroke {
            return None;
        }
        let action = self.press.take()?.response;
        if matches!(action, Gesture::Head | Gesture::Tail | Gesture::Belly) {
            self.taps = if now.saturating_sub(self.last) <= 1200 {
                self.taps.saturating_add(1)
            } else {
                1
            };
            self.last = now;
            if self.taps >= 3 {
                return Some(Gesture::Annoyed);
            }
        } else {
            self.taps = 0;
        }
        Some(action)
    }
}
