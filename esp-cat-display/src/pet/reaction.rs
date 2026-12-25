use super::Id;
use super::art::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Emotion(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expression {
    pub eyes: Eyes,
    pub mouth: Mouth,
    pub arms: Arms,
    pub ears: Ears,
    pub head: HeadShape,
    pub outline: Outline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reaction {
    pub emotion: Emotion,
    pub action: Action,
    pub intensity: u8,
    pub duration_ms: u32,
    pub hat: Hat,
    pub glasses: Glasses,
    pub item: Item,
    pub fur: Fur,
    pub build: Build,
    pub tail: TailStyle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveReaction {
    pub reaction: Reaction,
    pub until: u64,
}

include!(concat!(env!("OUT_DIR"), "/reaction_tables.rs"));

impl Default for Emotion {
    fn default() -> Self {
        Self(DEFAULT_EMOTION_INDEX)
    }
}

impl Default for Action {
    fn default() -> Self {
        Self(DEFAULT_ACTION_INDEX)
    }
}

impl Default for Reaction {
    fn default() -> Self {
        Self {
            emotion: Emotion::default(),
            action: Action::default(),
            intensity: DEFAULT_INTENSITY,
            duration_ms: 0,
            hat: default_hat(),
            glasses: default_glasses(),
            item: default_item(),
            fur: default_fur(),
            build: default_build(),
            tail: default_tail(),
        }
    }
}

impl Reaction {
    pub const MIN_DURATION_MS: u32 = 100;
    pub const MAX_DURATION_MS: u32 = 600_000;
    pub const MAX_INTENSITY: u8 = 100;

    pub fn parse_tokens(tokens: &[&str]) -> Option<Self> {
        if tokens.len() != 10 {
            return None;
        }
        let intensity = tokens[2].parse::<u128>().ok()?.min(100) as u8;
        let duration = if tokens[3] == "-" {
            0
        } else {
            let n = tokens[3].parse::<u128>().ok()?;
            if n == 0 {
                0
            } else {
                n.clamp(Self::MIN_DURATION_MS as u128, Self::MAX_DURATION_MS as u128) as u32
            }
        };
        Some(Self {
            emotion: Emotion::parse(tokens[0])?,
            action: Action::parse(tokens[1])?,
            intensity,
            duration_ms: duration,
            hat: Hat::parse(tokens[4])?,
            glasses: Glasses::parse(tokens[5])?,
            item: Item::parse(tokens[6])?,
            fur: Fur::parse(tokens[7])?,
            build: Build::parse(tokens[8])?,
            tail: TailStyle::parse(tokens[9])?,
        })
    }

    pub fn clamped(mut self) -> Self {
        self.intensity = self.intensity.min(Self::MAX_INTENSITY);
        if self.duration_ms != 0 {
            self.duration_ms = self
                .duration_ms
                .clamp(Self::MIN_DURATION_MS, Self::MAX_DURATION_MS);
        }
        self
    }

    pub fn look_default(self) -> bool {
        self.hat == default_hat()
            && self.glasses == default_glasses()
            && self.item == default_item()
            && self.fur == default_fur()
            && self.build == default_build()
            && self.tail == default_tail()
    }

    pub fn resolved_duration_ms(self) -> u32 {
        let r = self.clamped();
        if r.duration_ms != 0 {
            return r.duration_ms;
        }
        let id = r.clip();
        if let Some(d) = clip_duration(id) {
            return d;
        }
        if let Some(d) = action_duration(r.action) {
            return d;
        }
        if let Some(d) = emotion_duration(r.emotion) {
            return d;
        }
        DEFAULT_DURATION_MS
    }

    fn base_clip(self) -> Id {
        action_clip(self.action).unwrap_or_else(|| emotion_clip(self.emotion))
    }

    pub fn clip(self) -> Id {
        match self.clamped().base_clip() {
            Id::ReactDrink | Id::Espresso if self.item == Item::Latte => Id::Latte,
            clip => clip,
        }
    }
}

pub fn expression(name: &str) -> Option<Expression> {
    EXPRESSIONS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, e)| *e)
}
