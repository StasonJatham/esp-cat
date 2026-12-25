use super::{ACTIONS, Feelings, Id, draw, weight};

const TARGETS: [Id; 5] = [
    Id::Lunch,
    Id::Sleep,
    Id::ReactDance,
    Id::ReactCurious,
    Id::ReactJump,
];
const EXTRA: u16 = 1 << ACTIONS.len();

#[derive(Default)]
pub(in crate::pet) struct Demand {
    active: Option<u8>,
    recent: [Option<Id>; 2],
}

impl Demand {
    fn target(&mut self, needs: Option<[u8; 5]>) -> Option<Id> {
        let levels = needs.unwrap_or_default();
        if self.active.is_none_or(|i| levels[i as usize] < 70) {
            self.active = levels
                .iter()
                .enumerate()
                .filter(|(_, v)| **v >= 85)
                .max_by_key(|(_, v)| **v)
                .map(|(i, _)| i as u8);
        }
        self.active.map(|i| TARGETS[i as usize])
    }

    pub(super) fn pick(
        &mut self,
        used: &mut u16,
        allowed: u16,
        seed: u32,
        feelings: Feelings,
        needs: Option<[u8; 5]>,
    ) -> usize {
        let target = self.target(needs);
        let bonus = ACTIONS
            .iter()
            .position(|&id| Some(id) == target)
            .filter(|&i| {
                *used & EXTRA == 0
                    && *used & allowed & (1 << i) != 0
                    && !self.recent.contains(&target)
            });
        let choices = if bonus.is_some() {
            allowed | EXTRA
        } else {
            allowed
        };
        let resolve = |i| {
            if i == ACTIONS.len() {
                bonus.unwrap_or(0)
            } else {
                i
            }
        };
        let index = resolve(draw(used, choices, seed, |i| {
            weight(ACTIONS[resolve(i)], feelings)
        }));
        self.recent = [Some(ACTIONS[index]), self.recent[0]];
        index
    }
}
