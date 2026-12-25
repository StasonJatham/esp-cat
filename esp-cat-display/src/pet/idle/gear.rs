use super::{Context, Glasses, Hat, Id, IdleScene, draw};

const GLASSES: [Glasses; 6] = [
    Glasses::None,
    Glasses::Round,
    Glasses::Nerd,
    Glasses::Hearts,
    Glasses::Monocle,
    Glasses::Shades,
];

pub(super) struct Wardrobe {
    warm: bool,
    sunny: bool,
}

impl Wardrobe {
    pub(super) fn new(c: Context) -> Self {
        Self {
            warm: c.has(Context::WARM | Context::HOT | Context::SUN),
            sunny: c.summer_outfit(Context::SUN),
        }
    }

    pub(super) fn fits(&self, scene: IdleScene) -> bool {
        !(self.warm && (scene.scarf || scene.hat == Hat::Beanie))
            && (self.sunny || scene.glasses != Glasses::Shades)
    }

    pub(super) fn hat(&self, id: Id, roll: u32) -> Hat {
        match roll % 8 {
            _ if id == Id::Sleep => Hat::None,
            0..=2 if id == Id::Lunch => Hat::Chef,
            0 => Hat::Beret,
            1 => Hat::Crown,
            2 => Hat::Wizard,
            3 if !self.warm => Hat::Beanie,
            4 => Hat::Cap,
            _ => Hat::None,
        }
    }

    pub(super) fn glasses(&self, id: Id, used: &mut u16, roll: u32) -> Glasses {
        if matches!(id, Id::Sleep | Id::Lunch) {
            return Glasses::None;
        }
        let count = GLASSES.len() - usize::from(!self.sunny);
        GLASSES[draw(used, (1 << count) - 1, roll, |_| 1)]
    }

    pub(super) fn scarf(&self, id: Id, roll: u32) -> bool {
        !self.warm && !matches!(id, Id::Sleep | Id::Lunch | Id::ReactDrink) && roll & 1 != 0
    }
}
