mod consumption;
mod watch;
pub use consumption::EffectCredit;
pub use watch::GUARD_NAP;
mod gesture;
pub use gesture::Gesture;
mod idle;
pub(crate) use idle::Object;
mod schema;
pub use idle::{IdleScene, Story};
pub use schema::*;
mod catalog;
pub use catalog::{ALL, Id};
pub mod art;
pub mod reaction;
use crate::animation::{Composition, V2_ANIMATIONS, V2ActiveView, V2Outcome, V2Reason, V2State};
pub use reaction::{Action, ActiveReaction, Emotion, Expression, Reaction};
fn base(c: Context, f: Feelings) -> Id {
    if c.meeting {
        return Id::Meeting;
    }
    if !c.online {
        return Id::Disconnected;
    }
    ALL.iter()
        .copied()
        .filter(|&id| {
            let a = id.spec();
            id != Id::Meeting && a.mode == Mode::Base && (a.trigger)(c, f)
        })
        .max_by_key(|id| id.spec().priority)
        .unwrap_or(Id::Work)
}
pub struct Engine {
    consumption: consumption::Consumption,
    rooms: idle::Rooms,
    demand: idle::Demand,
    last_game: Option<Id>,
    pub due: u64,
    pub frame: Frame,
    pub feelings: Feelings,
    pub reaction: Option<ActiveReaction>,
    pub v2: Option<V2ActiveView>,
    gesture: Gesture,
    context: Context,
    base: Id,
    steps: Steps,
    minute_at: u64,
    work_since: u64,
    next_bonus: u64,
    bonus_until: u64,
    idle: Option<IdleScene>,
    needs: Option<[u8; 5]>,
    scene_seed: u32,
    scene_random: u32,
    last_bonus: Option<Id>,
    watch: watch::Watch,
    patrol: u16,
    pub patrol_move: u8,
    idle_actions: u16,
    idle_styles: [u16; idle::ACTIONS.len()],
    bonus_glasses: art::Glasses,
    bonus_seconds: u16,
    ready: [u64; ALL.len()],
    recent: [(u32, u64); 16],
}
impl Engine {
    pub fn new(c: Context, now: u64) -> Self {
        let mut feelings = Feelings::default();
        feelings.update(c, 0);
        let id = base(c, feelings);
        let mut e = Self {
            consumption: Default::default(),
            rooms: Default::default(),
            demand: Default::default(),
            last_game: None,
            due: now,
            frame: id.rest(),
            base: id,
            feelings,
            steps: &[],
            minute_at: now,
            work_since: now,
            next_bonus: 0,
            bonus_until: 0,
            idle: None,
            needs: None,
            scene_seed: 0,
            scene_random: 0,
            last_bonus: None,
            watch: watch::Watch::default(),
            patrol: 0,
            patrol_move: 0,
            idle_actions: 0,
            idle_styles: [0; idle::ACTIONS.len()],
            bonus_glasses: art::Glasses::None,
            bonus_seconds: 60,
            ready: [0; ALL.len()],
            recent: [(0, 0); 16],
            reaction: None,
            v2: None,
            gesture: Gesture::Head,
            context: c,
        };
        e.enter(id, now);
        e
    }
    pub fn set_bonus_seconds(&mut self, seconds: u16) {
        self.bonus_seconds = seconds.clamp(1, 900);
    }

    pub fn set_needs(&mut self, needs: Option<[u8; 5]>) {
        self.needs = needs;
    }

    pub fn idle_feelings(&self) -> Feelings {
        let local = self.feelings;
        let Some([hunger, fatigue, happy, curious, bored]) = self.needs else {
            return local;
        };
        let mix = |a: u8, b: u8| ((u16::from(a) * 2 + u16::from(b)) / 3).min(100) as u8;
        Feelings {
            hungry: mix(hunger, local.hungry),
            tired: mix(fatigue, local.tired),
            happy: happy.max(local.happy),
            curious: mix(curious, local.curious),
            bored: mix(bored, local.bored),
            ..local
        }
    }

    pub fn scene_seed(&self) -> Option<u32> {
        self.idle.map(|_| self.scene_seed)
    }

    fn enter(&mut self, id: Id, now: u64) {
        self.consumption = Default::default();
        self.idle = None;
        let previous = self.frame.id;
        self.base = id;
        self.watch = watch::Watch::default();
        self.patrol_move = 0;
        self.frame = id.rest();
        self.steps = if id == Id::NightWork && previous != Id::Sleep {
            &[]
        } else {
            id.spec().enter
        };
        self.due = now + 1100;
        self.next_bonus = now
            + if self.context.at_desk() && id == Id::Work {
                90_000
            } else {
                20_000
            };
        self.reaction = None;
        self.v2 = None;
        if !self.steps.is_empty() {
            self.step(now);
        }
    }
    fn step(&mut self, now: u64) {
        let (index, delay) = self.steps[0];
        self.steps = &self.steps[1..];
        self.frame.index = index;
        if index == 2
            && let Some(scene) = self.idle
        {
            self.rooms.contact(scene);
        }
        self.due = now + delay as u64;
    }
    fn resume_steps(&mut self, now: u64) {
        while !self.steps.is_empty() {
            self.step(self.due);
            if self.due > now {
                return;
            }
        }
        self.due = now.saturating_add(1);
    }

