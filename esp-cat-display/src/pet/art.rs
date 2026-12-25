pub type Stamp<'a> = dyn FnMut(i32, i32, i32, &[&str]) + 'a;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eyes {
    Open,
    Half,
    Closed,
    Happy,
    Money,
    Cold,
    Sad,
    Angry,
    Wide,
    Suspicious,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    None,
    Laptop,
    Bowl,
    Meal(Dish, u8),
    Coins,
    Hearts,
    Butterfly,
    Door,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ears {
    Pointed,
    Folded,
    Tufted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadShape {
    Round,
    Fluffy,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouth {
    Neutral,
    Smile,
    Open,
    Chew,
    Sip,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hat {
    None,
    Cap,
    Beanie,
    Crown,
    Party,
    Headset,
    Chef,
    Beret,
    Wizard,
    Santa,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neck {
    None,
    Scarf,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glasses {
    None,
    Round,
    Shades,
    Nerd,
    Hearts,
    Aviator,
    Monocle,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    None,
    Cookie,
    Fish,
    Straw,
    Mug,
    Espresso,
    Latte,
    Croissant,
    Donut,
    Strawberry,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fur {
    Orange,
    Gray,
    Black,
    Cream,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    Slim,
    Normal,
    Fluffy,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arms {
    Down,
    Wave,
    Hold,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TailStyle {
    Classic,
    Fluffy,
    Short,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outline {
    Normal,
    Bold,
    Soft,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brow {
    Neutral,
    Raised,
    Angry,
    Sad,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marking {
    Tabby,
    Bib,
    Patches,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    Zzz,
    Sparkle,
    Note,
    Steam,
    Sweat,
    Dizzy,
    CoinRain,
    Hearts,
    Blush,
    StockUp,
    StockDown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gaze {
    Center,
    Left,
    Right,
    Up,
    Down,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleKind {
    None,
    Thought,
    Speech,
    Quote,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleStyle {
    Pixel,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleIcon {
    None,
    StockUp,
    StockDown,
    Coffee,
    Heart,
    Sleep,
    Bell,
    Star,
    Note,
    Sparkle,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Tail,
    Body,
    Arms,
    Head,
    Face,
    Eyes,
    Mouth,
    Glasses,
    Hat,
    Neck,
    Item,
    FrontProp,
    Effects,
    Bubble,
}
pub const LAYER_COUNT: usize = 14;
impl Layer {
    pub const ORDER: [Layer; LAYER_COUNT] = [
        Layer::Tail,
        Layer::Body,
        Layer::Arms,
        Layer::Head,
        Layer::Face,
        Layer::Eyes,
        Layer::Mouth,
        Layer::Glasses,
        Layer::Hat,
        Layer::Neck,
        Layer::Item,
        Layer::FrontProp,
        Layer::Effects,
        Layer::Bubble,
    ];
    pub const fn index(self) -> usize {
        self as usize
    }
    pub const fn bit(self) -> u16 {
        1 << self as u16
    }
    pub const fn occludes(self, below: Layer) -> bool {
        (self as usize) > (below as usize)
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tail => "tail",
            Self::Body => "body",
            Self::Arms => "arms",
            Self::Head => "head",
            Self::Face => "face",
            Self::Eyes => "eyes",
            Self::Mouth => "mouth",
            Self::Glasses => "glasses",
            Self::Hat => "hat",
            Self::Neck => "neck",
            Self::Item => "item",
            Self::FrontProp => "front_props",
            Self::Effects => "effects",
            Self::Bubble => "bubble",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayerSet(pub u16);
impl LayerSet {
    pub const EMPTY: Self = Self(0);
    pub const ALL: Self = Self((1 << LAYER_COUNT) - 1);
    pub const fn single(layer: Layer) -> Self {
        Self(layer.bit())
    }
    pub const fn contains(self, layer: Layer) -> bool {
        self.0 & layer.bit() != 0
    }
    pub const fn with(self, layer: Layer) -> Self {
        Self(self.0 | layer.bit())
    }
    pub const fn without(self, layer: Layer) -> Self {
        Self(self.0 & !layer.bit())
    }
    pub const fn merge(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
    pub fn count(self) -> u32 {
        self.0.count_ones()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LookOverlay {
    pub hat: Hat,
    pub glasses: Glasses,
    pub item: Item,
    pub fur: Fur,
    pub build: Build,
    pub tail: TailStyle,
}
impl LookOverlay {
    pub const DEFAULT: Self = Self {
        hat: Hat::None,
        glasses: Glasses::None,
        item: Item::None,
        fur: Fur::Orange,
        build: Build::Normal,
        tail: TailStyle::Classic,
    };
    pub const fn new(
        hat: Hat,
        glasses: Glasses,
        item: Item,
        fur: Fur,
        build: Build,
        tail: TailStyle,
    ) -> Self {
        Self {
            hat,
            glasses,
            item,
            fur,
            build,
            tail,
        }
    }
    pub fn parse_tokens(
        hat: &str,
        glasses: &str,
        item: &str,
        fur: &str,
        build: &str,
        tail: &str,
    ) -> Option<Self> {
        Some(Self {
            hat: Hat::parse(hat)?,
            glasses: Glasses::parse(glasses)?,
            item: Item::parse(item)?,
            fur: Fur::parse(fur)?,
            build: Build::parse(build)?,
            tail: TailStyle::parse(tail)?,
        })
    }
    pub fn is_default(self) -> bool {
        self == Self::DEFAULT
    }
    pub fn apply(self, pose: &mut Pose) {
        pose.look.hat = self.hat;
        pose.look.glasses = self.glasses;
        pose.look.item = self.item;
        pose.look.fur = self.fur;
        pose.look.build = self.build;
        pose.look.tail = self.tail;
    }
    pub fn with(self, mut pose: Pose) -> Pose {
        self.apply(&mut pose);
        pose
    }
    pub fn of(look: CatLook) -> Self {
        Self {
            hat: look.hat,
            glasses: look.glasses,
            item: look.item,
            fur: look.fur,
            build: look.build,
            tail: look.tail,
        }
    }
}
pub const fn look_overlay(
    hat: Hat,
    glasses: Glasses,
    item: Item,
    fur: Fur,
    build: Build,
    tail: TailStyle,
) -> LookOverlay {
    LookOverlay::new(hat, glasses, item, fur, build, tail)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatLook {
    pub ears: Ears,
    pub head: HeadShape,
    pub mouth: Mouth,
    pub hat: Hat,
    pub neck: Neck,
    pub glasses: Glasses,
    pub item: Item,
    pub build: Build,
    pub arms: Arms,
    pub tail: TailStyle,
    pub fur: Fur,
    pub outline: Outline,
}
impl CatLook {
    pub const DEFAULT: CatLook = CatLook {
        ears: Ears::Pointed,
        head: HeadShape::Round,
        mouth: Mouth::Neutral,
        hat: Hat::None,
        neck: Neck::None,
        glasses: Glasses::None,
        item: Item::None,
        build: Build::Normal,
        arms: Arms::Down,
        tail: TailStyle::Classic,
        fur: Fur::Orange,
        outline: Outline::Normal,
    };
    pub fn with_overlay(self, overlay: LookOverlay) -> CatLook {
        CatLook {
            hat: overlay.hat,
            glasses: overlay.glasses,
            item: overlay.item,
            fur: overlay.fur,
            build: overlay.build,
            tail: overlay.tail,
            ..self
        }
    }
    pub fn overlay(self) -> LookOverlay {
        LookOverlay::of(self)
    }
}
impl Gaze {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "center" => Self::Center,
            "left" => Self::Left,
            "right" => Self::Right,
            "up" => Self::Up,
            "down" => Self::Down,
            "up_left" => Self::UpLeft,
            "up_right" => Self::UpRight,
            "down_left" => Self::DownLeft,
            "down_right" => Self::DownRight,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Center => "center",
            Self::Left => "left",
            Self::Right => "right",
            Self::Up => "up",
            Self::Down => "down",
            Self::UpLeft => "up_left",
            Self::UpRight => "up_right",
            Self::DownLeft => "down_left",
            Self::DownRight => "down_right",
        }
    }
    pub fn offsets(self) -> (i32, i32) {
        match self {
            Self::Center => (0, 0),
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
            Self::Up => (0, -1),
            Self::Down => (0, 1),
            Self::UpLeft => (-1, -1),
            Self::UpRight => (1, -1),
            Self::DownLeft => (-1, 1),
            Self::DownRight => (1, 1),
        }
    }
    pub fn apply(self, pose: &mut Pose) {
        let (gx, gy) = self.offsets();
        pose.gaze = gx;
        pose.gaze_y = gy;
    }
}
impl Brow {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "neutral" => Self::Neutral,
            "raised" => Self::Raised,
            "furrowed" | "angry" => Self::Angry,
            "soft" | "sad" => Self::Sad,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Raised => "raised",
            Self::Angry => "furrowed",
            Self::Sad => "soft",
        }
    }
}
impl Marking {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "tabby" | "stripes" | "none" => Self::Tabby,
            "bib" | "tuxedo" => Self::Bib,
            "patches" | "patch" => Self::Patches,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tabby => "stripes",
            Self::Bib => "tuxedo",
            Self::Patches => "patch",
        }
    }
}
impl Effect {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "none" => Self::None,
            "zzz" => Self::Zzz,
            "sparkle" => Self::Sparkle,
            "note" => Self::Note,
            "steam" => Self::Steam,
            "sweat" => Self::Sweat,
            "dizzy" => Self::Dizzy,
            "coin_rain" => Self::CoinRain,
            "hearts" => Self::Hearts,
            "blush" => Self::Blush,
            "stock_up" => Self::StockUp,
            "stock_down" => Self::StockDown,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Zzz => "zzz",
            Self::Sparkle => "sparkle",
            Self::Note => "note",
            Self::Steam => "steam",
            Self::Sweat => "sweat",
            Self::Dizzy => "dizzy",
            Self::CoinRain => "coin_rain",
            Self::Hearts => "hearts",
            Self::Blush => "blush",
            Self::StockUp => "stock_up",
            Self::StockDown => "stock_down",
        }
    }
}
impl BubbleKind {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "none" => Self::None,
            "thought" => Self::Thought,
            "speech" => Self::Speech,
            "quote" => Self::Quote,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Thought => "thought",
            Self::Speech => "speech",
            Self::Quote => "quote",
        }
    }
}
impl BubbleStyle {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "pixel" => Self::Pixel,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pixel => "pixel",
        }
    }
}
impl BubbleIcon {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "none" => Self::None,
            "stock_up" => Self::StockUp,
            "stock_down" => Self::StockDown,
            "coffee" | "cup" => Self::Coffee,
            "heart" => Self::Heart,
            "sleep" | "zzz" => Self::Sleep,
            "bell" => Self::Bell,
            "star" => Self::Star,
            "note" => Self::Note,
            "sparkle" => Self::Sparkle,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::StockUp => "stock_up",
            Self::StockDown => "stock_down",
            Self::Coffee => "cup",
            Self::Heart => "heart",
            Self::Sleep => "zzz",
            Self::Bell => "bell",
            Self::Star => "star",
            Self::Note => "note",
            Self::Sparkle => "sparkle",
        }
    }
}

#[path = "art/dishes.rs"]
mod dishes;
pub use dishes::Dish;
#[path = "art/motion.rs"]
mod motion;
pub use motion::*;

#[path = "art/appearance.rs"]
mod appearance;

#[path = "art/poses.rs"]
mod poses;
pub use poses::*;
