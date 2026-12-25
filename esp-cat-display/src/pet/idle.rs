mod motion;
use super::{Context, Engine, Frame, Id, art::*};
use crate::animation::Composition;

pub(super) const ACTIONS: &[Id] = &[
    Id::ReactDance,
    Id::ReactWave,
    Id::ReactJump,
    Id::ReactCurious,
    Id::ReactBashful,
    Id::ReactRelaxed,
    Id::ReactProud,
    Id::ReactDrink,
    Id::ReactSurprised,
    Id::Sleep,
    Id::Lunch,
];

const _: () = assert!(ACTIONS.len() < u16::BITS as usize);

fn draw(used: &mut u16, allowed: u16, seed: u32) -> Option<usize> {
    let mut choices = allowed & !*used;
    if choices.count_ones() < 3 {
        *used = 0;
        choices = allowed;
    }
    let skip = seed.checked_rem(choices.count_ones())?;
    for _ in 0..skip {
        choices &= choices - 1;
    }
    let index = choices.trailing_zeros();
    *used |= 1 << index;
    Some(index as usize)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IdleScene {
    pub dish: Option<Dish>,
    pub hat: Hat,
    pub glasses: Glasses,
    pub eyes: Eyes,
    pub scarf: bool,
    motion: motion::Motion,
}

pub(super) fn bonus_glasses(id: Id, random: u32) -> Glasses {
    if !matches!(
        id,
        Id::Chase | Id::Hearts | Id::Christmas | Id::Rain | Id::Overcast | Id::Frost
    ) {
        return Glasses::None;
    }
    match (random >> 8) % 8 {
        0 => Glasses::Round,
        1 => Glasses::Nerd,
        2 if matches!(id, Id::Hearts | Id::Christmas) => Glasses::Hearts,
        _ => Glasses::None,
    }
}

impl IdleScene {
    fn new(id: Id, c: Context, random: u32, style: usize) -> Self {
        let meal = id == Id::Lunch;
        let nap = id == Id::Sleep;
        let warm = c.has(Context::WARM | Context::HOT | Context::SUN);
        let dish = meal.then(|| Dish::snack(c.hour, random));
        let hat = match (random >> 8) % 8 {
            _ if nap => Hat::None,
            0..=2 if meal => Hat::Chef,
            0 => Hat::Beret,
            1 => Hat::Crown,
            2 => Hat::Wizard,
            3 if !warm => Hat::Beanie,
            _ => Hat::None,
        };
        let glasses = match style % 4 {
            _ if nap || meal => Glasses::None,
            1 => Glasses::Nerd,
            2 => Glasses::Round,
            3 if c.summer_outfit(Context::SUN) => Glasses::Shades,
            3 => Glasses::Hearts,
            _ => Glasses::None,
        };
        let eyes = if nap {
            Eyes::Closed
        } else if style & 4 != 0 {
            Eyes::Happy
        } else if random & 1 == 0 {
            Eyes::Half
        } else {
            Eyes::Open
        };
        Self {
            dish,
            motion: motion::Motion::new(random),
            hat,
            glasses,
            eyes,
            scarf: !nap && !meal && !warm && id != Id::ReactDrink && random & 0x80 != 0,
        }
    }

    pub(super) fn compatible(self, c: Context) -> bool {
        let warm = c.has(Context::WARM | Context::HOT | Context::SUN);
        !(warm && (self.scarf || self.hat == Hat::Beanie))
            && (self.glasses != Glasses::Shades || c.summer_outfit(Context::SUN))
    }

    pub fn pose(self, frame: Frame, seasonal: bool) -> Pose {
        let f = usize::from(frame.index);
        let mut p = frame.id.pose(f);
        if frame.id == Id::Sleep {
            return p;
        }
        if let Some(dish) = self.dish {
            dish.serve(&mut p, f);
        } else {
            if frame.id == Id::ReactDrink {
                p = Id::Coffee.pose(f);
            } else {
                self.motion.apply(frame, &mut p);
            }
            if self.scarf {
                p.look.neck = Neck::Scarf;
            }
            if self.eyes == Eyes::Happy {
                p.look.mouth = Mouth::Smile;
            }
        }
        if p.eyes == Eyes::Open {
            p.eyes = self.eyes;
        }
        if !seasonal {
            p.look.hat = self.hat;
        }
        p.look.glasses = self.glasses;
        p
    }
}

impl Engine {
    pub fn idle_scene(&self) -> Option<IdleScene> {
        self.idle
    }

    pub fn display_composition(&self, now: u64) -> Option<Composition> {
        self.v2_composition(now).or_else(|| {
            (self.frame.id == Id::Lunch || (self.idle.is_some() && self.frame.id != Id::Sleep))
                .then(|| Composition {
                    idle_scene: self.idle,
                    ..Composition::base()
                })
        })
    }

    pub(super) fn pick_idle(&mut self, selected: Option<Id>, random: u32) -> Option<Id> {
        if !matches!(selected, None | Some(Id::Hearts | Id::Chase)) {
            return selected;
        }
        let seed = random.wrapping_mul(0x9e3779b9).rotate_right(16);
        if selected.is_some() && selected != self.last_bonus && seed < u32::MAX / 7 {
            return selected;
        }
        let mut allowed = (1 << ACTIONS.len()) - 1;
        if let Some(i) = ACTIONS.iter().position(|&id| Some(id) == self.last_bonus) {
            allowed &= !(1 << i);
        }
        let index = draw(&mut self.idle_actions, allowed, seed)?;
        let id = ACTIONS[index];
        let style = draw(&mut self.idle_styles[index], 0xff, seed.rotate_left(11))?;
        self.idle = Some(IdleScene::new(
            id,
            self.context,
            seed.rotate_left(19),
            style,
        ));
        Some(id)
    }
}