    fn start(&mut self, id: Id, now: u64, random: u32) {
        self.consumption = Default::default();
        self.idle = None;
        let a = id.spec();
        self.frame = id.rest();
        let choice = if id == Id::Guard {
            self.patrol_move = idle::draw(&mut self.patrol, 0xff, random, |_| 1) as u8 + 1;
            u32::from(self.patrol_move - 1)
        } else {
            random
        };
        self.steps = (a.play)(choice, self.feelings);
        self.ready[id as usize] = now + a.cooldown as u64;
        if a.mode != Mode::Base {
            self.feelings.bored = 0;
            self.feelings.curious /= 2;
        }
        if id == Id::Break {
            self.work_since = now;
            self.feelings.work_minutes = 0;
        }
        self.step(now);
    }
    fn choose(&self, c: Context, mode: Mode, now: u64, random: u32) -> Option<Id> {
        if !c.online || c.meeting {
            return None;
        }
        let mut best = None;
        let mut priority = self.base.spec().priority;
        let mut total = 0;
        for &id in ALL {
            let a = id.spec();
            if a.mode != mode
                || a.priority < priority
                || now < self.ready[id as usize]
                || !(a.trigger)(c, self.feelings)
            {
                continue;
            }
            let w = (a.weight)(self.feelings) as u32;
            if w == 0 {
                continue;
            }
            if a.priority > priority {
                total = 0;
                priority = a.priority;
            }
            total += w;
            if random.wrapping_mul(0x9e3779b9).rotate_left(id as u32) % total < w {
                best = Some(id);
            }
        }
        best
    }
    pub fn react(&mut self, mut reaction: Reaction, now: u64) -> bool {
        reaction = reaction.clamped();
        let c = self.context;
        if !c.online || c.meeting {
            return false;
        }
        let id = reaction.clip();
        let spec = id.spec();
        if self.frame.id.spec().priority > spec.priority && self.frame.id.spec().mode != Mode::React
        {
            return false;
        }
        if now < self.ready[id as usize] {
            return false;
        }
        let duration = reaction.resolved_duration_ms();
        reaction.duration_ms = duration;
        let until = now + duration as u64;
        self.v2 = None;
        self.start(id, now, now as u32);
        self.reaction = Some(ActiveReaction { reaction, until });
        if self.due > until {
            self.due = until;
        }
        true
    }
    pub fn react_v2(&mut self, mut state: V2State, now: u64) -> V2Outcome {
        if state.no_reaction {
            return V2Outcome::NoReaction;
        }
        let c = self.context;
        if c.meeting {
            return V2Outcome::Rejected(V2Reason::Meeting);
        }
        if !c.online {
            return V2Outcome::Rejected(V2Reason::Offline);
        }
        let Some(anim) = V2_ANIMATIONS.get(state.animation as usize) else {
            return V2Outcome::Rejected(V2Reason::UnknownAnimation);
        };
        if state.conflicting_grip() {
            return V2Outcome::Rejected(V2Reason::UnsupportedFeature);
        }
        let playing = self.frame.id.spec();
        if playing.mode == Mode::Tap {
            return V2Outcome::Rejected(V2Reason::Touch);
        }
        if u16::from(self.base.spec().priority) > state.priority
            || (self.idle.is_none()
                && playing.mode != Mode::React
                && u16::from(playing.priority) > state.priority)
            || self
                .v2
                .as_ref()
                .is_some_and(|active| now < active.until && active.priority > state.priority)
        {
            return V2Outcome::Rejected(V2Reason::Priority);
        }
        if state.signature == 0 {
            if now < self.ready[anim.clip as usize] {
                return V2Outcome::Rejected(V2Reason::Cooldown);
            }
        } else {
            let recent = self
                .recent
                .iter()
                .position(|&(id, _)| id == state.signature);
            if let Some(i) = recent
                && now.saturating_sub(self.recent[i].1) < u64::from(state.cooldown_ms)
            {
                return V2Outcome::Rejected(V2Reason::Cooldown);
            }
            let end = recent.unwrap_or(self.recent.len() - 1);
            self.recent[..=end].rotate_right(1);
            self.recent[0] = (state.signature, now);
        }
        let duration = state.resolved_duration_ms();
        state.duration_ms = duration;
        let previous = self.v2_composition(now);
        let previous_set = previous.is_some();
        let previous = previous.unwrap_or_else(Composition::base);
        self.reaction = None;
        let clip = if matches!(anim.clip, Id::ReactDrink | Id::Espresso | Id::Latte)
            && state.look[2].is_some_and(|item| {
                crate::animation::token_str(crate::animation::V2_ITEM_TOKENS, item) == "latte"
            }) {
            Id::Latte
        } else {
            anim.clip
        };
        self.start(clip, now, now as u32);
        if state.signature == 0 {
            self.ready[anim.clip as usize] = now.saturating_add(u64::from(state.cooldown_ms));
        }
        let until = now.saturating_add(duration as u64);
        self.v2 = Some(V2ActiveView {
            state,
            animation: state.animation,
            started: now,
            duration_ms: duration,
            until,
            intensity: state.intensity,
            speed_pct: state.speed_pct,
            priority: state.priority,
            previous,
            previous_set,
        });
        if self.due > until {
            self.due = until;
        }
        V2Outcome::Accepted
    }

