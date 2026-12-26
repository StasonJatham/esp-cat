use super::*;
use crate::{
    animation::{
        BubbleState, Composition, V2_BUBBLE_ICON_TOKENS, V2_BUBBLE_TYPE_TOKENS, token_str,
    },
    live::Painter,
    pet::{Gesture, IdleScene, art::*},
    state::Room,
};

#[derive(PartialEq, Eq)]
struct LocalPose {
    scene: Option<IdleScene>,
    gesture: Option<Gesture>,
    frame: Frame,
    room: Option<Room>,
    month: [u8; 2],
    signals: u32,
    hat: u8,
    swat: u8,
}

pub struct LivePet {
    last: Option<LocalPose>,
    actor: Option<crate::environment::Actor>,
    painter: Painter,
    bubble: BubbleState,
    lift: u8,
    pendant: Option<u8>,
    active: bool,
    gear: [u8; 3],
    meal: Option<(Dish, u8)>,
    day: bool,
}

pub(super) fn sprite_area(rect: SlotRect) -> (usize, usize, usize) {
    let h = rect.h.min(224).min(rect.w * 224 / 240);
    let w = h * 240 / 224;
    (rect.x + (rect.w - w) / 2, w, h)
}

impl LivePet {
    pub const EMPTY: Self = Self {
        last: None,
        actor: None,
        painter: Painter::EMPTY,
        bubble: BubbleState::none(),
        lift: 0,
        pendant: None,
        active: false,
        gear: [0; 3],
        meal: None,
        day: false,
    };

    pub fn update_room(
        &self,
        view: &ViewState,
        dirty: DirtyColumns,
        pixels: &mut [u16],
        scratch: &mut [u16],
        full: bool,
    ) -> DirtyColumns {
        let mut compare = dirty != DirtyColumns::all();
        let mut transfer = DirtyColumns::EMPTY;
        let scene = view.displayed_room();
        let mut pass = room::Pass::default();
        if self.active
            && let Some(room) = scene
        {
            let (left, w, _) = sprite_area(room::pet_rect(room, view.frame));
            pass.live = left..left + w;
        }
        for range in dirty.column_ranges() {
            for x in range.start..range.end {
                let cached = &mut pixels[x * FRAME_HEIGHT..(x + 1) * FRAME_HEIGHT];
                let col = if compare { &mut *scratch } else { &mut *cached };
                let mut cache = [usize::MAX; 12];
                if let Some(room) = scene {
                    pass.render(room, &view.data, view.frame, &view.widgets, x, col);
                } else {
                    column_widgets(
                        &view.data,
                        view.day,
                        x,
                        col,
                        &mut cache,
                        view.frame,
                        &view.widgets,
                    );
                }
                self.overlay(view, x, col, &mut cache, scene, true);
                if view.quiet_bell != Bell::Off && x < 12 {
                    view.quiet_bell.column(view.day, x, col, &mut cache);
                }
                if compare && cached != scratch {
                    cached.copy_from_slice(scratch);
                    if full {
                        compare = false;
                    } else {
                        transfer.set(x);
                    }
                }
            }
        }
        if compare {
            transfer
        } else {
            DirtyColumns::all()
        }
    }

    pub fn visible_meal(&self) -> Option<(Dish, u8)> {
        self.meal.filter(|_| self.active)
    }

    pub fn visible_gear(&self) -> Option<[u8; 3]> {
        self.active.then_some(self.gear)
    }

    pub fn prepare(
        &mut self,
        view: &ViewState,
        composition: Option<&Composition>,
        dirty: &mut DirtyColumns,
    ) -> bool {
        self.prepare_at(view, composition, dirty, 0)
    }

