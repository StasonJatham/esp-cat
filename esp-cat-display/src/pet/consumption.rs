use super::{Engine, Id, art::Dish};

#[derive(Default)]
pub(super) enum Consumption {
    #[default]
    Waiting,
    Contact(Dish),
    Resting {
        since: u32,
        rest_ms: u16,
    },
    Paused(u16),
    Counted,
}

#[derive(Debug, PartialEq, Eq)]
pub enum EffectCredit {
    Meal,
    Nap,
}

impl Engine {
    pub fn presented(
        &mut self,
        now: u64,
        visible: bool,
        meal: Option<(Dish, u8)>,
    ) -> Option<EffectCredit> {
        use Consumption::*;
        let c = &mut self.consumption;
        if matches!(c, Counted) {
            return None;
        }
        if !visible || self.context.meeting || !self.context.online {
            match *c {
                Resting { rest_ms, .. } => *c = Paused(rest_ms),
                Contact(_) => *c = Waiting,
                _ => {}
            }
        } else if let Some((dish, phase)) = meal {
            if dish.contact(phase) {
                *c = Contact(dish);
            } else if matches!(*c,Contact(d) if d==dish) && (10..=15).contains(&phase) {
                *c = Counted;
                self.feelings.hungry = self.feelings.hungry.saturating_sub(20);
                return Some(EffectCredit::Meal);
            } else {
                *c = Waiting;
            }
        } else if self.frame.id == Id::Sleep
            && self.idle.is_some()
            && !matches!(self.frame.index, 10 | 11 | 1)
        {
            let tick = now as u32;
            let rest_ms = match *c {
                Resting { since, rest_ms } => {
                    rest_ms.saturating_add(tick.wrapping_sub(since).min(3000) as u16)
                }
                Paused(ms) => ms,
                _ => 0,
            };
            if rest_ms >= 3000 {
                *c = Counted;
                self.feelings.tired = self.feelings.tired.saturating_sub(20);
                return Some(EffectCredit::Nap);
            }
            *c = Resting {
                since: tick,
                rest_ms,
            };
        } else {
            *c = Waiting;
        }
        None
    }
}