    pub fn accessories(&self, now: u64) -> [u8; 3] {
        if self.context.meeting || !self.context.online {
            return [0; 3];
        }
        if let Some(active) = self.reaction.filter(|a| now < a.until) {
            let r = active.reaction;
            return [r.hat as u8, r.glasses as u8, r.item as u8];
        }
        if let Some(active) = self.v2.filter(|a| now < a.until) {
            let c = crate::animation::evaluate(&active, now);
            return [
                art::Hat::parse(c.look_hat()).unwrap_or(art::Hat::None) as u8,
                art::Glasses::parse(c.look_glasses()).unwrap_or(art::Glasses::None) as u8,
                art::Item::parse(c.look_item()).unwrap_or(art::Item::None) as u8,
            ];
        }
        if self.frame.id.spec().mode == Mode::Bonus {
            return [0, self.bonus_glasses as u8, 0];
        }
        [0; 3]
    }

    pub fn v2_active(&self) -> Option<V2ActiveView> {
        self.v2
    }

    pub fn v2_composition(&self, now: u64) -> Option<Composition> {
        self.v2
            .filter(|active| now < active.until)
            .map(|active| crate::animation::evaluate(&active, now))
    }

    pub fn sync(&mut self, c: Context, now: u64) {
        let arrived = c.at_desk() && !self.context.at_desk();
        self.context = c;
        let mins = now.saturating_sub(self.minute_at) / 60000;
        self.minute_at += mins * 60000;
        self.feelings.update(c, mins.min(65535) as u16);
        let id = base(c, self.feelings);
        if !c.at_desk() || arrived || id != Id::Work || self.base != Id::Work {
            self.work_since = now;
        }
        self.feelings.work_minutes =
            (now.saturating_sub(self.work_since) / 60_000).min(u64::from(u16::MAX)) as u16;
        let v1_live = self
            .reaction
            .is_some_and(|r| now < r.until && c.online && !c.meeting);
        let v2_live = self
            .v2
            .is_some_and(|v| now < v.until && c.online && !c.meeting);
        let live = v1_live || v2_live;
        let reaction_priority = self
            .v2
            .map(|v| v.priority.min(254) as u8)
            .unwrap_or(REACTION_PRIORITY);
        let preempt = live && id.spec().priority > reaction_priority;
        if (self.reaction.is_some() || self.v2.is_some()) && (!live || preempt) {
            self.enter(id, now);
        } else if id != self.base
            || (arrived
                && id == Id::Work
                && !live
                && (self.idle.is_some() || self.frame.id.spec().mode == Mode::Bonus))
        {
            if live {
                self.base = id;
            } else {
                self.enter(id, now);
            }
        } else if let Some(scene) = self.idle {
            if !scene.compatible(c) || !self.rooms.fits(scene) {
                self.enter(id, now);
            }
        } else if !live {
            let playing = self.frame.id.spec();
            if playing.mode != Mode::Base && !(playing.trigger)(c, self.feelings) {
                self.enter(id, now);
            }
        }
        if arrived && id == Id::Work {
            self.next_bonus = self.next_bonus.max(now + 90_000);
        }
        if !live
            && let Some(event) = self.choose(c, Mode::Event, now, 0)
            && (self.idle.is_some() || event.spec().priority > self.frame.id.spec().priority)
        {
            self.start(event, now, 0);
        }
    }
    pub fn advance(&mut self, c: Context, now: u64, random: u32) {
        self.sync(c, now);
        if self.frame.id == Id::Guard && self.night_watch(now, random) {
            return;
        }
        if now < self.due {
            return;
        }
        if let Some(until) = self
            .reaction
            .as_ref()
            .map(|r| r.until)
            .or_else(|| self.v2.as_ref().map(|v| v.until))
        {
            if self.steps.is_empty() {
                self.steps = (self.frame.id.spec().play)(random, self.feelings);
            }
            if self.steps.is_empty() {
                self.due = until;
            } else {
                self.resume_steps(now);
                self.due = self.due.min(until);
            }
            return;
        }
        let clip = self.frame.id.spec();
        let bonus = clip.mode == Mode::Bonus || self.idle.is_some();
        if bonus && now >= self.bonus_until {
            self.idle = None;
            self.steps = &[];
        }
        if !self.steps.is_empty() {
            self.resume_steps(now);
            if bonus {
                self.due = self.due.min(self.bonus_until);
            }
            return;
        }
        if bonus && now < self.bonus_until {
            if self.idle.is_some_and(|s| s.finished(self.frame.id)) {
                self.idle = None;
                self.frame = self.base.rest();
                self.due = now + u64::from(self.base.spec().pause);
                return;
            }
            self.frame = self.frame.id.rest();
            let random = if self.idle.is_some() {
                self.scene_random = self
                    .scene_random
                    .wrapping_mul(1664525)
                    .wrapping_add(1013904223);
                self.scene_random
            } else {
                random
            };
            let needs = self.idle_feelings();
            self.steps = if let Some(scene) = self.idle.as_mut() {
                scene.next_steps(self.frame.id, random, needs, c.hour)
            } else {
                (clip.play)(random, self.feelings)
            };
            let delay = self.idle.map_or(1000 + random % 2001, |s| s.pause(random));
            self.due = now + u64::from(delay);
            if self.due >= self.bonus_until {
                self.steps = &[];
                self.due = self.bonus_until;
            }
            return;
        }
        if self.frame != self.base.rest() {
            self.frame = self.base.rest();
            self.due = now + self.base.spec().pause as u64 + (random % 1800) as u64;
            return;
        }
        if self.base.allows_idle() && now >= self.next_bonus {
            self.next_bonus =
                now + if c.at_desk() { 90_000 } else { 30_000 } + u64::from(random % 60_001);
            let selected = self.choose(c, Mode::Bonus, now, random);
            if let Some(id) = self.pick_idle(selected, random) {
                self.last_bonus = Some(id);
                let duration = u64::from(self.bonus_seconds) * 1000;
                self.bonus_until = now + duration;
                self.next_bonus += duration;
                if let Some(scene) = self.idle {
                    self.scene_seed = random;
                    self.scene_random = random;
                    self.frame = id.rest();
                    let spec = id.spec();
                    self.steps = if !matches!(id, Id::Sleep | Id::Lunch) {
                        scene.opening_steps()
                    } else if spec.enter.is_empty() {
                        (spec.play)(if id == Id::Lunch { 0 } else { random }, self.feelings)
                    } else {
                        spec.enter
                    };
                    self.step(now);
                } else {
                    self.start(id, now, random);
                    self.bonus_glasses = idle::bonus_glasses(id, random);
                    self.ready[id as usize] += duration;
                }
                self.due = self.due.min(self.bonus_until);
                return;
            }
        }
        self.start(self.base, now, random);
    }
}