    pub fn prepare_at(
        &mut self,
        view: &ViewState,
        composition: Option<&Composition>,
        dirty: &mut DirtyColumns,
        now: u64,
    ) -> bool {
        let room = view.displayed_room();
        let slot = &view.widgets.slots[3];
        let actor = if slot.enabled
            && slot.kind == WidgetKind::Pet
            && !view.frame.id.is_visitor()
            && room.is_none_or(|r| r.warning == 0)
        {
            let rect = room.map_or(SLOT_RECTS[3], |r| room::pet_rect(r, view.frame));
            crate::environment::sample(&view.data, rect, now)
        } else {
            None
        };
        if self.actor != actor {
            for item in [self.actor, actor].into_iter().flatten() {
                item.mark(dirty);
            }
            self.actor = actor;
        }
        let ordinary = composition.is_none();
        let base = (ordinary
            && (view.data.speech.is_some() || (actor.is_some() && !view.frame.id.compact())))
        .then(Composition::base);
        let current = composition.or(base.as_ref()).filter(|_| {
            view.data.online
                && !view.data.active
                && !view.frame.id.is_visitor()
                && room.is_none_or(|r| r.warning == 0)
        });
        let changed = match current {
            Some(c) => {
                let bubble = view
                    .data
                    .speech
                    .map_or(c.bubble, crate::state::Speech::bubble);
                let full = !self.active || self.bubble != bubble || self.day != view.day;
                self.bubble = bubble;
                let hat = seasonal_hat(&view.data);
                let local = ((ordinary || c.idle_scene.is_some() || c.gesture.is_some())
                    && c.effect_count == 0
                    && c.channel_mask == 0)
                    .then(|| LocalPose {
                        scene: c.idle_scene,
                        gesture: c.gesture,
                        frame: view.frame,
                        room,
                        month: [view.data.date[3], view.data.date[4]],
                        signals: view.data.signals,
                        hat,
                        swat: actor.map_or(0, |item| item.swat),
                    });
                if !full && local.is_some() && self.last == local {
                    return false;
                }
                self.last = local;
                let previous_lift = self.lift;
                let previous_lamp = self.pendant;
                let mask = self.paint(view, c, room, hat, actor, ordinary);
                if full || previous_lift != self.lift || previous_lamp != self.pendant {
                    u64::MAX
                } else {
                    mask
                }
            }
            None if self.active => u64::MAX,
            None => return false,
        };
        self.active = current.is_some();
        if changed == 0 {
            return false;
        }
        let mut drawn = false;
        for (i, s) in view.widgets.slots.iter().enumerate() {
            if !s.enabled || s.kind != WidgetKind::Pet {
                continue;
            }
            drawn = true;
            let rect = if i == 3
                && let Some(scene) = room
            {
                room::pet_rect(scene, view.frame)
            } else if wide(&view.widgets, i) {
                footer_rect(i)
            } else {
                SLOT_RECTS[i]
            };
            if i == 3 && changed != u64::MAX {
                self.mark_sprite(rect, changed, dirty);
            } else {
                for x in rect.x..rect.x + rect.w {
                    dirty.set(x);
                }
            }
        }
        drawn && self.active
    }

    fn mark_sprite(&self, rect: SlotRect, changed: u64, dirty: &mut DirtyColumns) {
        let (left, w, _) = sprite_area(rect);
        let (offset, scale) = if self.bubble == BubbleState::none() {
            (0, 5)
        } else {
            (24, 4)
        };
        let project = |col: usize| left + ((offset + col * scale) * w).div_ceil(240);
        for col in 0..48 {
            if changed & (1 << col) != 0 {
                for x in project(col)..project(col + 1) {
                    dirty.set(x);
                }
            }
        }
    }

