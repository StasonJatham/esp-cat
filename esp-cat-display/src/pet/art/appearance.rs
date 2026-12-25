use super::*;

impl Eyes {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "open" => Self::Open,
            "half" => Self::Half,
            "closed" => Self::Closed,
            "happy" => Self::Happy,
            "money" => Self::Money,
            "cold" => Self::Cold,
            "sad" => Self::Sad,
            "angry" => Self::Angry,
            "wide" => Self::Wide,
            "suspicious" => Self::Suspicious,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Half => "half",
            Self::Closed => "closed",
            Self::Happy => "happy",
            Self::Money => "money",
            Self::Cold => "cold",
            Self::Sad => "sad",
            Self::Angry => "angry",
            Self::Wide => "wide",
            Self::Suspicious => "suspicious",
        }
    }
}
impl Mouth {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "neutral" => Self::Neutral,
            "smile" => Self::Smile,
            "open" => Self::Open,
            "chew" => Self::Chew,
            "sip" => Self::Sip,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Smile => "smile",
            Self::Open => "open",
            Self::Chew => "chew",
            Self::Sip => "sip",
        }
    }
}
impl Arms {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "down" => Self::Down,
            "wave" => Self::Wave,
            "hold" => Self::Hold,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Down => "down",
            Self::Wave => "wave",
            Self::Hold => "hold",
        }
    }
}
impl Ears {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "pointed" | "upright" => Self::Pointed,
            "folded" => Self::Folded,
            "tufted" => Self::Tufted,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pointed => "pointed",
            Self::Folded => "folded",
            Self::Tufted => "tufted",
        }
    }
}
impl HeadShape {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "round" => Self::Round,
            "fluffy" => Self::Fluffy,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Round => "round",
            Self::Fluffy => "fluffy",
        }
    }
}
impl Outline {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "normal" => Self::Normal,
            "bold" => Self::Bold,
            "soft" => Self::Soft,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Bold => "bold",
            Self::Soft => "soft",
        }
    }
}
impl Hat {
    pub const fn headroom(self) -> i32 {
        match self {
            Self::None | Self::Headset => 0,
            Self::Cap | Self::Santa => 4,
            Self::Crown | Self::Party | Self::Beanie | Self::Chef | Self::Beret | Self::Wizard => 2,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "none" => Self::None,
            "cap" => Self::Cap,
            "beanie" => Self::Beanie,
            "crown" => Self::Crown,
            "party" => Self::Party,
            "headset" => Self::Headset,
            "chef" => Self::Chef,
            "beret" => Self::Beret,
            "wizard" => Self::Wizard,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Cap => "cap",
            Self::Beanie => "beanie",
            Self::Crown => "crown",
            Self::Party => "party",
            Self::Headset => "headset",
            Self::Chef => "chef",
            Self::Beret => "beret",
            Self::Wizard => "wizard",
            Self::Santa => "santa",
        }
    }
}
impl Glasses {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "none" => Self::None,
            "round" => Self::Round,
            "shades" => Self::Shades,
            "nerd" => Self::Nerd,
            "hearts" => Self::Hearts,
            "aviator" => Self::Aviator,
            "monocle" => Self::Monocle,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Round => "round",
            Self::Shades => "shades",
            Self::Nerd => "nerd",
            Self::Hearts => "hearts",
            Self::Aviator => "aviator",
            Self::Monocle => "monocle",
        }
    }
}
impl Item {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "none" => Self::None,
            "cookie" => Self::Cookie,
            "fish" => Self::Fish,
            "straw" => Self::Straw,
            "mug" => Self::Mug,
            "espresso" => Self::Espresso,
            "latte" => Self::Latte,
            "croissant" => Self::Croissant,
            "donut" => Self::Donut,
            "strawberry" => Self::Strawberry,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Cookie => "cookie",
            Self::Fish => "fish",
            Self::Straw => "straw",
            Self::Mug => "mug",
            Self::Espresso => "espresso",
            Self::Latte => "latte",
            Self::Croissant => "croissant",
            Self::Donut => "donut",
            Self::Strawberry => "strawberry",
        }
    }
}
impl Fur {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "orange" => Self::Orange,
            "gray" => Self::Gray,
            "black" => Self::Black,
            "cream" => Self::Cream,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Orange => "orange",
            Self::Gray => "gray",
            Self::Black => "black",
            Self::Cream => "cream",
        }
    }
}
impl Build {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "slim" => Self::Slim,
            "normal" => Self::Normal,
            "fluffy" => Self::Fluffy,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Slim => "slim",
            Self::Normal => "normal",
            Self::Fluffy => "fluffy",
        }
    }
}
impl TailStyle {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "classic" => Self::Classic,
            "fluffy" => Self::Fluffy,
            "short" => Self::Short,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Fluffy => "fluffy",
            Self::Short => "short",
        }
    }
}
