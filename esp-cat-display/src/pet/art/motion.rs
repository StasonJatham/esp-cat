use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MotionKind {
    Idle = 0,
    Breathe,
    Bounce,
    Dance,
    Shiver,
    Walk,
    Nod,
    Tilt,
    Look,
    Turn,
    Wave,
    Reach,
    Tap,
    Wag,
    Twitch,
    Swish,
    Blink,
    Perk,
    Chew,
    Talk,
    Sip,
    Purr,
    Sleep,
    Speak,
    Sway,
    Flick,
}
impl MotionKind {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "idle" => Self::Idle,
            "breathe" => Self::Breathe,
            "bounce" => Self::Bounce,
            "dance" => Self::Dance,
            "shiver" => Self::Shiver,
            "walk" => Self::Walk,
            "nod" => Self::Nod,
            "tilt" => Self::Tilt,
            "look" => Self::Look,
            "turn" => Self::Turn,
            "wave" => Self::Wave,
            "reach" => Self::Reach,
            "tap" => Self::Tap,
            "wag" => Self::Wag,
            "twitch" => Self::Twitch,
            "swish" => Self::Swish,
            "blink" => Self::Blink,
            "perk" => Self::Perk,
            "chew" => Self::Chew,
            "talk" | "speak" => Self::Talk,
            "sip" => Self::Sip,
            "purr" => Self::Purr,
            "sleep" => Self::Sleep,
            "sway" => Self::Sway,
            "flick" => Self::Flick,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Breathe => "breathe",
            Self::Bounce => "bounce",
            Self::Dance => "dance",
            Self::Shiver => "shiver",
            Self::Walk => "walk",
            Self::Nod => "nod",
            Self::Tilt => "tilt",
            Self::Look => "look",
            Self::Turn => "turn",
            Self::Wave => "wave",
            Self::Reach => "reach",
            Self::Tap => "tap",
            Self::Wag => "wag",
            Self::Twitch => "twitch",
            Self::Swish => "swish",
            Self::Blink => "blink",
            Self::Perk => "perk",
            Self::Chew => "chew",
            Self::Talk => "talk",
            Self::Sip => "sip",
            Self::Purr => "purr",
            Self::Sleep => "sleep",
            Self::Speak => "speak",
            Self::Sway => "sway",
            Self::Flick => "flick",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Target {
    Body = 0,
    Head,
    PawLeft,
    PawRight,
    HindLeft,
    HindRight,
    Tail,
    Ears,
    Eyes,
    Mouth,
    Whiskers,
    Fur,
    Hat,
    Glasses,
    Neck,
    ItemMouth,
    ItemPawLeft,
    ItemPawRight,
    Prop,
    Effect,
    Bubble,
}
pub const TARGET_COUNT: usize = 21;
impl Target {
    pub const ALL: [Target; TARGET_COUNT] = [
        Target::Body,
        Target::Head,
        Target::PawLeft,
        Target::PawRight,
        Target::HindLeft,
        Target::HindRight,
        Target::Tail,
        Target::Ears,
        Target::Eyes,
        Target::Mouth,
        Target::Whiskers,
        Target::Fur,
        Target::Hat,
        Target::Glasses,
        Target::Neck,
        Target::ItemMouth,
        Target::ItemPawLeft,
        Target::ItemPawRight,
        Target::Prop,
        Target::Effect,
        Target::Bubble,
    ];
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "body" => Self::Body,
            "head" => Self::Head,
            "paw_left" => Self::PawLeft,
            "paw_right" => Self::PawRight,
            "hind_left" => Self::HindLeft,
            "hind_right" => Self::HindRight,
            "tail" => Self::Tail,
            "ears" => Self::Ears,
            "eyes" => Self::Eyes,
            "mouth" => Self::Mouth,
            "whiskers" => Self::Whiskers,
            "fur" => Self::Fur,
            "hat" => Self::Hat,
            "glasses" => Self::Glasses,
            "neck" => Self::Neck,
            "item_mouth" => Self::ItemMouth,
            "item_paw_left" => Self::ItemPawLeft,
            "item_paw_right" => Self::ItemPawRight,
            "prop" => Self::Prop,
            "effect" => Self::Effect,
            "bubble" => Self::Bubble,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Body => "body",
            Self::Head => "head",
            Self::PawLeft => "paw_left",
            Self::PawRight => "paw_right",
            Self::HindLeft => "hind_left",
            Self::HindRight => "hind_right",
            Self::Tail => "tail",
            Self::Ears => "ears",
            Self::Eyes => "eyes",
            Self::Mouth => "mouth",
            Self::Whiskers => "whiskers",
            Self::Fur => "fur",
            Self::Hat => "hat",
            Self::Glasses => "glasses",
            Self::Neck => "neck",
            Self::ItemMouth => "item_mouth",
            Self::ItemPawLeft => "item_paw_left",
            Self::ItemPawRight => "item_paw_right",
            Self::Prop => "prop",
            Self::Effect => "effect",
            Self::Bubble => "bubble",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transition {
    None,
    PopIn,
    Settle,
    Fade,
    Slide,
    RestorePrevious,
}
impl Transition {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "none" => Self::None,
            "pop_in" => Self::PopIn,
            "settle" => Self::Settle,
            "fade" => Self::Fade,
            "slide" => Self::Slide,
            "restore_previous" => Self::RestorePrevious,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::PopIn => "pop_in",
            Self::Settle => "settle",
            Self::Fade => "fade",
            Self::Slide => "slide",
            Self::RestorePrevious => "restore_previous",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Track {
    pub target: Target,
    pub motion: MotionKind,
    pub repeat: u8,
    pub speed_pct: u8,
    pub intensity: u8,
    pub delay_ms: u16,
    pub duration_ms: u16,
}
pub const TRACK_LIMIT: usize = 8;
pub const EFFECT_LIMIT: usize = 4;
pub const MAX_TRACK_DURATION_MS: u16 = 60_000;
impl Track {
    pub const DEFAULT: Self = Self {
        target: Target::Body,
        motion: MotionKind::Bounce,
        repeat: 1,
        speed_pct: 100,
        intensity: 50,
        delay_ms: 0,
        duration_ms: 600,
    };
    pub const fn new(
        target: Target,
        motion: MotionKind,
        repeat: u8,
        speed_pct: u8,
        intensity: u8,
        delay_ms: u16,
        duration_ms: u16,
    ) -> Self {
        Self {
            target,
            motion,
            repeat,
            speed_pct,
            intensity,
            delay_ms,
            duration_ms,
        }
    }
    pub fn parse_tokens(
        target: &str,
        motion: &str,
        repeat: &str,
        speed: &str,
        intensity: &str,
        delay: &str,
        duration: &str,
    ) -> Option<Self> {
        Some(Self {
            target: Target::parse(target)?,
            motion: MotionKind::parse(motion)?,
            repeat: repeat.parse::<u8>().ok()?.clamp(1, 16),
            speed_pct: speed.parse::<u8>().ok()?.clamp(25, 200),
            intensity: intensity.parse::<u8>().ok()?.min(100),
            delay_ms: delay.parse::<u16>().ok()?,
            duration_ms: duration.parse::<u16>().ok()?,
        })
    }
}
#[derive(Clone, Copy)]
pub struct Pose {
    pub posture: Posture,
    pub x: i32,
    pub y: i32,
    pub gaze: i32,
    pub gaze_y: i32,
    pub eyes: Eyes,
    pub twitch: bool,
    pub mouth: i32,
    pub milk_foam: bool,
    pub tail: i32,
    pub stretch: i32,
    pub curl: Option<i32>,
    pub typing: i32,
    pub prop: Prop,
    pub paint: fn(&mut Stamp, usize),
    pub look: CatLook,
    pub intensity: u8,
    pub blink: u8,
    pub brow: Brow,
    pub head_dx: i32,
    pub head_dy: i32,
    pub ear_l: i32,
    pub ear_r: i32,
    pub paw_l: i32,
    pub paw_r: i32,
    pub swat: u8,
    pub leg_l: i32,
    pub leg_r: i32,
    pub breath: i32,
    pub tail_curl: i32,
    pub markings: Marking,
    pub whiskers: bool,
    pub effects: [Effect; EFFECT_LIMIT],
    pub paw_item_l: Item,
    pub paw_item_r: Item,
}
impl Pose {
    pub fn head_origin(&self) -> (i32, i32) {
        (self.x + self.head_dx, self.y + self.head_dy + self.breath)
    }
    pub fn paw_lift(&self, side: i32) -> i32 {
        if side < 0 {
            self.paw_l
        } else if self.look.arms == Arms::Wave && self.paw_r == 0 {
            3
        } else {
            self.paw_r
        }
        .clamp(0, 6)
    }
    pub fn paw_anchor(&self, side: i32) -> (i32, i32) {
        if side > 0
            && let Some(grip) = self.meal_grip(side)
        {
            return grip.wrist;
        }
        if let Some((x, y)) = self.posture.wrist(side) {
            return (x, y - self.paw_lift(side).min(3));
        }
        let lift = self.paw_lift(side);
        if self.prop == Prop::Laptop {
            let tap = i32::from(self.typing == side) * 2;
            return (if side < 0 { 8 } else { 31 }, 29 - tap - lift.min(3));
        }
        if self.look.arms == Arms::Hold {
            let (x, y) = self.head_origin();
            return (x + 6 * side, y + 22 - lift.min(4));
        }
        if self.stretch > 0 {
            let reach = 3 * self.stretch.min(3);
            return (20 + side * (7 + reach), 26 - reach);
        }
        if self.prop == Prop::Butterfly && side > 0 && lift > 0 {
            return [(25, 29), (30, 26), (35, 23), (37, 20), (33, 23)][lift.min(5) as usize - 1];
        }
        let rest = if matches!(self.prop, Prop::Bowl | Prop::Meal(..)) {
            12
        } else {
            5
        };
        let (distance, y) = [
            (rest, 32),
            (10, 23),
            (12, 22),
            (14, 21),
            (15, 20),
            (14, 19),
            (12, 19),
        ][lift as usize];
        (20 + side * distance, y)
    }
    pub fn tail_anchor(&self) -> (i32, i32) {
        (self.x + 10, self.y + 31)
    }
    pub fn visible_gear(&self) -> [u8; 3] {
        let mask = self.layers();
        [
            self.look.hat as u8 * u8::from(mask.contains(Layer::Hat)),
            self.look.glasses as u8 * u8::from(mask.contains(Layer::Glasses)),
            self.look.neck as u8 * u8::from(mask.contains(Layer::Neck)),
        ]
    }
    pub fn layers(&self) -> LayerSet {
        let sleep = self.curl.is_some();
        let curl = self.curl.unwrap_or(0);
        let mut set = LayerSet::EMPTY
            .with(Layer::Body)
            .with(Layer::FrontProp)
            .with(Layer::Effects);
        let front = self.posture != Posture::Back;
        if !sleep
            && matches!(
                self.posture,
                Posture::Sit | Posture::Side | Posture::Prone | Posture::Crouch | Posture::Chin
            )
        {
            set = set.with(Layer::Tail);
        }
        if curl < 3 {
            set = set.with(Layer::Head);
            if self.posture == Posture::Sit {
                set = set.with(Layer::Arms);
            }
            if front {
                set = set.with(Layer::Face).with(Layer::Eyes).with(Layer::Mouth);
            }
        }
        if front && self.look.glasses != Glasses::None {
            set = set.with(Layer::Glasses);
        }
        if self.look.hat != Hat::None {
            set = set.with(Layer::Hat);
        }
        if self.look.neck != Neck::None
            && !matches!(
                self.posture,
                Posture::Chin | Posture::BellyUp | Posture::Hide
            )
        {
            set = set.with(Layer::Neck);
        }
        if front
            && (self.look.item != Item::None
                || self.paw_item_l != Item::None
                || self.paw_item_r != Item::None)
        {
            set = set.with(Layer::Item);
        }
        set
    }
    pub fn compatible(&self, layer: Layer) -> bool {
        self.layers().contains(layer)
    }
    pub fn with_effect(mut self, effect: Effect) -> Pose {
        self.effects = [effect, Effect::None, Effect::None, Effect::None];
        self
    }
    pub fn push_effect(&mut self, effect: Effect) {
        for slot in self.effects.iter_mut() {
            if *slot == Effect::None {
                *slot = effect;
                return;
            }
        }
    }
}
pub const EYES_TOKENS: &[&str] = &[
    "open", "half", "closed", "happy", "money", "cold", "sad", "angry", "wide",
];
pub const MOUTH_TOKENS: &[&str] = &["neutral", "smile", "open", "chew", "sip"];
pub const ARMS_TOKENS: &[&str] = &["down", "wave", "hold"];
pub const EARS_TOKENS: &[&str] = &["pointed", "folded", "tufted"];
pub const HEAD_TOKENS: &[&str] = &["round", "fluffy"];
pub const OUTLINE_TOKENS: &[&str] = &["normal", "bold", "soft"];
pub const HAT_TOKENS: &[&str] = &[
    "none", "cap", "beanie", "crown", "party", "headset", "chef", "beret", "wizard",
];
pub const GLASSES_TOKENS: &[&str] = &[
    "none", "round", "shades", "nerd", "hearts", "aviator", "monocle",
];
pub const ITEM_TOKENS: &[&str] = &[
    "none",
    "cookie",
    "fish",
    "straw",
    "mug",
    "espresso",
    "latte",
    "croissant",
    "donut",
    "strawberry",
];
pub const FUR_TOKENS: &[&str] = &["orange", "gray", "black", "cream"];
pub const BUILD_TOKENS: &[&str] = &["slim", "normal", "fluffy"];
pub const TAIL_TOKENS: &[&str] = &["classic", "fluffy", "short"];
pub const BROW_TOKENS: &[&str] = &["neutral", "raised", "furrowed", "soft"];
pub const MARKING_TOKENS: &[&str] = &["none", "stripes", "patch", "tuxedo"];
pub const EFFECT_TOKENS: &[&str] = &[
    "none",
    "hearts",
    "sparkle",
    "zzz",
    "steam",
    "blush",
    "sweat",
    "note",
    "coin_rain",
    "stock_up",
    "stock_down",
    "dizzy",
];
pub const GAZE_TOKENS: &[&str] = &[
    "center",
    "left",
    "right",
    "up",
    "down",
    "up_left",
    "up_right",
    "down_left",
    "down_right",
];
pub const BUBBLE_TYPE_TOKENS: &[&str] = &["none", "thought", "speech", "quote"];
pub const BUBBLE_STYLE_TOKENS: &[&str] = &["pixel"];
pub const BUBBLE_ICON_TOKENS: &[&str] = &[
    "none",
    "stock_up",
    "stock_down",
    "heart",
    "note",
    "zzz",
    "cup",
    "sparkle",
    "coffee",
    "sleep",
    "star",
    "bell",
];
pub const TRANSITION_TOKENS: &[&str] = &[
    "none",
    "pop_in",
    "settle",
    "fade",
    "slide",
    "restore_previous",
];
pub const MOTION_TOKENS: &[&str] = &[
    "idle", "breathe", "bounce", "dance", "shiver", "walk", "nod", "tilt", "look", "turn", "wave",
    "reach", "tap", "wag", "twitch", "swish", "blink", "perk", "chew", "talk", "sip", "purr",
    "sleep", "speak", "sway", "flick",
];