    fn paint(
        &mut self,
        view: &ViewState,
        c: &Composition,
        room: Option<Room>,
        hat: u8,
        actor: Option<crate::environment::Actor>,
        ordinary: bool,
    ) -> u64 {
        self.day = view.day;
        let mut pose = if let Some(scene) = c.idle_scene {
            scene.pose(view.frame, hat != 0)
        } else if let Some(gesture) = c.gesture {
            gesture.pose(view.frame.index)
        } else {
            let mut pose = view.frame.id.pose(usize::from(view.frame.index));
            if view.frame.id == Id::Lunch {
                Dish::daily(&view.data.date).serve(&mut pose, usize::from(view.frame.index));
            } else if ordinary {
                if let Some(item) = actor {
                    item.interact(view.frame, &mut pose);
                }
            } else {
                c.apply_pose(&mut pose);
            }
            pose
        };
        if pose.look.hat == Hat::None {
            match hat {
                SANTA_HAT => pose.look.hat = Hat::Santa,
                0 => {}
                _ => pose.look.hat = Hat::Party,
            }
        }
        let target = c.idle_scene.and_then(|scene| {
            encounter::interact(
                scene,
                room,
                &view.data,
                &mut pose,
                usize::from(view.frame.index),
            )
        });
        self.pendant = encounter::pendant(target);
        self.gear = pose.visible_gear();
        self.meal = match pose.prop {
            Prop::Meal(dish, phase) => Some((dish, phase)),
            _ => None,
        };
        let missing = (pose.look.hat.headroom() - pose.head_origin().1).max(0);
        let lift = if self.bubble == BubbleState::none() {
            missing.min(2)
        } else {
            0
        };
        pose.y += lift;
        pose.head_dy += missing - lift;
        self.lift = lift as u8;
        let tick = c.elapsed_ms.saturating_mul(u32::from(c.speed_pct)) / 100;
        let f = if ordinary || c.idle_scene.is_some() || c.gesture.is_some() {
            usize::from(view.frame.index)
        } else {
            (tick / 120) as usize
        };
        for i in 0..usize::from(c.effect_count) {
            let e = c.effects[i];
            if e.intensity > 0
                && (e.duration_ms == 0 || c.elapsed_ms < e.duration_ms)
                && let Some(kind) = c.effect_kind(i).and_then(Effect::parse)
            {
                pose.push_effect(kind);
            }
        }
        if let Some(effect) = c.channel_token(38).and_then(Effect::parse) {
            pose.push_effect(effect);
        }
        self.painter.draw_with(&pose, f, self.day, target)
    }

    pub fn column(&self, view: &ViewState, x: usize, out: &mut [u16], cache: &mut [usize; 12]) {
        if self.active || self.actor.is_some() {
            self.overlay(view, x, out, cache, view.displayed_room(), false);
        }
    }

    fn overlay(
        &self,
        view: &ViewState,
        x: usize,
        out: &mut [u16],
        cache: &mut [usize; 12],
        scene: Option<Room>,
        prepared: bool,
    ) {
        if !self.active {
            if let Some(item) = self.actor {
                item.column(x, out);
            }
            return;
        }
        let mut painted = false;
        for (i, s) in view.widgets.slots.iter().enumerate() {
            if !s.enabled || s.kind != WidgetKind::Pet {
                continue;
            }

            let rect = if let Some(room) = scene
                && i == 3
            {
                room::pet_rect(room, view.frame)
            } else if wide(&view.widgets, i) {
                footer_rect(i)
            } else {
                SLOT_RECTS[i]
            };
            if !(rect.x..rect.x + rect.w).contains(&x) {
                continue;
            }
            let (left, w, h) = sprite_area(rect);
            if !(left..left + w).contains(&x) {
                continue;
            }
            if let Some(room) = scene
                && i == 3
            {
                if room.theme.custom() {
                    if !prepared {
                        let mut pass = room::Pass::default();
                        pass.live = x..x + 1;
                        pass.render(room, &view.data, view.frame, &view.widgets, x, out);
                    }
                } else if let Some(lamp) = self.pendant {
                    let swing = (i32::from(lamp) - 39).clamp(-2, 2);
                    room::background_with_draft(room, &view.data, x, out, swing);
                    let u = (x - left) * 240 / w;
                    if u / 5 == usize::from(lamp) {
                        let top = rect.y + (rect.h - h) / 2;
                        out[319 - top - 12..320 - (28 + 2 * swing) as usize].fill(rgb565(0x151932));
                    }
                } else if !prepared {
                    room::background(room, &view.data, view.frame, x, out);
                }
            }
            let behind = self
                .actor
                .filter(|item| item.depth == crate::environment::Depth::Behind);
            painted = true;
            let u = (x - left) * 240 / w;
            let top = rect.y + (rect.h - h) / 2;
            let bg = if self.day { DAY_SOFT } else { NIGHT_SOFT };
            if let Some(item) = behind {
                if scene.is_none() {
                    out[320 - top - h..320 - top].fill(bg);
                }
                item.column(x, out);
            }
            let compact = self.bubble != BubbleState::none();
            let (scale, ox, oy) = if compact {
                (4, 24, 64)
            } else {
                (5, 0, 12 - 5 * usize::from(self.lift))
            };
            let sprite = self
                .painter
                .column(u.saturating_sub(ox).min(48 * scale - 1) / scale);
            for j in 0..h {
                let v = j * 224 / h;
                let pixel = if compact && v < 64 {
                    self.bubble_pixel(u, v, bg)
                } else if (ox..ox + 48 * scale).contains(&u) && (oy..oy + 40 * scale).contains(&v) {
                    self.painter.pixel(sprite[(v - oy) / scale])
                } else {
                    bg
                };
                if (scene.is_none() && behind.is_none()) || i != 3 || pixel != bg {
                    out[319 - top - j] = pixel;
                }
            }
            if let Some(item) = self
                .actor
                .filter(|item| item.depth == crate::environment::Depth::Foreground)
            {
                item.column(x, out);
            }
            cache.fill(usize::MAX);
        }
        if !painted && let Some(item) = self.actor {
            item.column(x, out);
        }
    }

