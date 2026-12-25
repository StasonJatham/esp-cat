mod adventure;
mod demand;
mod game;
mod rooms;
pub use adventure::Story;
pub(super) use demand::Demand;
pub(crate) use rooms::{Object, Rooms};
mod gear;
mod motion;
mod story;
use super::{Context, Engine, Feelings, Frame, Id, art::*};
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

fn stream(random: u32, slot: u32) -> u32 {
    let n = random.wrapping_add(slot.wrapping_mul(0x9e3779b9));
    let n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    let n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}

pub(super) fn draw(
    used: &mut u16,
    allowed: u16,
    seed: u32,
    weight: impl Fn(usize) -> u32,
) -> usize {
    let mut choices = allowed & !*used;
    if choices == 0 {
        *used = 0;
        choices = allowed;
    }
    let mut total = 0;
    let mut selected = 0;
    while choices != 0 {
        let index = choices.trailing_zeros() as usize;
        choices &= choices - 1;
        let w = weight(index);
        total += w;
        if stream(seed, index as u32) % total < w {
            selected = index;
        }
    }
    *used |= 1 << selected;
    selected
}

fn weight(id: Id, feelings: Feelings) -> u32 {
    let need = match id {
        Id::Lunch => feelings.hungry,
        Id::Sleep | Id::ReactRelaxed => feelings.tired,
        Id::ReactCurious | Id::ReactSurprised => feelings.curious,
        Id::ReactDance | Id::ReactWave => feelings.happy,
        Id::ReactJump => feelings.bored,
        _ => 0,
    };
    1 + u32::from(need) / 20
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IdleScene {
    pub dish: Option<Dish>,
    pub hat: Hat,
    pub glasses: Glasses,
    pub eyes: Eyes,
    pub scarf: bool,
    motion: motion::Motion,
    pub beat: Id,
    pub story: Story,
    pub stage: u8,
    pub variant: u8,
    pub(crate) object: Option<Object>,
    pub(crate) book_open: bool,
    room: Option<crate::state::Theme>,
    ending: Id,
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
    fn new(id: Id, c: Context, random: u32, styles: &mut u16) -> Self {
        let gear = gear::Wardrobe::new(c);
        let dish = (id == Id::Lunch).then(|| Dish::snack(c.hour, stream(random, 1)));
        Self {
            story: Story::pick(id, c, dish, stream(random, 11)),
            stage: 0,
            variant: stream(random, 12) as u8,
            object: None,
            book_open: false,
            room: None,
            ending: Id::ReactBashful,
            beat: if id == Id::ReactDrink && !(6..18).contains(&c.hour) {
                Id::Latte
            } else {
                id
            },
            dish,
            hat: gear.hat(id, stream(random, 2)),
            glasses: gear.glasses(id, styles, stream(random, 3)),
            eyes: match stream(random, 4) % 4 {
                _ if id == Id::Sleep => Eyes::Closed,
                0 => Eyes::Half,
                1 => Eyes::Happy,
                _ => Eyes::Open,
            },
            scarf: gear.scarf(id, stream(random, 5)),
            motion: motion::Motion::new(stream(random, 6)),
        }
    }

    pub(super) fn compatible(self, c: Context) -> bool {
        gear::Wardrobe::new(c).fits(self) && self.story.fits(c)
    }

    pub fn pose(self, frame: Frame, seasonal: bool) -> Pose {
        let action = frame.id;
        let frame = Frame {
            id: self.beat,
            ..frame
        };
        let f = usize::from(frame.index);
        let pose = self.story_pose(action, f);
        let mut p = pose.unwrap_or_else(|| frame.id.pose(f));
        if frame.id == Id::Sleep {
            return p;
        }
        if let Some(dish) = self.dish {
            dish.serve(&mut p, f);
            if self.story == Story::Supper && f == 15 {
                p.paw_l = 6;
                p.head_dx = -2;
                p.head_dy = 1;
                p.look.mouth = Mouth::Chew;
            }
        } else {
            if pose.is_none() {
                self.motion.apply(frame, &mut p);
            }
            if self.scarf {
                p.look.neck = Neck::Scarf;
            }
            if self.eyes == Eyes::Happy && pose.is_none() {
                p.look.mouth = Mouth::Smile;
            }
        }
        if p.eyes == Eyes::Open && self.stage == 0 {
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
            (self.gesture().is_some()
                || self.frame.id == Id::Lunch
                || (self.idle.is_some() && self.frame.id != Id::Sleep))
                .then(|| Composition {
                    idle_scene: self.idle,
                    gesture: self.gesture(),
                    ..Composition::base()
                })
        })
    }

    pub(super) fn pick_idle(&mut self, selected: Option<Id>, random: u32) -> Option<Id> {
        let selected = selected.filter(|id| {
            !self.context.at_desk()
                || id.spec().mode != super::Mode::Bonus
                || !self
                    .last_bonus
                    .is_some_and(|last| last.spec().mode == super::Mode::Bonus)
                || matches!(id, Id::Gain | Id::Loss)
        });
        if !matches!(selected, None | Some(Id::Hearts | Id::Chase)) {
            return selected;
        }
        if selected.is_some()
            && !matches!(self.last_bonus, Some(Id::Hearts | Id::Chase))
            && stream(random, 7) < u32::MAX / 7
        {
            return selected;
        }
        let mut allowed = (1 << ACTIONS.len()) - 1;
        if let Some(i) = ACTIONS.iter().position(|&id| Some(id) == self.last_bonus) {
            allowed &= !(1 << i);
        }
        let feelings = self.idle_feelings();
        let index = self.demand.pick(
            &mut self.idle_actions,
            allowed,
            stream(random, 8),
            feelings,
            self.needs,
        );
        let id = ACTIONS[index];
        self.consumption = Default::default();
        let mut scene = IdleScene::new(id, self.context, random, &mut self.idle_styles[index]);
        self.rooms.assign(&mut scene);
        scene.plan(feelings, &mut self.last_game);
        self.idle = Some(scene);
        Some(id)
    }
}