impl Feelings {
    fn update(&mut self, c: Context, minutes: u16) {
        let m = minutes.min(255) as u8;
        self.hungry = match c.hour {
            0..=7 => 0,
            8..=11 => c
                .hour
                .saturating_sub(8)
                .saturating_mul(60)
                .saturating_div(3)
                .saturating_add(c.minute / 3)
                .min(100),
            12 => 100u8.saturating_sub(c.minute),
            13 => 40u8.saturating_sub(c.minute.saturating_mul(2) / 3),
            _ => 0,
        };
        if c.online && c.hour >= 9 {
            self.coffee_today = false;
        }
        self.tired = match c.hour {
            6..=8 => 100u8
                .saturating_sub(c.hour.saturating_sub(6).saturating_mul(35))
                .saturating_sub(c.minute / 2),
            9..=16 => 0,
            17..=20 => c
                .hour
                .saturating_sub(17)
                .saturating_mul(20)
                .saturating_add(c.minute / 3)
                .min(100),
            _ => 100,
        };
        if c.online
            && c.hour < 9
            && (c.has(Context::COFFEE) || c.has(Context::ESPRESSO) || c.has(Context::LATTE))
        {
            self.coffee_today = true;
        }
        if self.coffee_today && (6..9).contains(&c.hour) {
            self.tired = 0;
        }
        self.happy = self.happy.saturating_sub(m.saturating_mul(4));
        if c.meeting || c.guard || !c.online || c.hour < 6 || c.hour >= 21 {
            self.bored = 0;
            self.curious = 0;
        } else {
            self.bored = self.bored.saturating_add(m.saturating_mul(3)).min(100);
            self.curious = self.curious.saturating_add(m.saturating_mul(5)).min(100);
        }
    }
}