    fn bubble_pixel(&self, x: usize, y: usize, bg: u16) -> u16 {
        let b = &self.bubble;
        let fill = if self.day {
            rgb565(0xe4edf4)
        } else {
            rgb565(0x24272b)
        };
        let ink = if self.day { DAY_FG } else { NIGHT_FG };
        let accent = if self.day { DAY_BLUE } else { NIGHT_BLUE };
        if y >= 48 {
            let speech = token_str(V2_BUBBLE_TYPE_TOKENS, b.kind) == "speech";
            return if (speech && x.abs_diff(115) < (64 - y) / 2)
                || (!speech
                    && ((x.abs_diff(123) < 5 && (50..57).contains(&y))
                        || (x.abs_diff(112) < 3 && y >= 59)))
            {
                fill
            } else {
                bg
            };
        }
        if y < 2 || !(4..236).contains(&x) || (x.abs_diff(120) > 107 && y.abs_diff(25) > 17) {
            return bg;
        }
        let both = !b.value.is_empty() || !b.secondary.is_empty();
        let icon = token_str(V2_BUBBLE_ICON_TOKENS, b.icon);
        let offset = if icon == "none" { 0 } else { 10 };
        if offset > 0 && (12..26).contains(&x) && (18..32).contains(&y) {
            let rows: [u8; 7] = match icon {
                "stock_up" => [8, 28, 62, 8, 8, 8, 8],
                "stock_down" => [8, 8, 8, 8, 62, 28, 8],
                "heart" => [0, 54, 127, 127, 62, 28, 8],
                "cup" => [0, 126, 69, 69, 126, 60, 0],
                "note" => [15, 9, 9, 9, 57, 59, 3],
                "zzz" => [127, 2, 4, 8, 16, 32, 127],
                _ => [8, 8, 28, 127, 28, 8, 8],
            };
            if rows[(y - 18) / 2] & (64 >> ((x - 12) / 2)) != 0 {
                return accent;
            }
        }
        let text = |s: &str, center: usize, top: usize, width: usize, color: u16| {
            if y < top || y >= top + 14 {
                return fill;
            }
            let len = s.chars().count();
            let scale = if len * 12 <= width { 2 } else { 1 };
            let left = center.saturating_sub(len * 3 * scale);
            if x >= left && y >= top && y < top + 7 * scale {
                let dx = (x - left) / scale;
                if let Some(c) = s.chars().nth(dx / 6).and_then(crate::notice::glyph_id)
                    && dx % 6 < 5
                    && notice::letter(c)[(y - top) / scale] & (16 >> (dx % 6)) != 0
                {
                    return color;
                }
            }
            fill
        };
        if both && y >= 25 {
            if b.value.is_empty() {
                return text(b.secondary.as_str(), 120, 28, 208, accent);
            }
            if x < 120 {
                return text(b.value.as_str(), 64 + offset, 28, 110 - offset * 2, ink);
            }
            text(b.secondary.as_str(), 176, 28, 110, accent)
        } else {
            text(
                b.text.as_str(),
                120 + offset,
                if both { 8 } else { 18 },
                208 - offset * 2,
                ink,
            )
        }
    }
}
